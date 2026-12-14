pub mod layer;
mod desktop;

use crate::texts;
use crate::ui::{AppWindow, OptionsShotState};
use serde_json::Value;
use slint::{ComponentHandle, ModelRc, StandardListViewItem, VecModel};
use viewshot_core::settings::{self, Cfg};

thread_local! {
    static WATCH: slint::Timer = slint::Timer::default();
}

pub fn setup(window: &AppWindow) {
    let watcher = layer::Watcher::new(vec![settings::layer_file()]);
    apply(window, &layer::load());
    connect(window, &watcher);
    desktop::setup(window);
    let weak = window.as_weak();
    WATCH.with(|t| {
        watcher.start(t, move || {
            if let Some(w) = weak.upgrade() {
                apply(&w, &layer::load());
            }
        })
    });
}

fn connect(window: &AppWindow, watcher: &layer::Watcher) {
    let state = window.global::<OptionsShotState>();
    let refresh = {
        let weak = window.as_weak();
        let watcher = watcher.clone();
        move || {
            watcher.changed();
            if let Some(w) = weak.upgrade() {
                apply(&w, &layer::load());
            }
        }
    };
    let r = refresh.clone();
    state.on_changed_bool(move |key, on| {
        layer::set(&key, Value::from(on));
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
        }
        r();
    });
    let r = refresh.clone();
    state.on_changed_text(move |key, value| {
        layer::set(&key, Value::from(value.as_str()));
        r();
    });
    let r = refresh.clone();
    state.on_hud_nudge(move |dx, dy| {
        layer::write(&layer::nudge(&layer::load(), dx.into(), dy.into()));
        r();
    });
    let r = refresh.clone();
    let weak = window.as_weak();
    state.on_add_excluded(move || {
        let Some(w) = weak.upgrade() else { return };
        let s = w.global::<OptionsShotState>();
        if let Some(apps) = with_app(&excluded(&layer::load()), &s.get_new_app()) {
            layer::set("excluded_apps", Value::from(apps));
        }
        s.set_new_app("".into());
        r();
    });
    let r = refresh;
    let weak = window.as_weak();
    state.on_remove_excluded(move || {
        let Some(w) = weak.upgrade() else { return };
        let row = w.global::<OptionsShotState>().get_excluded_row();
        if let Some(apps) = without(&excluded(&layer::load()), row) {
            layer::set("excluded_apps", Value::from(apps));
        }
        r();
    });
    state.on_eye_text(|right, lang| eye_text(right, &lang).into());
}

pub fn apply(window: &AppWindow, cfg: &Cfg) {
    let s = window.global::<OptionsShotState>();
    s.set_rec_video(cfg.b("rec_video"));
    s.set_gif_hold(cfg.b("gif_hold"));
    s.set_gif_max(cfg.f("gif_max_s", 15.0).clamp(1.0, 15.0) as f32);
    s.set_gif_fps(cfg.f("gif_fps", 10.0).clamp(5.0, 15.0) as f32);
    s.set_video_fps(cfg.f("video_fps", 24.0).clamp(10.0, 30.0) as f32);
    s.set_gif_endless(cfg.b("gif_endless"));
    s.set_video_split(cfg.b("video_split"));
    s.set_gif_stabilize(layer::index(cfg, "gif_stabilize"));
    s.set_pin_lock(cfg.b("pin_lock"));
    s.set_gif_crop(cfg.b("gif_crop"));
    s.set_hud(cfg.b("hud"));
    s.set_hud_pos(layer::index(cfg, "hud_pos"));
    s.set_hud_edit(cfg.b("hud_edit"));
    s.set_hud_dx(cfg.f("hud_dx", 0.0) as i32);
    s.set_hud_dy(cfg.f("hud_dy", 0.0) as i32);
    s.set_gesture_mode(layer::index(cfg, "gesture_mode"));
    s.set_detect_mode(layer::index(cfg, "detect_mode"));
    s.set_shutter(layer::index(cfg, "shutter"));
    s.set_mode_button(layer::index(cfg, "mode_button"));
    s.set_icon_position(cfg.s("icon_position").into());
    s.set_aspect(cfg.s("aspect").into());
    s.set_frame_inset(cfg.f("frame_inset_cm", 7.0).clamp(0.0, 15.0) as f32);
    s.set_eye_mix(cfg.f("eye_mix", 50.0).clamp(0.0, 100.0) as f32);
    set_excluded(window, &excluded(cfg));
}

fn set_excluded(window: &AppWindow, apps: &[String]) {
    let s = window.global::<OptionsShotState>();
    let items: Vec<StandardListViewItem> = apps.iter().map(|a| StandardListViewItem::from(a.as_str())).collect();
    let row = s.get_excluded_row();
    s.set_excluded(ModelRc::new(VecModel::from(items)));
    s.set_excluded_row(if row >= 0 && (row as usize) < apps.len() { row } else { -1 });
}

pub fn excluded(cfg: &Cfg) -> Vec<String> {
    match cfg.0.get("excluded_apps") {
        Some(Value::Array(list)) => list.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
        _ => Vec::new(),
    }
}

pub fn with_app(apps: &[String], name: &str) -> Option<Vec<String>> {
    let name = name.trim();
    if name.is_empty() || apps.iter().any(|a| a.to_lowercase() == name.to_lowercase()) {
        return None;
    }
    let mut out = apps.to_vec();
    out.push(name.to_string());
    Some(out)
}

pub fn without(apps: &[String], row: i32) -> Option<Vec<String>> {
    let row = usize::try_from(row).ok().filter(|r| *r < apps.len())?;
    let mut out = apps.to_vec();
    out.remove(row);
    Some(out)
}

pub fn eye_text(right: i32, lang: &str) -> String {
    let source = texts::t(if right > 50 { "right" } else { "left" }, lang);
    texts::t_args(
        "eye_value",
        lang,
        &[("left", &(100 - right).to_string()), ("right", &right.to_string()), ("source", &source)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render, shot};
    use crate::ui::OptionsState;

    fn demo() -> Cfg {
        let mut cfg = layer::load_from(std::path::Path::new("/nonexistent"));
        cfg.set("gif_endless", true);
        cfg.set("gif_stabilize", "smooth");
        cfg.set("hud_dx", 4);
        cfg.set("hud_dy", -2);
        cfg.set("detect_mode", "manual");
        cfg.set("aspect", "16:9");
        cfg.set("icon_position", "top_right");
        cfg.set("eye_mix", 65);
        cfg.set("excluded_apps", serde_json::json!(["wayvr", "steamvr_room_setup", "Beat Saber"]));
        cfg
    }

    #[test]
    fn excluded_add_and_remove() {
        let apps = vec!["wayvr".to_string()];
        assert_eq!(with_app(&apps, "  WayVR "), None);
        assert_eq!(with_app(&apps, " "), None);
        assert_eq!(with_app(&apps, "VRChat").unwrap(), vec!["wayvr", "VRChat"]);
        assert_eq!(without(&apps, 0).unwrap(), Vec::<String>::new());
        assert_eq!(without(&apps, 1), None);
        assert_eq!(without(&apps, -1), None);
    }

    #[test]
    fn eye_text_names_source() {
        assert_eq!(eye_text(70, "en"), "Left 30 %  ·  Right 70 %   (image: Right)");
        assert!(eye_text(50, "de").ends_with("(Bild: Links)"));
    }

    #[test]
    fn page_shots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            apply(&w, &demo());
            w.global::<OptionsShotState>().set_excluded_row(1);
            w.global::<OptionsShotState>().set_desktop_status(texts::t("desktop_shot_no_portal", lang).into());
            w.global::<OptionsState>().set_tab(1);
            shot(&w, 4, &format!("options_shot_{lang}_{mode}"));
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                let _ = render(1200, 3600).save(std::path::Path::new(&dir).join(format!("options_shot_full_{lang}_{mode}.png")));
            }
            assert_eq!(w.global::<OptionsShotState>().get_aspect(), "16:9");
            w.hide().ok();
        }
    }
}
