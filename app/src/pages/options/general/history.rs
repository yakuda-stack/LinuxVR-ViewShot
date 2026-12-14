use serde_json::Value;
use std::path::{Path, PathBuf};
use viewshot_core::settings::{write_json, Cfg};

pub const KEEP_CHOICES: [i64; 8] = [0, 5, 10, 15, 30, 45, 60, 120];
const MAX_ENTRIES: usize = 200;

pub fn file() -> PathBuf {
    viewshot_core::paths::config_dir().join("history.json")
}

pub fn keep_index(cfg: &Cfg) -> usize {
    let keep = cfg.f("history_keep", 0.0) as i64;
    KEEP_CHOICES.iter().position(|k| *k == keep).unwrap_or(0)
}

pub fn limit(keep: i64) -> usize {
    if keep > 0 { (keep as usize).min(MAX_ENTRIES) } else { MAX_ENTRIES }
}

pub fn trim(file: &Path, keep: i64) {
    let Some(Value::Array(mut entries)) = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()) else {
        return;
    };
    if entries.len() > limit(keep) {
        entries.truncate(limit(keep));
        write_json(file, &Value::Array(entries), 1).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use viewshot_core::settings::UI_DEFAULTS;

    #[test]
    fn trims_and_indexes() {
        let c = Cfg::with_defaults(UI_DEFAULTS, None);
        assert_eq!(KEEP_CHOICES[keep_index(&c)], 30);
        assert_eq!((limit(0), limit(5), limit(999)), (200, 5, 200));
        let dir = std::env::temp_dir().join(format!("vs-hist-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("history.json");
        std::fs::write(&f, serde_json::to_string(&(0..12).map(|i| serde_json::json!({"n": i})).collect::<Vec<_>>()).unwrap()).unwrap();
        trim(&f, 5);
        let v: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!((v.len(), v[0]["n"].as_i64()), (5, Some(0)));
        std::fs::remove_dir_all(&dir).ok();
    }
}
