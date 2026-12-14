use crate::texts;
use crate::ui::{AppWindow, MainState, PopWindow, Texts, Theme};
use slint::{CloseRequestResponse, ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

pub const TRANSLATION: &str = "translation";
pub const HISTORY: &str = "history";
const SYNC: Duration = Duration::from_millis(100);

struct Pop {
    window: PopWindow,
    _timer: Timer,
}

thread_local! {
    static MAIN: RefCell<Option<slint::Weak<AppWindow>>> = const { RefCell::new(None) };
    static POPS: RefCell<HashMap<&'static str, Pop>> = RefCell::new(HashMap::new());
}

macro_rules! mirror {
    ($from:expr, $to:expr; $($get:ident => $set:ident),* $(,)?) => {
        $(
            let value = $from.$get();
            if $to.$get() != value {
                $to.$set(value);
            }
        )*
    };
}

fn main_window() -> Option<AppWindow> {
    MAIN.with(|m| m.borrow().as_ref().and_then(|w| w.upgrade()))
}

pub fn setup(window: &AppWindow) {
    MAIN.with(|m| *m.borrow_mut() = Some(window.as_weak()));
    let s = window.global::<MainState>();
    s.on_toggle_popout(|| toggle(TRANSLATION));
    s.on_toggle_history_popout(|| toggle(HISTORY));
    window.window().on_close_requested(|| {
        dock_all();
        CloseRequestResponse::HideWindow
    });
}

pub fn is_open(kind: &str) -> bool {
    POPS.with(|p| p.borrow().contains_key(kind))
}

pub fn toggle(kind: &'static str) {
    if is_open(kind) {
        dock(kind);
    } else {
        pop_out(kind);
    }
}

fn set_popped(main: &AppWindow, kind: &str, on: bool) {
    let s = main.global::<MainState>();
    if kind == HISTORY {
        s.set_history_popped(on);
    } else {
        s.set_tr_popped(on);
    }
}

pub fn pop_out(kind: &'static str) -> Option<PopWindow> {
    let main = main_window()?;
    let pop = PopWindow::new().ok()?;
    pop.set_kind(kind.into());
    pop.set_logo(crate::app::logo());
    let tx = pop.global::<Texts>();
    tx.on_lookup(|key, lang| texts::t(&key, &lang).into());
    tx.on_format(|key, lang, name, value| texts::t_args(&key, &lang, &[(&name, &value)]).into());
    set_popped(&main, kind, true);
    sync(&main, &pop, kind);
    wire(&pop);
    pop.window().on_close_requested(move || {
        Timer::single_shot(Duration::ZERO, move || dock(kind));
        CloseRequestResponse::HideWindow
    });
    let timer = Timer::default();
    let weak = pop.as_weak();
    timer.start(TimerMode::Repeated, SYNC, move || {
        if let (Some(main), Some(pop)) = (main_window(), weak.upgrade()) {
            sync(&main, &pop, kind);
        }
    });
    pop.show().ok();
    POPS.with(|p| p.borrow_mut().insert(kind, Pop { window: pop.clone_strong(), _timer: timer }));
    Some(pop)
}

pub fn dock(kind: &str) {
    let pop = POPS.with(|p| p.borrow_mut().remove(kind));
    if let Some(pop) = pop {
        pop.window.hide().ok();
    }
    if let Some(main) = main_window() {
        set_popped(&main, kind, false);
    }
}

pub fn dock_all() {
    for kind in [TRANSLATION, HISTORY] {
        dock(kind);
    }
}

fn sync(main: &AppWindow, pop: &PopWindow, kind: &str) {
    let (mt, pt) = (main.global::<Texts>(), pop.global::<Texts>());
    mirror!(mt, pt; get_lang => set_lang);
    let (mth, pth) = (main.global::<Theme>(), pop.global::<Theme>());
    if mth.get_mode() != pth.get_mode() || mth.get_system_dark() != pth.get_system_dark() {
        pth.set_system_dark(mth.get_system_dark());
        pth.set_mode(mth.get_mode());
        pop.invoke_apply_theme();
    }
    let (m, p) = (main.global::<MainState>(), pop.global::<MainState>());
    if kind == HISTORY {
        if !m.get_history_on() {
            Timer::single_shot(Duration::ZERO, || dock(HISTORY));
        }
        mirror!(m, p; get_history_on => set_history_on, get_history => set_history, get_history_popped => set_history_popped);
        return;
    }
    mirror!(m, p;
        get_rec_label => set_rec_label,
        get_stream_label => set_stream_label,
        get_stream_limits => set_stream_limits,
        get_stream_limit_index => set_stream_limit_index,
        get_stream_msg => set_stream_msg,
        get_stream_busy => set_stream_busy,
        get_src_langs => set_src_langs,
        get_src_index => set_src_index,
        get_dst_langs => set_dst_langs,
        get_dst_index => set_dst_index,
        get_methods => set_methods,
        get_method_index => set_method_index,
        get_models => set_models,
        get_model_index => set_model_index,
        get_model_visible => set_model_visible,
        get_model_editing => set_model_editing,
        get_modes => set_modes,
        get_mode_index => set_mode_index,
        get_last_ai => set_last_ai,
        get_status => set_status,
        get_copy_enabled => set_copy_enabled,
        get_text => set_text,
        get_qr => set_qr,
        get_ocr_visible => set_ocr_visible,
        get_ocr_expanded => set_ocr_expanded,
        get_ocr_text => set_ocr_text,
        get_ocr_dirty => set_ocr_dirty,
        get_translate_enabled => set_translate_enabled,
        get_refresh_enabled => set_refresh_enabled,
        get_tr_popped => set_tr_popped,
    );
}

fn back(pop: &PopWindow) {
    let Some(main) = main_window() else { return };
    let (m, p) = (main.global::<MainState>(), pop.global::<MainState>());
    mirror!(p, m;
        get_stream_limit_index => set_stream_limit_index,
        get_src_index => set_src_index,
        get_dst_index => set_dst_index,
        get_method_index => set_method_index,
        get_model_index => set_model_index,
        get_mode_index => set_mode_index,
    );
}

fn forward(pop: &PopWindow, call: impl Fn(&MainState) + 'static) -> impl Fn() + 'static {
    let weak = pop.as_weak();
    move || {
        if let Some(pop) = weak.upgrade() {
            back(&pop);
        }
        if let Some(main) = main_window() {
            call(&main.global::<MainState>());
        }
    }
}

fn forward1<A: 'static>(pop: &PopWindow, call: impl Fn(&MainState, A) + 'static) -> impl Fn(A) + 'static {
    let weak = pop.as_weak();
    move |a| {
        if let Some(pop) = weak.upgrade() {
            back(&pop);
        }
        if let Some(main) = main_window() {
            call(&main.global::<MainState>(), a);
        }
    }
}

fn wire(pop: &PopWindow) {
    let p = pop.global::<MainState>();
    p.on_toggle_popout(|| dock(TRANSLATION));
    p.on_toggle_history_popout(|| dock(HISTORY));
    p.on_toggle_rec(forward(pop, |m| m.invoke_toggle_rec()));
    p.on_stream_toggle(forward(pop, |m| m.invoke_stream_toggle()));
    p.on_stream_forget(forward(pop, |m| m.invoke_stream_forget()));
    p.on_translate(forward(pop, |m| m.invoke_translate()));
    p.on_refresh(forward(pop, |m| m.invoke_refresh()));
    p.on_copy(forward(pop, |m| m.invoke_copy()));
    p.on_toggle_ocr(forward(pop, |m| m.invoke_toggle_ocr()));
    p.on_retranslate(forward(pop, |m| m.invoke_retranslate()));
    p.on_history_clear(forward(pop, |m| m.invoke_history_clear()));
    p.on_stream_limit_changed(forward1(pop, |m, i| m.invoke_stream_limit_changed(i)));
    p.on_src_changed(forward1(pop, |m, i| m.invoke_src_changed(i)));
    p.on_dst_changed(forward1(pop, |m, i| m.invoke_dst_changed(i)));
    p.on_method_changed(forward1(pop, |m, i| m.invoke_method_changed(i)));
    p.on_model_changed(forward1(pop, |m, i| m.invoke_model_changed(i)));
    p.on_mode_changed(forward1(pop, |m, i| m.invoke_mode_changed(i)));
    p.on_open_qr(forward1(pop, |m, i| m.invoke_open_qr(i)));
    p.on_copy_qr(forward1(pop, |m, i| m.invoke_copy_qr(i)));
    p.on_history_clicked(forward1(pop, |m, i| m.invoke_history_clicked(i)));
    p.on_model_typed(forward1(pop, |m, text| m.invoke_model_typed(text)));
    p.on_ocr_edited(forward1(pop, |m, text| m.invoke_ocr_edited(text)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render};
    use crate::ui::MainHistoryRow;
    use slint::{ModelRc, VecModel};

    fn save(name: &str, width: u32, height: u32) {
        if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
            let _ = render(width, height).save(std::path::Path::new(&dir).join(format!("{name}.png")));
        }
    }

    #[test]
    fn pop_out_and_dock() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            let s = w.global::<MainState>();
            s.set_history_on(true);
            s.set_text("Hallo Welt – Übersetzung im eigenen Fenster".into());
            s.set_status("🌐 Lingva".into());
            let rows = vec![
                MainHistoryRow { line: "12:01   Hello world".into(), tip: "Hello world".into() },
                MainHistoryRow { line: "12:05   Good morning".into(), tip: "".into() },
            ];
            s.set_history(ModelRc::new(VecModel::from(rows)));
            s.set_tr_popped(true);
            s.set_history_popped(true);
            crate::shots::shot(&w, 0, &format!("popout_main_{lang}_{mode}"));
            s.set_tr_popped(false);
            s.set_history_popped(false);
            s.invoke_toggle_popout();
            assert!(s.get_tr_popped() && is_open(TRANSLATION));
            let pop = POPS.with(|p| p.borrow().get(TRANSLATION).map(|p| p.window.clone_strong())).unwrap();
            assert_eq!(pop.global::<MainState>().get_text(), s.get_text());
            assert_eq!(pop.global::<Texts>().get_lang(), lang);
            save(&format!("popout_translation_{lang}_{mode}"), 560, 640);
            s.invoke_toggle_history_popout();
            assert!(s.get_history_popped());
            let hist = POPS.with(|p| p.borrow().get(HISTORY).map(|p| p.window.clone_strong())).unwrap();
            hist.show().ok();
            save(&format!("popout_history_{lang}_{mode}"), 520, 560);
            pop.global::<MainState>().invoke_toggle_popout();
            assert!(!s.get_tr_popped() && !is_open(TRANSLATION));
            dock_all();
            assert!(!s.get_history_popped());
            w.hide().ok();
        }
    }
}
