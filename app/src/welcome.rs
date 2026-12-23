use crate::pages::{main_page, options::general};
use crate::prompt::{self, INFO, QUESTION};
use crate::ui::{AppWindow, MainState, Nav, OptionsState, Texts};
use crate::{needs, texts, tour};
use slint::ComponentHandle;
use viewshot_core::{paths, settings, sort_folder};

pub const MAIN_PAGE: i32 = 0;
pub const OPTIONS_PAGE: i32 = 4;
pub const TRANSLATION_TAB: i32 = 3;

fn lang(window: &AppWindow) -> String {
    window.global::<Texts>().get_lang().to_string()
}

fn save(values: &[(&str, serde_json::Value)]) {
    settings::update_file(&settings::ui_file(), values).ok();
}

pub fn maybe_start(window: &AppWindow) {
    let cfg = settings::load_ui();
    if cfg.b("welcome_done") {
        maybe_ask_sort(window, cfg.b("folder_sort_asked"));
        tour::maybe_offer(window);
        return;
    }
    save(&[("folder_sort_asked", true.into())]);
    run(window);
}

pub fn run(window: &AppWindow) {
    let l = lang(window);
    let t = |key: &str| texts::t(key, &l);
    let buttons = vec![t("welcome_next"), "English".into(), "Deutsch".into(), "Français".into()];
    prompt::ask(window, INFO, t("welcome_title"), t("welcome_1"), buttons, |w, i| {
        if i > 0 {
            crate::app::set_first_language(w, ["en", "de", "fr"][i - 1]);
            run(w);
            return;
        }
        if main_page::needs_install() {
            install_step(w);
        } else {
            needs_step(w);
        }
    });
}

fn install_step(window: &AppWindow) {
    let l = lang(window);
    let t = |key: &str| texts::t(key, &l);
    let buttons = vec![t("welcome_install_now"), t("welcome_later")];
    prompt::ask(window, INFO, t("welcome_title"), t("welcome_2"), buttons, |w, i| {
        if i == 0 {
            w.global::<Nav>().set_page(MAIN_PAGE);
            w.global::<MainState>().invoke_install();
        }
        needs_step(w);
    });
}

fn needs_step(window: &AppWindow) {
    if needs::missing_now(window) {
        needs::ask_missing(window, tour_step);
    } else {
        tour_step(window);
    }
}

fn tour_step(window: &AppWindow) {
    tour::mark_asked();
    let l = lang(window);
    let t = |key: &str| texts::t(key, &l);
    let buttons = vec![t("tour_offer_yes"), t("tour_offer_no")];
    prompt::ask(window, QUESTION, t("tour_offer_title"), t("tour_offer_text"), buttons, |w, i| {
        if i == 0 {
            save(&[("welcome_done", true.into())]);
            tour::start_first(w);
        } else {
            translators_step(w);
        }
    });
}

fn translators_step(window: &AppWindow) {
    let l = lang(window);
    let t = |key: &str| texts::t(key, &l);
    prompt::ask(window, INFO, t("welcome_title"), t("welcome_3"), vec![t("ok")], |w, _| {
        save(&[("welcome_done", true.into())]);
        w.global::<Nav>().set_page(OPTIONS_PAGE);
        w.global::<OptionsState>().set_tab(TRANSLATION_TAB);
    });
}

pub fn maybe_ask_sort(window: &AppWindow, asked: bool) {
    if asked {
        return;
    }
    save(&[("folder_sort_asked", true.into())]);
    ask_sort(window);
}

pub fn ask_sort(window: &AppWindow) {
    let n = general::loose_files(&paths::photo_dir());
    if n == 0 {
        return;
    }
    let l = lang(window);
    let t = |key: &str| texts::t(key, &l);
    let question = texts::t_args("sort_question", &l, &[("n", &n.to_string())]);
    prompt::ask(window, QUESTION, t("sort_title"), question, vec![t("sort_now"), t("sort_later")], |w, i| {
        if i == 0 {
            sort_now(w);
        }
    });
}

fn sort_now(window: &AppWindow) {
    let weak = window.as_weak();
    let l = lang(window);
    std::thread::spawn(move || {
        let text = general::sort_text(&sort_folder::sort_now(), &l);
        let title = texts::t("sort_title", &l);
        let ok = texts::t("ok", &l);
        weak.upgrade_in_event_loop(move |w| prompt::ask(&w, INFO, title, text, vec![ok], |_, _| {})).ok();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, shot};
    use crate::ui::Prompt;

    #[test]
    fn welcome_steps_in_python_order() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            prompt::clear();
            let p = w.global::<Prompt>();
            run(&w);
            assert_eq!(p.get_text(), texts::t("welcome_1", lang));
            assert_eq!(p.get_main_button(), texts::t("welcome_next", lang));
            shot(&w, 0, &format!("welcome_1_{lang}_{mode}"));
            p.set_open(false);
            prompt::clear();
            install_step(&w);
            assert_eq!(p.get_text(), texts::t("welcome_2", lang));
            shot(&w, 0, &format!("welcome_2_{lang}_{mode}"));
            p.set_open(false);
            prompt::clear();
            let question = texts::t_args("sort_question", lang, &[("n", "12")]);
            prompt::ask(&w, QUESTION, texts::t("sort_title", lang), question, vec![texts::t("sort_now", lang), texts::t("sort_later", lang)], |_, _| {});
            shot(&w, 0, &format!("welcome_sort_{lang}_{mode}"));
            p.set_open(false);
            prompt::clear();
            translators_step(&w);
            assert_eq!(p.get_text(), texts::t("welcome_3", lang));
            p.set_open(false);
            prompt::clear();
            w.hide().ok();
        }
    }
}
