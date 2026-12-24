//! Einstellungen der App (ui.json) und des Layers (layer.json) – lesen und
//! einzelne Werte ändern (z. B. Klick im VR-Panel), genau wie die App:
//! frisch laden, Wert setzen, über eine Hilfsdatei ersetzen. Unbekannte Werte bleiben.

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// Standardwerte – müssen zu UI/core/config.py + translation.py + llm_translator.py passen
/// (geprüft über tests/fixtures/daemon_contract.json).
pub const UI_DEFAULTS: &str = r#"{
  "language": "de",
  "gallery_main_subfolders": false,
  "gallery_folders": [],
  "history": false,
  "history_keep": 30,
  "tr_method": "lingva",
  "tr_source": "",
  "tr_target": "de",
  "tr_auto": true,
  "tr_google_key": "",
  "tr_deepl_key": "",
  "tr_libre_url": "http://127.0.0.1:5000",
  "tr_libre_online_url": "",
  "tr_libre_online_key": "",
  "tr_libre_seen": false,
  "tr_llm_claude_model": "sonnet",
  "tr_llm_gemini_model": "flash",
  "tr_llm_chatgpt_model": "gpt-5.6-luna",
  "tr_llm_grok_model": "grok-4.7",
  "tr_llm_custom_cmd": "",
  "tr_llm_custom_model": "",
  "tr_llm_vision_model": "qwen2.5vl:7b",
  "tr_vision_url": "",
  "tr_vision_keep_alive": "2m",
  "tr_translate_method": "",
  "tr_explain_method": "",
  "tr_answer_method": "",
  "tr_translate_model": "",
  "tr_explain_model": "",
  "tr_answer_model": "",
  "tr_route": "auto",
  "tr_classify": "rules",
  "tr_auto_once": "",
  "tr_auto_once_photo": "",
  "tr_auto_once_next": "",
  "tr_llm_mode": "translate",
  "tr_llm_gemini_retry": false,
  "tr_llm_gemini_retry_s": 60,
  "tr_llm_claude_retry": false,
  "tr_llm_claude_retry_s": 60,
  "tr_llm_chatgpt_retry": false,
  "tr_llm_chatgpt_retry_s": 60,
  "tr_llm_grok_retry": false,
  "tr_llm_grok_retry_s": 60,
  "out_osc": false,
  "out_osc_host": "127.0.0.1",
  "out_osc_port": 9025,
  "out_vrchat": false,
  "out_file": false,
  "out_file_path": "",
  "side_decide": false,
  "side_gesture": true,
  "side_stream": false
}"#;

/// layer.json – nur, was der Dienst braucht (Rest: layer/src/config.rs)
pub const LAYER_DEFAULTS: &str = r##"{
  "live_interval_s": 3,
  "pin_interval_s": 3,
  "photo_only": false,
  "overlay": false,
  "panel": true,
  "panel_edit": false,
  "panel_port": 47931,
  "panel_opacity": 100,
  "panel_anchor": "left",
  "detect_mode": "auto",
  "shutter": "right",
  "mode_button": "left",
  "gesture_mode": "auto",
  "panel_button": true,
  "panel_button_color": "#5b8dc9",
  "panel_open_on_shot": true,
  "gif_hold": true,
  "gif_max_s": 15,
  "gif_endless": false,
  "video_split": true,
  "gif_stabilize": "off",
  "pin_lock": true,
  "gif_crop": true,
  "icon_position": "bottom_left",
  "aspect": "free",
  "hud": true,
  "hud_pos": "top_right",
  "hud_dx": 0,
  "hud_dy": 0,
  "hud_edit": false,
  "frame_inset_cm": 7,
  "eye_mix": 50,
  "mirror_only": false,
  "mirror_view": "both_left",
  "mirror_height": 1080,
  "mirror_fps": 60,
  "mirror_zoom": 110,
  "mirror_shift": 0,
  "mirror_smooth": 0,
  "excluded_apps": ["wayvr"]
}"##;

#[derive(Clone, Debug, Default)]
pub struct Cfg(pub Map<String, Value>);

impl Cfg {
    pub fn with_defaults(defaults: &str, file: Option<&Path>) -> Cfg {
        let mut map: Map<String, Value> = serde_json::from_str(defaults).unwrap_or_default();
        if let Some(file) = file {
            if let Ok(text) = std::fs::read_to_string(file) {
                if let Ok(Value::Object(user)) = serde_json::from_str::<Value>(&text) {
                    for (k, v) in user {
                        map.insert(k, v);
                    }
                }
            }
        }
        Cfg(map)
    }

    pub fn s(&self, key: &str) -> String {
        match self.0.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(v) => v.to_string(),
        }
    }

    /// Python-Wahrheit: "", 0, false, null, [] → falsch
    pub fn b(&self, key: &str) -> bool {
        truthy(self.0.get(key))
    }

    pub fn f(&self, key: &str, default: f64) -> f64 {
        match self.0.get(key) {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(default),
            Some(Value::String(s)) => s.trim().parse().unwrap_or(default),
            Some(Value::Bool(b)) => f64::from(u8::from(*b)),
            _ => default,
        }
    }

    pub fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.0.insert(key.to_string(), value.into());
    }

    /// Kopie mit geänderten Werten (wie dict(cfg, k=v) in Python)
    pub fn with(&self, pairs: &[(&str, &str)]) -> Cfg {
        let mut c = self.clone();
        for (k, v) in pairs {
            c.set(k, *v);
        }
        c
    }
}

pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

pub fn ui_file() -> PathBuf {
    crate::paths::config_dir().join("ui.json")
}

pub fn layer_file() -> PathBuf {
    crate::paths::config_dir().join("layer.json")
}

pub const NEW_INSTALL: [(&str, &str); 6] = [
    ("language", "en"),
    ("tr_target", "en"),
    ("tr_method", "libre_online"),
    ("tr_libre_online_url", "https://translate.adminforge.de"),
    ("tr_route", "auto"),
    ("tr_classify", "rules"),
];

pub fn seed_new_install(file: &Path) -> std::io::Result<bool> {
    if file.exists() {
        return Ok(false);
    }
    let values: Vec<(&str, Value)> = NEW_INSTALL.iter().map(|(k, v)| (*k, Value::from(*v))).collect();
    update_file(file, &values)?;
    Ok(true)
}

pub fn load_ui() -> Cfg {
    Cfg::with_defaults(UI_DEFAULTS, Some(&ui_file()))
}

pub fn load_layer() -> Cfg {
    Cfg::with_defaults(LAYER_DEFAULTS, Some(&layer_file()))
}

/// Werte in einer JSON-Datei ändern: frisch lesen, setzen, atomar ersetzen.
/// Nur diese Schlüssel werden angefasst – alles andere bleibt, wie es ist.
pub fn update_file(file: &Path, changes: &[(&str, Value)]) -> std::io::Result<()> {
    // ui.json und layer.json schreibt die App mit indent=2
    let mut map: Map<String, Value> = std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    for (k, v) in changes {
        map.insert((*k).to_string(), v.clone());
    }
    write_json(file, &Value::Object(map), 2)
}

/// Wie json.dumps(indent=…, ensure_ascii=False) + Hilfsdatei → umbenennen
pub fn write_json(file: &Path, value: &Value, indent: usize) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let ind = vec![b' '; indent];
    let fmt = serde_json::ser::PrettyFormatter::with_indent(&ind);
    let mut out = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut out, fmt);
    serde::Serialize::serialize(value, &mut ser).map_err(std::io::Error::other)?;
    let tmp = file.with_extension("json.daemon-tmp");
    std::fs::write(&tmp, out)?;
    std::fs::rename(&tmp, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_values_override_defaults() {
        let dir = std::env::temp_dir().join(format!("vs-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("ui.json");
        std::fs::write(&f, r#"{"tr_method": "libre", "extra": [1]}"#).unwrap();
        let c = Cfg::with_defaults(UI_DEFAULTS, Some(&f));
        assert_eq!(c.s("tr_method"), "libre");
        assert_eq!(c.s("tr_target"), "de");
        update_file(&f, &[("tr_target", Value::from("en"))]).unwrap();
        let text = std::fs::read_to_string(&f).unwrap();
        assert!(text.contains("\"extra\"") && text.contains("\"en\""));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn new_install_starts_with_libretranslate_online() {
        let dir = std::env::temp_dir().join(format!("vs-seed-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let f = dir.join("ui.json");
        assert!(seed_new_install(&f).unwrap());
        let c = Cfg::with_defaults(UI_DEFAULTS, Some(&f));
        assert_eq!((c.s("language"), c.s("tr_target")), ("en".into(), "en".into()));
        assert_eq!(c.s("tr_method"), "libre_online");
        assert!(crate::tr::is_configured("libre_online", &c));
        assert_eq!(crate::tr::route_mode(&c), "manual");
        assert!(!crate::tr::has_tasks(&c));
        let ai = c.with(&[("tr_method", "llm_claude")]);
        assert_eq!((crate::tr::route_mode(&ai), crate::tr::classify_mode(&ai)), ("auto", "rules"));
        std::fs::write(&f, r#"{"language": "en"}"#).unwrap();
        assert!(!seed_new_install(&f).unwrap());
        assert_eq!(Cfg::with_defaults(UI_DEFAULTS, Some(&f)).s("tr_method"), "lingva");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn python_truthiness() {
        assert!(!truthy(Some(&Value::from(""))));
        assert!(!truthy(Some(&Value::from(0))));
        assert!(truthy(Some(&Value::from("x"))));
    }
}
