use crate::ui::{AppWindow, Theme};
use slint::ComponentHandle;
use std::process::Command;
use viewshot_core::settings;

pub const MODES: [&str; 3] = ["dark", "light", "system"];

pub fn system_dark() -> bool {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    if let Ok(text) = std::fs::read_to_string(home.join(".config/kdeglobals")) {
        let scheme = text.lines().find_map(|l| l.strip_prefix("ColorScheme=")).unwrap_or("");
        if !scheme.is_empty() {
            return scheme.to_lowercase().contains("dark");
        }
    }
    Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("dark"))
        .unwrap_or(true)
}

pub fn apply(window: &AppWindow, mode: &str) {
    let theme = window.global::<Theme>();
    theme.set_system_dark(system_dark());
    theme.set_mode(if MODES.contains(&mode) { mode } else { "dark" }.into());
    window.invoke_apply_theme();
}

pub fn choose(window: &AppWindow, mode: &str) {
    apply(window, mode);
    settings::update_file(&settings::ui_file(), &[("theme", mode.into())]).ok();
}
