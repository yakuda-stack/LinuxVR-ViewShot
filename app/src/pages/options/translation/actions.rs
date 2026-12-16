use super::logic::{self, TASKS};
use super::models::Ollama;
use super::net;
use super::setup_llm::{self, Step};
use super::view::{self, is_cli, with};
use crate::texts::{t, t_args};
use crate::ui::{AppWindow, OptionsTranslationState, Texts};
use serde_json::Value;
use slint::ComponentHandle;
use std::time::Duration;
use viewshot_core::settings::{self, Cfg};
use viewshot_core::tr::{llm, services, vision, ROUTE_AUTO, ROUTE_MANUAL};
use viewshot_core::{terminal, tr};

fn state(w: &AppWindow) -> OptionsTranslationState<'_> {
    w.global::<OptionsTranslationState>()
}

fn lang() -> String {
    with(|c| c.lang.clone())
}

fn cfg() -> Cfg {
    with(|c| c.cfg.clone())
}

fn save(changes: &[(&str, Value)]) {
    with(|c| {
        for (k, v) in changes {
            c.cfg.set(k, v.clone());
        }
    });
    settings::update_file(&settings::ui_file(), changes).ok();
}

pub fn save_value(_w: &AppWindow, key: &str, value: Value) {
    save(&[(key, value)]);
}

pub fn refresh(w: &AppWindow) {
    let lang = w.global::<Texts>().get_lang().to_string();
    with(|c| {
        c.cfg = settings::load_ui();
        c.lang = lang;
        let main = c.cfg.s("tr_method");
        if main != c.last_main || c.shown.is_empty() {
            c.shown = main.clone();
        }
        c.last_main = main;
    });
    state(w).set_test_result("".into());
    view::push(w);
    block_shown(w);
    fetch_ollama(w);
}

fn fetch_ollama(w: &AppWindow) {
    let weak = w.as_weak();
    let cfg = cfg();
    std::thread::spawn(move || {
        let found = Ollama::fetch(&cfg);
        weak.upgrade_in_event_loop(move |w| {
            with(|c| c.ollama = found);
            view::push(&w);
        })
        .ok();
    });
}

fn block_shown(w: &AppWindow) {
    let shown = with(|c| c.shown.clone());
    if shown == services::LIBRE {
        libre_check(w);
    } else if shown == llm::VISION {
        vision_check(w);
    } else if is_cli(&shown) {
        llm_status(w, &shown, String::new());
    }
}

fn show(w: &AppWindow, method: &str) {
    with(|c| c.shown = method.to_string());
    state(w).set_test_result("".into());
    view::push(w);
    block_shown(w);
}

pub fn favorite_toggled(w: &AppWindow, index: i32, on: bool) {
    let Some(method) = logic::all_methods().get(index as usize).cloned() else { return };
    let (before, after, favs) = with(|c| {
        let before = c.cfg.s("tr_method");
        logic::toggle_favorite(&mut c.cfg, &method, on);
        (before, c.cfg.s("tr_method"), c.cfg.0.get("tr_favorites").cloned().unwrap_or_default())
    });
    save(&[("tr_favorites", favs), ("tr_method", after.clone().into())]);
    if before != after {
        with(|c| c.last_main = after.clone());
        show(w, &after);
    } else {
        view::push(w);
    }
}

pub fn route_chosen(w: &AppWindow, index: i32) {
    let route = if index == 0 { ROUTE_AUTO } else { ROUTE_MANUAL };
    let mode = with(|c| {
        logic::set_route(&mut c.cfg, route);
        c.cfg.s("tr_llm_mode")
    });
    save(&[("tr_route", route.into()), ("tr_llm_mode", mode.into())]);
    view::push(w);
}

pub fn classify_chosen(w: &AppWindow, index: i32) {
    save(&[("tr_classify", if index == 1 { tr::CLASSIFY_AI } else { tr::CLASSIFY_RULES }.into())]);
    view::push(w);
}

pub fn main_chosen(w: &AppWindow, index: i32) {
    let method = with(|c| c.main.get(index as usize).and_then(|e| e.method()).map(String::from));
    let Some(method) = method else { return view::push(w) };
    let mode = with(|c| {
        logic::set_main(&mut c.cfg, &method);
        c.last_main = method.clone();
        c.cfg.s("tr_llm_mode")
    });
    save(&[("tr_method", method.clone().into()), ("tr_llm_mode", mode.into())]);
    show(w, &method);
}

pub fn task_chosen(w: &AppWindow, task: i32, index: i32) {
    let i = task as usize;
    let method = with(|c| c.tasks.get(i).and_then(|t| t.get(index as usize)).and_then(|e| e.method()).map(String::from));
    if let (Some(method), Some((_, key, model_key))) = (method, TASKS.get(i)) {
        save(&[(key, method.into()), (model_key, "".into())]);
    }
    view::push(w);
}

fn model_key_for(slot: &str, method: &str) -> Option<&'static str> {
    match slot.strip_prefix("task").and_then(|n| n.parse::<usize>().ok()) {
        Some(i) => TASKS.get(i).map(|t| t.2),
        None => llm::model_key(method),
    }
}

fn set_model(w: &AppWindow, slot: &str, model: &str) {
    let method = with(|c| c.models.get(slot).map(|(m, _)| m.clone()));
    if let Some(key) = method.as_deref().and_then(|m| model_key_for(slot, m)) {
        if !model.is_empty() {
            if let Some(service_key) = logic::resolved_task_key(&cfg(), slot) {
                save(&[(service_key, method.clone().unwrap_or_default().into())]);
            }
            save(&[(key, model.into())]);
        }
    }
    view::push(w);
}

pub fn model_chosen(w: &AppWindow, slot: &str, index: i32) {
    let model = with(|c| c.models.get(slot).and_then(|(_, v)| v.get(index as usize).cloned())).unwrap_or_default();
    set_model(w, slot, &model);
}

pub fn model_typed(w: &AppWindow, slot: &str, text: &str) {
    set_model(w, slot, text.trim());
}

pub fn language_chosen(w: &AppWindow, key: &str, with_auto: bool, index: i32) {
    if let Some(code) = logic::language_codes(with_auto).get(index as usize) {
        save(&[(key, code.clone().into())]);
    }
    view::push(w);
}

pub fn settings_group_chosen(w: &AppWindow, ai: bool) {
    let method = with(|c| (llm::is_llm(&c.shown) != ai).then(|| logic::group_start(&c.cfg, ai)));
    if let Some(m) = method {
        show(w, &m);
    }
}

pub fn settings_chosen(w: &AppWindow, index: i32) {
    let method = with(|c| c.settings.get(index as usize).and_then(|e| e.method()).map(String::from));
    match method {
        Some(m) => show(w, &m),
        None => view::push(w),
    }
}

// pub fn text_edited(_w: &AppWindow, key: &str, text: &str) {
pub fn text_edited(w: &AppWindow, key: &str, text: &str) {
    let value = if key == "tr_custom_snippet" { text.to_string() } else { text.trim().to_string() };
    save(&[(key, value.into())]);
    if key == "tr_custom_snippet" {
        state(w).set_custom_python_missing(logic::python_missing(text));
    }
}

pub fn online_server_chosen(w: &AppWindow, index: i32) {
    if let Some(url) = logic::LIBRE_ONLINE_PRESETS.get(index as usize) {
        save(&[("tr_libre_online_url", (*url).into())]);
        state(w).set_libre_online_url((*url).into());
    }
}

pub fn reset_snippet(w: &AppWindow) {
    save(&[("tr_custom_snippet", logic::LIBRE_EXAMPLE.into())]);
    state(w).set_custom_snippet(logic::LIBRE_EXAMPLE.into());
    state(w).set_custom_python_missing(false);
}

pub fn libre_check(w: &AppWindow) {
    let s = state(w);
    s.set_libre_status_kind(3);
    s.set_libre_status(t("libre_checking", &lang()).into());
    s.set_libre_use_visible(false);
    let url = cfg().s("tr_libre_url");
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let found = net::find_libre(&url).unwrap_or_default();
        weak.upgrade_in_event_loop(move |w| libre_found(&w, found)).ok();
    });
}

fn libre_found(w: &AppWindow, url: String) {
    let lang = lang();
    with(|c| c.found_libre = url.clone());
    if !url.is_empty() && !cfg().b("tr_libre_seen") {
        save(&[("tr_libre_seen", true.into())]);
    }
    let configured = cfg().s("tr_libre_url");
    let configured = if configured.is_empty() { services::DEFAULT_LIBRE_URL.to_string() } else { configured };
    let s = state(w);
    if url.is_empty() {
        s.set_libre_status(t("libre_not_running", &lang).into());
        s.set_libre_status_kind(2);
    } else if url.trim_end_matches('/') == configured.trim_end_matches('/') {
        s.set_libre_status(t_args("libre_running", &lang, &[("url", &url)]).into());
        s.set_libre_status_kind(1);
    } else {
        s.set_libre_status(t_args("libre_running_other", &lang, &[("url", &url)]).into());
        s.set_libre_status_kind(1);
        s.set_libre_use_visible(true);
    }
}

pub fn libre_use(w: &AppWindow) {
    let url = with(|c| c.found_libre.clone());
    save(&[("tr_libre_url", url.clone().into())]);
    state(w).set_libre_url(url.into());
    libre_check(w);
}

fn llm_status(w: &AppWindow, method: &str, error: String) {
    let weak = w.as_weak();
    let (method, lang) = (method.to_string(), lang());
    std::thread::spawn(move || {
        let status = setup_llm::status(&method, &lang);
        weak.upgrade_in_event_loop(move |w| {
            if with(|c| c.shown != method) {
                return;
            }
            let s = state(&w);
            let text = if error.is_empty() { status.text } else { format!("{error}\n{}", status.text) };
            s.set_llm_status(text.into());
            s.set_llm_status_ok(status.ok);
            s.set_llm_install_visible(status.install);
            s.set_llm_reinstall(status.reinstall);
            s.set_llm_login_visible(status.login);
            s.set_llm_login_unknown(status.login_unknown);
            s.set_llm_install_busy(with(|c| c.installing));
        })
        .ok();
    });
}

pub fn llm_install(w: &AppWindow) {
    if with(|c| std::mem::replace(&mut c.installing, true)) {
        return;
    }
    let method = with(|c| c.shown.clone());
    let lang = lang();
    state(w).set_llm_install_busy(true);
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let mut error = String::new();
        for step in setup_llm::install_steps(&method) {
            let Some(argv) = setup_llm::resolve(&step, &method) else {
                error = t("tr_llm_install_failed", &lang);
                break;
            };
            let info = if step == Step::Npm || argv[0] == "pkexec" || argv[0].ends_with("/pkexec") {
                t("pkg_password", &lang)
            } else {
                t_args("tr_llm_installing", &lang, &[("cmd", &setup_llm::shown_command(&argv))])
            };
            weak.upgrade_in_event_loop(move |w| state(&w).set_llm_status(info.into())).ok();
            if let Err(last) = setup_llm::run_step(&argv) {
                error = t("tr_llm_install_failed", &lang);
                if !last.is_empty() {
                    error = format!("{error}: {last}");
                }
                break;
            }
        }
        weak.upgrade_in_event_loop(move |w| {
            with(|c| c.installing = false);
            state(&w).set_llm_install_busy(false);
            llm_status(&w, &method, error);
        })
        .ok();
    });
}

pub fn llm_login(w: &AppWindow) {
    let method = with(|c| c.shown.clone());
    let lang = lang();
    let s = state(w);
    let started = setup_llm::login_argv(&method).is_some_and(|argv| terminal::run(&argv, &t("tr_press_enter", &lang)));
    if !started {
        s.set_llm_status(t_args("tr_no_terminal", &lang, &[("cmd", setup_llm::login_command(&method))]).into());
        return;
    }
    s.set_llm_status(t("tr_llm_login_running", &lang).into());
    with(|c| c.login_polls = 0);
    let weak = w.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(2), move || {
        let polls = with(|c| {
            c.login_polls += 1;
            c.login_polls
        });
        let done = setup_llm::logged_in(&method) != Some(false);
        if done || polls > 150 {
            LOGIN_TIMER.with(|t| t.borrow().as_ref().map(slint::Timer::stop));
            if let Some(w) = weak.upgrade() {
                llm_status(&w, &method, String::new());
            }
        }
    });
    LOGIN_TIMER.with(|t| *t.borrow_mut() = Some(timer));
}

thread_local! {
    static LOGIN_TIMER: std::cell::RefCell<Option<slint::Timer>> = const { std::cell::RefCell::new(None) };
}

pub fn retry_changed(_w: &AppWindow, which: usize, value: Value) {
    let method = with(|c| c.shown.clone());
    if let Some((on, secs)) = logic::retry_keys(&method) {
        save(&[(if which == 0 { on.as_str() } else { secs.as_str() }, value)]);
    }
}

pub fn vision_check(w: &AppWindow) {
    let c = cfg();
    let lang = lang();
    let weak = w.as_weak();
    state(w).set_vision_install_visible(!llm::installed(llm::VISION));
    std::thread::spawn(move || {
        let url = vision::url_of(&c);
        let result = if net::ollama_running(&url) { Some(Ollama::fetch(&c)) } else { None };
        weak.upgrade_in_event_loop(move |w| {
            let s = state(&w);
            match result {
                None => {
                    s.set_vision_status(t_args("tr_vision_off", &lang, &[("url", &url)]).into());
                    s.set_vision_status_kind(2);
                }
                Some(found) => {
                    let models = found.vision.clone();
                    let text = if models.is_empty() {
                        t("tr_vision_no_model", &lang)
                    } else {
                        let first: Vec<&str> = models.iter().take(4).map(String::as_str).collect();
                        t_args("tr_vision_ok", &lang, &[("n", &models.len().to_string()), ("models", &first.join(", "))])
                    };
                    s.set_vision_status(text.into());
                    s.set_vision_status_kind(if models.is_empty() { 2 } else { 1 });
                    with(|c| c.ollama = found);
                    view::push(&w);
                }
            }
        })
        .ok();
    });
}

pub fn vision_install(w: &AppWindow) {
    let lang = lang();
    let script = setup_llm::ollama_install_script(None, setup_llm::gpu_vendor(std::path::Path::new("/sys/class/drm")));
    let argv = vec!["bash".to_string(), "-c".to_string(), script.clone()];
    let ok = terminal::run(&argv, &t("tr_press_enter", &lang));
    let s = state(w);
    s.set_vision_status_kind(if ok { 3 } else { 2 });
    s.set_vision_status(if ok { t("tr_vision_installing", &lang) } else { t_args("tr_vision_install_manual", &lang, &[("cmd", &script)]) }.into());
}

pub fn vision_pull(w: &AppWindow) {
    let lang = lang();
    let model = llm::model_of(llm::VISION, &cfg());
    let started = llm::find_binary("ollama").is_some_and(|exe| {
        let argv = vec![exe.to_string_lossy().to_string(), "pull".into(), model.clone()];
        terminal::run(&argv, &t("tr_press_enter", &lang))
    });
    if !started {
        let s = state(w);
        s.set_vision_status_kind(2);
        s.set_vision_status(t_args("tr_vision_pull_manual", &lang, &[("model", &model)]).into());
    }
}

pub fn keep_chosen(_w: &AppWindow, index: i32) {
    if let Some(value) = logic::KEEP_ALIVE.get(index as usize) {
        save(&[("tr_vision_keep_alive", (*value).into())]);
    }
}

pub fn test(w: &AppWindow) {
    let lang = lang();
    let s = state(w);
    s.set_testing(true);
    s.set_test_kind(0);
    s.set_test_result(t("tr_testing", &lang).into());
    let (method, c) = with(|c| (c.shown.clone(), c.cfg.clone()));
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let text = match logic::translate_only(&method, &t("tr_test_text", &lang), &c) {
            Ok(out) => format!("✔ {out}"),
            Err(e) if e.is_empty() => format!("✘ {}", t("tr_no_answer", &lang)),
            Err(e) => format!("✘ {e}"),
        };
        weak.upgrade_in_event_loop(move |w| {
            let s = state(&w);
            s.set_testing(false);
            s.set_test_kind(if text.starts_with('✔') { 1 } else { 2 });
            s.set_test_result(text.into());
        })
        .ok();
    });
}
