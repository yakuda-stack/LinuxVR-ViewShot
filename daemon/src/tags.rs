use crate::paths;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

pub const ALL: [&str; 3] = ["text", "qr", "image"];
pub const GIF_VID: &str = "gif_vid";
pub const FILTERS: [&str; 4] = ["text", "qr", "image", GIF_VID];
pub const MOTION_EXTS: [&str; 2] = ["gif", "mp4"];

pub fn icon(tag: &str) -> &'static str {
    match tag {
        "text" => "📝",
        "qr" => "🔳",
        "image" => "🖼",
        GIF_VID => "🎞",
        _ => "",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub tags: Vec<String>,
    pub manual: bool,
}

static LOCK: Mutex<()> = Mutex::new(());

pub fn tags_file() -> PathBuf {
    paths::config_dir().join("tags.json")
}

fn load(file: &Path) -> Map<String, Value> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn save(file: &Path, data: &Map<String, Value>) {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).ok();
    }
    if let Ok(text) = serde_json::to_string_pretty(&Value::Object(data.clone())) {
        std::fs::write(file, text).ok();
    }
}

fn name_of(photo: &Path) -> String {
    photo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn entry_of(value: &Value) -> Entry {
    let tags = value["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect());
    Entry { tags: tags.unwrap_or_default(), manual: value["manual"].as_bool().unwrap_or(false) }
}

pub fn get_in(file: &Path, photo: &Path) -> Option<Entry> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load(file).get(&name_of(photo)).map(entry_of)
}

pub fn get(photo: &Path) -> Option<Entry> {
    get_in(&tags_file(), photo)
}

pub fn is_gif_vid(photo: &Path) -> bool {
    photo.extension().is_some_and(|e| MOTION_EXTS.contains(&e.to_string_lossy().to_lowercase().as_str()))
}

pub fn tags_of(photo: &Path, entry: Option<&Entry>) -> Vec<String> {
    let mut found = entry.map(|e| e.tags.clone()).unwrap_or_default();
    if is_gif_vid(photo) && !found.iter().any(|t| t == GIF_VID) {
        found.push(GIF_VID.to_string());
    }
    found
}

pub fn filter_in(file: &Path, photos: &[PathBuf], key: Option<&str>) -> Vec<PathBuf> {
    match key {
        None | Some("") => photos.to_vec(),
        Some(GIF_VID) => photos.iter().filter(|p| is_gif_vid(p)).cloned().collect(),
        Some(tag) => {
            let data = {
                let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
                load(file)
            };
            photos
                .iter()
                .filter(|p| data.get(&name_of(p)).is_some_and(|v| entry_of(v).tags.iter().any(|t| t == tag)))
                .cloned()
                .collect()
        }
    }
}

pub fn filter_photos(photos: &[PathBuf], key: Option<&str>) -> Vec<PathBuf> {
    filter_in(&tags_file(), photos, key)
}

pub fn set_in(file: &Path, photo: &Path, tags: &[&str], manual: bool) {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load(file);
    let name = name_of(photo);
    if !manual && data.get(&name).is_some_and(|v| entry_of(v).manual) {
        return;
    }
    let kept: Vec<&str> = ALL.iter().copied().filter(|t| tags.contains(t)).collect();
    data.insert(name, json!({"tags": kept, "manual": manual}));
    save(file, &data);
}

pub fn set_tags(photo: &Path, tags: &[&str], manual: bool) {
    set_in(&tags_file(), photo, tags, manual)
}

pub fn forget_in(file: &Path, photo: &Path) {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut data = load(file);
    if data.remove(&name_of(photo)).is_some() {
        save(file, &data);
    }
}

pub fn forget(photo: &Path) {
    forget_in(&tags_file(), photo)
}

static PRONOUN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(he|him|his|she|her|they|them|it|its|any|all|xe|xem|ze|zir|fae|faer|er|ihm|ihn|sie|ihr|es|dey|dem)(\s*/\s*[a-zäöü]+)+$",
    )
    .unwrap()
});
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\W\d_]{2,}").unwrap());
static CJK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\x{3040}-\x{30ff}\x{3400}-\x{9fff}\x{ac00}-\x{d7af}]").unwrap());

pub const RANKS: [&str; 13] = [
    "visitor",
    "new user",
    "user",
    "known user",
    "trusted user",
    "veteran user",
    "legendary user",
    "friend",
    "nuisance",
    "vrchat team",
    "moderator",
    "vrchat+",
    "supporter",
];

pub fn word_count(line: &str) -> usize {
    let cjk = CJK.find_iter(line).count();
    let latin = WORD.find_iter(&CJK.replace_all(line, " ")).count();
    latin + cjk / 2
}

pub fn is_nameplate(line: &str) -> bool {
    let text = line.trim();
    if text.is_empty() {
        return true;
    }
    if CJK.find_iter(text).count() >= 6 {
        return false;
    }
    if RANKS.contains(&text.to_lowercase().as_str()) || PRONOUN.is_match(text) {
        return true;
    }
    let words = text.split_whitespace().count();
    if words == 1 || word_count(text) < 2 {
        return true;
    }
    words <= 2
}

pub fn has_real_text(lines: &[String]) -> bool {
    let counts: Vec<usize> = lines.iter().filter(|l| !is_nameplate(l)).map(|l| word_count(l)).collect();
    counts.iter().any(|c| *c >= 4) || counts.iter().sum::<usize>() >= 6
}

pub fn vr_type(photo: &Path) -> Option<String> {
    let file = std::fs::File::open(photo).ok()?;
    let reader = png::Decoder::new(std::io::BufReader::new(file)).read_info().ok()?;
    let info = reader.info();
    let value = info
        .uncompressed_latin1_text
        .iter()
        .find(|t| t.keyword == "ViewShot-Type")
        .map(|t| t.text.trim().to_string())
        .or_else(|| {
            info.utf8_text.iter().find(|t| t.keyword == "ViewShot-Type").and_then(|t| t.get_text().ok())
        })?;
    ALL.contains(&value.trim()).then(|| value.trim().to_string())
}

pub fn live_interval_s(photo: &Path) -> Option<f64> {
    let file = std::fs::File::open(photo).ok()?;
    let reader = png::Decoder::new(std::io::BufReader::new(file)).read_info().ok()?;
    let info = reader.info();
    info.uncompressed_latin1_text
        .iter()
        .find(|t| t.keyword == "ViewShot-Interval")
        .and_then(|t| t.text.trim().parse().ok())
}

pub fn classify(photo: &Path, ocr_lines: Option<&[String]>) -> Vec<&'static str> {
    let mut tags = Vec::new();
    if ocr_lines.is_some_and(has_real_text) {
        tags.push("text");
    }
    if !crate::qr::find_codes(photo).is_empty() {
        tags.push("qr");
    }
    if tags.is_empty() {
        tags.push("image");
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn nameplates_like_python() {
        assert!(!has_real_text(&v(&["dkw_cat", "Mýstico_o", "Minoric", "he/him", "lease to Drop"])));
        assert!(!has_real_text(&v(&["xX_Fox_Xx", "she / they", "Trusted User", "[NOVA] Club Nova", "Mystic Fox"])));
        assert!(has_real_text(&v(&["Please do not touch", "the artwork"])));
        assert!(has_real_text(&v(&["このワールドへようこそ", "ルールを守ってください"])));
        assert!(!has_real_text(&v(&["さくら", "猫丸"])));
        assert_eq!(word_count("Hallo Welt 42 a"), 2);
        assert!(is_nameplate("Er / Ihm") && is_nameplate("") && !is_nameplate("Bitte nicht anfassen"));
    }

    #[test]
    fn store_filter_and_manual_wins() {
        let dir = std::env::temp_dir().join(format!("viewshot_tags_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tags.json");
        let photos: Vec<PathBuf> = ["a.png", "b.gif", "c.mp4", "d.png"].iter().map(|n| dir.join(n)).collect();
        set_in(&file, &photos[0], &["text"], true);
        set_in(&file, &photos[0], &["image"], false);
        set_in(&file, &photos[3], &["qr", "bogus", "text"], false);
        assert_eq!(get_in(&file, &photos[0]), Some(Entry { tags: vec!["text".into()], manual: true }));
        assert_eq!(get_in(&file, &photos[3]).unwrap().tags, vec!["text", "qr"]);
        assert_eq!(filter_in(&file, &photos, None), photos);
        assert_eq!(filter_in(&file, &photos, Some("gif_vid")), photos[1..3].to_vec());
        assert_eq!(filter_in(&file, &photos, Some("text")), vec![photos[0].clone(), photos[3].clone()]);
        assert_eq!(tags_of(&photos[2], None), vec!["gif_vid"]);
        assert!(tags_of(&photos[3], None).is_empty());
        forget_in(&file, &photos[0]);
        assert_eq!(get_in(&file, &photos[0]), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn vr_type_chunk_and_classify() {
        let dir = std::env::temp_dir().join(format!("viewshot_vrtype_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, kind: Option<&str>| {
            let path = dir.join(name);
            let file = std::fs::File::create(&path).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), 4, 4);
            enc.set_color(png::ColorType::Rgba);
            if let Some(kind) = kind {
                enc.add_text_chunk("ViewShot-Type".into(), kind.into()).unwrap();
            }
            enc.write_header().unwrap().write_image_data(&[255u8; 64]).unwrap();
            path
        };
        assert_eq!(vr_type(&write("q.png", Some("qr"))), Some("qr".to_string()));
        assert_eq!(vr_type(&write("x.png", Some("nonsense"))), None);
        let plain = write("p.png", None);
        assert_eq!(vr_type(&plain), None);
        assert_eq!(classify(&plain, None), vec!["image"]);
        assert_eq!(classify(&plain, Some(&v(&["Please do not touch the artwork"]))), vec!["text"]);
        std::fs::remove_dir_all(&dir).ok();
    }
}
