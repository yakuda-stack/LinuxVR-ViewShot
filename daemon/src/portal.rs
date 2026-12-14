use crate::log;
use futures_lite::StreamExt;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use zbus::blocking::Connection;
use zbus::message::Type;
use zbus::{MatchRule, Message, MessageStream};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

pub const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";
pub const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
pub const REQUEST_IFACE: &str = "org.freedesktop.portal.Request";
pub const SESSION_IFACE: &str = "org.freedesktop.portal.Session";
pub const REGISTRY_IFACE: &str = "org.freedesktop.host.portal.Registry";
pub const PROPERTIES_IFACE: &str = "org.freedesktop.DBus.Properties";
pub const DESKTOP_ID: &str = "linuxvr-viewshot";
pub const RECEIVE_TIMEOUT: Duration = Duration::from_millis(250);

pub type Options = HashMap<&'static str, Value<'static>>;
pub type Results = HashMap<String, OwnedValue>;

#[derive(Debug, Clone, PartialEq)]
pub enum PortalError {
    Cancelled(String),
    Failed(String),
}

impl std::fmt::Display for PortalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PortalError::Cancelled(s) | PortalError::Failed(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for PortalError {}

impl From<zbus::Error> for PortalError {
    fn from(e: zbus::Error) -> Self {
        PortalError::Failed(e.to_string())
    }
}

impl From<zbus::zvariant::Error> for PortalError {
    fn from(e: zbus::zvariant::Error) -> Self {
        PortalError::Failed(e.to_string())
    }
}

pub fn token_hex(bytes: usize) -> String {
    use std::io::Read;
    let mut buf = vec![0u8; bytes];
    let random = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut buf));
    if random.is_err() {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
            ^ u128::from(std::process::id());
        for (i, b) in buf.iter_mut().enumerate() {
            *b = (seed >> ((i % 16) * 8)) as u8;
        }
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn request_options() -> Options {
    let mut opts = Options::new();
    opts.insert("handle_token", Value::from(format!("viewshot_{}", token_hex(8))));
    opts
}

pub fn unwrap_variant<'a>(value: &'a Value<'a>) -> &'a Value<'a> {
    match value {
        Value::Value(inner) => unwrap_variant(inner),
        other => other,
    }
}

pub fn text_of(value: &Value) -> Option<String> {
    match unwrap_variant(value) {
        Value::Str(s) => Some(s.to_string()),
        Value::ObjectPath(p) => Some(p.to_string()),
        _ => None,
    }
}

pub fn result_text(results: &Results, key: &str) -> String {
    results.get(key).and_then(|v| text_of(v)).unwrap_or_default()
}

pub fn dict_text(value: &Value, key: &str) -> Option<String> {
    let Value::Dict(dict) = unwrap_variant(value) else { return None };
    dict.iter().find(|(k, _)| text_of(k).as_deref() == Some(key)).and_then(|(_, v)| text_of(v))
}

pub fn is_signal(msg: &Message, interface: &str, member: &str) -> bool {
    let header = msg.header();
    msg.message_type() == Type::Signal
        && header.interface().is_some_and(|i| i.as_str() == interface)
        && header.member().is_some_and(|m| m.as_str() == member)
}

pub fn path_of(msg: &Message) -> String {
    msg.header().path().map(|p| p.to_string()).unwrap_or_default()
}

pub struct Portal {
    conn: Connection,
    signals: MessageStream,
    stop: Arc<AtomicBool>,
}

impl Portal {
    pub fn open(stop: Arc<AtomicBool>) -> Result<Portal, PortalError> {
        let conn = Connection::session()?;
        let rule = MatchRule::builder().msg_type(Type::Signal).path_namespace(PORTAL_PATH)?.build();
        let signals = zbus::block_on(MessageStream::for_match_rule(rule, conn.inner(), Some(64)))?;
        Ok(Portal { conn, signals, stop })
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    pub fn call<B>(&self, path: &str, interface: &str, method: &str, body: &B) -> Result<Message, PortalError>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        self.conn
            .call_method(Some(PORTAL_NAME), path, Some(interface), method, body)
            .map_err(|e| PortalError::Failed(format!("{method}: {e}")))
    }

    pub fn register_app(&self) {
        if let Err(e) = self.call(PORTAL_PATH, REGISTRY_IFACE, "Register", &(DESKTOP_ID, Options::new())) {
            log::line(&format!("Portal: Registry nicht verfügbar: {e}"));
        }
    }

    pub fn version(&self, interface: &str) -> Result<u32, PortalError> {
        let reply = self.call(PORTAL_PATH, PROPERTIES_IFACE, "Get", &(interface, "version"))?;
        let value: OwnedValue = reply.body().deserialize()?;
        match unwrap_variant(&value) {
            Value::U32(v) => Ok(*v),
            other => Err(PortalError::Failed(format!("version: {other:?}"))),
        }
    }

    pub fn receive(&mut self, timeout: Duration) -> Option<Message> {
        let signals = &mut self.signals;
        zbus::block_on(futures_lite::future::or(async { signals.next().await.and_then(Result::ok) }, async {
            async_io::Timer::after(timeout).await;
            None
        }))
    }

    pub fn request<B>(
        &mut self,
        interface: &str,
        method: &str,
        body: &B,
        timeout: Option<Duration>,
        stopped: &str,
        mut other: impl FnMut(&Message),
    ) -> Result<Results, PortalError>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        let reply = self.call(PORTAL_PATH, interface, method, body)?;
        let path: OwnedObjectPath = reply.body().deserialize()?;
        let deadline = timeout.map(|t| Instant::now() + t);
        loop {
            if self.stopped() {
                return Err(PortalError::Cancelled(stopped.to_string()));
            }
            if deadline.is_some_and(|d| Instant::now() >= d) {
                return Err(PortalError::Cancelled(format!("{method}: keine Antwort")));
            }
            let Some(msg) = self.receive(RECEIVE_TIMEOUT) else { continue };
            if is_signal(&msg, REQUEST_IFACE, "Response") && path_of(&msg) == path.as_str() {
                let (code, results): (u32, Results) = msg.body().deserialize()?;
                if code != 0 {
                    return Err(PortalError::Cancelled(format!("{method}: Antwort {code}")));
                }
                return Ok(results);
            }
            other(&msg);
        }
    }

    pub fn close_session(&self, session: &str) {
        if session.is_empty() {
            return;
        }
        let _ = self.conn.call_method(Some(PORTAL_NAME), session, Some(SESSION_IFACE), "Close", &());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_and_options() {
        let t = token_hex(8);
        assert_eq!(t.len(), 16);
        assert!(t.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(token_hex(8), t);
        let opts = request_options();
        let token = text_of(&opts["handle_token"]).unwrap();
        assert!(token.starts_with("viewshot_") && token.len() == "viewshot_".len() + 16);
    }

    #[test]
    fn values_are_read_through_variants() {
        let nested = Value::Value(Box::new(Value::from("abc")));
        assert_eq!(text_of(&nested).as_deref(), Some("abc"));
        let mut results = Results::new();
        results.insert(
            "session_handle".into(),
            OwnedValue::try_from(Value::from(zbus::zvariant::ObjectPath::try_from("/org/x/1").unwrap())).unwrap(),
        );
        assert_eq!(result_text(&results, "session_handle"), "/org/x/1");
        assert_eq!(result_text(&results, "missing"), "");
        let mut dict = HashMap::new();
        dict.insert("trigger_description", Value::from("Alt+Y"));
        let value = Value::from(dict);
        assert_eq!(dict_text(&value, "trigger_description").as_deref(), Some("Alt+Y"));
        assert_eq!(dict_text(&value, "other"), None);
    }

    #[test]
    fn error_text() {
        assert_eq!(PortalError::Cancelled("Start: Antwort 1".into()).to_string(), "Start: Antwort 1");
    }
}
