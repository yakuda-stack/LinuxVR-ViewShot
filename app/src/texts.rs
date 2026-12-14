use serde_json::Value;
use std::sync::LazyLock;

static TEXTS: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/texts.json"))).unwrap_or(Value::Null));

pub fn t(key: &str, lang: &str) -> String {
    let entry = &TEXTS[key];
    [lang, "en"]
        .iter()
        .find_map(|l| entry[*l].as_str().filter(|s| !s.is_empty()))
        .unwrap_or(key)
        .to_string()
}

pub fn t_args(key: &str, lang: &str, args: &[(&str, &str)]) -> String {
    let mut text = t(key, lang);
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

#[cfg(test)]
pub fn has(key: &str) -> bool {
    TEXTS.get(key).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_fallback_and_args() {
        assert_eq!(t("nav_main", "fr"), "Accueil");
        assert_eq!(t("does_not_exist", "de"), "does_not_exist");
        assert!(has("tour_next") && !has("nope"));
        assert_eq!(t_args("tour_step_of", "de", &[("n", "2"), ("total", "13")]), "SCHRITT 2 / 13");
    }
}
