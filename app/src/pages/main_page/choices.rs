use crate::texts::t;
use serde_json::Value;
use viewshot_core::settings::Cfg;
use viewshot_core::tr::{self as trn, llm, METHODS};
use viewshot_core::i18n;

pub const CUSTOM_MODEL: &str = "__custom__";
pub const ENDLESS: i64 = -1;
pub const DEFAULT_LIMIT: i64 = 10;
const LIMITS: [i64; 5] = [5, 10, 15, 0, ENDLESS];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub labels: Vec<String>,
    pub values: Vec<Option<String>>,
    pub index: usize,
}

impl Choice {
    fn push(&mut self, label: String, value: Option<String>) {
        self.labels.push(label);
        self.values.push(value);
    }

    fn select(mut self, current: &str) -> Choice {
        self.index = self
            .values
            .iter()
            .position(|v| v.as_deref() == Some(current))
            .or_else(|| self.values.iter().position(Option::is_some))
            .unwrap_or(0);
        self
    }

    pub fn value(&self, index: i32) -> Option<String> {
        usize::try_from(index).ok().and_then(|i| self.values.get(i).cloned().flatten())
    }
}

pub fn languages(lang: &str, with_auto: bool, current: &str) -> Choice {
    let mut c = Choice::default();
    for (i, (code, de, en)) in i18n::languages().into_iter().enumerate() {
        if i == 0 && !with_auto {
            continue;
        }
        c.push(if lang == "de" { de } else { en }, Some(code));
    }
    c.select(current)
}

pub fn favorites(cfg: &Cfg) -> Vec<String> {
    cfg.0.get("tr_favorites").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
}

pub fn menu_methods(cfg: &Cfg) -> Vec<String> {
    let main = cfg.s("tr_method");
    let methods: Vec<String> =
        METHODS.iter().filter(|m| **m == main || trn::is_configured(m, cfg)).map(|m| m.to_string()).collect();
    let favs = favorites(cfg);
    if !methods.iter().any(|m| favs.contains(m)) {
        return methods;
    }
    methods.into_iter().filter(|m| favs.contains(m) || *m == main).collect()
}

pub fn methods(cfg: &Cfg, lang: &str) -> Choice {
    let all = menu_methods(cfg);
    let mut c = Choice::default();
    for (title, ai) in [("tr_group_plain", false), ("tr_group_ai", true)] {
        let group: Vec<&String> = all.iter().filter(|m| llm::is_llm(m) == ai).collect();
        if group.is_empty() {
            continue;
        }
        c.push(format!("──  {}  ──", t(title, lang)), None);
        for m in group {
            c.push(t(&format!("tr_m_{m}"), lang), Some(m.clone()));
        }
    }
    c.select(&cfg.s("tr_method"))
}

pub fn modes(cfg: &Cfg, photo_only: bool, lang: &str) -> Choice {
    let modes: Vec<&str> = if trn::has_tasks(cfg) { llm::MODES.to_vec() } else { vec![llm::MODE_TRANSLATE] };
    let mut c = Choice::default();
    let mut current = if trn::route_mode(cfg) == trn::ROUTE_AUTO {
        c.push(t("tr_mode_auto", lang), Some(String::new()));
        for m in &modes {
            c.push(format!("{}  · 1×", t(&format!("tr_mode_{m}"), lang)), Some(m.to_string()));
        }
        cfg.s("tr_auto_once")
    } else {
        for m in &modes {
            c.push(t(&format!("tr_mode_{m}"), lang), Some(m.to_string()));
        }
        let m = cfg.s("tr_llm_mode");
        if m.is_empty() { llm::MODE_TRANSLATE.to_string() } else { m }
    };
    c.push(t("tr_mode_photo", lang), Some(llm::MODE_PHOTO.into()));
    if photo_only {
        current = llm::MODE_PHOTO.into();
    }
    let index = c.values.iter().position(|v| v.as_deref() == Some(current.as_str())).unwrap_or(0);
    Choice { index, ..c }
}

pub fn has_model(cfg: &Cfg) -> bool {
    let method = cfg.s("tr_method");
    llm::model_key(&method).is_some() && !(method == llm::LLM_CUSTOM && !llm::custom_has_model(cfg))
}

pub fn models(cfg: &Cfg, lang: &str, mut list: Vec<String>) -> Choice {
    let method = cfg.s("tr_method");
    let current = llm::model_of(&method, cfg);
    if !current.is_empty() && !list.contains(&current) {
        list.push(current.clone());
    }
    let mut c = Choice::default();
    for model in list {
        let badge = i18n::model_badge(&model);
        let label = if badge.is_empty() { model.clone() } else { format!("{model}   {}", t(&badge, lang)) };
        c.push(label, Some(model));
    }
    c.push(format!("✏  {}", t("tr_model_other", lang)), Some(CUSTOM_MODEL.into()));
    c.select(&current)
}

pub fn set_main(cfg: &mut Cfg, method: &str) {
    let was_auto = trn::route_mode(cfg) == trn::ROUTE_AUTO;
    cfg.set("tr_method", method);
    if was_auto && trn::route_mode(cfg) == trn::ROUTE_MANUAL {
        cfg.set("tr_llm_mode", llm::MODE_TRANSLATE);
    }
}

pub fn limits(endless: bool) -> Vec<i64> {
    LIMITS.iter().copied().filter(|v| endless || *v != ENDLESS).collect()
}

pub fn limit_label(value: i64) -> String {
    match value {
        0 => "✋".into(),
        ENDLESS => "♾".into(),
        v => format!("{v} s"),
    }
}

pub fn limit_of(cfg: &Cfg, endless: bool) -> i64 {
    let value = cfg.0.get("stream_limit").and_then(Value::as_i64).unwrap_or(DEFAULT_LIMIT);
    if limits(endless).contains(&value) { value } else { DEFAULT_LIMIT }
}

fn short(s: &str) -> String {
    let s = s.split(" (").next().unwrap_or(s);
    ["KI: ", "AI: ", "IA : "].iter().find_map(|p| s.strip_prefix(p)).unwrap_or(s).to_string()
}

pub fn last_ai(cfg: &Cfg, method: &str, task: &str, lang: &str) -> String {
    if method.is_empty() {
        return "–".into();
    }
    let mut text = if llm::is_ollama(method, cfg) {
        format!("{}Ollama", if method == llm::VISION { "🖼 " } else { "" })
    } else {
        short(&t(&format!("tr_m_{method}"), lang))
    };
    let mode = if task.is_empty() { llm::MODE_TRANSLATE } else { task };
    let model = llm::task_model_of(cfg, mode, method);
    if !model.is_empty() {
        text.push_str(&format!(" ({model})"));
    }
    if !task.is_empty() && task != llm::MODE_TRANSLATE {
        text.push_str(&format!("  ·  {}", short(&t(&format!("tr_mode_{task}"), lang))));
    }
    text
}

pub fn cached(name: &str, cfg: &Cfg) -> Option<(String, String)> {
    let entry = trn::entry(name)?;
    let ocr = entry.get("ocr")?.as_str().unwrap_or("").to_string();
    if ocr.is_empty() {
        return Some((String::new(), String::new()));
    }
    let translated = entry.get("tr")?.get(trn::key(cfg))?.as_str()?.to_string();
    Some((ocr, translated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use viewshot_core::settings::UI_DEFAULTS;

    fn cfg(pairs: &[(&str, &str)]) -> Cfg {
        Cfg::with_defaults(UI_DEFAULTS, None).with(pairs)
    }

    #[test]
    fn methods_grouped_with_headers() {
        let c = methods(&cfg(&[]), "de");
        assert_eq!(c.values[0], None);
        assert!(c.labels[0].starts_with("──  "));
        assert_eq!(c.value(c.index as i32).as_deref(), Some("lingva"));
        let mut favs = Cfg::with_defaults(UI_DEFAULTS, None);
        favs.set("tr_favorites", serde_json::json!(["google"]));
        assert_eq!(menu_methods(&favs), vec!["lingva".to_string(), "google".to_string()]);
    }

    #[test]
    fn modes_follow_route() {
        let manual = modes(&cfg(&[("tr_method", "lingva")]), false, "en");
        assert_eq!(manual.values, vec![Some("translate".into()), Some("photo".into())]);
        let auto = modes(&cfg(&[("tr_method", "llm_vision"), ("tr_auto_once", "answer")]), false, "en");
        assert_eq!(auto.values[0].as_deref(), Some(""));
        assert_eq!(auto.value(auto.index as i32).as_deref(), Some("answer"));
        assert!(auto.labels[1].ends_with("· 1×"));
        let photo = modes(&cfg(&[]), true, "en");
        assert_eq!(photo.value(photo.index as i32).as_deref(), Some("photo"));
    }

    #[test]
    fn languages_models_and_limits() {
        let src = languages("de", true, "");
        assert_eq!(src.labels[0], "Automatisch erkennen");
        let dst = languages("en", false, "ja");
        assert_eq!(dst.labels[dst.index], "Japanese");
        let c = cfg(&[("tr_method", "llm_vision"), ("tr_llm_vision_model", "my:1b")]);
        assert!(has_model(&c) && !has_model(&cfg(&[])));
        let m = models(&c, "de", vec!["a".into()]);
        assert_eq!(m.value(m.index as i32).as_deref(), Some("my:1b"));
        assert_eq!(m.values.last().cloned().flatten().as_deref(), Some(CUSTOM_MODEL));
        assert_eq!(limits(false), vec![5, 10, 15, 0]);
        assert_eq!(limit_label(0), "✋");
        assert_eq!(limit_label(ENDLESS), "♾");
        assert_eq!(limit_of(&cfg(&[]), false), DEFAULT_LIMIT);
    }

    #[test]
    fn main_switch_and_last_ai() {
        let mut c = cfg(&[("tr_method", "llm_claude"), ("tr_llm_mode", "answer")]);
        set_main(&mut c, "libre");
        assert_eq!(c.s("tr_llm_mode"), "translate");
        assert_eq!(last_ai(&c, "", "", "de"), "–");
        let c = cfg(&[]);
        assert_eq!(last_ai(&c, "llm_vision", "answer", "de"), "🖼 Ollama (qwen2.5vl:7b)  ·  ❓ Frage beantworten");
    }
}
