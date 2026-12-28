use super::super::shot::layer::Watcher;
use crate::mirror::{desktop, switch};
use crate::ui::{AppWindow, OptionsMirrorState};
use slint::{ComponentHandle, Timer};
use switch::{Source, State};
use viewshot_core::portal::PortalError;

thread_local! {
    static WATCH: Timer = Timer::default();
}

pub fn setup(window: &AppWindow) {
    let watcher = Watcher::new(vec![switch::file(), desktop::token_file()]);
    apply(window, &switch::load());
    connect(window);
    let weak = window.as_weak();
    WATCH.with(|t| {
        watcher.start(t, move || {
            if let Some(w) = weak.upgrade() {
                apply(&w, &switch::load());
            }
        })
    });
}

fn connect(window: &AppWindow) {
    let state = window.global::<OptionsMirrorState>();
    let weak = window.as_weak();
    state.on_show_desktop(move |on| {
        let Some(w) = weak.upgrade() else { return };
        if !switch::mirror_open() {
            return note(&w, "mirror_source_closed", "");
        }
        let wanted = State::only(if on { Source::Desktop } else { Source::Vr });
        switch::save(&wanted);
        apply(&w, &wanted);
    });
    let weak = window.as_weak();
    state.on_pick_window(move || {
        let Some(w) = weak.upgrade() else { return };
        w.global::<OptionsMirrorState>().set_picking(true);
        note(&w, "", "");
        let weak = weak.clone();
        std::thread::spawn(move || {
            let result = desktop::pick();
            weak.upgrade_in_event_loop(move |w| picked(&w, result)).ok();
        });
    });
}

fn picked(window: &AppWindow, result: Result<(), PortalError>) {
    let state = window.global::<OptionsMirrorState>();
    state.set_picking(false);
    state.set_window(desktop::has_window());
    match result {
        Ok(()) | Err(PortalError::Cancelled(_)) => {}
        Err(PortalError::Failed(e)) => note(window, "mirror_desktop_failed", &e),
    }
}

fn note(window: &AppWindow, key: &str, detail: &str) {
    let state = window.global::<OptionsMirrorState>();
    state.set_source_note(key.into());
    state.set_source_detail(detail.into());
}

pub fn apply(window: &AppWindow, now: &State) {
    let state = window.global::<OptionsMirrorState>();
    state.set_desktop(now.source == Source::Desktop);
    state.set_window(desktop::has_window());
    note(window, &now.note, &now.detail);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::app_window;
    use crate::texts;

    #[test]
    fn every_note_has_a_text() {
        for key in [
            "mirror_source_closed",
            "mirror_desktop_failed",
            "mirror_desktop_missing",
            "mirror_desktop_cancelled",
            "mirror_desktop_ended",
        ] {
            assert!(texts::has(key), "{key}");
        }
    }

    #[test]
    fn card_follows_the_source() {
        let w = app_window("de", "dark");
        let state = w.global::<OptionsMirrorState>();
        apply(&w, &State::only(Source::Desktop));
        assert!(state.get_desktop());
        apply(&w, &State { source: Source::Vr, note: "mirror_desktop_ended".into(), detail: String::new() });
        assert!(!state.get_desktop());
        assert_eq!(state.get_source_note(), "mirror_desktop_ended");
        w.hide().ok();
    }
}
