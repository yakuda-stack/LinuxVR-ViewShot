//! Foto → Text → Übersetzung, genau wie UI/core/translation.py:
//! gleiche Dienste, gleiche Weiche (🤖 Auto / ✋ Manuell, Dienst je Aufgabe),
//! gleicher Cache (translations.json) mit gleichem Schlüssel – die App zeigt
//! also später an, was der Dienst übersetzt hat, ohne neu zu fragen.

pub mod custom;
pub mod llm;
pub mod rules;
pub mod services;
pub mod vision;

use crate::ocr::Line;
use crate::settings::{write_json, Cfg};
use llm::{is_llm, MODES, MODE_ANSWER, MODE_AUTO, MODE_CLASSIFY, MODE_TRANSLATE, TASK_KEYS};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const ROUTE_AUTO: &str = "auto";
pub const ROUTE_MANUAL: &str = "manual";
pub const TASK_NONE: &str = "none";

/// Reihenfolge wie im Dropdown der App
pub const METHODS: [&str; 12] = [
    services::LINGVA,
    services::GOOGLE,
    services::LIBRE,
    services::LIBRE_ONLINE,
    services::DEEPL,
    services::CUSTOM,
    llm::CLAUDE,
    llm::GEMINI,
    llm::CHATGPT,
    llm::GROK,
    llm::LLM_CUSTOM,
    llm::VISION,
];

/// Ist der Dienst eingerichtet?
pub fn is_configured(method: &str, cfg: &Cfg) -> bool {
    match method {
        services::LINGVA | services::GOOGLE => true,
        services::LIBRE => {
            cfg.b("tr_libre_seen")
                || llm::find_binary("libretranslate").is_some()
                || {
                    let u = cfg.s("tr_libre_url");
                    !u.is_empty() && u != services::DEFAULT_LIBRE_URL
                }
        }
        services::LIBRE_ONLINE => cfg.b("tr_libre_online_key") || cfg.b("tr_libre_online_url"),
        services::DEEPL => cfg.b("tr_deepl_key"),
        services::CUSTOM => custom::is_configured(cfg.0.get("tr_custom_snippet").and_then(Value::as_str).unwrap_or(custom::LIBRE_EXAMPLE)),
        // eigener Übersetzer = Python-Schnipsel → geht nur mit offener App
        llm::LLM_CUSTOM => !cfg.s("tr_llm_custom_cmd").trim().is_empty(),
        llm::VISION => llm::installed(method) || !cfg.s("tr_vision_url").trim().is_empty(),
        m if is_llm(m) => llm::installed(m),
        _ => false,
    }
}

fn mode_or_translate(cfg: &Cfg) -> String {
    let m = cfg.s("tr_llm_mode");
    if m.is_empty() { MODE_TRANSLATE.to_string() } else { m }
}

/// Welcher Dienst macht diese Aufgabe? "" = kann keiner (nur übersetzen)
pub fn task_method(cfg: &Cfg, mode: &str) -> String {
    let main = cfg.s("tr_method");
    if mode == MODE_TRANSLATE {
        // 🌐 Übersetzen: eigener Dienst (jeder Übersetzer oder jede KI), "" = wie Main
        let t = cfg.s(llm::TRANSLATE_KEY);
        if t == TASK_NONE {
            return plain_method(cfg);
        }
        return if t.is_empty() { main } else { t };
    }
    let Some((_, key)) = TASK_KEYS.iter().find(|(m, _)| *m == mode) else { return main };
    let m = cfg.s(key);
    if m == TASK_NONE {
        return String::new();
    }
    let method = if m.is_empty() { main } else { m };
    if is_llm(&method) { method } else { String::new() }
}

pub fn plain_method(cfg: &Cfg) -> String {
    let main = cfg.s("tr_method");
    if is_llm(&main) { services::LINGVA.to_string() } else { main }
}

pub fn translate_without_ai(cfg: &Cfg) -> bool {
    cfg.s(llm::TRANSLATE_KEY) == TASK_NONE
}

pub fn fallback_method(cfg: &Cfg) -> String {
    if main_hidden(cfg) || translate_without_ai(cfg) { task_method(cfg, MODE_TRANSLATE) } else { cfg.s("tr_method") }
}

/// Dienste, die laut Einstellung dran sein dürfen (alles andere = Ersatz wie Lingva)
pub fn planned(cfg: &Cfg) -> Vec<String> {
    let mut p = vec![cfg.s("tr_method"), task_method(cfg, MODE_TRANSLATE)];
    p.extend(TASK_KEYS.iter().map(|(m, _)| task_method(cfg, m)));
    p
}

pub fn has_tasks(cfg: &Cfg) -> bool {
    TASK_KEYS.iter().any(|(m, _)| !task_method(cfg, m).is_empty())
}

pub fn route_mode(cfg: &Cfg) -> &'static str {
    let r = cfg.0.get("tr_route").and_then(Value::as_str).unwrap_or(ROUTE_AUTO);
    if r == ROUTE_AUTO && is_llm(&cfg.s("tr_method")) { ROUTE_AUTO } else { ROUTE_MANUAL }
}

/// Aufgabe, die JETZT gilt (Manuell: die gewählte; Auto: "auto" oder die 1× gewählte)
pub fn task_cfg(cfg: &Cfg) -> Cfg {
    let mut c = cfg.clone();
    if route_mode(cfg) == ROUTE_MANUAL {
        let m = cfg.s("tr_llm_mode");
        c.set("tr_llm_mode", if MODES.contains(&m.as_str()) { m } else { MODE_TRANSLATE.to_string() });
    } else {
        let once = cfg.s("tr_auto_once");
        c.set("tr_llm_mode", if MODES.contains(&once.as_str()) { once } else { MODE_AUTO.to_string() });
    }
    c
}

/// Wie task_cfg für ein bestimmtes Foto (1× gewählt: dieses + nächstes Foto, dann Auto).
/// Ändert cfg; true = in ui.json speichern.
pub fn photo_task_cfg(cfg: &mut Cfg, photo_name: &str) -> (Cfg, bool) {
    let mut changed = false;
    if route_mode(cfg) == ROUTE_AUTO && cfg.b("tr_auto_once") && !photo_name.is_empty() {
        let (a, b) = (cfg.s("tr_auto_once_photo"), cfg.s("tr_auto_once_next"));
        if photo_name != a && photo_name != b {
            if b.is_empty() {
                cfg.set("tr_auto_once_next", photo_name);
            } else {
                cfg.set("tr_auto_once", "");
                cfg.set("tr_auto_once_photo", "");
                cfg.set("tr_auto_once_next", "");
            }
            changed = true;
        }
    }
    (task_cfg(cfg), changed)
}

/// Ohne KI zum Entscheiden: Regeln in rules.rs (Fragezeichen, Optionen, Lücken …)
pub fn looks_like_quiz(text: &str) -> bool {
    rules::looks_like_quiz(text)
}

pub const CLASSIFY_RULES: &str = "rules";
pub const CLASSIFY_AI: &str = "ai";

/// 🤖 Automatisch: wer entscheidet? ⚡ Regeln (Standard, ohne KI) oder 🧠 die Main-KI
pub fn classify_mode(cfg: &Cfg) -> &'static str {
    if cfg.s("tr_classify") == CLASSIFY_AI { CLASSIFY_AI } else { CLASSIFY_RULES }
}

pub fn main_hidden(cfg: &Cfg) -> bool {
    route_mode(cfg) == ROUTE_AUTO && classify_mode(cfg) == CLASSIFY_RULES
}

pub fn shown_task_choice(cfg: &Cfg, key: &str) -> String {
    let value = cfg.s(key);
    if value.is_empty() && main_hidden(cfg) { cfg.s("tr_method") } else { value }
}

pub trait Progress {
    fn step(&self, step: &str, arg: &str);
}

impl<F: Fn(&str, &str)> Progress for F {
    fn step(&self, step: &str, arg: &str) {
        self(step, arg)
    }
}

pub fn classify(cfg: &Cfg, text: &str, image: Option<&Path>, log: &mut Vec<String>, progress: &dyn Progress) -> String {
    let main = cfg.s("tr_method");
    let quiz = looks_like_quiz(text);
    let ask_ai = classify_mode(cfg) == CLASSIFY_AI && is_llm(&main) && is_configured(&main, cfg);
    // 🧠 Main-KI: erkennen schon die Regeln ein Quiz (z. B. 花より○○) → gleich ❓ Frage beantworten
    // (die KI hält Lückentexte gern für reine Übersetzung) – wie translation.classify
    if ask_ai && quiz {
        return MODE_ANSWER.into();
    }
    if ask_ai && (!text.trim().is_empty() || main == llm::VISION) {
        progress.step("classify", &main);
        let r = if main == llm::VISION {
            vision::classify(cfg, text, image).map(String::from)
        } else {
            llm::translate(&main, &cfg.with(&[("tr_llm_mode", MODE_CLASSIFY)]), text, &cfg.s("tr_source"), &cfg.s("tr_target"), None)
                .map(|v| vision::parse_task(&v).to_string())
        };
        match r {
            Ok(m) => return m,
            Err(e) => log.push(e),
        }
    }
    if quiz { MODE_ANSWER.into() } else { MODE_TRANSLATE.into() }
}

/// Aufgabe + Dienst für diesen Text → cfg dafür
pub fn route(cfg: &Cfg, text: &str, image: Option<&Path>, log: &mut Vec<String>, progress: &dyn Progress) -> Cfg {
    let mut mode = mode_or_translate(cfg);
    let auto = mode == MODE_AUTO;
    if auto {
        mode = if has_tasks(cfg) { classify(cfg, text, image, log, progress) } else { MODE_TRANSLATE.into() };
        progress.step("auto", &mode);
    }
    let mut method = task_method(cfg, &mode);
    if mode != MODE_TRANSLATE
        && (method.is_empty() || !is_configured(&method, cfg) || (text.trim().is_empty() && method != llm::VISION))
    {
        method = task_method(cfg, MODE_TRANSLATE);
        mode = MODE_TRANSLATE.into();
    }
    // let main = cfg.s("tr_method");
    let main = fallback_method(cfg);
    if mode == MODE_TRANSLATE
        && method != main
        && (!is_configured(&method, cfg) || (text.trim().is_empty() && method != llm::VISION))
    {
        method = main; // 🌐 Übersetzen-Dienst nicht eingerichtet → Main übersetzt
    }
    let mut out = cfg.clone();
    let method = if method.is_empty() { cfg.s("tr_method") } else { method };
    // 🧩 eigenes Modell der Aufgabe (z. B. Main 4B, Übersetzen 12B)
    let model = llm::task_model(cfg, &mode, &method);
    if let Some(key) = llm::model_key(&method).filter(|_| !model.is_empty()) {
        out.set(key, model);
    }
    out.set("tr_method", method);
    out.set("tr_llm_mode", mode);
    out.set("_routed", auto);
    out
}

fn chain(method: &str) -> Vec<String> {
    let mut c = vec![method.to_string()];
    for f in [services::LINGVA, services::GOOGLE] {
        if !c.iter().any(|m| m == f) {
            c.push(f.to_string());
        }
    }
    c
}

fn try_one(method: &str, text: &str, cfg: &Cfg, image: Option<&Path>) -> (Option<String>, String) {
    let (src, tgt) = (cfg.s("tr_source"), cfg.s("tr_target"));
    if is_llm(method) {
        return match llm::translate(method, cfg, text, &src, &tgt, image) {
            Ok(v) if !v.is_empty() => (Some(v), String::new()),
            Ok(_) => (None, String::new()),
            Err(e) => (None, e),
        };
    }
    services::translate(method, cfg, text, &src, &tgt)
}

pub struct Done {
    pub text: String,
    pub method: String,
    pub task: String,
}

pub fn try_order(cfg: &Cfg, routed: &str) -> Vec<String> {
    let main = fallback_method(cfg);
    let mut ch = chain(routed);
    if !ch.contains(&main) {
        ch.insert(1, main);
    }
    ch
}

/// Übersetzen mit Weiche + Ersatz-Kette (Lingva, Google). Fehlertexte landen in `log`.
pub fn translate_text_used(text: &str, cfg: &Cfg, log: &mut Vec<String>, progress: &dyn Progress, image: Option<&Path>) -> Option<Done> {
    // let main = cfg.s("tr_method");
    let order_cfg = cfg.clone();
    let mut cfg = route(cfg, text, image, log, progress);
    let routed = cfg.s("tr_method");
    // let mut ch = chain(&routed);
    // if !ch.contains(&main) {
    //     ch.insert(1, main.clone());
    // }
    let ch = try_order(&order_cfg, &routed);
    for method in ch {
        if method != routed {
            cfg.set("tr_llm_mode", MODE_TRANSLATE);
        }
        if text.trim().is_empty() && method != llm::VISION {
            continue;
        }
        progress.step("service", &method);
        let start = std::time::Instant::now();
        let (out, error) = try_one(&method, text, &cfg, image);
        crate::log::line(&format!(
            "{} {method}: {:.1} s, {}",
            mode_or_translate(&cfg),
            start.elapsed().as_secs_f32(),
            if out.is_some() { "ok".to_string() } else { format!("Fehler: {error}") }
        ));
        if let Some(out) = out {
            return Some(Done { text: out, method, task: mode_or_translate(&cfg) });
        }
        log.push(if error.is_empty() { format!("{method}: keine Antwort") } else { error });
    }
    None
}

// ───────────────────────── Cache (translations.json) ─────────────────────────

fn svc(method: &str, cfg: &Cfg) -> String {
    let model = llm::model_of(method, cfg);
    if model.is_empty() { method.to_string() } else { format!("{method}@{model}") }
}

/// Wie svc, aber für eine Aufgabe – mit ihrem eigenen Modell (falls eingestellt)
fn task_svc(mode: &str, cfg: &Cfg) -> String {
    let method = task_method(cfg, mode);
    let model = llm::task_model_of(cfg, mode, &method);
    if model.is_empty() { method } else { format!("{method}@{model}") }
}

/// Cache-Schlüssel – exakt wie translation._key in der App
pub fn key(cfg: &Cfg) -> String {
    let main = cfg.s("tr_method");
    let mut method = svc(&main, cfg);
    let mode = mode_or_translate(cfg);
    // 🌐 eigener Übersetzen-Dienst/-Modell (nur wenn ≠ Main – sonst bleiben alte Schlüssel gleich)
    let t = task_svc(MODE_TRANSLATE, cfg);
    let trans = if t != method { format!("translate={t}") } else { String::new() };
    if mode == MODE_AUTO && has_tasks(cfg) {
        method.push_str("#auto");
        if !trans.is_empty() {
            method.push_str(&format!("|{trans}"));
        }
        for (m, _) in TASK_KEYS {
            let t = task_method(cfg, m);
            if !t.is_empty() {
                method.push_str(&format!("|{m}={}{}", task_svc(m, cfg), llm::prompt_version(&t, m)));
            }
        }
    } else if TASK_KEYS.iter().any(|(m, _)| *m == mode) && !task_method(cfg, &mode).is_empty() {
        let s = task_method(cfg, &mode);
        let (main_svc, own) = (method.clone(), task_svc(&mode, cfg));
        method.push_str(&format!("#{mode}{}", llm::prompt_version(&s, &mode)));
        if own != main_svc {
            method.push_str(&format!("={own}"));
        }
    } else if !trans.is_empty() {
        method.push_str(&format!("#{trans}"));
    }
    let src = cfg.s("tr_source");
    format!("{method}|{}|{}", if src.is_empty() { "auto" } else { &src }, cfg.s("tr_target"))
}

static CACHE_LOCK: Mutex<()> = Mutex::new(());

pub fn cache_file() -> PathBuf {
    crate::paths::config_dir().join("translations.json")
}

/// Cache lesen. Err = Datei da, aber (gerade) nicht lesbar → dann NIE überschreiben,
/// sonst wären alle gespeicherten Übersetzungen weg.
fn try_load_cache() -> Result<Map<String, Value>, ()> {
    match std::fs::read_to_string(cache_file()) {
        Ok(t) => serde_json::from_str(&t).map_err(|_| ()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(_) => Err(()),
    }
}

fn load_cache() -> Map<String, Value> {
    try_load_cache().unwrap_or_default()
}

/// Darf der Dienst gerade schreiben? (App offen → sie schreibt selbst, nicht dazwischenfunken)
#[allow(non_snake_case)]
fn WRITE_ALLOWED() -> bool {
    !crate::app::app_running()
}

/// Eintrag eines Fotos ändern (frisch laden → ändern → speichern)
pub fn update_entry(photo: &str, f: impl FnOnce(&mut Map<String, Value>)) {
    let _g = CACHE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if !WRITE_ALLOWED() {
        return;
    }
    let Ok(mut cache) = try_load_cache() else {
        crate::log::line("translations.json gerade nicht lesbar – nichts gespeichert");
        return;
    };
    let entry = cache.entry(photo.to_string()).or_insert_with(|| json!({}));
    if !entry.is_object() {
        *entry = json!({});
    }
    f(entry.as_object_mut().unwrap());
    let _ = write_json(&cache_file(), &Value::Object(cache), 1);
}

pub fn entry(photo: &str) -> Option<Map<String, Value>> {
    let _g = CACHE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load_cache().get(photo).and_then(|v| v.as_object().cloned())
}

pub fn cached_lines(photo: &str) -> Vec<Line> {
    entry(photo)
        .and_then(|e| e.get("lines").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// (Dienst, Aufgabe) der gespeicherten Antwort – „Letzte KI“
pub fn last_ai(photo: &str, cfg: &Cfg) -> Option<(String, String)> {
    let e = entry(photo)?;
    let who = e.get("who")?.get(key(cfg))?.as_array()?.clone();
    Some((who.first()?.as_str()?.to_string(), who.get(1)?.as_str()?.to_string()))
}

pub struct PhotoResult {
    pub ocr: String,
    pub lines: Vec<Line>,
    pub translated: String,
    pub method: String,
    pub task: String,
    pub cached: bool,
    pub errors: Vec<String>,
}

/// Foto lesen + übersetzen (mit Cache) – wie translation.translate_photo.
/// `force` = ↻ Nochmal senden: gespeicherte Antwort nicht nehmen (bleibt aber, bis die neue da ist)
pub fn translate_photo(
    photo: &Path,
    cfg: &Cfg,
    force: bool,
    ocr: &mut dyn FnMut(&Path) -> Result<Vec<Line>, String>,
    progress: &dyn Progress,
) -> Result<PhotoResult, String> {
    let name = photo.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut method = cfg.s("tr_method");
    let mut res = PhotoResult {
        ocr: String::new(),
        lines: Vec::new(),
        translated: String::new(),
        method: method.clone(),
        task: MODE_TRANSLATE.into(),
        cached: false,
        errors: Vec::new(),
    };
    progress.step("ocr", "");
    let hit = entry(&name);
    if let Some(e) = hit.as_ref().filter(|e| e.contains_key("ocr")) {
        res.ocr = e["ocr"].as_str().unwrap_or("").to_string();
        res.lines = e.get("lines").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    } else {
        res.lines = ocr(photo)?;
        res.ocr = res.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n");
        let (t, l) = (res.ocr.clone(), serde_json::to_value(&res.lines).unwrap_or_default());
        update_entry(&name, |e| {
            e.insert("ocr".into(), Value::from(t));
            e.insert("lines".into(), l);
        });
    }
    if res.ocr.is_empty() && method != llm::VISION {
        return Ok(res);
    }
    let k = key(cfg);
    if let Some(t) = entry(&name).filter(|_| !force).and_then(|e| e.get("tr").and_then(|tr| tr.get(&k)).and_then(|v| v.as_str().map(String::from))) {
        res.translated = t;
        res.cached = true;
        if let Some((m, task)) = last_ai(&name, cfg) {
            res.method = m;
            res.task = task;
        }
        return Ok(res);
    }
    let Some(done) = translate_text_used(&res.ocr, cfg, &mut res.errors, progress, Some(photo)) else {
        if res.ocr.is_empty() {
            return Ok(res);
        }
        return Err(res.errors.join("; "));
    };
    method = done.method.clone();
    // unter dem Dienst merken, der es wirklich übersetzt hat
    let used_key = if planned(cfg).contains(&method) {
        k
    } else {
        key(&cfg.with(&[("tr_method", &method), ("tr_llm_mode", MODE_TRANSLATE)]))
    };
    let (t, who) = (done.text.clone(), json!([done.method, done.task]));
    update_entry(&name, |e| {
        let tr = e.entry("tr").or_insert_with(|| json!({}));
        if let Some(o) = tr.as_object_mut() {
            o.insert(used_key.clone(), Value::from(t));
        }
        let w = e.entry("who").or_insert_with(|| json!({}));
        if let Some(o) = w.as_object_mut() {
            o.insert(used_key, who);
        }
    });
    res.translated = done.text;
    res.method = method;
    res.task = done.task;
    Ok(res)
}

/// 🕘 Verlauf (nur wenn in der App eingeschaltet) – wie core/history.add
pub fn add_history(cfg: &Cfg, photo: &str, ocr: &str, translated: &str, method: &str) {
    if !cfg.b("history") || translated.is_empty() || !WRITE_ALLOWED() {
        return;
    }
    let file = crate::paths::config_dir().join("history.json");
    let mut entries: Vec<Value> = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if entries.iter().any(|e| e["photo"] == photo && e["tr"] == translated) {
        return;
    }
    let time = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    entries.insert(0, json!({"time": time, "photo": photo, "ocr": ocr, "tr": translated, "method": method}));
    let keep = cfg.f("history_keep", 0.0) as usize;
    entries.truncate(if keep > 0 { keep.min(200) } else { 200 });
    let _ = write_json(&file, &Value::Array(entries), 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::UI_DEFAULTS;

    fn cfg(pairs: &[(&str, &str)]) -> Cfg {
        Cfg::with_defaults(UI_DEFAULTS, None).with(pairs)
    }

    #[test]
    fn task_model_only_for_its_task() {
        // 🧩 Main 4B, Übersetzen mit derselben KI, aber 12B – Main bleibt 4B
        let quiet = |_: &str, _: &str| {};
        let c = cfg(&[("tr_method", llm::VISION), ("tr_llm_vision_model", "translategemma:4b"),
                      ("tr_translate_method", llm::VISION), ("tr_translate_model", "translategemma:12b"),
                      ("tr_llm_mode", MODE_TRANSLATE)]);
        let out = route(&c, "Hallo", None, &mut Vec::new(), &quiet);
        assert_eq!(out.s("tr_llm_vision_model"), "translategemma:12b");
        assert_eq!(c.s("tr_llm_vision_model"), "translategemma:4b");
        assert!(llm::task_model(&c.with(&[("tr_translate_method", "deepl")]), MODE_TRANSLATE, llm::VISION).is_empty());
    }

    #[test]
    fn keys_like_python() {
        assert_eq!(key(&cfg(&[])), "lingva|auto|de");
        let c = cfg(&[("tr_method", "llm_vision"), ("tr_llm_mode", "answer")]);
        assert_eq!(key(&c), "llm_vision@qwen2.5vl:7b#answer4|auto|de");
        let c = cfg(&[("tr_method", "libre"), ("tr_answer_method", "llm_claude"), ("tr_llm_mode", "answer")]);
        assert_eq!(key(&c), "libre#answer4=llm_claude@sonnet|auto|de");
    }

    #[test]
    fn auto_once_counts_for_two_photos() {
        let mut c = cfg(&[("tr_method", "llm_vision"), ("tr_auto_once", "explain"), ("tr_auto_once_photo", "a.png")]);
        assert_eq!(photo_task_cfg(&mut c, "a.png").0.s("tr_llm_mode"), "explain");
        assert_eq!(photo_task_cfg(&mut c, "b.png").0.s("tr_llm_mode"), "explain");
        assert_eq!(photo_task_cfg(&mut c, "c.png").0.s("tr_llm_mode"), "auto");
    }

    #[test]
    fn none_skips_ai_tasks() {
        let quiet = |_: &str, _: &str| {};
        let c = cfg(&[("tr_method", llm::CLAUDE), ("tr_explain_method", TASK_NONE), ("tr_answer_method", TASK_NONE)]);
        assert!(task_method(&c, MODE_ANSWER).is_empty() && task_method(&c, llm::MODE_EXPLAIN).is_empty());
        assert!(!has_tasks(&c));
        let manual = c.with(&[("tr_route", ROUTE_MANUAL), ("tr_llm_mode", MODE_ANSWER)]);
        let out = route(&manual, "Welches Tier?\nHund\nKatze", None, &mut Vec::new(), &quiet);
        assert_eq!((out.s("tr_llm_mode").as_str(), out.s("tr_method").as_str()), (MODE_TRANSLATE, llm::CLAUDE));
        let auto = c.with(&[("tr_llm_mode", MODE_AUTO), ("tr_classify", CLASSIFY_AI)]);
        let steps = std::cell::RefCell::new(Vec::new());
        let track = |s: &str, a: &str| steps.borrow_mut().push(format!("{s}:{a}"));
        let out = route(&auto, "Welches Tier?\nHund\nKatze", None, &mut Vec::new(), &track);
        assert_eq!(out.s("tr_llm_mode"), MODE_TRANSLATE);
        assert!(!steps.borrow().iter().any(|s| s.starts_with("classify")));
    }

    #[test]
    fn none_everywhere_with_rules_never_calls_ai() {
        let quiet = |_: &str, _: &str| {};
        let c = cfg(&[("tr_method", llm::VISION), ("tr_classify", CLASSIFY_RULES), ("tr_llm_mode", MODE_AUTO),
                      ("tr_translate_method", TASK_NONE), ("tr_explain_method", TASK_NONE), ("tr_answer_method", TASK_NONE)]);
        assert!(main_hidden(&c) && translate_without_ai(&c));
        for text in ["Welches Tier?\nHund\nKatze", "Willkommen im Hotel"] {
            let out = route(&c, text, None, &mut Vec::new(), &quiet);
            assert_eq!((out.s("tr_llm_mode").as_str(), out.s("tr_method").as_str()), (MODE_TRANSLATE, services::LINGVA));
            assert!(try_order(&c, &out.s("tr_method")).iter().all(|m| !is_llm(m)));
        }
        assert_eq!(key(&c), "llm_vision@qwen2.5vl:7b#translate=lingva|auto|de");
        let plain = cfg(&[("tr_method", services::DEEPL), ("tr_translate_method", TASK_NONE)]);
        assert_eq!(task_method(&plain, MODE_TRANSLATE), services::DEEPL);
    }

    #[test]
    fn rules_hide_main_and_fall_back_to_translate_task() {
        let c = cfg(&[("tr_method", llm::CLAUDE), ("tr_translate_method", services::GOOGLE)]);
        assert!(main_hidden(&c));
        assert!(!main_hidden(&c.with(&[("tr_classify", CLASSIFY_AI)])));
        assert!(!main_hidden(&c.with(&[("tr_route", ROUTE_MANUAL)])));
        assert!(!main_hidden(&cfg(&[("tr_method", services::LINGVA)])));
        assert_eq!(shown_task_choice(&c, "tr_explain_method"), llm::CLAUDE);
        assert_eq!(shown_task_choice(&c.with(&[("tr_explain_method", TASK_NONE)]), "tr_explain_method"), TASK_NONE);
        assert_eq!(try_order(&c, llm::GEMINI), vec![llm::GEMINI, services::LINGVA, services::GOOGLE]);
        let ai = c.with(&[("tr_classify", CLASSIFY_AI)]);
        assert_eq!(try_order(&ai, llm::GEMINI), vec![llm::GEMINI, llm::CLAUDE, services::LINGVA, services::GOOGLE]);
    }

    #[test]
    fn quiz_rule() {
        assert!(looks_like_quiz("Welches Tier?\nHund\nKatze"));
        assert!(!looks_like_quiz("Willkommen\nim Hotel"));
    }
}
