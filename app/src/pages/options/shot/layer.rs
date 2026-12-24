use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;
use viewshot_core::settings::{self, Cfg};

pub const COMBOS: [&str; 3] = ["left", "right", "both"];
pub const HUD_STEP_CM: i64 = 2;
pub const HUD_MAX_CM: i64 = 40;

pub fn choices(key: &str) -> &'static [&'static str] {
    match key {
        "gesture_mode" => &["on", "auto", "off"],
        "detect_mode" => &["auto", "manual"],
        "shutter" | "mode_button" => &COMBOS,
        "gif_stabilize" => &["off", "smooth", "lock"],
        "hud_pos" => &["top_right", "bottom_right", "bottom_left", "top_center"],
        "mirror_view" => &["left", "right", "both_left", "both_right"],
        "panel_anchor" => &["left", "right", "head", "world"],
        _ => &[],
    }
}

pub fn index(cfg: &Cfg, key: &str) -> i32 {
    let value = cfg.s(key);
    choices(key).iter().position(|c| *c == value).unwrap_or(0) as i32
}

pub fn choice(key: &str, index: i32) -> Option<&'static str> {
    usize::try_from(index).ok().and_then(|i| choices(key).get(i).copied())
}

pub fn load() -> Cfg {
    load_from(&settings::layer_file())
}

pub fn load_from(file: &Path) -> Cfg {
    Cfg::with_defaults(settings::LAYER_DEFAULTS, Some(file))
}

pub fn changes(cfg: &Cfg, key: &str, value: Value) -> Vec<(String, Value)> {
    let mut out = vec![(key.to_string(), value.clone())];
    let other = match key {
        "shutter" => "mode_button",
        "mode_button" => "shutter",
        _ => return out,
    };
    let new = value.as_str().unwrap_or_default();
    if cfg.s(other) == new {
        if let Some(free) = COMBOS.iter().find(|c| **c != new) {
            out.push((other.to_string(), Value::from(*free)));
        }
    }
    out
}

pub fn nudge(cfg: &Cfg, dx: i64, dy: i64) -> Vec<(String, Value)> {
    [("hud_dx", dx), ("hud_dy", dy)]
        .iter()
        .map(|(key, d)| {
            let value = if dx == 0 && dy == 0 { 0 } else { cfg.f(key, 0.0) as i64 + d * HUD_STEP_CM };
            (key.to_string(), Value::from(value.clamp(-HUD_MAX_CM, HUD_MAX_CM)))
        })
        .collect()
}

pub fn write_in(file: &Path, pairs: &[(String, Value)]) -> std::io::Result<()> {
    let refs: Vec<(&str, Value)> = pairs.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
    settings::update_file(file, &refs)
}

pub fn set_in(file: &Path, key: &str, value: Value) -> std::io::Result<()> {
    write_in(file, &changes(&load_from(file), key, value))
}

pub fn set(key: &str, value: Value) {
    set_in(&settings::layer_file(), key, value).ok();
}

pub fn write(pairs: &[(String, Value)]) {
    write_in(&settings::layer_file(), pairs).ok();
}

#[derive(Clone)]
pub struct Watcher {
    files: Rc<Vec<PathBuf>>,
    last: Rc<RefCell<String>>,
}

impl Watcher {
    pub fn new(files: Vec<PathBuf>) -> Watcher {
        let w = Watcher { files: Rc::new(files), last: Rc::default() };
        w.changed();
        w
    }

    fn text(&self) -> String {
        self.files
            .iter()
            .map(|f| std::fs::read_to_string(f).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\u{0}")
    }

    pub fn changed(&self) -> bool {
        let now = self.text();
        let mut last = self.last.borrow_mut();
        if *last == now {
            return false;
        }
        *last = now;
        true
    }

    pub fn start(&self, timer: &slint::Timer, on_change: impl Fn() + 'static) {
        let watcher = self.clone();
        timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
            if watcher.changed() {
                on_change();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vs-optlayer-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("layer.json")
    }

    #[test]
    fn shutter_and_mode_button_never_equal() {
        let file = temp("combo");
        set_in(&file, "shutter", Value::from("left")).unwrap();
        let cfg = load_from(&file);
        assert_eq!(cfg.s("shutter"), "left");
        assert_eq!(cfg.s("mode_button"), "right");
        set_in(&file, "mode_button", Value::from("right")).unwrap();
        assert_eq!(load_from(&file).s("shutter"), "left");
        std::fs::remove_dir_all(file.parent().unwrap()).ok();
    }

    #[test]
    fn set_keeps_other_keys() {
        let file = temp("keep");
        std::fs::write(&file, r#"{"eye_mix": 20, "panel_edit": true, "custom": 1}"#).unwrap();
        set_in(&file, "frame_inset_cm", Value::from(9)).unwrap();
        let cfg = load_from(&file);
        assert_eq!(cfg.f("eye_mix", 0.0), 20.0);
        assert!(cfg.b("panel_edit"));
        assert_eq!(cfg.f("frame_inset_cm", 0.0), 9.0);
        assert_eq!(cfg.f("custom", 0.0), 1.0);
        std::fs::remove_dir_all(file.parent().unwrap()).ok();
    }

    #[test]
    fn nudge_steps_clamps_and_resets() {
        let mut cfg = load_from(Path::new("/nonexistent"));
        cfg.set("hud_dx", 39);
        let n = nudge(&cfg, 1, 0);
        assert_eq!(n[0].1, Value::from(40));
        assert_eq!(n[1].1, Value::from(0));
        cfg.set("hud_dy", -4);
        assert_eq!(nudge(&cfg, 0, -1)[1].1, Value::from(-6));
        assert!(nudge(&cfg, 0, 0).iter().all(|(_, v)| v.as_i64() == Some(0)));
    }

    #[test]
    fn choice_round_trip() {
        let mut cfg = load_from(Path::new("/nonexistent"));
        assert_eq!(index(&cfg, "gesture_mode"), 1);
        cfg.set("hud_pos", "top_center");
        assert_eq!(index(&cfg, "hud_pos"), 3);
        assert_eq!(choice("gif_stabilize", 2), Some("lock"));
        assert_eq!(choice("gif_stabilize", 5), None);
        assert_eq!(choice("nope", 0), None);
    }

    #[test]
    fn watcher_sees_changes_once() {
        let file = temp("watch");
        std::fs::write(&file, "{}").unwrap();
        let w = Watcher::new(vec![file.clone()]);
        assert!(!w.changed());
        std::fs::write(&file, r#"{"hud": false}"#).unwrap();
        assert!(w.changed());
        assert!(!w.changed());
        std::fs::remove_dir_all(file.parent().unwrap()).ok();
    }
}
