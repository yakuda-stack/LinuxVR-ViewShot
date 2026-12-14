use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use viewshot_core::paths;

pub const PHOTO_MAX: u32 = 1600;
pub const THUMB: u32 = 160;
pub const PICKER_MAX: usize = 300;
pub const IMAGE_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];

pub fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

pub fn list_photos(photo_dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(SystemTime, PathBuf)> = [photo_dir.join("picture"), photo_dir.to_path_buf()]
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flat_map(|rd| rd.flatten())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .filter(|p| !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
        .filter_map(|p| Some((mtime(&p)?, p)))
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().map(|(_, p)| p).collect()
}

pub fn ready(path: &Path) -> bool {
    if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) {
        paths::photo_ready(path)
    } else {
        path.is_file()
    }
}

pub fn load(path: &Path, max: u32) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let img = image::open(paths::preview_of(path)).ok()?;
    let img = if img.width() > max || img.height() > max { img.thumbnail(max, max) } else { img };
    let rgba = img.to_rgba8();
    Some(SharedPixelBuffer::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height()))
}

pub fn short_name(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    stem.strip_prefix("ViewShot_").map(String::from).unwrap_or(stem)
}

pub struct Info {
    pub taken: String,
    pub size: Option<(u32, u32)>,
    pub megabytes: f64,
}

pub fn info(path: &Path) -> Info {
    let taken = mtime(path)
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d.%m.%Y  %H:%M:%S").to_string())
        .unwrap_or_default();
    let megabytes = std::fs::metadata(path).map(|m| m.len() as f64 / 1024.0 / 1024.0).unwrap_or(0.0);
    Info { taken, size: image::image_dimensions(paths::preview_of(path)).ok(), megabytes }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photos_newest_first_without_helpers() {
        let dir = std::env::temp_dir().join(format!("vs-main-photos-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("picture")).unwrap();
        std::fs::create_dir_all(dir.join("live")).unwrap();
        let img = image::RgbaImage::from_pixel(40, 20, image::Rgba([10, 20, 30, 255]));
        let old = dir.join("ViewShot_old.png");
        img.save(&old).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let new = dir.join("picture/ViewShot_new.png");
        img.save(&new).unwrap();
        img.save(dir.join("live/live.png")).unwrap();
        img.save(dir.join("picture/.hidden.png")).unwrap();
        std::fs::write(dir.join("note.txt"), "x").unwrap();
        assert_eq!(list_photos(&dir), vec![new.clone(), old.clone()]);
        assert!(ready(&new));
        std::fs::write(dir.join("half.png"), b"\x89PNG\r\n\x1a\nxxxxxxxxxxxxxxxx").unwrap();
        assert!(!ready(&dir.join("half.png")));
        let buf = load(&new, 10).unwrap();
        assert_eq!((buf.width(), buf.height()), (10, 5));
        assert_eq!(short_name(&new), "new");
        let i = info(&new);
        assert_eq!(i.size, Some((40, 20)));
        assert!(!i.taken.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }
}
