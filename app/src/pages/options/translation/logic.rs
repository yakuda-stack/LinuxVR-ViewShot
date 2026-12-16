use serde_json::Value;
use viewshot_core::settings::Cfg;
use viewshot_core::tr::{self, llm, services, ROUTE_AUTO, ROUTE_MANUAL};

pub const KEEP_ALIVE: [&str; 7] = ["0", "30s", "2m", "5m", "10m", "30m", "-1"];
// pub const LIBRE_ONLINE_PRESETS: [&str; 2] = ["", "https://libretranslate.com"];
pub const LIBRE_ONLINE_PRESETS: [&str; 3] = ["", "https://libretranslate.com", "https://translate.adminforge.de"];
pub const CUSTOM_EXAMPLE: &str = "ollama run llama3.2 {prompt}";
// pub const LIBRE_EXAMPLE: &str = "# Example: a LibreTranslate server (local or hosted).\n# {text} {source} {target} are filled in by the app.\ncurl -X POST -H \"Content-Type: application/json\" \\\n  -d '{\"q\": \"{text}\", \"source\": \"{source}\", \"target\": \"{target}\", \"format\": \"text\"}' \\\n  http://localhost:5000/translate\n";
pub const LIBRE_EXAMPLE: &str = viewshot_core::tr::custom::LIBRE_EXAMPLE;
pub const TASKS: [(&str, &str, &str); 3] = [
    (llm::MODE_TRANSLATE, llm::TRANSLATE_KEY, "tr_translate_model"),
    (llm::MODE_EXPLAIN, "tr_explain_method", "tr_explain_model"),
    (llm::MODE_ANSWER, "tr_answer_method", "tr_answer_model"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Header(&'static str),
    Method(String),
}

impl Entry {
    pub fn method(&self) -> Option<&str> {
        match self {
            Entry::Method(m) => Some(m),
            Entry::Header(_) => None,
        }
    }
}

pub fn all_methods() -> Vec<String> {
    tr::METHODS.iter().map(|m| m.to_string()).collect()
}

pub fn favorites(cfg: &Cfg) -> Vec<String> {
    cfg.0
        .get("tr_favorites")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

pub fn favorites_only(cfg: &Cfg, methods: Vec<String>, keep: &str) -> Vec<String> {
    let favs = favorites(cfg);
    if !methods.iter().any(|m| favs.contains(m)) {
        return methods;
    }
    methods.into_iter().filter(|m| favs.contains(m) || m == keep).collect()
}

pub fn grouped(methods: &[String]) -> Vec<Entry> {
    let mut out = Vec::new();
    for (title, ai) in [("tr_group_plain", false), ("tr_group_ai", true)] {
        let group: Vec<&String> = methods.iter().filter(|m| llm::is_llm(m) == ai).collect();
        if group.is_empty() {
            continue;
        }
        out.push(Entry::Header(title));
        out.extend(group.into_iter().map(|m| Entry::Method(m.clone())));
    }
    out
}

pub fn settings_entries(ai: bool) -> Vec<Entry> {
    all_methods().into_iter().filter(|m| llm::is_llm(m) == ai).map(Entry::Method).collect()
}

pub fn group_start(cfg: &Cfg, ai: bool) -> String {
    [cfg.s("tr_method"), tr::task_method(cfg, llm::MODE_TRANSLATE)]
        .into_iter()
        .chain(all_methods())
        .find(|m| !m.is_empty() && llm::is_llm(m) == ai)
        .unwrap_or_default()
}

pub fn index_of(entries: &[Entry], method: &str) -> usize {
    entries
        .iter()
        .position(|e| e.method() == Some(method))
        .or_else(|| entries.iter().position(|e| e.method().is_some()))
        .unwrap_or(0)
}

pub fn main_entries(cfg: &Cfg) -> Vec<Entry> {
    grouped(&favorites_only(cfg, all_methods(), &cfg.s("tr_method")))
}

pub fn task_entries(cfg: &Cfg, mode: &str, current: &str) -> Vec<Entry> {
    // let mut out = vec![Entry::Method(String::new())];
    let mut out = Vec::new();
    if !tr::main_hidden(cfg) {
        out.push(Entry::Method(String::new()));
    }
    out.push(Entry::Method(tr::TASK_NONE.to_string()));
    if mode == llm::MODE_TRANSLATE {
        out.extend(grouped(&favorites_only(cfg, all_methods(), current)));
    } else {
        let ais = llm::METHODS.iter().map(|m| m.to_string()).collect();
        out.extend(favorites_only(cfg, ais, current).into_iter().map(Entry::Method));
    }
    out
}

pub fn resolved_task_key(cfg: &Cfg, slot: &str) -> Option<&'static str> {
    let (_, key, _) = TASKS.get(slot.strip_prefix("task")?.parse::<usize>().ok()?)?;
    (tr::main_hidden(cfg) && cfg.s(key).is_empty()).then_some(*key)
}

pub fn set_main(cfg: &mut Cfg, method: &str) {
    let was_auto = tr::route_mode(cfg) == ROUTE_AUTO;
    cfg.set("tr_method", method);
    if was_auto && tr::route_mode(cfg) == ROUTE_MANUAL {
        cfg.set("tr_llm_mode", llm::MODE_TRANSLATE);
    }
}

pub fn set_route(cfg: &mut Cfg, route: &str) {
    let was_auto = tr::route_mode(cfg) == ROUTE_AUTO;
    cfg.set("tr_route", route);
    if was_auto && tr::route_mode(cfg) == ROUTE_MANUAL {
        cfg.set("tr_llm_mode", llm::MODE_TRANSLATE);
    }
}

pub fn toggle_favorite(cfg: &mut Cfg, method: &str, on: bool) {
    let old = favorites(cfg);
    let favs: Vec<String> = all_methods()
        .into_iter()
        .filter(|m| (old.contains(m) && m != method) || (m == method && on))
        .collect();
    let usable: Vec<&String> = favs.iter().filter(|m| tr::is_configured(m, cfg)).collect();
    if let Some(first) = usable.first() {
        if !favs.contains(&cfg.s("tr_method")) {
            let first = first.to_string();
            cfg.set("tr_method", first);
        }
    }
    cfg.set("tr_favorites", Value::from(favs));
}

pub fn has_model(cfg: &Cfg, method: &str) -> bool {
    llm::model_key(method).is_some() && (method != llm::LLM_CUSTOM || llm::custom_has_model(cfg))
}

pub fn privacy(method: &str) -> &'static str {
    match method {
        services::LIBRE | llm::VISION => "local",
        services::CUSTOM | llm::LLM_CUSTOM => "custom",
        _ => "cloud",
    }
}

pub fn python_missing(snippet: &str) -> bool {
    let (cmd, _) = tr::custom::clean(snippet);
    tr::custom::python_file(&cmd).is_some() && viewshot_core::convert::which(tr::custom::PYTHON).is_none()
}

pub fn custom_snippet(cfg: &Cfg) -> String {
    match cfg.0.get("tr_custom_snippet").and_then(Value::as_str) {
        Some(s) => s.to_string(),
        None => LIBRE_EXAMPLE.to_string(),
    }
}

pub fn online_server_index(cfg: &Cfg) -> usize {
    let url = cfg.s("tr_libre_online_url");
    LIBRE_ONLINE_PRESETS.iter().position(|p| *p == url).unwrap_or(LIBRE_ONLINE_PRESETS.len())
}

pub fn keep_index(cfg: &Cfg) -> usize {
    let k = cfg.s("tr_vision_keep_alive");
    let k = if k.is_empty() { "2m".to_string() } else { k };
    KEEP_ALIVE.iter().position(|v| *v == k).unwrap_or(2)
}

pub fn retry_keys(method: &str) -> Option<(String, String)> {
    let name = method.strip_prefix("llm_")?;
    [llm::CLAUDE, llm::GEMINI, llm::CHATGPT, llm::GROK]
        .contains(&method)
        .then(|| (format!("tr_llm_{name}_retry"), format!("tr_llm_{name}_retry_s")))
}

pub fn retry_settings(cfg: &Cfg, method: &str) -> (bool, i32) {
    let Some((on, secs)) = retry_keys(method) else { return (false, 60) };
    (cfg.b(&on), cfg.f(&secs, 60.0).clamp(5.0, 600.0) as i32)
}

pub fn translate_only(method: &str, text: &str, cfg: &Cfg) -> Result<String, String> {
    let cfg = cfg.with(&[("tr_llm_mode", llm::MODE_TRANSLATE)]);
    let (src, tgt) = (cfg.s("tr_source"), cfg.s("tr_target"));
    if llm::is_llm(method) {
        return llm::translate(method, &cfg, text, &src, &tgt, None).and_then(|v| if v.is_empty() { Err(String::new()) } else { Ok(v) });
    }
    match services::translate(method, &cfg, text, &src, &tgt) {
        (Some(out), _) => Ok(out),
        (None, e) => Err(e),
    }
}

pub fn language_index(code: &str, with_auto: bool) -> usize {
    language_codes(with_auto).iter().position(|c| c == code).unwrap_or(0)
}

pub fn language_codes(with_auto: bool) -> Vec<String> {
    viewshot_core::i18n::languages()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| with_auto || *i > 0)
        .map(|(_, (code, _, _))| code)
        .collect()
}

pub fn language_labels(with_auto: bool, lang: &str) -> Vec<String> {
    viewshot_core::i18n::languages()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| with_auto || *i > 0)
        .map(|(_, (_, de, en))| if lang == "de" { de } else { en })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use viewshot_core::settings::UI_DEFAULTS;

    fn cfg() -> Cfg {
        Cfg::with_defaults(UI_DEFAULTS, None)
    }

    #[test]
    fn python_hint_only_for_py_files() {
        assert!(!python_missing(LIBRE_EXAMPLE));
        assert!(!python_missing("argos-translate {text}"));
        assert_eq!(python_missing("~/my_translator.py"), viewshot_core::convert::which("python3").is_none());
    }

    #[test]
    fn favorites_filter_and_keep() {
        let mut c = cfg();
        assert_eq!(favorites_only(&c, all_methods(), "lingva").len(), 12);
        c.set("tr_favorites", Value::from(vec!["deepl", "llm_claude"]));
        assert_eq!(favorites_only(&c, all_methods(), "lingva"), vec!["lingva", "deepl", "llm_claude"]);
        let e = main_entries(&c);
        assert_eq!(e[0], Entry::Header("tr_group_plain"));
        assert_eq!(index_of(&e, "llm_claude"), 4);
        assert_eq!(index_of(&e, "nope"), 1);
    }

    #[test]
    fn settings_are_split_into_translators_and_ai() {
        let (plain, ai) = (settings_entries(false), settings_entries(true));
        assert_eq!((plain.len(), ai.len()), (6, 6));
        assert!(plain.iter().chain(&ai).all(|e| e.method().is_some()));
        let c = cfg().with(&[("tr_method", "llm_gemini"), ("tr_translate_method", "deepl")]);
        assert_eq!(group_start(&c, true), "llm_gemini");
        assert_eq!(group_start(&c, false), "deepl");
        assert_eq!(group_start(&cfg(), true), "llm_claude");
    }

    #[test]
    fn toggling_favorites_moves_main() {
        let mut c = cfg();
        toggle_favorite(&mut c, "google", true);
        assert_eq!(favorites(&c), vec!["google"]);
        assert_eq!(c.s("tr_method"), "google");
        toggle_favorite(&mut c, "lingva", true);
        assert_eq!(favorites(&c), vec!["lingva", "google"]);
        toggle_favorite(&mut c, "google", false);
        assert_eq!(favorites(&c), vec!["lingva"]);
    }

    #[test]
    fn main_without_ai_resets_task() {
        let mut c = cfg().with(&[("tr_method", "llm_claude"), ("tr_llm_mode", "explain")]);
        set_main(&mut c, "libre");
        assert_eq!(c.s("tr_llm_mode"), "translate");
        let mut c = cfg().with(&[("tr_method", "llm_claude"), ("tr_llm_mode", "answer")]);
        set_route(&mut c, ROUTE_MANUAL);
        assert_eq!((c.s("tr_route").as_str(), c.s("tr_llm_mode").as_str()), ("manual", "translate"));
    }

    #[test]
    fn rules_drop_same_as_main_and_offer_none() {
        let c = cfg().with(&[("tr_method", "llm_claude"), ("tr_classify", "rules")]);
        let t = task_entries(&c, llm::MODE_ANSWER, "llm_claude");
        assert_eq!(t[0].method(), Some(tr::TASK_NONE));
        assert!(!t.iter().any(|e| e.method() == Some("")));
        let ai = c.with(&[("tr_classify", "ai")]);
        assert_eq!(task_entries(&ai, llm::MODE_ANSWER, "")[0].method(), Some(""));
        assert_eq!(online_server_index(&c.with(&[("tr_libre_online_url", "https://translate.adminforge.de")])), 2);
        assert_eq!(resolved_task_key(&c, "task2"), Some("tr_answer_method"));
        assert_eq!(resolved_task_key(&c.with(&[("tr_answer_method", "llm_gemini")]), "task2"), None);
        assert_eq!(resolved_task_key(&ai, "task2"), None);
    }

    #[test]
    fn tasks_and_small_tables() {
        let c = cfg();
        let t = task_entries(&c, llm::MODE_EXPLAIN, "");
        // assert_eq!(t.len(), 7);
        assert_eq!(t.len(), 8);
        assert_eq!(t[0].method(), Some(""));
        assert_eq!(t[1].method(), Some(tr::TASK_NONE));
        // assert_eq!(task_entries(&c, llm::MODE_TRANSLATE, "")[1], Entry::Header("tr_group_plain"));
        assert_eq!(task_entries(&c, llm::MODE_TRANSLATE, "")[2], Entry::Header("tr_group_plain"));
        assert_eq!(retry_keys("llm_gemini").unwrap().1, "tr_llm_gemini_retry_s");
        assert!(retry_keys("llm_vision").is_none());
        assert_eq!(keep_index(&c), 2);
        assert_eq!(online_server_index(&c), 0);
        // assert_eq!(online_server_index(&c.with(&[("tr_libre_online_url", "https://x")])), 2);
        assert_eq!(online_server_index(&c.with(&[("tr_libre_online_url", "https://x")])), 3);
        assert_eq!(privacy("llm_vision"), "local");
        assert!(has_model(&c, "llm_claude") && !has_model(&c, "llm_custom") && !has_model(&c, "deepl"));
        assert_eq!(custom_snippet(&c), LIBRE_EXAMPLE);
        assert_eq!(language_codes(true)[0], "");
        assert_eq!(language_index("ja", false), language_codes(false).iter().position(|c| c == "ja").unwrap());
    }
}
