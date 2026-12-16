use crate::convert::{self, which};
use crate::{desktop_shot, ocr, paths, pkginstall, stream_rec};

pub const FETCH_OCR: &str = include_str!("../../scripts/fetch_ocr.sh");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Ocr,
    Ffmpeg,
    Stream,
    Clipboard,
    Shot,
    Python,
}

pub const LISTED: [Need; 4] = [Need::Ocr, Need::Ffmpeg, Need::Stream, Need::Clipboard];
const ALL: [Need; 6] = [Need::Ocr, Need::Ffmpeg, Need::Stream, Need::Clipboard, Need::Shot, Need::Python];

impl Need {
    pub fn key(self) -> &'static str {
        match self {
            Need::Ocr => "ocr",
            Need::Ffmpeg => "ffmpeg",
            Need::Stream => "stream",
            Need::Clipboard => "clipboard",
            Need::Shot => "shot",
            Need::Python => "python",
        }
    }

    pub fn from_key(key: &str) -> Option<Need> {
        ALL.into_iter().find(|n| n.key() == key)
    }

    pub fn link(self) -> &'static str {
        match self {
            Need::Ocr => "https://onnxruntime.ai/docs/install/",
            Need::Ffmpeg => "https://ffmpeg.org/download.html",
            Need::Stream => "https://gstreamer.freedesktop.org/documentation/installing/on-linux.html",
            Need::Clipboard => "https://github.com/bugaevc/wl-clipboard",
            Need::Shot => "https://apps.kde.org/spectacle/",
            Need::Python => "https://www.python.org/downloads/",
        }
    }

    pub fn missing(self) -> bool {
        match self {
            Need::Ocr => ocr::find_onnxruntime().is_none() || ocr::find_models().is_none(),
            Need::Ffmpeg => convert::ffmpeg().is_none() || which("ffprobe").is_none(),
            Need::Stream => !stream_rec::missing_packages().is_empty(),
            Need::Clipboard => !clipboard_ok(),
            Need::Shot => !desktop_shot::missing_packages().is_empty(),
            Need::Python => which("python3").is_none(),
        }
    }

    pub fn packages(self, arch: bool) -> Vec<&'static str> {
        match self {
            Need::Ocr if arch && ocr::find_onnxruntime().is_none() => vec!["onnxruntime-cpu"],
            Need::Ocr => Vec::new(),
            Need::Ffmpeg => vec!["ffmpeg"],
            Need::Stream => stream_rec::missing_packages(),
            Need::Clipboard => vec![if wayland() { "wl-clipboard" } else { "xclip" }],
            Need::Shot => vec!["spectacle"],
            Need::Python => vec!["python"],
        }
    }
}

fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

fn clipboard_ok() -> bool {
    if wayland() { which("wl-copy").is_some() } else { which("xclip").is_some() }
}

pub fn missing() -> Vec<Need> {
    LISTED.into_iter().filter(|n| n.missing()).collect()
}

pub fn packages(needs: &[Need], arch: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    for package in needs.iter().flat_map(|n| n.packages(arch)) {
        if !out.contains(&package) {
            out.push(package);
        }
    }
    out
}

pub fn fetch_ocr_command(models_only: bool) -> Vec<String> {
    let mut cmd: Vec<String> = ["bash", "-c", FETCH_OCR, "fetch_ocr"].iter().map(|s| s.to_string()).collect();
    cmd.push(paths::lib_dir().to_string_lossy().into_owned());
    if models_only {
        cmd.push("--models-only".into());
    }
    cmd
}

pub fn needs_download(needs: &[Need], arch: bool) -> bool {
    needs.contains(&Need::Ocr) && (ocr::find_models().is_none() || (!arch && ocr::find_onnxruntime().is_none()))
}

pub fn shown_commands(needs: &[Need]) -> String {
    let arch = pkginstall::is_arch(None);
    let list = packages(needs, arch);
    let mut lines = Vec::new();
    if !list.is_empty() {
        lines.push(pkginstall::manual_packages(&list, None));
    }
    if needs_download(needs, arch) {
        lines.push(format!("⬇  OCR → {}", paths::lib_dir().to_string_lossy()));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_links_and_packages() {
        for need in ALL {
            assert_eq!(Need::from_key(need.key()), Some(need));
            assert!(need.link().starts_with("https://"));
        }
        assert_eq!(Need::from_key("all"), None);
        assert_eq!(packages(&[Need::Ffmpeg, Need::Ffmpeg, Need::Python], true), vec!["ffmpeg", "python"]);
        assert!(Need::Ocr.packages(false).is_empty());
    }

    #[test]
    fn ocr_script_is_embedded() {
        let cmd = fetch_ocr_command(true);
        assert!(cmd[2].contains("libonnxruntime.so") && cmd[2].starts_with("#!"));
        assert_eq!(cmd.last().unwrap(), "--models-only");
        assert_eq!(fetch_ocr_command(false).len(), 5);
    }
}
