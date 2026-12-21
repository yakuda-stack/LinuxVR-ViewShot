mod color;
mod steamvr;

use super::shot::layer;
use crate::ui::{AppWindow, OptionsVrState};
use serde_json::Value;
use slint::{ComponentHandle, ModelRc, VecModel};
use viewshot_core::settings::{self, Cfg};
use viewshot_backend::{self as backend, Choice};
use viewshot_core::{overlay, panel, paths};

thread_local! {
    static WATCH: slint::Timer = slint::Timer::default();
    static STATUS: slint::Timer = slint::Timer::default();
}

pub fn setup(window: &AppWindow) {
    let s = window.global::<OptionsVrState>();
    let palette: Vec<slint::Color> = panel::BUTTON_COLORS.iter().filter_map(|c| color(c)).collect();
    s.set_palette(ModelRc::new(VecModel::from(palette)));
    let watcher = layer::Watcher::new(vec![settings::layer_file(), paths::panel_pose_file(), paths::button_pose_file()]);
    apply(window, &layer::load());
    apply_sizes(window, panel::width_cm(), panel::button_cm());
    connect(window, &watcher);
    let weak = window.as_weak();
    WATCH.with(|t| {
        watcher.start(t, move || {
            if let Some(w) = weak.upgrade() {
                apply(&w, &layer::load());
                apply_sizes(&w, panel::width_cm(), panel::button_cm());
            }
        })
    });
    let weak = window.as_weak();
    STATUS.with(|t| {
        t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(3), move || {
            if let Some(w) = weak.upgrade() {
                refresh_status(&w, Choice::parse(&layer::load().s("vr_backend")));
            }
        })
    });
}

fn refresh_status(window: &AppWindow, choice: Choice) {
    let s = window.global::<OptionsVrState>();
    s.set_vr_status_key(steamvr::status_key(choice, backend::detected()).into());
    s.set_steamvr_found(steamvr::binary().is_some());
    s.set_steamvr_running(steamvr::running());
}

fn connect(window: &AppWindow, watcher: &layer::Watcher) {
    let state = window.global::<OptionsVrState>();
    let refresh = {
        let weak = window.as_weak();
        let watcher = watcher.clone();
        move || {
            watcher.changed();
            if let Some(w) = weak.upgrade() {
                apply(&w, &layer::load());
                apply_sizes(&w, panel::width_cm(), panel::button_cm());
            }
        }
    };
    let r = refresh.clone();
    state.on_changed_bool(move |key, on| {
        layer::set(&key, Value::from(on));
        if key == "overlay" && !on {
            overlay::clear();
        }
        r();
    });
    let r = refresh.clone();
    state.on_changed_int(move |key, value| {
        layer::set(&key, Value::from(value));
        r();
    });
    let r = refresh.clone();
    state.on_changed_choice(move |key, index| {
        if let Some(value) = layer::choice(&key, index) {
            layer::set(&key, Value::from(value));
            if key == "panel_anchor" {
                reset_position();
            }
        }
        r();
    });
    let r = refresh.clone();
    state.on_panel_size_changed(move |cm| {
        panel::set_width_cm(cm);
        r();
    });
    let r = refresh.clone();
    state.on_button_size_changed(move |cm| {
        panel::set_button_cm(cm);
        r();
    });
    let r = refresh.clone();
    state.on_panel_reset(move || {
        reset_position();
        r();
    });
    let r = refresh.clone();
    state.on_pick_color(move |i| {
        if let Some(c) = usize::try_from(i).ok().and_then(|i| panel::BUTTON_COLORS.get(i)) {
            layer::set("panel_button_color", Value::from(*c));
        }
        r();
    });
    let r = refresh.clone();
    state.on_hex_entered(move |text| {
        if let Some(hex) = normalize_hex(&text) {
            layer::set("panel_button_color", Value::from(hex));
        }
        r();
    });
    let weak = window.as_weak();
    state.on_start_steamvr(move || {
        if let Some(w) = weak.upgrade() {
            let started = steamvr::start();
            w.global::<OptionsVrState>().set_steamvr_note(if started { "vr_steamvr_started" } else { "vr_steamvr_missing" }.into());
        }
    });
    connect_picker(window, refresh);
}

fn connect_picker(window: &AppWindow, refresh: impl Fn() + Clone + 'static) {
    let state = window.global::<OptionsVrState>();
    let weak = window.as_weak();
    state.on_picker_start(move || {
        if let Some(w) = weak.upgrade() {
            let s = w.global::<OptionsVrState>();
            picker_show(&s, &s.get_button_hex());
            s.set_picker_open(true);
        }
    });
    let weak = window.as_weak();
    state.on_picker_changed(move |h, sat, v| {
        if let Some(w) = weak.upgrade() {
            w.global::<OptionsVrState>().set_picker_hex(color::hsv_to_hex(h, sat, v).into());
        }
    });
    let weak = window.as_weak();
    state.on_picker_hex_entered(move |text| {
        if let Some(w) = weak.upgrade() {
            picker_show(&w.global::<OptionsVrState>(), &text);
        }
    });
    let weak = window.as_weak();
    state.on_picker_ok(move || {
        if let Some(w) = weak.upgrade() {
            let s = w.global::<OptionsVrState>();
            if let Some(hex) = normalize_hex(&s.get_picker_hex()) {
                layer::set("panel_button_color", Value::from(hex));
            }
            s.set_picker_open(false);
        }
        refresh();
    });
}

fn picker_show(s: &OptionsVrState, hex: &str) {
    if let Some((h, sat, v)) = color::hex_to_hsv(hex) {
        s.set_picker_hue(h);
        s.set_picker_sat(sat);
        s.set_picker_val(v);
        s.set_picker_hex(normalize_hex(hex).unwrap_or_default().into());
    }
}

pub fn apply(window: &AppWindow, cfg: &Cfg) {
    let s = window.global::<OptionsVrState>();
    s.set_panel(cfg.b("panel"));
    s.set_panel_anchor(layer::index(cfg, "panel_anchor"));
    s.set_panel_opacity((cfg.f("panel_opacity", 100.0) / 10.0).round().clamp(3.0, 10.0) as f32);
    s.set_panel_edit(cfg.b("panel_edit"));
    s.set_panel_button(cfg.b("panel_button"));
    s.set_panel_open_on_shot(cfg.b("panel_open_on_shot"));
    let hex = normalize_hex(&cfg.s("panel_button_color")).unwrap_or_else(|| panel::BUTTON_COLORS[0].to_string());
    s.set_button_color(color(&hex).unwrap_or_default());
    s.set_button_hex(hex.into());
    s.set_live_interval(cfg.f("live_interval_s", 3.0).clamp(0.0, 10.0) as f32);
    s.set_pin_interval(cfg.f("pin_interval_s", 3.0).clamp(0.0, 10.0) as f32);
    s.set_overlay(cfg.b("overlay"));
    s.set_vr_backend(layer::index(cfg, "vr_backend"));
    refresh_status(window, Choice::parse(&cfg.s("vr_backend")));
}

pub fn apply_sizes(window: &AppWindow, panel_cm: Option<i32>, button_cm: Option<i32>) {
    let s = window.global::<OptionsVrState>();
    s.set_panel_size_known(panel_cm.is_some());
    s.set_panel_size(panel_cm.unwrap_or(32).clamp(panel::SIZE_CM.0, panel::SIZE_CM.1) as f32);
    s.set_button_size_known(button_cm.is_some());
    s.set_button_size(button_cm.unwrap_or(3).clamp(panel::BUTTON_CM.0, panel::BUTTON_CM.1) as f32);
}

fn reset_position() {
    for file in [paths::panel_pose_file(), paths::button_pose_file()] {
        std::fs::remove_file(file).ok();
    }
}

pub fn normalize_hex(text: &str) -> Option<String> {
    let digits = text.trim().trim_start_matches('#').to_lowercase();
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match digits.len() {
        6 => Some(format!("#{digits}")),
        3 => Some(format!("#{}", digits.chars().flat_map(|c| [c, c]).collect::<String>())),
        _ => None,
    }
}

fn color(hex: &str) -> Option<slint::Color> {
    let n = u32::from_str_radix(normalize_hex(hex)?.trim_start_matches('#'), 16).ok()?;
    Some(slint::Color::from_rgb_u8((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render, shot};
    use crate::ui::OptionsState;

    #[test]
    fn hex_colors() {
        assert_eq!(normalize_hex(" #5B8DC9 ").as_deref(), Some("#5b8dc9"));
        assert_eq!(normalize_hex("f80").as_deref(), Some("#ff8800"));
        assert_eq!(normalize_hex("#12345"), None);
        assert_eq!(normalize_hex("#zzzzzz"), None);
        assert_eq!(color("#ff0000"), Some(slint::Color::from_rgb_u8(255, 0, 0)));
    }

    #[test]
    fn page_shots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            let mut cfg = layer::load_from(std::path::Path::new("/nonexistent"));
            cfg.set("panel_anchor", "head");
            cfg.set("panel_opacity", 80);
            cfg.set("panel_button_color", "#4caf7a");
            cfg.set("live_interval_s", 5);
            cfg.set("pin_interval_s", 0);
            apply(&w, &cfg);
            apply_sizes(&w, Some(40), None);
            w.global::<OptionsState>().set_tab(2);
            shot(&w, 4, &format!("options_vr_{lang}_{mode}"));
            w.global::<OptionsVrState>().invoke_picker_start();
            assert!(w.global::<OptionsVrState>().get_picker_open());
            assert_eq!(w.global::<OptionsVrState>().get_picker_hex(), "#4caf7a");
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                let _ = render(1200, 1500).save(std::path::Path::new(&dir).join(format!("options_vr_full_{lang}_{mode}.png")));
            }
            assert_eq!(w.global::<OptionsVrState>().get_button_hex(), "#4caf7a");
            w.hide().ok();
        }
    }
}
