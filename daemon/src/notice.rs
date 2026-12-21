use serde::Deserialize;
use std::collections::HashMap;

pub const URL: &str = "https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/notice.json";
const TIMEOUT_S: u64 = 6;

#[derive(Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Notice {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub below_version: String,
    #[serde(default)]
    pub title: HashMap<String, String>,
    #[serde(default)]
    pub text: HashMap<String, String>,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub button: HashMap<String, String>,
}

fn pick(map: &HashMap<String, String>, lang: &str) -> String {
    [lang, "en", "de"]
        .iter()
        .find_map(|l| map.get(*l).filter(|s| !s.trim().is_empty()))
        .cloned()
        .unwrap_or_default()
}

impl Notice {
    pub fn title(&self, lang: &str) -> String {
        pick(&self.title, lang)
    }

    pub fn text(&self, lang: &str) -> String {
        pick(&self.text, lang)
    }

    pub fn button(&self, lang: &str) -> String {
        pick(&self.button, lang)
    }

    pub fn safe_link(&self) -> Option<&str> {
        let link = self.link.trim();
        link.starts_with("https://").then_some(link)
    }

    pub fn due(&self, seen: &str, version: &str) -> bool {
        let fits = self.below_version.trim().is_empty() || crate::app_update::is_newer(&self.below_version, version);
        self.active && !self.id.trim().is_empty() && self.id != seen && !self.text("en").is_empty() && fits
    }
}

pub fn parse(json: &str) -> Option<Notice> {
    serde_json::from_str(json).ok()
}

pub fn fetch() -> Option<Notice> {
    let reply = ureq::get(URL)
        .set("User-Agent", &format!("LinuxVR-ViewShot/{}", crate::app_update::VERSION))
        .timeout(std::time::Duration::from_secs(TIMEOUT_S))
        .call();
    match reply.map_err(|e| e.to_string()).and_then(|r| r.into_string().map_err(|e| e.to_string())) {
        Ok(body) => parse(&body),
        Err(e) => {
            crate::log::line(&format!("Hinweis-Abfrage: {e}"));
            None
        }
    }
}

pub fn pending(seen: &str) -> Option<Notice> {
    fetch().filter(|n| n.due(seen, crate::app_update::VERSION))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(active: bool) -> Notice {
        parse(&format!(
            r#"{{"id":"rename","active":{active},"title":{{"de":"Neuer Name","en":"New name"}},"text":{{"de":"Text","en":"Text en"}},"link":"https://github.com/yakuda-stack","button":{{"en":"More"}}}}"#
        ))
        .unwrap()
    }

    #[test]
    fn only_active_and_unseen() {
        assert!(sample(true).due("", "1.2.6"));
        assert!(!sample(false).due("", "1.2.6"));
        assert!(!sample(true).due("rename", "1.2.6"));
    }

    #[test]
    fn language_fallback() {
        let n = sample(true);
        assert_eq!(n.title("de"), "Neuer Name");
        assert_eq!(n.title("fr"), "New name");
        assert_eq!(n.button("de"), "More");
    }

    #[test]
    fn below_version_limits() {
        let mut n = sample(true);
        n.below_version = "1.3.0".into();
        assert!(n.due("", "1.2.6"));
        assert!(!n.due("", "1.3.0"));
    }

    #[test]
    fn only_https_links() {
        let mut n = sample(true);
        assert!(n.safe_link().is_some());
        n.link = "file:///etc/passwd".into();
        assert!(n.safe_link().is_none());
    }

    #[test]
    fn broken_json_is_ignored() {
        assert!(parse("nope").is_none());
        assert!(!parse("{}").unwrap().due("", "1.0.0"));
    }

    #[test]
    fn repo_file_parses() {
        let n = parse(include_str!("../../notice.json")).expect("notice.json");
        assert!(!n.id.is_empty());
        for lang in ["de", "en", "fr"] {
            assert!(!n.title(lang).is_empty() && !n.text(lang).is_empty());
        }
    }
}
