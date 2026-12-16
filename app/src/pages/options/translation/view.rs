use super::logic::{self, Entry, TASKS};
use super::models::{self, Ollama};
use crate::texts::{t, t_args};
use crate::ui::{AppWindow, OptionsTranslationState, TrFavorite, TrTask};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use viewshot_core::settings::{Cfg, UI_DEFAULTS};
use viewshot_core::tr::{self, llm, services, vision};

#[derive(Default)]
pub struct Ctl {
    pub cfg: Cfg,
    pub lang: String,
    pub ollama: Ollama,
    pub main: Vec<Entry>,
    pub settings: Vec<Entry>,
    pub tasks: Vec<Vec<Entry>>,
    pub models: HashMap<String, (String, Vec<String>)>,
    pub shown: String,
    pub last_main: String,
    pub found_libre: String,
    pub login_polls: u32,
    pub installing: bool,
}

thread_local! {
    static CTL: RefCell<Ctl> = RefCell::new(Ctl { cfg: Cfg::with_defaults(UI_DEFAULTS, None), ..Ctl::default() });
}

pub fn with<R>(f: impl FnOnce(&mut Ctl) -> R) -> R {
    CTL.with(|c| f(&mut c.borrow_mut()))
}

pub fn strings(items: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

pub fn method_label(m: &str, lang: &str) -> String {
    t(&format!("tr_m_{m}"), lang)
}

fn entry_labels(entries: &[Entry], lang: &str, empty: &str) -> Vec<String> {
    entries
        .iter()
        .map(|e| match e {
            Entry::Header(key) => format!("──  {}  ──", t(key, lang)),
            Entry::Method(m) if m.is_empty() => empty.to_string(),
            Entry::Method(m) if m == tr::TASK_NONE => t("tr_task_none", lang),
            Entry::Method(m) => method_label(m, lang),
        })
        .collect()
}

pub fn privacy_text(method: &str, lang: &str) -> String {
    t_args(&format!("privacy_{}", logic::privacy(method)), lang, &[("service", &method_label(method, lang))])
}

pub fn is_cli(method: &str) -> bool {
    [llm::CLAUDE, llm::GEMINI, llm::CHATGPT, llm::GROK].contains(&method)
}

fn picker(c: &mut Ctl, slot: &str, method: &str, current: &str) -> (ModelRc<SharedString>, i32) {
    let (values, index) = c.ollama.values(method, current);
    let labels = models::labels(&values, &c.lang);
    c.models.insert(slot.to_string(), (method.to_string(), values));
    (strings(labels), index as i32)
}

fn push_favorites(s: &OptionsTranslationState, c: &Ctl) {
    let favs = logic::favorites(&c.cfg);
    let all: Vec<TrFavorite> = logic::all_methods()
        .iter()
        .enumerate()
        .map(|(i, m)| TrFavorite { label: method_label(m, &c.lang).into(), checked: favs.contains(m), index: i as i32 })
        .collect();
    let half = all.len().div_ceil(2);
    s.set_favorites_left(ModelRc::new(VecModel::from(all[..half].to_vec())));
    s.set_favorites_right(ModelRc::new(VecModel::from(all[half..].to_vec())));
}

fn push_service(s: &OptionsTranslationState, c: &mut Ctl) {
    let main = c.cfg.s("tr_method");
    let main_ai = llm::is_llm(&main);
    let mode = tr::route_mode(&c.cfg);
    s.set_route_index(if mode == tr::ROUTE_AUTO { 0 } else { 1 });
    s.set_route_enabled(main_ai);
    s.set_route_hint(if main_ai { format!("tr_route_hint_{mode}") } else { "tr_route_hint_noai".into() }.into());
    s.set_show_classify(mode == tr::ROUTE_AUTO);
    s.set_classify_index(if tr::classify_mode(&c.cfg) == tr::CLASSIFY_AI { 1 } else { 0 });
    let hidden = tr::main_hidden(&c.cfg);
    s.set_main_visible(!hidden);
    c.main = logic::main_entries(&c.cfg);
    s.set_main_methods(strings(entry_labels(&c.main, &c.lang, "")));
    s.set_main_index(logic::index_of(&c.main, &main) as i32);
    let has = logic::has_model(&c.cfg, &main);
    s.set_main_has_model(has);
    if has {
        let current = llm::model_of(&main, &c.cfg);
        let (labels, index) = picker(c, "main", &main, &current);
        s.set_main_models(labels);
        s.set_main_model_index(index);
    }
    let tasks: Vec<TrTask> = TASKS.iter().enumerate().map(|(i, task)| task_row(c, i, task, main_ai)).collect();
    s.set_tasks(ModelRc::new(VecModel::from(tasks)));
    s.set_sources(strings(logic::language_labels(true, &c.lang)));
    s.set_source_index(logic::language_index(&c.cfg.s("tr_source"), true) as i32);
    s.set_targets(strings(logic::language_labels(false, &c.lang)));
    s.set_target_index(logic::language_index(&c.cfg.s("tr_target"), false) as i32);
    // s.set_privacy(privacy_text(&main, &c.lang).into());
    let privacy_method = if hidden || tr::translate_without_ai(&c.cfg) { tr::task_method(&c.cfg, llm::MODE_TRANSLATE) } else { main.clone() };
    s.set_privacy(privacy_text(&privacy_method, &c.lang).into());
    s.set_auto_translate(c.cfg.b("tr_auto"));
    s.set_ocr_ok(viewshot_core::ocr::find_onnxruntime().is_some() && viewshot_core::ocr::find_models().is_some());
}

fn task_row(c: &mut Ctl, i: usize, (mode, key, _): &(&str, &str, &str), main_ai: bool) -> TrTask {
    // let current = c.cfg.s(key);
    let current = tr::shown_task_choice(&c.cfg, key);
    let entries = logic::task_entries(&c.cfg, mode, &current);
    let same = if main_ai || *mode == llm::MODE_TRANSLATE { t("tr_tasks_same", &c.lang) } else { t("tr_tasks_off", &c.lang) };
    let labels = entry_labels(&entries, &c.lang, &same);
    let index = entries.iter().position(|e| e.method() == Some(current.as_str())).unwrap_or(0);
    c.tasks.truncate(i);
    c.tasks.push(entries);
    let has_model = !current.is_empty() && logic::has_model(&c.cfg, &current);
    let (models, model_index) = if has_model {
        let model = llm::task_model_of(&c.cfg, mode, &current);
        picker(c, &format!("task{i}"), &current, &model)
    } else {
        (strings(Vec::new()), 0)
    };
    let status = if current.is_empty() {
        String::new()
    } else if current == tr::TASK_NONE && *mode == llm::MODE_TRANSLATE {
        t_args("tr_task_none_hint_translate", &c.lang, &[("service", &method_label(&tr::plain_method(&c.cfg), &c.lang))])
    } else if current == tr::TASK_NONE {
        t("tr_task_none_hint", &c.lang)
    } else if !tr::is_configured(&current, &c.cfg) {
        format!("⚠  {}", t("tr_answer_not_ready", &c.lang))
    } else {
        privacy_text(&current, &c.lang)
    };
    TrTask {
        label: t(&format!("tr_mode_{mode}"), &c.lang).into(),
        info: t(&format!("tr_info_{mode}"), &c.lang).into(),
        services: strings(labels),
        service_index: index as i32,
        has_model,
        models,
        model_index,
        status: status.into(),
    }
}

fn push_settings(s: &OptionsTranslationState, c: &mut Ctl) {
    let ai = llm::is_llm(&c.shown);
    s.set_settings_ai(ai);
    c.settings = logic::settings_entries(ai);
    s.set_settings_methods(strings(entry_labels(&c.settings, &c.lang, "")));
    s.set_settings_index(logic::index_of(&c.settings, &c.shown) as i32);
    let shown = c.shown.clone();
    s.set_block(shown.clone().into());
    s.set_block_cli(is_cli(&shown));
    let cfg = &c.cfg;
    s.set_google_key(cfg.s("tr_google_key").into());
    s.set_deepl_key(cfg.s("tr_deepl_key").into());
    s.set_libre_url(cfg.s("tr_libre_url").into());
    s.set_libre_default_url(services::DEFAULT_LIBRE_URL.into());
    s.set_libre_installed(llm::find_binary("libretranslate").is_some());
    s.set_online_server_index(logic::online_server_index(cfg) as i32);
    s.set_libre_online_url(cfg.s("tr_libre_online_url").into());
    s.set_libre_online_key(cfg.s("tr_libre_online_key").into());
    s.set_custom_snippet(logic::custom_snippet(cfg).into());
    s.set_custom_python_missing(logic::python_missing(&logic::custom_snippet(cfg)));
    s.set_vision_url(cfg.s("tr_vision_url").into());
    s.set_vision_default_url(vision::DEFAULT_URL.into());
    s.set_keep_index(logic::keep_index(cfg) as i32);
    s.set_llm_custom_cmd(cfg.s("tr_llm_custom_cmd").into());
    s.set_custom_example(logic::CUSTOM_EXAMPLE.into());
    let (on, secs) = logic::retry_settings(cfg, &shown);
    s.set_retry_on(on);
    s.set_retry_secs(secs);
    s.set_retry_hint(t_args("tr_retry_hint", &c.lang, &[("n", "2"), ("max", "300")]).into());
    if llm::model_key(&shown).is_some() {
        let current = llm::model_of(&shown, &c.cfg);
        let (labels, index) = picker(c, "block", &shown, &current);
        s.set_block_models(labels);
        s.set_block_model_index(index);
    }
}

pub fn push(w: &AppWindow) {
    let s = w.global::<OptionsTranslationState>();
    with(|c| {
        push_favorites(&s, c);
        push_service(&s, c);
        push_settings(&s, c);
    });
}
