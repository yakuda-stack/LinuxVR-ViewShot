mod actions;
mod logic;
mod models;
mod net;
mod setup_llm;
mod view;

use crate::ui::{AppWindow, OptionsTranslationState};
use slint::{ComponentHandle, SharedString, Weak};

fn on(weak: &Weak<AppWindow>, f: impl Fn(&AppWindow) + 'static) -> impl Fn() + 'static {
    let weak = weak.clone();
    move || {
        if let Some(w) = weak.upgrade() {
            f(&w);
        }
    }
}

fn on1<A>(weak: &Weak<AppWindow>, f: impl Fn(&AppWindow, A) + 'static) -> impl Fn(A) + 'static {
    let weak = weak.clone();
    move |a| {
        if let Some(w) = weak.upgrade() {
            f(&w, a);
        }
    }
}

fn on2<A, B>(weak: &Weak<AppWindow>, f: impl Fn(&AppWindow, A, B) + 'static) -> impl Fn(A, B) + 'static {
    let weak = weak.clone();
    move |a, b| {
        if let Some(w) = weak.upgrade() {
            f(&w, a, b);
        }
    }
}

pub fn setup(window: &AppWindow) {
    let s = window.global::<OptionsTranslationState>();
    let weak = window.as_weak();
    s.on_refresh(on(&weak, actions::refresh));
    s.on_favorite_toggled(on2(&weak, actions::favorite_toggled));
    s.on_route_chosen(on1(&weak, actions::route_chosen));
    s.on_classify_chosen(on1(&weak, actions::classify_chosen));
    s.on_main_chosen(on1(&weak, actions::main_chosen));
    s.on_task_chosen(on2(&weak, actions::task_chosen));
    s.on_model_chosen(on2(&weak, |w, slot: SharedString, i| actions::model_chosen(w, &slot, i)));
    s.on_model_typed(on2(&weak, |w, slot: SharedString, text: SharedString| actions::model_typed(w, &slot, &text)));
    s.on_source_chosen(on1(&weak, |w, i: i32| actions::language_chosen(w, "tr_source", true, i)));
    s.on_target_chosen(on1(&weak, |w, i: i32| actions::language_chosen(w, "tr_target", false, i)));
    s.on_auto_toggled(on1(&weak, |w, on: bool| actions::save_value(w, "tr_auto", on.into())));
    s.on_settings_group_chosen(on1(&weak, actions::settings_group_chosen));
    s.on_settings_chosen(on1(&weak, actions::settings_chosen));
    s.on_text_edited(on2(&weak, |w, key: SharedString, text: SharedString| actions::text_edited(w, &key, &text)));
    s.on_libre_check(on(&weak, actions::libre_check));
    s.on_libre_use(on(&weak, actions::libre_use));
    s.on_online_server_chosen(on1(&weak, actions::online_server_chosen));
    s.on_reset_snippet(on(&weak, actions::reset_snippet));
    s.on_custom_cmd_done(on(&weak, view::push));
    s.on_llm_install(on(&weak, actions::llm_install));
    s.on_llm_login(on(&weak, actions::llm_login));
    s.on_retry_toggled(on1(&weak, |w, on: bool| actions::retry_changed(w, 0, on.into())));
    s.on_retry_secs_edited(on1(&weak, |w, secs: i32| actions::retry_changed(w, 1, secs.into())));
    s.on_vision_check(on(&weak, actions::vision_check));
    s.on_vision_install(on(&weak, actions::vision_install));
    s.on_vision_pull(on(&weak, actions::vision_pull));
    s.on_keep_chosen(on1(&weak, actions::keep_chosen));
    s.on_test(on(&weak, actions::test));
}

pub fn needs_changed(window: &AppWindow) {
    view::push(window);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render, shot};
    use crate::ui::{Nav, OptionsState};
    use viewshot_core::tr::llm;

    #[test]
    fn translation_tab_screenshots() {
        for (lang, mode, block) in [("de", "dark", "llm_claude"), ("en", "light", "llm_vision")] {
            let w = app_window(lang, mode);
            w.global::<OptionsState>().set_tab(3);
            shot(&w, 4, &format!("options_translation_{lang}_{mode}"));
            render(1200, 780);
            let s = w.global::<OptionsTranslationState>();
            assert!(slint::Model::row_count(&s.get_main_methods()) > 3);
            view::with(|c| {
                c.cfg.set("tr_method", block);
                c.cfg.set("tr_explain_method", llm::CLAUDE);
                c.cfg.set("tr_favorites", serde_json::json!(["lingva", "llm_claude", "llm_vision"]));
                c.shown = block.to_string();
            });
            view::push(&w);
            s.set_llm_status("✔ claude ist installiert\n✔ angemeldet – fertig eingerichtet".into());
            s.set_llm_status_ok(true);
            s.set_vision_status("✔ Ollama · 2: qwen2.5vl:7b, gemma3:4b".into());
            s.set_vision_status_kind(1);
            s.set_vision_install_visible(true);
            s.set_test_result("✔ Hallo, das ist ein Test.".into());
            s.set_test_kind(1);
            w.global::<Nav>().set_page(4);
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                render(1200, 2600).save(std::path::Path::new(&dir).join(format!("options_translation_full_{lang}_{mode}.png"))).ok();
            }
            w.hide().ok();
        }
    }

    #[test]
    fn settings_group_buttons_screenshots() {
        let w = app_window("de", "dark");
        w.global::<OptionsState>().set_tab(3);
        shot(&w, 4, "options_translation_groups_start");
        let s = w.global::<OptionsTranslationState>();
        view::with(|c| {
            c.lang = "de".to_string();
            for (key, value) in viewshot_core::settings::NEW_INSTALL {
                c.cfg.set(key, value);
            }
            c.cfg.set("tr_translate_method", "");
            c.cfg.set("tr_explain_method", "");
            c.cfg.set("tr_answer_method", "");
            c.cfg.set("tr_favorites", serde_json::json!([]));
            c.shown = "libre_online".to_string();
        });
        view::push(&w);
        assert!(!s.get_settings_ai());
        for key in ["main", "classify", "translate", "explain", "answer"] {
            assert!(crate::texts::has(&format!("tr_info_{key}")));
        }
        assert_eq!((s.get_route_index(), s.get_online_server_index()), (1, 2));
        if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
            render(1200, 1700).save(std::path::Path::new(&dir).join("options_translation_new_install_de_dark.png")).ok();
        }
        s.invoke_settings_group_chosen(true);
        assert!(s.get_settings_ai());
        assert_eq!(s.get_block(), "llm_claude");
        assert_eq!(slint::Model::row_count(&s.get_settings_methods()), 6);
        if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
            render(1200, 1700).save(std::path::Path::new(&dir).join("options_translation_group_ai_de_dark.png")).ok();
        }
        s.invoke_settings_group_chosen(false);
        assert_eq!(s.get_block(), "libre_online");
        w.hide().ok();
    }

    #[test]
    fn rules_hide_main_and_none_screenshots() {
        let w = app_window("de", "dark");
        w.global::<OptionsState>().set_tab(3);
        shot(&w, 4, "options_translation_rules_start");
        let s = w.global::<OptionsTranslationState>();
        let setup = |classify: &str| {
            view::with(|c| {
                c.lang = "de".to_string();
                c.cfg.set("tr_method", llm::CLAUDE);
                c.cfg.set("tr_route", "auto");
                c.cfg.set("tr_classify", classify);
                c.cfg.set("tr_translate_method", viewshot_core::tr::TASK_NONE);
                c.cfg.set("tr_explain_method", viewshot_core::tr::TASK_NONE);
                c.cfg.set("tr_answer_method", "");
                c.cfg.set("tr_favorites", serde_json::json!([]));
                c.cfg.set("tr_libre_online_url", "https://translate.adminforge.de");
                c.shown = "libre_online".to_string();
            });
            view::push(&w);
        };
        setup("rules");
        assert!(!s.get_main_visible());
        let tasks = s.get_tasks();
        let explain = slint::Model::row_data(&tasks, 1).unwrap();
        assert_eq!(slint::Model::row_data(&explain.services, explain.service_index as usize).unwrap(), "✖ Keine");
        let answer = slint::Model::row_data(&tasks, 2).unwrap();
        assert!(slint::Model::row_data(&answer.services, answer.service_index as usize).unwrap().contains("Claude"));
        assert_eq!(s.get_online_server_index(), 2);
        w.global::<Nav>().set_page(4);
        if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
            render(1200, 2200).save(std::path::Path::new(&dir).join("options_translation_rules_none_de_dark.png")).ok();
        }
        setup("ai");
        assert!(s.get_main_visible());
        if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
            render(1200, 1400).save(std::path::Path::new(&dir).join("options_translation_ai_none_de_dark.png")).ok();
        }
        w.hide().ok();
    }
}
