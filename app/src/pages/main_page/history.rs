use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use viewshot_core::settings::write_json;

pub const MAX_ENTRIES: usize = 200;
const PREVIEW_CHARS: usize = 90;

pub fn file() -> PathBuf {
    viewshot_core::paths::config_dir().join("history.json")
}

pub fn load(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

pub fn limit(keep: f64) -> usize {
    if keep >= 1.0 {
        (keep as usize).min(MAX_ENTRIES)
    } else {
        MAX_ENTRIES
    }
}

pub fn add(file: &Path, photo: &str, ocr: &str, translated: &str, method: &str, keep: f64, now: &str) -> bool {
    if translated.is_empty() {
        return false;
    }
    let mut entries = load(file);
    if entries.iter().any(|e| e["photo"] == photo && e["tr"] == translated) {
        return false;
    }
    entries.insert(0, json!({"time": now, "photo": photo, "ocr": ocr, "tr": translated, "method": method}));
    entries.truncate(limit(keep));
    write_json(file, &Value::Array(entries), 1).is_ok()
}

pub fn clear(file: &Path) {
    std::fs::remove_file(file).ok();
}

pub fn row(entry: &Value, today: &str) -> String {
    let time = entry["time"].as_str().unwrap_or("");
    let when = if time.starts_with(today) { time.get(11..).unwrap_or(time) } else { time };
    let first = entry["tr"].as_str().unwrap_or("").trim().lines().next().unwrap_or("").to_string();
    let preview = if first.chars().count() > PREVIEW_CHARS {
        format!("{} …", first.chars().take(PREVIEW_CHARS).collect::<String>())
    } else {
        first
    };
    format!("{when}   {preview}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_skips_doubles_and_keeps_limit() {
        let dir = std::env::temp_dir().join(format!("vs-main-history-{}", std::process::id()));
        let f = dir.join("history.json");
        assert!(add(&f, "a.png", "Hallo", "Hello", "lingva", 0.0, "2026-12-12 10:00"));
        assert!(!add(&f, "a.png", "Hallo", "Hello", "lingva", 0.0, "2026-12-12 10:01"));
        assert!(!add(&f, "b.png", "x", "", "lingva", 0.0, "2026-12-12 10:01"));
        for i in 0..6 {
            add(&f, &format!("{i}.png"), "x", &format!("t{i}"), "google", 5.0, "2026-12-12 11:00");
        }
        let entries = load(&f);
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0]["photo"], "5.png");
        clear(&f);
        assert!(load(&f).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn limits_and_rows() {
        assert_eq!(limit(0.0), MAX_ENTRIES);
        assert_eq!(limit(15.0), 15);
        assert_eq!(limit(999.0), MAX_ENTRIES);
        let long = "x".repeat(100);
        let e = json!({"time": "2026-12-12 14:32", "tr": format!("\n {long}\nzweite")});
        assert_eq!(row(&e, "2026-12-12"), format!("14:32   {} …", "x".repeat(90)));
        assert_eq!(row(&json!({"time": "2026-12-01 09:00", "tr": "Hi"}), "2026-12-12"), "2026-12-01 09:00   Hi");
    }
}
