use std::path::{Path, PathBuf};
use std::process::Command;
use viewshot_core::convert;

const BASE: &str = "https://github.com/google/fonts/raw/main/";
pub const FONTS: [(&str, &str, &str); 6] = [
    ("Anton", "ofl/anton/Anton-Regular.ttf", "Anton-Regular.ttf"),
    ("Bebas Neue", "ofl/bebasneue/BebasNeue-Regular.ttf", "BebasNeue-Regular.ttf"),
    ("Oswald", "ofl/oswald/Oswald%5Bwght%5D.ttf", "Oswald-Variable.ttf"),
    ("Bangers", "ofl/bangers/Bangers-Regular.ttf", "Bangers-Regular.ttf"),
    ("Comic Neue", "ofl/comicneue/ComicNeue-Bold.ttf", "ComicNeue-Bold.ttf"),
    ("Permanent Marker", "apache/permanentmarker/PermanentMarker-Regular.ttf", "PermanentMarker-Regular.ttf"),
];
const TIMEOUT_S: &str = "30";
const MIN_BYTES: u64 = 1000;

pub fn names() -> String {
    FONTS.iter().map(|f| f.0).collect::<Vec<_>>().join(", ")
}

pub fn font_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".local").join("share"));
    base.join("fonts").join("linuxvr-viewshot")
}

pub fn installed_files(dir: &Path) -> Vec<PathBuf> {
    FONTS.iter().map(|f| dir.join(f.2)).filter(|p| p.is_file()).collect()
}

fn download(url: &str, out: &Path) -> Result<(), String> {
    let name = out.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = out.with_file_name(format!(".{name}.part"));
    let curl = convert::which("curl").ok_or_else(|| "curl".to_string())?;
    let run = Command::new(curl)
        .args(["-fsSL", "--max-time", TIMEOUT_S, "-o"])
        .arg(&tmp)
        .arg(url)
        .output()
        .map_err(|e| e.to_string());
    let result = match run {
        Ok(run) if run.status.success() && std::fs::metadata(&tmp).is_ok_and(|m| m.len() >= MIN_BYTES) => {
            std::fs::rename(&tmp, out).map_err(|e| e.to_string())
        }
        Ok(run) if !run.status.success() => {
            Err(String::from_utf8_lossy(&run.stderr).trim().lines().last().unwrap_or("curl").to_string())
        }
        Ok(_) => Err(format!("{name}: Download kaputt")),
        Err(e) => Err(e),
    };
    std::fs::remove_file(&tmp).ok();
    result
}

pub fn install(dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut errors = Vec::new();
    for (name, path, file) in FONTS.iter().filter(|f| !dir.join(f.2).is_file()) {
        if let Err(e) = download(&format!("{BASE}{path}"), &dir.join(file)) {
            errors.push(format!("{name}: {e}"));
        }
    }
    if let Some(tool) = convert::which("fc-cache") {
        Command::new(tool).arg("-f").arg(dir).output().ok();
    }
    let files = installed_files(dir);
    if files.is_empty() && !errors.is_empty() {
        return Err(errors.join("; "));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_only_lists_known_files() {
        let dir = std::env::temp_dir().join(format!("meme-fonts-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Anton-Regular.ttf"), b"x").unwrap();
        std::fs::write(dir.join("Other.ttf"), b"x").unwrap();
        assert_eq!(installed_files(&dir), vec![dir.join("Anton-Regular.ttf")]);
        assert!(names().starts_with("Anton, Bebas Neue"));
        std::fs::remove_dir_all(dir).ok();
    }
}
