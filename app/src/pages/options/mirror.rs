pub mod source;
pub mod wayvr;

use super::shot::layer;
use crate::mirror;
use crate::texts;
use crate::ui::{AppWindow, OptionsMirrorState, Texts};
use serde_json::Value;
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::process::Child;
use std::time::Duration;
use viewshot_core::settings::{self, Cfg};

const CHECK: Duration = Duration::from_millis(300);
pub const HEIGHTS: [i64; 4] = [720, 1080, 1440, 2160];
pub const FPS: [i64; 4] = [30, 60, 90, 120];

thread_local! {
    static WATCH: Timer = Timer::default();
    static ALIVE: Timer = Timer::default();
    static CHILD: RefCell<Option<Child>> = const { RefCell::new(None) };
}

pub fn setup(window: &AppWindow) {
    let watcher = layer::Watcher::new(vec![settings::layer_file()]);
    apply(window, &layer::load());
    connect(window, &watcher);
    source::setup(window);
    wayvr::setup(window);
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
    let state = window.global::<OptionsMirrorState>();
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
    let weak = window.as_weak();
    state.on_toggled(move |on| {
        if let Some(w) = weak.upgrade() {
            if on { open(&w) } else { close(&w) }
        }
    });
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
        if let Some(value) = choice(&key, index) {
            layer::set(&key, value);
        }
        r();
    });
    let r = refresh.clone();
    state.on_reset_picture(move || {
        reset(&["mirror_view", "mirror_zoom", "mirror_shift", "mirror_smooth"]);
        r();
    });
    state.on_reset_quality(move || {
        reset(&["mirror_height", "mirror_fps"]);
        refresh();
    });
}

fn choice(key: &str, index: i32) -> Option<Value> {
    let i = usize::try_from(index).ok()?;
    match key {
        "mirror_height" => HEIGHTS.get(i).map(|v| Value::from(*v)),
        "mirror_fps" => FPS.get(i).map(|v| Value::from(*v)),
        _ => layer::choice(key, index).map(Value::from),
    }
}

fn reset(keys: &[&str]) {
    let defaults = Cfg::with_defaults(settings::LAYER_DEFAULTS, None);
    let pairs: Vec<(String, Value)> =
        keys.iter().filter_map(|k| defaults.0.get(*k).map(|v| (k.to_string(), v.clone()))).collect();
    layer::write(&pairs);
}

fn nearest(list: &[i64], value: f64) -> i32 {
    let best = list.iter().enumerate().min_by_key(|(_, v)| (**v as f64 - value).abs() as i64);
    best.map_or(1, |(i, _)| i as i32)
}

pub fn apply(window: &AppWindow, cfg: &Cfg) {
    let s = window.global::<OptionsMirrorState>();
    s.set_only(cfg.b("mirror_only"));
    s.set_view(layer::index(cfg, "mirror_view"));
    s.set_zoom(cfg.f("mirror_zoom", 110.0).clamp(100.0, 200.0) as f32);
    s.set_shift(cfg.f("mirror_shift", 0.0).clamp(-100.0, 100.0) as f32);
    s.set_smooth(cfg.f("mirror_smooth", 0.0).clamp(0.0, 100.0) as f32);
    s.set_size(nearest(&HEIGHTS, cfg.f("mirror_height", 1080.0)));
    s.set_fps(nearest(&FPS, cfg.f("mirror_fps", 60.0)));
}

fn open(window: &AppWindow) {
    if CHILD.with(|c| c.borrow().is_some()) {
        return;
    }
    let s = window.global::<OptionsMirrorState>();
    match mirror::spawn() {
        Ok(child) => {
            CHILD.with(|c| *c.borrow_mut() = Some(child));
            s.set_status("".into());
            s.set_open(true);
            let weak = window.as_weak();
            ALIVE.with(|t| t.start(TimerMode::Repeated, CHECK, move || check(&weak)));
        }
        Err(e) => fail(window, &e.to_string()),
    }
}

fn close(window: &AppWindow) {
    CHILD.with(|c| {
        if let Some(child) = c.borrow_mut().as_mut() {
            drop(child.stdin.take());
        }
    });
    window.global::<OptionsMirrorState>().set_open(false);
}

fn check(window: &slint::Weak<AppWindow>) {
    let ended = CHILD.with(|c| c.borrow_mut().as_mut().and_then(|child| child.try_wait().transpose()));
    let Some(ended) = ended else { return };
    CHILD.with(|c| *c.borrow_mut() = None);
    ALIVE.with(|t| t.stop());
    let Some(w) = window.upgrade() else { return };
    w.global::<OptionsMirrorState>().set_open(false);
    if ended.as_ref().is_ok_and(|s| s.code() == Some(mirror::ALREADY_OPEN)) {
        let lang = w.global::<Texts>().get_lang();
        w.global::<OptionsMirrorState>().set_status(texts::t("mirror_already_open", &lang).into());
    } else if !ended.as_ref().is_ok_and(|s| s.success()) {
        fail(&w, &ended.map_or_else(|e| e.to_string(), |s| s.to_string()));
    }
}

fn fail(window: &AppWindow, error: &str) {
    let lang = window.global::<Texts>().get_lang();
    let s = window.global::<OptionsMirrorState>();
    s.set_open(false);
    s.set_status(texts::t_args("mirror_failed", &lang, &[("error", error)]).into());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render};
    use crate::ui::{Nav, OptionsState};

    #[test]
    fn choices_become_numbers() {
        assert_eq!(choice("mirror_height", 1), Some(Value::from(1080)));
        assert_eq!(choice("mirror_fps", 3), Some(Value::from(120)));
        assert_eq!(choice("mirror_view", 2), Some(Value::from("both_left")));
        assert_eq!(choice("mirror_fps", 9), None);
        assert_eq!(nearest(&HEIGHTS, 1000.0), 1);
    }

    #[test]
    fn page_shots() {
        for (lang, mode, risk) in [("de", "dark", false), ("en", "light", true)] {
            let w = app_window(lang, mode);
            let mut cfg = layer::load_from(std::path::Path::new("/nonexistent"));
            if risk {
                cfg.set("mirror_height", 1440);
                cfg.set("mirror_only", true);
            }
            apply(&w, &cfg);
            let s = w.global::<OptionsMirrorState>();
            assert_eq!((s.get_view(), s.get_size(), s.get_fps()), (2, if risk { 2 } else { 1 }, 1));
            assert!(!s.get_open());
            w.global::<OptionsState>().set_tab(4);
            w.global::<Nav>().set_page(4);
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                render(1200, 900).save(std::path::Path::new(&dir).join(format!("options_mirror_{lang}_{mode}.png"))).ok();
            }
            assert_eq!(s.get_only(), risk);
            w.global::<OptionsState>().set_tab(1);
            crate::shots::shot(&w, 4, &format!("options_mirror_note_{lang}_{mode}"));
            w.hide().ok();
        }
    }
}
