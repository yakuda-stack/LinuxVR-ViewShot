use crate::portal::{self, Options, Portal, PortalError, Results, PORTAL_PATH};
use crate::stream;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
use zbus::zvariant::{ObjectPath, Value};

pub const SCREENCAST_IFACE: &str = "org.freedesktop.portal.ScreenCast";
pub const SOURCE_MONITOR: u32 = 1;
pub const SOURCE_WINDOW: u32 = 2;
pub const CURSOR_HIDDEN: u32 = 1;
pub const PERSIST_UNTIL_REVOKED: u32 = 2;
pub const PERSIST_VERSION: u32 = 4;
pub const PORTAL_TIMEOUT_S: u64 = 120;
pub const STOPPED: &str = "abgebrochen";

pub fn select_options(version: u32, token: &str) -> Options {
    let mut select = portal::request_options();
    select.insert("types", Value::from(SOURCE_MONITOR | SOURCE_WINDOW));
    select.insert("multiple", Value::from(false));
    select.insert("cursor_mode", Value::from(CURSOR_HIDDEN));
    if version >= PERSIST_VERSION {
        select.insert("persist_mode", Value::from(PERSIST_UNTIL_REVOKED));
        if !token.is_empty() {
            select.insert("restore_token", Value::from(token.to_string()));
        }
    }
    select
}

pub fn first_node(streams: Option<&Value>) -> Option<u32> {
    let Value::Array(list) = portal::unwrap_variant(streams?) else { return None };
    let Value::Structure(first) = portal::unwrap_variant(list.inner().first()?) else { return None };
    match portal::unwrap_variant(first.fields().first()?) {
        Value::U32(node) => Some(*node),
        _ => None,
    }
}

pub fn first_node_of(results: &Results) -> Option<u32> {
    first_node(results.get("streams").map(|v| &**v))
}

pub struct ScreenCast {
    stop: Arc<AtomicBool>,
    portal: Option<Portal>,
    session: String,
    fd: Option<OwnedFd>,
    token_file: PathBuf,
    ask: bool,
    pub node: u32,
}

impl ScreenCast {
    pub fn new(stop: Arc<AtomicBool>) -> ScreenCast {
        ScreenCast {
            stop,
            portal: None,
            session: String::new(),
            fd: None,
            token_file: stream::token_file(),
            ask: false,
            node: 0,
        }
    }

    pub fn with_token(mut self, file: PathBuf) -> ScreenCast {
        self.token_file = file;
        self
    }

    pub fn pick_again(mut self) -> ScreenCast {
        self.ask = true;
        self
    }

    pub fn fd(&self) -> Option<RawFd> {
        self.fd.as_ref().map(AsRawFd::as_raw_fd)
    }

    pub fn open(&mut self) -> Result<(), PortalError> {
        let timeout = Some(Duration::from_secs(PORTAL_TIMEOUT_S));
        let portal = self.portal.insert(Portal::open(self.stop.clone())?);
        portal.register_app();
        let version = portal.version(SCREENCAST_IFACE)?;
        let mut create = portal::request_options();
        create.insert("session_handle_token", Value::from(format!("viewshot_stream_{}", portal::token_hex(4))));
        let results = portal.request(SCREENCAST_IFACE, "CreateSession", &(create,), timeout, STOPPED, |_| {})?;
        self.session = portal::result_text(&results, "session_handle");
        if self.session.is_empty() {
            return Err(PortalError::Failed("keine Sitzung bekommen".into()));
        }
        let session = ObjectPath::try_from(self.session.as_str())?;
        let token = if self.ask { String::new() } else { stream::load_token_from(&self.token_file) };
        let select = select_options(version, &token);
        portal.request(SCREENCAST_IFACE, "SelectSources", &(&session, select), timeout, STOPPED, |_| {})?;
        let start = portal::request_options();
        let results = portal.request(SCREENCAST_IFACE, "Start", &(&session, "", start), timeout, STOPPED, |_| {})?;
        self.node = first_node_of(&results).ok_or_else(|| PortalError::Cancelled("kein Fenster gewählt".into()))?;
        let token = portal::result_text(&results, "restore_token");
        if !token.is_empty() {
            stream::save_token_to(&self.token_file, &token);
        }
        let reply = portal
            .call(PORTAL_PATH, SCREENCAST_IFACE, "OpenPipeWireRemote", &(&session, Options::new()))
            .map_err(|e| PortalError::Failed(format!("OpenPipeWireRemote: {e}")))?;
        let fd: zbus::zvariant::OwnedFd = reply.body().deserialize()?;
        self.fd = Some(fd.into());
        Ok(())
    }

    pub fn close(&mut self) {
        self.fd = None;
        if let Some(portal) = self.portal.take() {
            portal.close_session(&self.session);
        }
        self.session.clear();
    }
}

impl Drop for ScreenCast {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_like_python() {
        let old = select_options(3, "abc");
        assert_eq!(old.get("types"), Some(&Value::U32(3)));
        assert_eq!(old.get("multiple"), Some(&Value::Bool(false)));
        assert_eq!(old.get("cursor_mode"), Some(&Value::U32(1)));
        assert!(!old.contains_key("persist_mode") && !old.contains_key("restore_token"));
        assert!(old.contains_key("handle_token"));
        let new = select_options(4, "abc");
        assert_eq!(new.get("persist_mode"), Some(&Value::U32(2)));
        assert_eq!(portal::text_of(&new["restore_token"]).as_deref(), Some("abc"));
        assert!(!select_options(5, "").contains_key("restore_token"));
    }

    #[test]
    fn node_from_streams() {
        let mut props = std::collections::HashMap::new();
        props.insert("source_type", Value::from(2u32));
        let streams = vec![(57u32, props)];
        let value = Value::from(streams);
        assert_eq!(first_node(Some(&value)), Some(57));
        let wrapped = Value::Value(Box::new(value.try_clone().unwrap()));
        assert_eq!(first_node(Some(&wrapped)), Some(57));
        let empty: Vec<(u32, std::collections::HashMap<&str, Value>)> = Vec::new();
        assert_eq!(first_node(Some(&Value::from(empty))), None);
        assert_eq!(first_node(None), None);
    }
}
