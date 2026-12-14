use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use viewshot_core::paths;
use viewshot_core::settings::{self, Cfg};

pub const MODES: [&str; 3] = ["off", "all", "selected"];
pub const UNIT: &str = "linuxvr-viewshot-daemon";

fn unit_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".config"))
        .join("systemd/user")
}

pub fn layer_log() -> PathBuf {
    paths::state_dir().join("layer.log")
}

pub fn installed() -> bool {
    paths::lib_dir().join("viewshot-daemon").is_file() && unit_dir().join(format!("{UNIT}.socket")).is_file()
}

pub fn running() -> bool {
    Command::new("systemctl")
        .args(["--user", "is-active", "--quiet", &format!("{UNIT}.service")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn recent_apps_in(text: &str, limit: usize) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in text.lines().rev() {
        let Some((_, name)) = line.split_once("Instanz erstellt für App: ") else { continue };
        let name = name.trim().to_string();
        if !name.is_empty() && !name.contains("test instance") && !found.contains(&name) {
            found.push(name);
        }
    }
    found.truncate(limit);
    found
}

pub fn recent_apps(log: &Path) -> Vec<String> {
    std::fs::read(log).map(|b| recent_apps_in(&String::from_utf8_lossy(&b), 12)).unwrap_or_default()
}

pub fn selected(layer: &Cfg) -> Vec<String> {
    layer
        .0
        .get("daemon_apps")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

pub fn games(layer: &Cfg, log: &Path) -> Vec<(String, bool)> {
    let chosen = selected(layer);
    let mut out: Vec<(String, bool)> = chosen.iter().map(|g| (g.clone(), true)).collect();
    out.extend(recent_apps(log).into_iter().filter(|g| !chosen.contains(g)).map(|g| (g, false)));
    out
}

pub fn mode_index(layer: &Cfg) -> usize {
    let mode = layer.s("daemon");
    MODES.iter().position(|m| *m == mode).unwrap_or(1)
}

pub fn toggled(chosen: Vec<String>, name: &str, on: bool) -> Vec<String> {
    let mut out: Vec<String> = chosen.into_iter().filter(|g| g != name).collect();
    if on {
        out.push(name.to_string());
    }
    out
}

pub fn save_layer(key: &str, value: Value) {
    settings::update_file(&settings::layer_file(), &[(key, value)]).ok();
}

pub fn status_key(mode: &str) -> (&'static str, &'static str) {
    if !installed() {
        ("⚠  ", "daemon_not_installed")
    } else if mode == "off" {
        ("", "daemon_off_status")
    } else {
        ("✔  ", "daemon_ready")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use viewshot_core::settings::LAYER_DEFAULTS;

    #[test]
    fn games_from_log_and_layer() {
        let log = "x\nInstanz erstellt für App: VRChat\nInstanz erstellt für App: hello_xr test instance\nInstanz erstellt für App: Beat Saber\nInstanz erstellt für App: VRChat\n";
        assert_eq!(recent_apps_in(log, 12), vec!["VRChat", "Beat Saber"]);
        let dir = std::env::temp_dir().join(format!("vs-daemon-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("layer.log");
        std::fs::write(&file, log).unwrap();
        let mut layer = Cfg::with_defaults(LAYER_DEFAULTS, None);
        layer.set("daemon_apps", Value::from(vec!["Beat Saber", "Pavlov"]));
        assert_eq!(
            games(&layer, &file),
            vec![("Beat Saber".into(), true), ("Pavlov".into(), true), ("VRChat".into(), false)]
        );
        assert_eq!(mode_index(&layer), 1);
        assert_eq!(toggled(selected(&layer), "Beat Saber", false), vec!["Pavlov"]);
        assert_eq!(toggled(vec![], "VRChat", true), vec!["VRChat"]);
        std::fs::remove_dir_all(&dir).ok();
    }
}
