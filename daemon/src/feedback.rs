use crate::{layer_install, paths, stream_rec};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const FEEDBACK_URL: &str = "https://dcb-feedback.sroller108.workers.dev";
pub const APP_HEADER: (&str, &str) = ("x-dcb-app", "linuxvr-viewshot");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const MIN_TITLE: usize = 3;
pub const MAX_TITLE: usize = 100;
pub const MIN_TEXT: usize = 10;
pub const MAX_TEXT: usize = 2000;
pub const MAX_NAME: usize = 40;
pub const MAX_CONTACT: usize = 100;
pub const MAX_CONTACTS: usize = 5;
pub const MAX_LOGS: usize = 60_000;
pub const TIMEOUT_S: u64 = 15;

pub const KINDS: [&str; 4] = ["wish", "feedback", "bug", "other"];
pub const CONTACT_TYPES: [&str; 5] = ["discord", "email", "fluxer", "vrchat", "other"];
pub const LOG_NAMES: [&str; 3] = ["layer.log", "daemon.log", stream_rec::LOG_NAME];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Problem {
    Kind,
    TitleShort,
    TitleLong,
    TextShort,
    TextLong,
}

impl Problem {
    pub fn key(self) -> &'static str {
        match self {
            Problem::Kind => "feedback_err_kind",
            Problem::TitleShort => "feedback_err_title_short",
            Problem::TitleLong => "feedback_err_title_long",
            Problem::TextShort => "feedback_err_text_short",
            Problem::TextLong => "feedback_err_text_long",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SendError {
    Rejected,
    NotAccepted,
    TooMany,
    Discord,
    Status(u16),
    Offline(String),
    BadReply,
}

impl SendError {
    pub fn from_status(code: u16) -> SendError {
        match code {
            400 => SendError::Rejected,
            403 => SendError::NotAccepted,
            429 => SendError::TooMany,
            502 => SendError::Discord,
            other => SendError::Status(other),
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            SendError::Rejected => "feedback_err_400",
            SendError::NotAccepted => "feedback_err_403",
            SendError::TooMany => "feedback_err_429",
            SendError::Discord => "feedback_err_502",
            SendError::Status(_) => "feedback_err_status",
            SendError::Offline(_) => "feedback_err_offline",
            SendError::BadReply => "feedback_err_reply",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            SendError::Status(code) => code.to_string(),
            SendError::Offline(e) => e.clone(),
            _ => String::new(),
        }
    }
}

fn chars(s: &str) -> usize {
    s.trim().chars().count()
}

pub fn check(kind: &str, title: &str, text: &str) -> Result<(), Problem> {
    if !KINDS.contains(&kind) {
        return Err(Problem::Kind);
    }
    match chars(title) {
        n if n < MIN_TITLE => return Err(Problem::TitleShort),
        n if n > MAX_TITLE => return Err(Problem::TitleLong),
        _ => {}
    }
    match chars(text) {
        n if n < MIN_TEXT => Err(Problem::TextShort),
        n if n > MAX_TEXT => Err(Problem::TextLong),
        _ => Ok(()),
    }
}

pub fn head(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

pub fn tail(s: &str, max: usize) -> &str {
    let count = s.chars().count();
    if count <= max {
        return s;
    }
    let start = s.char_indices().nth(count - max).map(|(i, _)| i).unwrap_or(0);
    &s[start..]
}

pub fn os_name(os_release: &str) -> String {
    os_release
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map(|v| v.trim().trim_matches('"').to_string())
        .unwrap_or_default()
}

pub fn gpu_from_lspci(text: &str) -> Option<String> {
    text.lines()
        .find(|l| l.contains("VGA compatible controller") || l.contains("3D controller") || l.contains("Display controller"))
        .and_then(|l| l.split_once(": "))
        .map(|(_, name)| name.trim().to_string())
        .filter(|n| !n.is_empty())
}

pub fn runtime_from_json(text: &str, path: &Path) -> String {
    let json: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let runtime = &json["runtime"];
    runtime["name"]
        .as_str()
        .map(str::to_string)
        .or_else(|| runtime["library_path"].as_str().map(|p| Path::new(p).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

fn on_path(name: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

fn kernel() -> String {
    std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .or_else(|| {
            std::process::Command::new("uname")
                .arg("-r")
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        })
        .unwrap_or_default()
}

fn os_line() -> String {
    let name = std::fs::read_to_string("/etc/os-release").map(|t| os_name(&t)).unwrap_or_default();
    let name = if name.is_empty() { "Linux".to_string() } else { name };
    match kernel() {
        k if k.is_empty() => name,
        k => format!("{name} · Kernel {k}"),
    }
}

fn desktop_line() -> String {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    match (desktop.is_empty(), session.is_empty()) {
        (true, true) => "?".to_string(),
        (false, true) => desktop,
        (true, false) => session,
        (false, false) => format!("{desktop} ({session})"),
    }
}

fn gpu_line() -> Option<String> {
    if !on_path("lspci") {
        return None;
    }
    let out = std::process::Command::new("lspci").output().ok()?;
    gpu_from_lspci(&String::from_utf8_lossy(&out.stdout))
}

fn runtime_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::env::var_os("XR_RUNTIME_JSON").map(PathBuf::from).into_iter().collect();
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| dirs::home_dir().map(|h| h.join(".config")));
    files.extend(config.map(|c| c.join("openxr/1/active_runtime.json")));
    files.push(PathBuf::from("/etc/xdg/openxr/1/active_runtime.json"));
    files.push(PathBuf::from("/usr/share/openxr/1/active_runtime.json"));
    files
}

fn runtime_line() -> Option<String> {
    let active = runtime_files()
        .into_iter()
        .find_map(|f| std::fs::read_to_string(&f).ok().map(|t| runtime_from_json(&t, &f)));
    let servers: Vec<&str> = ["wivrn-server", "monado-service"].into_iter().filter(|s| on_path(s)).collect();
    match (active, servers.is_empty()) {
        (None, true) => None,
        (Some(a), true) => Some(a),
        (None, false) => Some(servers.join(", ")),
        (Some(a), false) => Some(format!("{a} ({})", servers.join(", "))),
    }
}

pub fn system_info(install_kind: &str) -> Vec<(String, String)> {
    let mut info = vec![
        ("App".to_string(), format!("LinuxVR-ViewShot {VERSION}")),
        ("OS".to_string(), os_line()),
        ("Desktop".to_string(), desktop_line()),
        ("Install".to_string(), if install_kind.is_empty() { "?".to_string() } else { install_kind.to_string() }),
    ];
    if let Some(gpu) = gpu_line() {
        info.push(("GPU".to_string(), gpu));
    }
    if let Some(runtime) = runtime_line() {
        info.push(("VR runtime".to_string(), runtime));
    }
    let layer = layer_install::installed_version();
    info.push(("Layer".to_string(), if layer.is_empty() { "-".to_string() } else { layer }));
    info
}

pub fn preview(info: &[(String, String)]) -> String {
    info.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n")
}

fn hide_home(text: &str) -> String {
    match dirs::home_dir().map(|h| h.to_string_lossy().to_string()).filter(|h| h.len() > 1) {
        Some(home) => text.replace(&home, "~"),
        None => text.to_string(),
    }
}

pub fn logs_in(dir: &Path) -> String {
    let budget = MAX_LOGS / LOG_NAMES.len();
    let mut out = String::new();
    for name in LOG_NAMES {
        let Ok(bytes) = std::fs::read(dir.join(name)) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        out.push_str(&format!("===== {name} =====\n{}\n", tail(text.trim_end(), budget)));
    }
    hide_home(&out)
}

pub fn logs() -> String {
    logs_in(&paths::state_dir())
}

pub fn build_payload(
    kind: &str,
    title: &str,
    text: &str,
    name: &str,
    contacts: &[(String, String)],
    sysinfo: Option<&[(String, String)]>,
    logs: Option<&str>,
) -> Value {
    let mut payload = json!({
        "kind": kind,
        "title": head(title, MAX_TITLE),
        "text": head(text, MAX_TEXT),
        "name": head(name, MAX_NAME),
        "consent": true,
    });
    if let Some(info) = sysinfo.filter(|i| !i.is_empty()) {
        let map: Map<String, Value> = info.iter().map(|(k, v)| (k.clone(), Value::from(v.as_str()))).collect();
        payload["sysinfo"] = Value::Object(map);
    }
    let list: Vec<Value> = contacts
        .iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .take(MAX_CONTACTS)
        .map(|(t, v)| json!({ "type": t, "value": head(v, MAX_CONTACT) }))
        .collect();
    if !list.is_empty() {
        payload["contacts"] = Value::from(list);
    }
    if let Some(logs) = logs.map(str::trim).filter(|l| !l.is_empty()) {
        payload["logs"] = Value::from(tail(logs, MAX_LOGS));
    }
    payload
}

pub fn send(payload: &Value) -> Result<(), SendError> {
    let reply = ureq::post(FEEDBACK_URL)
        .set("content-type", "application/json")
        .set("User-Agent", &format!("LinuxVR-ViewShot/{VERSION}"))
        .set(APP_HEADER.0, APP_HEADER.1)
        .timeout(Duration::from_secs(TIMEOUT_S))
        .send_json(payload.clone());
    match reply {
        Ok(r) => match r.into_json::<Value>() {
            Ok(v) if v["ok"] == true => Ok(()),
            _ => Err(SendError::BadReply),
        },
        Err(ureq::Error::Status(code, _)) => Err(SendError::from_status(code)),
        Err(e) => Err(SendError::Offline(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_limits() {
        assert_eq!(check("bug", "abc", "0123456789"), Ok(()));
        assert_eq!(check("nope", "abc", "0123456789"), Err(Problem::Kind));
        assert_eq!(check("wish", "  ab  ", "0123456789"), Err(Problem::TitleShort));
        assert_eq!(check("wish", &"x".repeat(101), "0123456789"), Err(Problem::TitleLong));
        assert_eq!(check("other", "äöü", "ääääääääää"), Ok(()));
        assert_eq!(check("feedback", "abc", "kurz"), Err(Problem::TextShort));
        assert_eq!(check("feedback", "abc", &"y".repeat(2001)), Err(Problem::TextLong));
        assert_eq!(Problem::TextLong.key(), "feedback_err_text_long");
    }

    #[test]
    fn payload_shape() {
        let contacts = vec![
            ("discord".to_string(), " yakuda ".to_string()),
            ("email".to_string(), "  ".to_string()),
            ("vrchat".to_string(), "z".repeat(150)),
        ];
        let info = vec![("App".to_string(), "x".to_string())];
        let p = build_payload("bug", " Titel ", "Ein langer Text", &"n".repeat(50), &contacts, Some(&info), Some("log"));
        assert_eq!(p["kind"], "bug");
        assert_eq!(p["title"], "Titel");
        assert_eq!(p["consent"], true);
        assert_eq!(p["name"].as_str().unwrap().chars().count(), MAX_NAME);
        assert_eq!(p["sysinfo"]["App"], "x");
        let list = p["contacts"].as_array().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], json!({ "type": "discord", "value": "yakuda" }));
        assert_eq!(list[1]["value"].as_str().unwrap().len(), MAX_CONTACT);
        assert_eq!(p["logs"], "log");
        let bare = build_payload("wish", "abc", "0123456789", "", &[], None, Some("  "));
        assert!(bare.get("sysinfo").is_none() && bare.get("contacts").is_none() && bare.get("logs").is_none());
        let many: Vec<(String, String)> = (0..8).map(|i| ("other".to_string(), i.to_string())).collect();
        assert_eq!(build_payload("wish", "abc", "0123456789", "", &many, None, None)["contacts"].as_array().unwrap().len(), MAX_CONTACTS);
    }

    #[test]
    fn system_info_shape() {
        let info = system_info("aur");
        let keys: Vec<&str> = info.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(&keys[..4], &["App", "OS", "Desktop", "Install"]);
        assert_eq!(keys.last(), Some(&"Layer"));
        assert_eq!(info[0].1, format!("LinuxVR-ViewShot {VERSION}"));
        assert_eq!(info[3].1, "aur");
        assert!(info.iter().all(|(_, v)| !v.is_empty()));
        assert!(preview(&info).starts_with("App: LinuxVR-ViewShot"));
    }

    #[test]
    fn parsers() {
        assert_eq!(os_name("NAME=Arch\nPRETTY_NAME=\"Arch Linux\"\n"), "Arch Linux");
        let lspci = "00:00.0 Host bridge: AMD\n0a:00.0 VGA compatible controller: AMD/ATI Navi 31 [Radeon RX 7900 XTX] (rev c8)\n";
        assert_eq!(gpu_from_lspci(lspci).as_deref(), Some("AMD/ATI Navi 31 [Radeon RX 7900 XTX] (rev c8)"));
        assert_eq!(gpu_from_lspci("00:00.0 Host bridge: AMD"), None);
        let p = Path::new("/x/active_runtime.json");
        assert_eq!(runtime_from_json(r#"{"runtime":{"name":"Monado","library_path":"/a/libb.so"}}"#, p), "Monado");
        assert_eq!(runtime_from_json(r#"{"runtime":{"library_path":"/usr/lib/libopenxr_wivrn.so"}}"#, p), "libopenxr_wivrn.so");
    }

    #[test]
    fn tails_and_logs() {
        assert_eq!(tail("abcdef", 3), "def");
        assert_eq!(tail("äöüß", 2), "üß");
        assert_eq!(tail("ab", 5), "ab");
        let dir = std::env::temp_dir().join(format!("vs-fb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("daemon.log"), "line 1\nline 2\n").unwrap();
        let text = logs_in(&dir);
        assert!(text.contains("===== daemon.log =====\nline 1\nline 2"));
        assert!(!text.contains("layer.log"));
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(SendError::from_status(429), SendError::TooMany);
        assert_eq!(SendError::from_status(500).detail(), "500");
    }
}
