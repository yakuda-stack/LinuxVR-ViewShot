use crate::texts::t;
use viewshot_core::i18n;
use viewshot_core::settings::{Cfg, UI_DEFAULTS};
use viewshot_core::tr::llm;

#[derive(Clone, Debug, Default)]
pub struct Ollama {
    pub vision: Vec<String>,
    pub all: Vec<String>,
}

impl Ollama {
    pub fn fetch(cfg: &Cfg) -> Ollama {
        Ollama {
            vision: viewshot_core::tr::vision::installed_models(cfg, true),
            all: viewshot_core::tr::vision::installed_models(cfg, false),
        }
    }

    pub fn models_for(&self, method: &str) -> Vec<String> {
        match method {
            llm::VISION => {
                let mut out = self.vision.clone();
                out.extend(i18n::models(method).into_iter().filter(|m| !self.vision.contains(m)));
                out
            }
            llm::LLM_CUSTOM => self.all.clone(),
            m => i18n::models(m),
        }
    }

    pub fn values(&self, method: &str, current: &str) -> (Vec<String>, usize) {
        let default = llm::model_key(method).map(|k| Cfg::with_defaults(UI_DEFAULTS, None).s(k)).unwrap_or_default();
        let current = if current.trim().is_empty() { default } else { current.trim().to_string() };
        let mut values = self.models_for(method);
        if !current.is_empty() && !values.contains(&current) {
            values.push(current.clone());
        }
        let index = values.iter().position(|v| *v == current).unwrap_or(0);
        (values, index)
    }
}

pub fn label(model: &str, lang: &str) -> String {
    let badge = i18n::model_badge(model);
    if badge.is_empty() { model.to_string() } else { format!("{model}   {}", t(&badge, lang)) }
}

pub fn labels(values: &[String], lang: &str) -> Vec<String> {
    values.iter().map(|m| label(m, lang)).chain(std::iter::once(format!("✏  {}", t("tr_model_other", lang)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_with_current_and_other() {
        let o = Ollama { vision: vec!["llava:7b".into()], all: vec!["llama3.2".into()] };
        let (v, i) = o.values(llm::CLAUDE, "");
        assert_eq!((v[i].as_str(), v.len()), ("sonnet", 3));
        let (v, i) = o.values(llm::CLAUDE, "claude-new");
        assert_eq!((v[i].as_str(), i), ("claude-new", 3));
        let (v, _) = o.values(llm::VISION, "");
        assert_eq!(v[0], "llava:7b");
        assert!(v.contains(&"qwen2.5vl:7b".to_string()));
        assert_eq!(o.values(llm::LLM_CUSTOM, "").0, vec!["llama3.2"]);
        let l = labels(&["translategemma:12b".to_string()], "de");
        assert_eq!(l.len(), 2);
        assert!(l[0].starts_with("translategemma:12b   ⭐"));
        assert!(l[1].starts_with("✏"));
    }
}
