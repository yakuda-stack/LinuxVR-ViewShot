use crate::prompt::{self, INFO, QUESTION};
use crate::texts::{t, t_args};
use crate::ui::{AppWindow, NeedItem, NeedsState, Texts};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};
use std::cell::{Cell, RefCell};
use std::process::{Command, Stdio};
use std::time::Duration;
use viewshot_core::needs::{self, Need, LISTED};
use viewshot_core::{log, pkginstall, qr, terminal};

const TERMINAL_POLL: Duration = Duration::from_secs(3);
const TERMINAL_POLLS: u32 = 200;
const CANCEL_CODES: [i32; 2] = [126, 127];

thread_local! {
    static POLL: RefCell<Option<Timer>> = const { RefCell::new(None) };
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Done,
    Cancelled,
    Failed(String),
}

fn lang(w: &AppWindow) -> String {
    w.global::<Texts>().get_lang().to_string()
}

fn state(w: &AppWindow) -> NeedsState<'_> {
    w.global::<NeedsState>()
}

pub fn setup(window: &AppWindow) {
    let s = state(window);
    let weak = window.as_weak();
    s.on_install(move |key| {
        if let Some(w) = weak.upgrade() {
            ask(&w, &wanted(&key), |_| {});
        }
    });
    s.on_open_link(|key| {
        if let Some(need) = Need::from_key(&key) {
            qr::open_link(need.link()).ok();
        }
    });
    let weak = window.as_weak();
    s.on_recheck(move || {
        if let Some(w) = weak.upgrade() {
            state(&w).set_status("".into());
            check(&w);
        }
    });
    show(window, &[]);
    if !cfg!(test) {
        check(window);
    }
}

fn wanted(key: &str) -> Vec<Need> {
    match Need::from_key(key) {
        Some(need) => vec![need],
        None => needs::missing(),
    }
}

pub fn check(window: &AppWindow) {
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let missing = needs::missing();
        weak.upgrade_in_event_loop(move |w| show(&w, &missing)).ok();
    });
}

pub fn show(window: &AppWindow, missing: &[Need]) {
    let lang = lang(window);
    let items: Vec<NeedItem> = LISTED
        .iter()
        .map(|n| NeedItem {
            key: n.key().into(),
            name: name(*n, &lang).into(),
            why: why(*n, missing.contains(n), &lang).into(),
            missing: missing.contains(n),
        })
        .collect();
    let s = state(window);
    s.set_items(ModelRc::new(VecModel::from(items)));
    s.set_missing_count(missing.len() as i32);
    s.set_ocr(missing.contains(&Need::Ocr));
    s.set_ffmpeg(missing.contains(&Need::Ffmpeg));
    s.set_stream(missing.contains(&Need::Stream));
}

fn why(need: Need, missing: bool, lang: &str) -> String {
    let text = t(&format!("need_{}_why", need.key()), lang);
    match viewshot_core::ocr::find_onnxruntime() {
        Some(lib) if need == Need::Ocr && !missing => format!("{text}\n{}", lib.display()),
        _ => text,
    }
}

pub fn missing_now(window: &AppWindow) -> bool {
    state(window).get_missing_count() > 0
}

fn name(need: Need, lang: &str) -> String {
    t(&format!("need_{}", need.key()), lang)
}

fn ask_text(list: &[Need], lang: &str) -> String {
    let names = list.iter().map(|n| name(*n, lang)).collect::<Vec<_>>().join(", ");
    t_args("need_ask_text", lang, &[("names", &names), ("commands", &needs::shown_commands(list))])
}

pub fn ask(window: &AppWindow, list: &[Need], then: impl FnOnce(&AppWindow) + 'static) {
    if list.is_empty() || state(window).get_busy() {
        check(window);
        then(window);
        return;
    }
    let lang = lang(window);
    let list = list.to_vec();
    let buttons = vec![t("need_install", &lang), t("need_later", &lang)];
    prompt::ask(window, QUESTION, t("need_ask_title", &lang), ask_text(&list, &lang), buttons, move |w, i| {
        if i == 0 {
            start(w, list);
        }
        then(w);
    });
}

pub fn ask_missing(window: &AppWindow, then: impl FnOnce(&AppWindow) + 'static) {
    ask(window, &needs::missing(), then);
}

fn start(window: &AppWindow, list: Vec<Need>) {
    let lang = lang(window);
    let arch = pkginstall::is_arch(None);
    let packages = needs::packages(&list, arch);
    let command = pkginstall::install_packages(&packages, None);
    if !packages.is_empty() && command.is_none() {
        in_terminal(window, list, &packages, &lang);
        return;
    }
    let s = state(window);
    s.set_busy(true);
    s.set_status(t("need_busy", &lang).into());
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let mut outcome = Outcome::Done;
        if let Some(command) = command.filter(|_| !packages.is_empty()) {
            outcome = run(&command);
        }
        if outcome == Outcome::Done && needs::needs_download(&list, arch) {
            outcome = run(&needs::fetch_ocr_command(viewshot_core::ocr::find_onnxruntime().is_some() || arch));
        }
        let complete = list.iter().all(|n| !n.missing());
        weak.upgrade_in_event_loop(move |w| finished(&w, outcome, complete, &list)).ok();
    });
}

fn run(command: &[String]) -> Outcome {
    let out = Command::new(&command[0]).args(&command[1..]).stdin(Stdio::null()).output();
    match out {
        Ok(out) if out.status.success() => Outcome::Done,
        Ok(out) => {
            let root = command[0].ends_with("pkexec");
            if root && out.status.code().is_some_and(|c| CANCEL_CODES.contains(&c)) {
                return Outcome::Cancelled;
            }
            let text = String::from_utf8_lossy(&out.stderr);
            let last = text.trim().lines().last().unwrap_or("?").to_string();
            log::line(&format!("Zusatzprogramme: {}", text.trim()));
            Outcome::Failed(last)
        }
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

fn status_text(outcome: &Outcome, complete: bool, lang: &str) -> String {
    match outcome {
        Outcome::Cancelled => t("need_cancelled", lang),
        Outcome::Failed(error) => t_args("need_failed", lang, &[("error", error)]),
        Outcome::Done if complete => t("need_done", lang),
        Outcome::Done => t_args("need_failed", lang, &[("error", &t("need_still", lang))]),
    }
}

fn finished(window: &AppWindow, outcome: Outcome, complete: bool, list: &[Need]) {
    let lang = lang(window);
    let s = state(window);
    s.set_busy(false);
    s.set_status(status_text(&outcome, complete, &lang).into());
    if matches!(outcome, Outcome::Failed(_)) {
        manual(window, list, &lang);
    }
    check(window);
    crate::pages::needs_changed(window);
}

fn manual(window: &AppWindow, list: &[Need], lang: &str) {
    let text = t_args("need_manual_text", lang, &[("commands", &needs::shown_commands(list))]);
    prompt::ask(window, INFO, t("need_manual_title", lang), text, vec![t("ok", lang)], |_, _| {});
}

fn in_terminal(window: &AppWindow, list: Vec<Need>, packages: &[&str], lang: &str) {
    let started = pkginstall::terminal_command(packages, None)
        .is_some_and(|argv| terminal::run(&argv, &t("tr_press_enter", lang)));
    if !started {
        let rest: Vec<Need> = list.iter().copied().filter(|n| needs::packages(&[*n], false).is_empty()).collect();
        manual(window, &list, lang);
        if !rest.is_empty() && !pkginstall::is_arch(None) {
            start(window, rest);
        }
        return;
    }
    state(window).set_busy(true);
    state(window).set_status(t("need_terminal", lang).into());
    let weak = window.as_weak();
    let left = Cell::new(TERMINAL_POLLS);
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, TERMINAL_POLL, move || {
        left.set(left.get().saturating_sub(1));
        let Some(w) = weak.upgrade() else { return };
        let packages_left = list.iter().any(|n| !needs::needs_download(&[*n], pkginstall::is_arch(None)) && n.missing());
        if packages_left && left.get() > 0 {
            return;
        }
        state(&w).set_busy(false);
        let downloads: Vec<Need> = list.iter().copied().filter(|n| n.missing() && *n == Need::Ocr).collect();
        if !packages_left && !downloads.is_empty() {
            start(&w, downloads);
        } else {
            finished(&w, Outcome::Done, !packages_left, &list);
        }
        POLL.with(|p| {
            if let Some(timer) = p.borrow().as_ref() {
                timer.stop();
            }
        });
    });
    POLL.with(|p| *p.borrow_mut() = Some(timer));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render, shot};
    use crate::ui::{Nav, OptionsState, Prompt};

    #[test]
    fn outcomes_and_texts() {
        let cmd = |s: &str| vec!["bash".to_string(), "-c".to_string(), s.to_string()];
        assert_eq!(run(&cmd("exit 0")), Outcome::Done);
        assert_eq!(run(&cmd("echo a >&2; echo kaputt >&2; exit 3")), Outcome::Failed("kaputt".into()));
        assert!(matches!(run(&["/does/not/exist".to_string()]), Outcome::Failed(_)));
        assert_eq!(status_text(&Outcome::Done, true, "de"), t("need_done", "de"));
        assert!(status_text(&Outcome::Done, false, "de").starts_with('✘'));
        for need in LISTED {
            assert!(crate::texts::has(&format!("need_{}", need.key())) && crate::texts::has(&format!("need_{}_why", need.key())));
        }
    }

    #[test]
    fn missing_programs_screenshots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            show(&w, &[Need::Ocr, Need::Ffmpeg, Need::Stream]);
            assert!(missing_now(&w));
            w.global::<OptionsState>().set_tab(0);
            w.global::<Nav>().set_page(4);
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                render(1200, 1500).save(std::path::Path::new(&dir).join(format!("needs_general_{lang}_{mode}.png"))).ok();
            }
            shot(&w, 0, &format!("needs_main_{lang}_{mode}"));
            shot(&w, 2, &format!("needs_converter_{lang}_{mode}"));
            shot(&w, 3, &format!("needs_editor_{lang}_{mode}"));
            w.global::<OptionsState>().set_tab(3);
            w.global::<Nav>().set_page(4);
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                render(1200, 1300).save(std::path::Path::new(&dir).join(format!("needs_translation_{lang}_{mode}.png"))).ok();
            }
            prompt::clear();
            ask(&w, &[Need::Ocr, Need::Ffmpeg], |_| {});
            assert!(w.global::<Prompt>().get_open());
            assert!(w.global::<Prompt>().get_text().contains("ffmpeg"));
            shot(&w, 4, &format!("needs_prompt_{lang}_{mode}"));
            w.global::<Prompt>().set_open(false);
            prompt::clear();
            show(&w, &[]);
            assert!(!missing_now(&w));
            w.hide().ok();
        }
    }
}
