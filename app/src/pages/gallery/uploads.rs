use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use viewshot_core::{paths, settings};

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) LinuxVR-ViewShot";

pub fn uploads_file() -> PathBuf {
    paths::config_dir().join("uploads.json")
}

pub fn parse_check(output: &str) -> Result<bool, String> {
    let mut parts = output.trim().splitn(2, ' ');
    let code: u32 = parts.next().and_then(|c| c.parse().ok()).ok_or_else(|| output.trim().to_string())?;
    let url = parts.next().unwrap_or_default();
    match code {
        404 => Ok(false),
        200..=399 => Ok(!url.contains("/404")),
        _ => Err(format!("HTTP {code}")),
    }
}

pub fn is_online(view_url: &str) -> Result<bool, String> {
    let out = Command::new("curl")
        .args(["-sS", "-L", "-o", "/dev/null", "--max-time", "20", "-A", USER_AGENT, "-w", "%{http_code} %{url_effective}"])
        .arg(view_url)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    parse_check(&String::from_utf8_lossy(&out.stdout))
}

pub fn forget(file: &Path, photo: &Path) {
    let Some(name) = photo.file_name().map(|n| n.to_string_lossy().into_owned()) else { return };
    let Some(mut data) = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
        return;
    };
    if data.as_object_mut().and_then(|m| m.remove(&name)).is_some() {
        settings::write_json(file, &data, 2).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_result_like_python() {
        assert_eq!(parse_check("200 https://www.directupload.eu/file/d/1/x_png.htm"), Ok(true));
        assert_eq!(parse_check("200 https://www.directupload.eu/404/"), Ok(false));
        assert_eq!(parse_check("404 https://www.directupload.eu/file/d/1/x_png.htm"), Ok(false));
        assert!(parse_check("500 x").is_err() && parse_check("").is_err());
    }

    #[test]
    fn forget_removes_only_this_photo() {
        let dir = std::env::temp_dir().join(format!("viewshot-gallery-uploads-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("uploads.json");
        std::fs::write(&file, r#"{"a.png": {"view": "v", "delete": "d"}, "b.png": {"view": "w", "delete": "e"}}"#).unwrap();
        forget(&file, Path::new("/x/a.png"));
        let left: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert!(left.get("a.png").is_none() && left.get("b.png").is_some());
        std::fs::remove_dir_all(&dir).ok();
    }
}
