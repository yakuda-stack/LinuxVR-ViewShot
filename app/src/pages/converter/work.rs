use crate::texts::{t, t_args};
use std::path::{Path, PathBuf};
use viewshot_core::{convert, gifshrink};

pub const MEDIA_MAX: usize = 300;

#[derive(Debug, Default, PartialEq)]
pub struct Shrunk {
    pub n: usize,
    pub old: u64,
    pub new: u64,
    pub small: usize,
}

pub fn choices(key: &str) -> &'static [u32] {
    match key {
        "conv_fps" => &convert::FPS_CHOICES,
        "conv_side" => &convert::SIDE_CHOICES,
        _ => &convert::TARGET_MB_CHOICES,
    }
}

pub fn default_of(key: &str) -> u32 {
    match key {
        "conv_fps" => 12,
        "conv_side" => 480,
        "conv_max_s" => 15,
        _ => 10,
    }
}

pub fn labels(key: &str, suffix: &str) -> Vec<String> {
    choices(key).iter().map(|v| format!("{v}{suffix}")).collect()
}

pub fn index_of(key: &str, stored: f64) -> i32 {
    choices(key).iter().position(|v| *v as f64 == stored).unwrap_or(0) as i32
}

pub fn value_at(key: &str, index: i32) -> u32 {
    let list = choices(key);
    list[(index.max(0) as usize).min(list.len() - 1)]
}

pub fn has_ext(path: &Path, exts: &[&str]) -> bool {
    let name = path.to_string_lossy().to_lowercase();
    exts.iter().any(|e| name.ends_with(e))
}

pub fn gallery_media(photos: &[PathBuf], exts: &[&str]) -> Vec<PathBuf> {
    photos.iter().filter(|p| has_ext(p, exts)).take(MEDIA_MAX).cloned().collect()
}

pub fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn names_preview(gifs: &[PathBuf]) -> String {
    let names: Vec<String> = gifs.iter().take(3).map(|p| file_name(p)).collect();
    let more = if gifs.len() > 3 { " …" } else { "" };
    format!("{}{more}", names.join(", "))
}

pub fn mb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1e6)
}

pub fn compress_all(
    gifs: &[PathBuf],
    keep_backup: bool,
    target: u64,
    mut progress: impl FnMut(usize, usize),
) -> Result<Shrunk, String> {
    let gifs: Vec<&PathBuf> = gifs.iter().filter(|g| g.is_file()).collect();
    let mut res = Shrunk::default();
    for (i, gif) in gifs.iter().enumerate() {
        progress(i + 1, gifs.len());
        let size = std::fs::metadata(gif).map(|m| m.len()).map_err(|e| e.to_string())?;
        if size <= target {
            res.small += 1;
            continue;
        }
        let done = gifshrink::compress(gif, keep_backup, target)?;
        res.old += done.old;
        res.new += done.new;
    }
    res.n = gifs.len() - res.small;
    Ok(res)
}

pub fn shrunk_text(lang: &str, res: &Shrunk) -> String {
    let mut parts = Vec::new();
    if res.n > 0 {
        let n = res.n.to_string();
        parts.push(t_args("conv_compress_done", lang, &[("n", &n), ("old", &mb(res.old)), ("new", &mb(res.new))]));
    }
    if res.small > 0 {
        parts.push(t_args("conv_already_small", lang, &[("n", &res.small.to_string())]));
    }
    parts.join("  ·  ")
}

pub fn converted_text(lang: &str, done: &convert::Converted) -> String {
    t_args("conv_done", lang, &[("name", &file_name(&done.path)), ("mb", &mb(done.size))])
}

pub fn convert_error_text(lang: &str, error: &str) -> String {
    match error {
        "ffmpeg" => t("conv_no_ffmpeg", lang),
        "viewshot-daemon" => t("gif_no_tool", lang),
        _ => format!("{}: {error}", t("conv_failed", lang)),
    }
}

pub fn compress_error_text(lang: &str, error: &str) -> String {
    match error {
        "viewshot-daemon" => t("gif_no_tool", lang),
        _ => format!("{}: {error}", t("gif_compress_failed", lang)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("viewshot_conv_ui_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn choices_map_both_ways() {
        assert_eq!(labels("conv_side", " px")[1], "480 px");
        assert_eq!(index_of("conv_fps", 15.0), 3);
        assert_eq!(index_of("conv_fps", 99.0), 0);
        assert_eq!(value_at("conv_target_mb", 2), 5);
        assert_eq!(value_at("conv_target_mb", 9), 5);
        assert_eq!(value_at("conv_side", -1), 320);
    }

    #[test]
    fn media_filter_and_names() {
        let photos: Vec<PathBuf> = ["a.GIF", "b.png", "c.mp4", "d.gif"].iter().map(PathBuf::from).collect();
        assert_eq!(gallery_media(&photos, &[".gif"]), vec![PathBuf::from("a.GIF"), PathBuf::from("d.gif")]);
        assert_eq!(gallery_media(&photos, &convert::VIDEO_EXTS), vec![PathBuf::from("c.mp4")]);
        let gifs: Vec<PathBuf> = ["/x/1.gif", "/x/2.gif", "/x/3.gif", "/x/4.gif"].iter().map(PathBuf::from).collect();
        assert_eq!(names_preview(&gifs), "1.gif, 2.gif, 3.gif …");
        assert_eq!(names_preview(&gifs[..2]), "1.gif, 2.gif");
    }

    #[test]
    fn texts_like_python() {
        let res = Shrunk { n: 2, old: 23_400_000, new: 9_100_000, small: 1 };
        assert_eq!(shrunk_text("en", &res), "✔ 2 GIF(s) done: 23.4 → 9.1 MB  ·  1 already small enough");
        assert_eq!(convert_error_text("de", "ffmpeg"), t("conv_no_ffmpeg", "de"));
        assert_eq!(convert_error_text("en", "boom"), "Converting failed: boom");
        assert_eq!(compress_error_text("en", "boom"), "Compressing failed: boom");
        let done = convert::Converted { path: PathBuf::from("/o/clip.gif"), size: 4_200_000, shrunk: false };
        assert_eq!(converted_text("en", &done), "✔ Done: clip.gif (4.2 MB) – it's in the gallery");
    }

    #[test]
    fn compress_all_skips_small_and_missing() {
        let dir = temp_dir("small");
        let gif = dir.join("tiny.gif");
        std::fs::write(&gif, b"GIF89a").unwrap();
        let mut seen = Vec::new();
        let res = compress_all(&[gif, dir.join("gone.gif")], true, 1000, |i, n| seen.push((i, n))).unwrap();
        assert_eq!(res, Shrunk { n: 0, old: 0, new: 0, small: 1 });
        assert_eq!(seen, vec![(1, 1)]);
        assert!(!dir.join("backup").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn compress_all_shrinks_big_gif() {
        let dir = temp_dir("big");
        let gif = dir.join("noise.gif");
        let mut img = image::RgbaImage::new(300, 200);
        let mut seed = 3u32;
        for p in img.pixels_mut() {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            *p = image::Rgba([(seed >> 16) as u8, (seed >> 8) as u8, seed as u8, 255]);
        }
        let frames: Vec<image::Frame> = (0..8).map(|_| image::Frame::new(img.clone())).collect();
        {
            let file = std::fs::File::create(&gif).unwrap();
            let mut enc = image::codecs::gif::GifEncoder::new(file);
            enc.encode_frames(frames).unwrap();
        }
        let before = std::fs::metadata(&gif).unwrap().len();
        let res = compress_all(std::slice::from_ref(&gif), false, before / 2, |_, _| {}).unwrap();
        assert_eq!((res.n, res.small, res.old), (1, 0, before));
        assert!(res.new <= before / 2);
        std::fs::remove_dir_all(&dir).ok();
    }
}
