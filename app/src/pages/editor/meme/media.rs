use image::{AnimationDecoder, RgbaImage};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use viewshot_core::{convert, editor, paths, settings::Cfg};

pub const MEDIA_MAX: usize = 300;
pub const THUMB: u32 = 160;
const PLAY_SIDE: u32 = 480;
const PLAY_FRAMES: usize = 300;
const MIN_DELAY_MS: u64 = 20;

pub fn meme_exts() -> Vec<&'static str> {
    let mut exts = vec![".gif"];
    exts.extend(convert::VIDEO_EXTS);
    exts.extend(editor::STILL_EXTS);
    exts
}

pub fn has_ext(path: &Path, exts: &[&str]) -> bool {
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
    exts.contains(&ext.as_str())
}

pub fn tmp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("viewshot-meme-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn first_frame(path: &Path, out: &Path) -> Option<RgbaImage> {
    if editor::is_still(path) {
        if let Ok(img) = image::open(path) {
            return Some(img.to_rgba8());
        }
    }
    editor::frame_png(path, 0.0, out).then(|| image::open(out).ok()).flatten().map(|i| i.to_rgba8())
}

pub fn load_picture(path: &Path, tmp: &Path) -> Option<RgbaImage> {
    if let Ok(img) = image::open(path) {
        return Some(img.to_rgba8());
    }
    let tool = convert::ffmpeg()?;
    let out = tmp.join("meme_image.png");
    let ok = Command::new(tool)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(path)
        .args(["-frames:v", "1"])
        .arg(&out)
        .output()
        .is_ok_and(|run| run.status.success());
    ok.then(|| image::open(&out).ok()).flatten().map(|i| i.to_rgba8())
}

pub fn gif_frames(path: &Path) -> Vec<(RgbaImage, Duration)> {
    let Ok(file) = std::fs::File::open(path) else { return Vec::new() };
    let Ok(decoder) = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(file)) else { return Vec::new() };
    decoder
        .into_frames()
        .take(PLAY_FRAMES)
        .map_while(Result::ok)
        .map(|frame| {
            let (num, den) = frame.delay().numer_denom_ms();
            let ms = (num as u64 / den.max(1) as u64).max(MIN_DELAY_MS);
            (shrink(frame.into_buffer(), PLAY_SIDE), Duration::from_millis(ms))
        })
        .collect()
}

fn shrink(img: RgbaImage, side: u32) -> RgbaImage {
    if img.width().max(img.height()) <= side {
        return img;
    }
    let (w, h) = editor::fit(img.width(), img.height(), side);
    image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle)
}

pub fn play_frames(src: &Path, raw: (u32, u32), out: &Path) -> Vec<(RgbaImage, Duration)> {
    if editor::is_gif(src) {
        return gif_frames(src);
    }
    let size = editor::fit(raw.0, raw.1, editor::MEME_GIF_SIDE);
    if editor::preview_gif(src, out, size, editor::PREVIEW_FPS, editor::PREVIEW_MAX_S) {
        gif_frames(out)
    } else {
        Vec::new()
    }
}

pub fn gallery_media(cfg: &Cfg) -> Vec<PathBuf> {
    let exts = meme_exts();
    paths::gallery_photos(cfg).into_iter().map(|p| p.path).filter(|p| has_ext(p, &exts)).take(MEDIA_MAX).collect()
}

pub fn thumbnail(path: &Path) -> Option<RgbaImage> {
    let img = image::open(paths::preview_of(path)).ok()?;
    Some(img.thumbnail(THUMB, THUMB).to_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exts_and_gif_frames() {
        let exts = meme_exts();
        assert!(has_ext(Path::new("/a/B.GIF"), &exts) && has_ext(Path::new("x.webp"), &exts));
        assert!(!has_ext(Path::new("x.txt"), &exts));
        let dir = std::env::temp_dir().join(format!("meme-media-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let gif = dir.join("a.gif");
        {
            let file = std::fs::File::create(&gif).unwrap();
            let mut enc = image::codecs::gif::GifEncoder::new(file);
            for c in [0u8, 255] {
                let img = RgbaImage::from_pixel(800, 400, image::Rgba([c, 0, 0, 255]));
                enc.encode_frame(image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(100, 1))).unwrap();
            }
        }
        let frames = gif_frames(&gif);
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].0.dimensions(), (480, 240));
        assert_eq!(frames[1].1, Duration::from_millis(100));
        assert_eq!(load_picture(&gif, &dir).unwrap().dimensions(), (800, 400));
        assert_eq!(first_frame(&dir.join("missing.png"), &dir.join("o.png")), None);
        std::fs::remove_dir_all(dir).ok();
    }
}
