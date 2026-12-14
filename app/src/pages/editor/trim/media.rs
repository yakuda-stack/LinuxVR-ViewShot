use super::model::{Frame, Pixels};
use image::codecs::gif::GifDecoder;
use image::imageops::FilterType;
use image::{AnimationDecoder, RgbaImage};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use viewshot_core::editor;

pub const BIG_W: u32 = 480;
pub const PLAY_MAX_W: u32 = 360;
pub const PLAY_MAX_FRAMES: usize = 300;
pub const MIN_DELAY_MS: f64 = 20.0;

pub fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("viewshot-editor-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok();
    dir
}

pub fn pixels(img: &RgbaImage) -> Pixels {
    Pixels::clone_from_slice(img.as_raw(), img.width(), img.height())
}

pub fn load_png(path: &Path) -> Option<Pixels> {
    image::open(path).ok().map(|img| pixels(&img.to_rgba8()))
}

fn gif_frames(path: &Path) -> Option<image::Frames<'static>> {
    let file = File::open(path).ok()?;
    GifDecoder::new(BufReader::new(file)).ok().map(|d| d.into_frames())
}

fn shrink(img: RgbaImage, max_w: u32) -> RgbaImage {
    if img.width() <= max_w {
        return img;
    }
    let h = ((img.height() as f64 * max_w as f64 / img.width() as f64).round() as u32).max(1);
    image::imageops::resize(&img, max_w, h, FilterType::Triangle)
}

pub fn load_frames(path: &Path, max_w: u32, max_frames: usize) -> Vec<Frame> {
    let Some(count) = gif_frames(path).map(|frames| frames.count()) else { return Vec::new() };
    let step = count.div_ceil(max_frames.max(1)).max(1);
    let Some(frames) = gif_frames(path) else { return Vec::new() };
    let mut out = Vec::new();
    let mut t = 0.0;
    for (i, frame) in frames.enumerate() {
        let Ok(frame) = frame else { break };
        let (num, den) = frame.delay().numer_denom_ms();
        let mut delay = num as f64 / den.max(1) as f64;
        if delay < MIN_DELAY_MS {
            delay = 100.0;
        }
        if i % step == 0 {
            out.push(Frame { pixels: pixels(&shrink(frame.into_buffer(), max_w)), t });
        }
        t += delay / 1000.0;
    }
    out
}

pub fn play_frames(src: &Path, length: f64, out: &Path) -> Vec<Frame> {
    if editor::is_gif(src) {
        return load_frames(src, PLAY_MAX_W, PLAY_MAX_FRAMES);
    }
    let Ok(info) = editor::probe(src) else { return Vec::new() };
    let size = editor::fit(info.w, info.h, BIG_W);
    if !editor::preview_gif(src, out, size, editor::trim_preview_fps(length), length + 1.0) {
        return Vec::new();
    }
    load_frames(out, PLAY_MAX_W, PLAY_MAX_FRAMES)
}

pub fn strip(src: &Path, length: f64, out: &Path) -> Option<Pixels> {
    editor::filmstrip(src, out, length).then(|| load_png(out)).flatten()
}

pub fn frame(src: &Path, t: f64, out: &Path) -> Option<Pixels> {
    editor::frame_png(src, t, out).then(|| load_png(out)).flatten()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::process::Command;

    pub fn make_clip(dir: &Path, name: &str, seconds: u32) -> PathBuf {
        let out = dir.join(name);
        let ok = Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i"])
            .arg(format!("testsrc=duration={seconds}:size=160x90:rate=10"))
            .arg(&out)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        assert!(ok, "ffmpeg");
        out
    }

    pub fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("viewshot-trim-test-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn gif_frames_have_times() {
        let dir = test_dir("frames");
        let gif = make_clip(&dir, "a.gif", 2);
        let frames = load_frames(&gif, 100, 300);
        assert!(frames.len() >= 15, "{}", frames.len());
        assert_eq!(frames[0].t, 0.0);
        assert!((frames[1].t - 0.1).abs() < 0.011);
        assert_eq!(frames[0].pixels.width(), 100);
        let few = load_frames(&gif, 360, 5);
        assert!(few.len() <= 5 && few.len() >= 4);
        assert!(few[1].t > 0.3);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn video_preview_strip_and_frame() {
        let dir = test_dir("media");
        let vid = make_clip(&dir, "a.mp4", 3);
        let frames = play_frames(&vid, 3.0, &dir.join("play.gif"));
        assert!(frames.len() >= 20);
        let strip = strip(&vid, 3.0, &dir.join("strip.png")).unwrap();
        assert_eq!(strip.height(), editor::STRIP_H);
        assert!(strip.width() > strip.height() * 10);
        let pic = frame(&vid, 1.0, &dir.join("f.png")).unwrap();
        assert_eq!((pic.width(), pic.height()), (160, 90));
        assert!(load_png(&dir.join("missing.png")).is_none());
        std::fs::remove_dir_all(&dir).ok();
    }
}
