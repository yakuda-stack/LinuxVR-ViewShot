use crate::portal::{self, Portal, PortalError, PORTAL_PATH};
use crate::{convert::which, paths};
use chrono::{DateTime, Local};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::Message;

pub const SHOT_DIR: &str = "desktop";

pub fn shot_name(now: DateTime<Local>) -> String {
    format!("Desktop_{}.png", now.format("%Y-%m-%d_%H-%M-%S%.3f"))
}

pub fn shot_path() -> PathBuf {
    paths::photo_dir().join(SHOT_DIR).join(shot_name(Local::now()))
}

pub fn missing_packages() -> Vec<&'static str> {
    if which("spectacle").is_none() {
        vec!["spectacle"]
    } else {
        Vec::new()
    }
}

pub fn take(path: &Path) -> std::io::Result<bool> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Command::new("spectacle")
        .args(["--background", "--region", "--output"])
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    Ok(path.is_file())
}

pub const DEFAULT_TRIGGER: &str = "ALT+y";
pub const DEFAULT_TRIGGER_TEXT: &str = "Alt+Y";
pub const SHORTCUT_ID: &str = "desktop-shot";
pub const SESSION_TOKEN: &str = "viewshot_desktop_shot";
pub const SHORTCUTS_IFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
pub const CONFIGURE_VERSION: u32 = 2;
pub const STOPPED: &str = "ausgeschaltet";

type ShortcutList = Vec<(String, HashMap<String, OwnedValue>)>;

#[derive(Debug, Clone, PartialEq)]
pub enum ShortcutEvent {
    Bound(String),
    Activated,
    OldPortal,
}

pub fn triggers_of(value: &Value) -> Vec<(String, String)> {
    let Value::Array(list) = portal::unwrap_variant(value) else { return Vec::new() };
    list.inner()
        .iter()
        .filter_map(|item| {
            let Value::Structure(s) = portal::unwrap_variant(item) else { return None };
            let id = portal::text_of(s.fields().first()?)?;
            let trigger = s.fields().get(1).and_then(|info| portal::dict_text(info, "trigger_description"));
            Some((id, trigger.unwrap_or_default()))
        })
        .collect()
}

pub fn trigger_of(shortcuts: &[(String, String)]) -> Option<String> {
    shortcuts.iter().find(|(id, _)| id == SHORTCUT_ID).map(|(_, t)| t.clone())
}

pub fn shown_trigger(trigger: String) -> String {
    if trigger.is_empty() {
        DEFAULT_TRIGGER_TEXT.to_string()
    } else {
        trigger
    }
}

pub fn bind_shortcuts(description: &str) -> Vec<(&'static str, HashMap<&'static str, Value<'static>>)> {
    let mut info = HashMap::new();
    info.insert("description", Value::from(description.to_string()));
    info.insert("preferred_trigger", Value::from(DEFAULT_TRIGGER));
    vec![(SHORTCUT_ID, info)]
}

fn dispatch(msg: &Message, session: &str, on_event: &mut dyn FnMut(ShortcutEvent)) {
    if session.is_empty() {
        return;
    }
    if portal::is_signal(msg, SHORTCUTS_IFACE, "Activated") {
        let body: Result<(OwnedObjectPath, String, u64, HashMap<String, OwnedValue>), _> = msg.body().deserialize();
        if let Ok((path, id, _, _)) = body {
            if path.as_str() == session && id == SHORTCUT_ID {
                on_event(ShortcutEvent::Activated);
            }
        }
    } else if portal::is_signal(msg, SHORTCUTS_IFACE, "ShortcutsChanged") {
        let body: Result<(OwnedObjectPath, ShortcutList), _> = msg.body().deserialize();
        if let Ok((path, list)) = body {
            if path.as_str() != session {
                return;
            }
            let pairs: Vec<(String, String)> = list
                .iter()
                .map(|(id, info)| {
                    let trigger = info.get("trigger_description").and_then(|v| portal::text_of(v));
                    (id.clone(), trigger.unwrap_or_default())
                })
                .collect();
            if let Some(trigger) = trigger_of(&pairs) {
                on_event(ShortcutEvent::Bound(shown_trigger(trigger)));
            }
        }
    }
}

pub fn run_shortcut(
    stop: Arc<AtomicBool>,
    configure: Arc<AtomicBool>,
    description: &str,
    mut on_event: impl FnMut(ShortcutEvent),
) -> Result<(), PortalError> {
    let mut portal = Portal::open(stop.clone())?;
    portal.register_app();
    let mut session = String::new();
    let result = shortcut_session(&mut portal, &stop, &configure, description, &mut session, &mut on_event);
    portal.close_session(&session);
    result
}

fn shortcut_session(
    portal: &mut Portal,
    stop: &AtomicBool,
    configure: &AtomicBool,
    description: &str,
    session: &mut String,
    on_event: &mut dyn FnMut(ShortcutEvent),
) -> Result<(), PortalError> {
    let version = portal.version(SHORTCUTS_IFACE)?;
    let mut create = portal::request_options();
    create.insert("session_handle_token", Value::from(SESSION_TOKEN));
    let results = portal.request(SHORTCUTS_IFACE, "CreateSession", &(create,), None, STOPPED, |_| {})?;
    *session = portal::result_text(&results, "session_handle");
    if session.is_empty() {
        return Err(PortalError::Failed("keine Sitzung bekommen".into()));
    }
    let path = ObjectPath::try_from(session.as_str())?;
    let body = (&path, bind_shortcuts(description), "", portal::request_options());
    let current = session.clone();
    let results =
        portal.request(SHORTCUTS_IFACE, "BindShortcuts", &body, None, STOPPED, |m| dispatch(m, &current, on_event))?;
    let list = results.get("shortcuts").map(|v| triggers_of(v)).unwrap_or_default();
    let trigger = trigger_of(&list).ok_or_else(|| PortalError::Cancelled("Kürzel nicht vergeben".into()))?;
    on_event(ShortcutEvent::Bound(shown_trigger(trigger)));
    while !stop.load(Ordering::SeqCst) {
        if configure.swap(false, Ordering::SeqCst) {
            if version < CONFIGURE_VERSION {
                on_event(ShortcutEvent::OldPortal);
            } else {
                let opts: HashMap<&str, Value> = HashMap::new();
                let _ = portal.call(PORTAL_PATH, SHORTCUTS_IFACE, "ConfigureShortcuts", &(&path, "", opts));
            }
        }
        if let Some(msg) = portal.receive(portal::RECEIVE_TIMEOUT) {
            dispatch(&msg, &current, on_event);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn name_like_python() {
        let t = Local.with_ymd_and_hms(2026, 12, 12, 9, 5, 7).unwrap() + chrono::Duration::milliseconds(42);
        assert_eq!(shot_name(t), "Desktop_2026-12-12_09-05-07.042.png");
        assert!(shot_path().parent().unwrap().ends_with(SHOT_DIR));
    }

    #[test]
    fn shortcut_values_like_python() {
        let bind = bind_shortcuts("Screenshot");
        assert_eq!(bind[0].0, "desktop-shot");
        assert_eq!(portal::text_of(&bind[0].1["preferred_trigger"]).as_deref(), Some("ALT+y"));
        assert_eq!(portal::text_of(&bind[0].1["description"]).as_deref(), Some("Screenshot"));
        let mut other = HashMap::new();
        other.insert("trigger_description", Value::from("Ctrl+X"));
        let mut ours = HashMap::new();
        ours.insert("trigger_description", Value::from("Meta+S"));
        let value = Value::from(vec![("other", other), (SHORTCUT_ID, ours)]);
        let list = triggers_of(&value);
        assert_eq!(trigger_of(&list).as_deref(), Some("Meta+S"));
        assert_eq!(trigger_of(&list[..1]), None);
        let empty: Vec<(&str, HashMap<&str, Value>)> = vec![(SHORTCUT_ID, HashMap::new())];
        assert_eq!(trigger_of(&triggers_of(&Value::from(empty))).as_deref(), Some(""));
        assert_eq!(shown_trigger(String::new()), "Alt+Y");
        assert_eq!(shown_trigger("Meta+S".into()), "Meta+S");
    }
}
