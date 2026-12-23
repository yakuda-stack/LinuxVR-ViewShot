use crate::ui::{AppWindow, Nav, OptionsState, Texts, Tour};
use crate::{app, texts, tutorial};
use slint::ComponentHandle;
use std::cell::Cell;
use viewshot_core::settings;

const VIDEO: &str = "video";

pub struct Step {
    pub id: &'static str,
    pub page: Option<i32>,
    pub tab: Option<i32>,
    pub target: &'static str,
}

pub const STEPS: [Step; 14] = [
    Step { id: "intro", page: None, tab: None, target: "" },
    Step { id: "status", page: Some(0), tab: None, target: "status" },
    Step { id: "howto", page: Some(0), tab: None, target: "howto" },
    Step { id: "photo", page: Some(0), tab: None, target: "photo" },
    Step { id: "gallery", page: Some(1), tab: None, target: "" },
    Step { id: "converter", page: Some(2), tab: None, target: "converter" },
    Step { id: "editor", page: Some(3), tab: None, target: "editor" },
    Step { id: "meme", page: Some(3), tab: None, target: "meme" },
    Step { id: "general", page: Some(4), tab: Some(0), target: "general" },
    Step { id: "shot", page: Some(4), tab: Some(1), target: "shot" },
    Step { id: "vr", page: Some(4), tab: Some(2), target: "vr" },
    Step { id: "vr_panel", page: None, tab: None, target: "" },
    Step { id: "translation", page: Some(4), tab: Some(3), target: "translation" },
    Step { id: VIDEO, page: None, tab: None, target: "" },
];

thread_local! {
    static INDEX: Cell<usize> = const { Cell::new(0) };
    static FIRST_START: Cell<bool> = const { Cell::new(false) };
}

pub fn plain(text: &str) -> String {
    text.replace("<b>", "").replace("</b>", "").replace("<br>", "\n")
}

fn lang(window: &AppWindow) -> String {
    window.global::<Texts>().get_lang().to_string()
}

// fn mark_asked() {
pub fn mark_asked() {
    settings::update_file(&settings::ui_file(), &[("tour_asked", true.into())]).ok();
}

pub fn show(window: &AppWindow) {
    let index = INDEX.with(Cell::get).min(STEPS.len() - 1);
    let step = &STEPS[index];
    let lang = lang(window);
    let t = |key: &str| texts::t(key, &lang);
    if let Some(page) = step.page {
        window.global::<Nav>().set_page(page);
    }
    if let Some(tab) = step.tab {
        window.global::<OptionsState>().set_tab(tab);
    }
    let tour = window.global::<Tour>();
    let total = STEPS.len().to_string();
    let n = (index + 1).to_string();
    tour.set_step(texts::t_args("tour_step_of", &lang, &[("n", &n), ("total", &total)]).into());
    tour.set_title(plain(&t(&format!("tour_{}_title", step.id))).into());
    tour.set_text(plain(&t(&format!("tour_{}_text", step.id))).into());
    tour.set_target(step.target.into());
    tour.set_first(index == 0);
    tour.set_last(index == STEPS.len() - 1);
    tour.set_languages(index == 0);
    tour.set_video(step.id == VIDEO);
    let next = if index == STEPS.len() - 1 { t("tour_finish") } else { format!("{}  →", t("tour_next")) };
    tour.set_next_text(next.into());
    tour.set_back_text(t("tour_back").into());
    tour.set_skip_text(t("tour_skip").into());
    tour.set_active(true);
    if step.id == VIDEO {
        tutorial::start(window);
    } else {
        tutorial::stop(window);
    }
}

pub fn start(window: &AppWindow) {
    mark_asked();
    FIRST_START.with(|f| f.set(false));
    INDEX.with(|i| i.set(0));
    window.global::<Tour>().set_offer(false);
    show(window);
}

pub fn start_first(window: &AppWindow) {
    start(window);
    FIRST_START.with(|f| f.set(true));
}

pub fn stop(window: &AppWindow) {
    tutorial::stop(window);
    let tour = window.global::<Tour>();
    tour.set_active(false);
    tour.set_target("".into());
}

fn step_by(window: &AppWindow, delta: isize) {
    let index = INDEX.with(Cell::get) as isize + delta;
    if index >= STEPS.len() as isize {
        stop(window);
        return;
    }
    INDEX.with(|i| i.set(index.max(0) as usize));
    show(window);
}

pub fn offer(window: &AppWindow) {
    let lang = lang(window);
    let t = |key: &str| texts::t(key, &lang);
    let tour = window.global::<Tour>();
    tour.set_offer_title(t("tour_offer_title").into());
    tour.set_offer_text(t("tour_offer_text").into());
    tour.set_offer_yes(t("tour_offer_yes").into());
    tour.set_offer_no(t("tour_offer_no").into());
    tour.set_offer(true);
}

pub fn maybe_offer(window: &AppWindow) {
    if !settings::load_ui().b("tour_asked") {
        offer(window);
    }
}

pub fn setup(window: &AppWindow) {
    let tour = window.global::<Tour>();
    let weak = window.as_weak();
    let with = move |f: fn(&AppWindow)| {
        let weak = weak.clone();
        move || {
            if let Some(w) = weak.upgrade() {
                f(&w);
            }
        }
    };
    tour.on_next(with(|w| step_by(w, 1)));
    tour.on_back(with(|w| step_by(w, -1)));
    tour.on_stop(with(stop));
    tour.on_accept_offer(with(start));
    tour.on_decline_offer(with(|w| {
        mark_asked();
        w.global::<Tour>().set_offer(false);
    }));
    let weak = window.as_weak();
    tour.on_pick_language(move |code| {
        if let Some(w) = weak.upgrade() {
            if FIRST_START.with(Cell::get) {
                app::set_first_language(&w, &code);
            } else {
                app::set_language(&w, &code);
            }
            show(&w);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_have_texts_and_pages() {
        for step in &STEPS {
            for part in ["title", "text"] {
                let key = format!("tour_{}_{part}", step.id);
                for lang in ["de", "en", "fr"] {
                    assert_ne!(texts::t(&key, lang), key);
                }
            }
            assert!(step.tab.is_none() || step.page == Some(4));
        }
        assert_eq!(plain("a <b>b</b><br>c"), "a b\nc");
    }

    #[test]
    fn tour_walks_all_steps() {
        let window = crate::shots::app_window("de", "dark");
        INDEX.with(|i| i.set(0));
        show(&window);
        let tour = window.global::<Tour>();
        assert!(tour.get_active() && tour.get_first() && tour.get_languages());
        crate::shots::shot(&window, 0, "tour_intro");
        for _ in 1..STEPS.len() {
            step_by(&window, 1);
        }
        assert!(tour.get_last());
        assert_eq!(window.global::<OptionsState>().get_tab(), 3);
        let v = window.global::<crate::ui::TutorialVideo>();
        assert!(tour.get_video());
        v.set_frame(tutorial::tests::picture("de", 24.9));
        v.set_progress(0.3);
        v.set_time("0:25 / 1:24".into());
        v.set_playing(true);
        crate::shots::shot(&window, 4, "tour_last");
        v.set_playing(false);
        crate::shots::shot(&window, 4, "tour_last_paused");
        window.global::<Nav>().set_page(4);
        crate::shots::render(760, 520).save(std::env::temp_dir().join("tour_small.png")).ok();
        INDEX.with(|i| i.set(1));
        show(&window);
        crate::shots::shot(&window, 0, "tour_status");
        step_by(&window, 100);
        assert!(!tour.get_active());
        window.hide().ok();
    }
}
