use crate::paths;
use std::path::{Path, PathBuf};

pub const PICTURE_EXTS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
pub const MOTION_EXTS: [&str; 2] = ["gif", "mp4"];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub pictures: usize,
    pub gif_vid: usize,
    pub skipped: usize,
}

pub fn target_in(path: &Path, picture: &Path, gif_vid: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    if name.ends_with(".part") {
        return None;
    }
    if name.starts_with('.') {
        return name.to_lowercase().ends_with(".mp4.png").then(|| gif_vid.join(&name));
    }
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if PICTURE_EXTS.contains(&ext.as_str()) {
        return Some(picture.join(&name));
    }
    if MOTION_EXTS.contains(&ext.as_str()) {
        return Some(gif_vid.join(&name));
    }
    None
}

pub fn target_for(path: &Path) -> Option<PathBuf> {
    target_in(path, &paths::picture_dir(), &paths::gif_vid_dir())
}

pub fn pending_in(root: &Path) -> Vec<(PathBuf, PathBuf)> {
    let (picture, gif_vid) = (root.join("picture"), root.join("gif_vid"));
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut out: Vec<(PathBuf, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter_map(|p| target_in(&p, &picture, &gif_vid).map(|t| (p, t)))
        .collect();
    out.sort();
    out
}

pub fn pending() -> Vec<(PathBuf, PathBuf)> {
    pending_in(&paths::photo_dir())
}

pub fn sort_in(root: &Path) -> Counts {
    let gif_vid = root.join("gif_vid");
    for dir in [root.join("picture"), gif_vid.join("convert"), gif_vid.clone()] {
        std::fs::create_dir_all(dir).ok();
    }
    let mut counts = Counts::default();
    for (src, dst) in pending_in(root) {
        if dst.exists() || std::fs::rename(&src, &dst).is_err() {
            counts.skipped += 1;
            continue;
        }
        if src.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
            continue;
        }
        if dst.parent() == Some(gif_vid.as_path()) {
            counts.gif_vid += 1;
        } else {
            counts.pictures += 1;
        }
    }
    counts
}

pub fn sort_now() -> Counts {
    sort_in(&paths::photo_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_like_python() {
        let root = std::env::temp_dir().join(format!("viewshot_sort_{}", std::process::id()));
        std::fs::create_dir_all(root.join("live")).unwrap();
        for name in ["a.png", "b.JPG", "c.gif", "d.mp4", ".d.mp4.png", ".x.png", "e.png.part", "notes.txt"] {
            std::fs::write(root.join(name), b"x").unwrap();
        }
        std::fs::create_dir_all(root.join("picture")).unwrap();
        std::fs::write(root.join("picture/a.png"), b"old").unwrap();
        let t = |name: &str| target_in(Path::new(name), Path::new("/p"), Path::new("/g"));
        assert_eq!(t("x.webp"), Some(PathBuf::from("/p/x.webp")));
        assert_eq!(t(".v.MP4.png"), Some(PathBuf::from("/g/.v.MP4.png")));
        assert_eq!((t(".hidden.png"), t("a.gif.part"), t("a.txt")), (None, None, None));
        assert_eq!(pending_in(&root).len(), 5);
        let counts = sort_in(&root);
        assert_eq!(counts, Counts { pictures: 1, gif_vid: 2, skipped: 1 });
        assert!(root.join("picture/b.JPG").is_file() && root.join("gif_vid/.d.mp4.png").is_file());
        assert!(root.join("a.png").is_file() && root.join("notes.txt").is_file() && root.join("e.png.part").is_file());
        assert!(root.join("gif_vid/convert").is_dir() && root.join("live").is_dir());
        std::fs::remove_dir_all(&root).ok();
    }
}
