pub const API_URL: &str = "https://api.github.com/repos/yakuda-stack/LinuxVR-ViewShot/releases/latest";
pub const RELEASE_URL: &str = "https://github.com/yakuda-stack/LinuxVR-ViewShot/releases/latest";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const TIMEOUT_S: u64 = 6;

pub fn parts(version: &str) -> Vec<u64> {
    let main = version.split('-').next().unwrap_or("");
    main.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parts(latest) > parts(current)
}

pub fn tag_version(json: &serde_json::Value) -> String {
    let tag = json.get("tag_name").and_then(|t| t.as_str()).unwrap_or("");
    tag.strip_prefix('v').unwrap_or(tag).to_string()
}

pub fn fetch_latest() -> String {
    let reply = ureq::get(API_URL)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", &format!("LinuxVR-ViewShot/{VERSION}"))
        .timeout(std::time::Duration::from_secs(TIMEOUT_S))
        .call();
    match reply.map_err(|e| e.to_string()).and_then(|r| r.into_json::<serde_json::Value>().map_err(|e| e.to_string())) {
        Ok(json) => tag_version(&json),
        Err(e) => {
            crate::log::line(&format!("Update-Prüfung: {e}"));
            String::new()
        }
    }
}

pub fn newer_version() -> Option<String> {
    let latest = fetch_latest();
    is_newer(&latest, VERSION).then_some(latest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_like_python() {
        assert_eq!(parts("1.0.10"), vec![1, 0, 10]);
        assert_eq!(parts("0.5.0-alpha"), vec![0, 5, 0]);
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(!is_newer("1.0.9", "1.0.9"));
        assert!(!is_newer("", "1.0.9"));
        assert!(is_newer("1.2.0", "1.1.99"));
        assert_eq!(tag_version(&serde_json::json!({"tag_name": "v1.2.3"})), "1.2.3");
        assert_eq!(tag_version(&serde_json::json!({})), "");
    }
}
