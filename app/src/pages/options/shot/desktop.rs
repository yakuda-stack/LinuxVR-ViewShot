use crate::texts;
// use crate::ui::{AppWindow, OptionsShotState, Texts};
use crate::ui::{AppWindow, GalleryState, OptionsShotState, Texts};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use viewshot_core::desktop_shot::ShortcutEvent;
use viewshot_core::portal::PortalError;
use viewshot_core::{desktop_shot, log, pkginstall, settings, terminal};

pub const DEFAULT_KEY: &str = "Alt+Y";
pub const PACKAGES: [&str; 1] = ["spectacle"];

pub fn setup(window: &AppWindow) {
    let s = window.global::<OptionsShotState>();
    let on = settings::load_ui().b("desktop_shot") && desktop_shot::missing_packages().is_empty();
    s.set_desktop_shot(on);
    s.set_desktop_key(DEFAULT_KEY.into());
    s.set_desktop_bound(false);
    // if on {
    //     s.set_desktop_status(texts::t("desktop_shot_no_portal", &lang(window)).into());
    // }
    if active() {
        let trigger = SERVICE.with(|sv| sv.borrow().trigger.clone());
        if !trigger.is_empty() {
            s.set_desktop_key(trigger.into());
            s.set_desktop_bound(true);
        }
    } else if on {
        start(window);
    }
    let weak = window.as_weak();
    s.on_desktop_toggled(move |on| {
        if let Some(w) = weak.upgrade() {
            toggled(&w, on);
        }
    });
    let weak = window.as_weak();
    s.on_desktop_info(move || {
        if let Some(w) = weak.upgrade() {
            let s = w.global::<OptionsShotState>();
            let text = info_text(&lang(&w));
            s.set_desktop_message(if s.get_desktop_message() == text { "".into() } else { text.into() });
        }
    });
    s.on_desktop_change(|| SERVICE.with(|sv| sv.borrow().configure.store(true, Ordering::SeqCst)));
}

fn lang(window: &AppWindow) -> String {
    window.global::<Texts>().get_lang().to_string()
}

fn toggled(window: &AppWindow, on: bool) {
    let s = window.global::<OptionsShotState>();
    let lang = lang(window);
    s.set_desktop_status("".into());
    s.set_desktop_message("".into());
    let missing = if on { desktop_shot::missing_packages() } else { Vec::new() };
    if !missing.is_empty() {
        s.set_desktop_shot(false);
        install(window, &missing, &lang);
        return;
    }
    settings::update_file(&settings::ui_file(), &[("desktop_shot", on.into())]).ok();
    // if on {
    //     s.set_desktop_status(texts::t("desktop_shot_no_portal", &lang).into());
    // }
    if on {
        start(window);
    } else {
        stop();
        s.set_desktop_bound(false);
        s.set_desktop_key(DEFAULT_KEY.into());
    }
}

#[derive(Default)]
struct Service {
    run: u64,
    stop: Option<Arc<AtomicBool>>,
    configure: Arc<AtomicBool>,
    trigger: String,
}

thread_local! {
    static SERVICE: RefCell<Service> = RefCell::new(Service::default());
}

static SELECTING: AtomicBool = AtomicBool::new(false);

pub fn active() -> bool {
    SERVICE.with(|sv| sv.borrow().stop.is_some())
}

fn current(run: u64) -> bool {
    SERVICE.with(|sv| sv.borrow().run == run)
}

pub fn ended_key(result: &Result<(), PortalError>) -> Option<&'static str> {
    match result {
        Ok(()) => None,
        Err(PortalError::Cancelled(_)) => Some("desktop_shot_cancelled"),
        Err(PortalError::Failed(_)) => Some("desktop_shot_no_portal"),
    }
}

fn start(window: &AppWindow) {
    if active() {
        return;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let configure = Arc::new(AtomicBool::new(false));
    let run = SERVICE.with(|sv| {
        let mut sv = sv.borrow_mut();
        sv.run += 1;
        sv.stop = Some(stop.clone());
        sv.configure = configure.clone();
        sv.trigger.clear();
        sv.run
    });
    let description = texts::t("desktop_shot_desc", &lang(window));
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let events = weak.clone();
        let result = desktop_shot::run_shortcut(stop.clone(), configure, &description, move |event| {
            let weak = events.clone();
            let _ = slint::invoke_from_event_loop(move || on_event(&weak, run, event));
        });
        if let Err(e) = &result {
            log::line(&format!("Desktop-Screenshot: {e}"));
        }
        if stop.load(Ordering::SeqCst) {
            return;
        }
        if let Some(key) = ended_key(&result) {
            let _ = slint::invoke_from_event_loop(move || ended(&weak, run, key));
        }
    });
}

fn stop() {
    SERVICE.with(|sv| {
        let mut sv = sv.borrow_mut();
        if let Some(stop) = sv.stop.take() {
            stop.store(true, Ordering::SeqCst);
        }
        sv.trigger.clear();
    });
}

fn on_event(weak: &slint::Weak<AppWindow>, run: u64, event: ShortcutEvent) {
    let Some(w) = weak.upgrade() else { return };
    if !current(run) {
        return;
    }
    let s = w.global::<OptionsShotState>();
    match event {
        ShortcutEvent::Bound(trigger) => {
            SERVICE.with(|sv| sv.borrow_mut().trigger = trigger.clone());
            s.set_desktop_key(trigger.into());
            s.set_desktop_bound(true);
        }
        ShortcutEvent::Activated => shoot(weak.clone()),
        ShortcutEvent::OldPortal => s.set_desktop_status(texts::t("desktop_shot_old_portal", &lang(&w)).into()),
    }
}

fn ended(weak: &slint::Weak<AppWindow>, run: u64, key: &str) {
    let Some(w) = weak.upgrade() else { return };
    if !current(run) {
        return;
    }
    SERVICE.with(|sv| {
        let mut sv = sv.borrow_mut();
        sv.stop = None;
        sv.trigger.clear();
    });
    let s = w.global::<OptionsShotState>();
    s.set_desktop_bound(false);
    s.set_desktop_key(DEFAULT_KEY.into());
    if s.get_desktop_shot() {
        s.set_desktop_shot(false);
        settings::update_file(&settings::ui_file(), &[("desktop_shot", false.into())]).ok();
    }
    s.set_desktop_status(texts::t(key, &lang(&w)).into());
}

fn shoot(weak: slint::Weak<AppWindow>) {
    if SELECTING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let path = desktop_shot::shot_path();
        let result = desktop_shot::take(&path);
        SELECTING.store(false, Ordering::SeqCst);
        if let Err(e) = &result {
            log::line(&format!("Desktop-Screenshot: {e}"));
        }
        let _ = slint::invoke_from_event_loop(move || {
            let Some(w) = weak.upgrade() else { return };
            let s = w.global::<OptionsShotState>();
            let lang = lang(&w);
            match result {
                Ok(true) => {
                    let path = path.to_string_lossy().to_string();
                    s.set_desktop_status(texts::t_args("desktop_shot_saved", &lang, &[("path", &path)]).into());
                    w.global::<GalleryState>().invoke_refresh();
                }
                Ok(false) => {}
                Err(_) => s.set_desktop_status(texts::t("desktop_shot_failed", &lang).into()),
            }
        });
    });
}

fn install(window: &AppWindow, packages: &[&str], lang: &str) {
    let s = window.global::<OptionsShotState>();
    let mut argv: Vec<String> = ["sudo", "pacman", "-S"].iter().map(|a| a.to_string()).collect();
    argv.extend(packages.iter().map(|p| p.to_string()));
    if pkginstall::is_arch(None) && terminal::run(&argv, &texts::t("tr_press_enter", lang)) {
        s.set_desktop_status(texts::t("desktop_shot_install_again", lang).into());
        return;
    }
    s.set_desktop_message(install_text(packages, lang).into());
}

pub fn commands(packages: &[&str]) -> String {
    packages.iter().map(|p| pkginstall::manual_command(p, None)).collect::<Vec<_>>().join("\n")
}

pub fn install_text(packages: &[&str], lang: &str) -> String {
    texts::t_args(
        "desktop_shot_install_text",
        lang,
        &[("packages", &packages.join(", ")), ("commands", &commands(packages))],
    )
}

pub fn info_text(lang: &str) -> String {
    texts::t_args("desktop_shot_info", lang, &[("commands", &commands(&PACKAGES))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_have_packages_and_commands() {
        let text = install_text(&["spectacle"], "en");
        assert!(text.starts_with("This still needs: spectacle"));
        assert!(text.contains(&commands(&["spectacle"])));
        assert!(!info_text("de").contains("{commands}"));
        assert!(texts::has("desktop_shot_no_portal"));
    }

    #[test]
    fn portal_end_texts() {
        assert_eq!(ended_key(&Ok(())), None);
        assert_eq!(ended_key(&Err(PortalError::Cancelled("x".into()))), Some("desktop_shot_cancelled"));
        assert_eq!(ended_key(&Err(PortalError::Failed("x".into()))), Some("desktop_shot_no_portal"));
        assert!(!active());
        for key in ["desktop_shot_cancelled", "desktop_shot_old_portal", "desktop_shot_saved", "desktop_shot_failed", "desktop_shot_desc"] {
            assert!(texts::has(key), "{key}");
        }
    }
}
