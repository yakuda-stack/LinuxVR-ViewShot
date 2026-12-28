use chrono::{Local, Offset};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const HOUR: i32 = 60 * 60;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Zone {
    pub name: String,
    pub time: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Clock {
    pub time: String,
    pub date: String,
    pub zones: Vec<Zone>,
}

fn config_files(root: &Path) -> Vec<PathBuf> {
    let folder = root.join("conf.d");
    let mut parts: Vec<PathBuf> = std::fs::read_dir(&folder)
        .map(|dir| dir.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    parts.retain(|p| p.extension().is_some_and(|e| ["yaml", "yml", "json", "json5"].iter().any(|k| e == *k)));
    parts.sort();
    [root.join("config.yaml"), folder.join("config.yaml")].into_iter().chain(parts).collect()
}

fn after_key<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let rest = line.trim_start().trim_start_matches(['"', '\'']).strip_prefix(key)?;
        let rest = rest.trim_start_matches(['"', '\'']).trim_start().strip_prefix(':')?;
        Some(&text[rest.as_ptr() as usize - text.as_ptr() as usize..])
    })
}

fn zones_in(text: &str) -> Option<Vec<String>> {
    let rest = after_key(text, "timezones")?;
    let clean = |s: &str| s.trim().trim_matches(['"', '\'']).trim().to_string();
    let list: Vec<String> = if let Some(list) = rest.trim_start().strip_prefix('[') {
        list.split(']').next().unwrap_or_default().split(',').map(clean).collect()
    } else {
        rest.lines()
            .skip(1)
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map_while(|l| l.strip_prefix('-'))
            .map(|l| clean(l.split(" #").next().unwrap_or(l)))
            .collect()
    };
    Some(list.into_iter().filter(|z| !z.is_empty()).collect())
}

fn default_zones(offset: i32) -> Vec<String> {
    let zones = if offset < -HOUR {
        ["Europe/Paris", "Asia/Tokyo"]
    } else if offset < 5 * HOUR {
        ["America/New_York", "Asia/Tokyo"]
    } else {
        ["Europe/Paris", "America/New_York"]
    };
    zones.map(String::from).to_vec()
}

fn time_in(zone: &str, format: &str) -> Option<String> {
    let known = !zone.contains("..") && Path::new("/usr/share/zoneinfo").join(zone).is_file();
    if !known {
        return None;
    }
    let out = Command::new("date").env("TZ", zone).arg(format!("+{format}")).stdin(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn read(root: &Path, shown: &[usize]) -> Clock {
    let texts: Vec<String> = config_files(root).iter().filter_map(|f| std::fs::read_to_string(f).ok()).collect();
    let now = Local::now();
    let zones = texts.iter().rev().find_map(|t| zones_in(t)).unwrap_or_else(|| default_zones(now.offset().fix().local_minus_utc()));
    let half_day = texts.iter().rev().find_map(|t| after_key(t, "clock_12h")).is_some_and(|v| v.trim_start().starts_with("true"));
    let format = if half_day { "%I:%M %p" } else { "%H:%M" };
    let local = now.format(format).to_string();
    let zones = shown
        .iter()
        .filter_map(|i| zones.get(*i))
        .map(|zone| Zone {
            name: zone.rsplit('/').next().unwrap_or(zone).replace('_', " "),
            time: time_in(zone, format).unwrap_or_else(|| local.clone()),
        })
        .collect();
    Clock { date: now.format("%d.%m.%Y").to_string(), time: local, zones }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_from_yaml_and_json() {
        let yaml = "a: 1\ntimezones:\n- \"America/New_York\"\n# x\n  - Europe/London # home\nother: 2\n- no";
        assert_eq!(zones_in(yaml).unwrap(), ["America/New_York", "Europe/London"]);
        let json = "{\n  \"timezones\": [\n \"Asia/Tokyo\",\n 'Europe/Paris', ],\n \"clock_12h\": true }";
        assert_eq!(zones_in(json).unwrap(), ["Asia/Tokyo", "Europe/Paris"]);
        assert_eq!(zones_in("sets: 1"), None);
        assert!(after_key(json, "clock_12h").unwrap().trim_start().starts_with("true"));
    }

    #[test]
    fn last_file_wins_and_only_shown_zones_count() {
        let root = std::env::temp_dir().join(format!("vs-clock-{}", std::process::id()));
        std::fs::create_dir_all(root.join("conf.d")).unwrap();
        std::fs::write(root.join("config.yaml"), "timezones: [\"Asia/Tokyo\"]").unwrap();
        std::fs::write(root.join("conf.d/tz.yaml"), "timezones:\n- America/New_York\n- Europe/London\n- Japan/Tokyo\n").unwrap();
        std::fs::write(root.join("conf.d/tz.bak"), "timezones: [\"A/B\"]").unwrap();
        let names = |shown: &[usize]| read(&root, shown).zones.into_iter().map(|z| z.name).collect::<Vec<_>>();
        assert_eq!(names(&[0, 1]), ["New York", "London"]);
        assert_eq!(names(&[1, 2, 7]), ["London", "Tokyo"]);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn defaults_like_wayvr() {
        assert_eq!(default_zones(HOUR), ["America/New_York", "Asia/Tokyo"]);
        assert_eq!(default_zones(-5 * HOUR), ["Europe/Paris", "Asia/Tokyo"]);
        assert_eq!(default_zones(9 * HOUR), ["Europe/Paris", "America/New_York"]);
    }
}
