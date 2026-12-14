use super::state::{background, display_name, with, Gallery};
use super::thumbs::{to_image, Buffer};
use image::AnimationDecoder;
use slint::{Timer, TimerMode};
use std::path::Path;
use std::time::Duration;
use viewshot_core::{actions, paths};

const MAX_SIDE: u32 = 2560;
const GIF_SIDE: u32 = 1280;
const GIF_BUDGET: usize = 768 * 1024 * 1024;

pub enum Loaded {
    Still(Buffer),
    Gif(Vec<(Buffer, Duration)>),
    Failed,
}

#[derive(Default)]
pub struct Viewer {
    generation: u64,
    frames: Vec<(slint::Image, Duration)>,
    frame: usize,
    timer: Timer,
}

fn buffer_of(img: image::RgbaImage, side: u32) -> Buffer {
    let img = if img.width() > side || img.height() > side {
        image::DynamicImage::ImageRgba8(img).resize(side, side, image::imageops::FilterType::Triangle).to_rgba8()
    } else {
        img
    };
    Buffer::clone_from_slice(img.as_raw(), img.width(), img.height())
}

pub fn decode_still(path: &Path) -> Option<Buffer> {
    let img = image::ImageReader::open(paths::preview_of(path)).ok()?.with_guessed_format().ok()?.decode().ok()?;
    Some(buffer_of(img.to_rgba8(), MAX_SIDE))
}

pub fn decode_gif(path: &Path) -> Vec<(Buffer, Duration)> {
    let Ok(file) = std::fs::File::open(path) else { return Vec::new() };
    let Ok(decoder) = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(file)) else { return Vec::new() };
    let mut frames = Vec::new();
    let mut bytes = 0;
    for frame in decoder.into_frames() {
        let Ok(frame) = frame else { break };
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = num / den.max(1);
        let buffer = buffer_of(frame.into_buffer(), GIF_SIDE);
        bytes += buffer.as_bytes().len();
        frames.push((buffer, Duration::from_millis(if ms < 20 { 100 } else { ms as u64 })));
        if bytes > GIF_BUDGET {
            break;
        }
    }
    frames
}

pub fn load(path: &Path) -> Loaded {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif")) {
        let mut frames = decode_gif(path);
        if frames.len() > 1 {
            return Loaded::Gif(frames);
        }
        if let Some((buffer, _)) = frames.pop() {
            return Loaded::Still(buffer);
        }
    }
    decode_still(path).map(Loaded::Still).unwrap_or(Loaded::Failed)
}

impl Gallery {
    pub fn show_photo(&mut self, index: usize) {
        let Some(photo) = self.photos.get(index).cloned() else { return };
        self.current = index;
        self.viewer.generation += 1;
        self.viewer.frames.clear();
        self.viewer.timer.stop();
        let preview = self.thumb_key(index).and_then(|k| self.thumbs.get(&k)).unwrap_or_default();
        let total = self.photos.len();
        self.ui(|s| {
            s.set_viewer_name(display_name(&photo.path).into());
            s.set_viewer_path(photo.path.to_string_lossy().to_string().into());
            s.set_current(index as i32);
            s.set_total(total as i32);
            s.set_year(photo.month.0);
            s.set_month(photo.month.1 as i32);
            s.set_photo(preview);
            s.set_photo_loading(true);
            s.set_page(1);
        });
        self.sync_viewer();
        let generation = self.viewer.generation;
        let path = photo.path.clone();
        background(move || load(&path), move |g, loaded| g.photo_loaded(generation, loaded));
    }

    pub fn photo_loaded(&mut self, generation: u64, loaded: Loaded) {
        if generation != self.viewer.generation {
            return;
        }
        self.ui(|s| s.set_photo_loading(false));
        match loaded {
            Loaded::Still(buffer) => {
                let image = to_image(buffer);
                self.ui(|s| s.set_photo(image));
            }
            Loaded::Gif(frames) => {
                self.viewer.frames = frames.into_iter().map(|(b, d)| (to_image(b), d)).collect();
                self.viewer.frame = 0;
                self.gif_frame(generation);
            }
            Loaded::Failed => self.ui(|s| s.set_photo(slint::Image::default())),
        }
    }

    fn gif_frame(&mut self, generation: u64) {
        if generation != self.viewer.generation || self.viewer.frames.is_empty() {
            return;
        }
        let (image, delay) = self.viewer.frames[self.viewer.frame % self.viewer.frames.len()].clone();
        self.viewer.frame = (self.viewer.frame + 1) % self.viewer.frames.len();
        self.ui(|s| s.set_photo(image));
        self.viewer.timer.start(TimerMode::SingleShot, delay, move || with(move |g| g.gif_frame(generation)));
    }

    pub fn step(&mut self, direction: i32) {
        if self.page() != 1 {
            return;
        }
        let new = self.current as i64 + direction as i64;
        if new >= 0 && (new as usize) < self.photos.len() {
            self.show_photo(new as usize);
        }
    }

    pub fn show_grid(&mut self) {
        self.viewer.generation += 1;
        self.viewer.frames.clear();
        self.viewer.timer.stop();
        self.ui(|s| {
            s.set_page(0);
            s.set_photo(slint::Image::default());
        });
    }

    pub fn sync_viewer(&self) {
        let Some(photo) = self.photo() else { return };
        let links = actions::saved_links(&photo);
        let is_gif = photo.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif"));
        let busy = &self.busy;
        self.ui(|s| {
            s.set_upload_busy(busy.uploading.contains(&photo));
            s.set_has_links(links.is_some());
            s.set_check_busy(busy.checking.contains(&photo));
            s.set_is_gif(is_gif);
            s.set_compress_busy(busy.compressing.contains(&photo));
            s.set_can_edit(is_gif || paths::is_video(&photo));
            if let Some((view, delete)) = &links {
                s.set_link_view(view.into());
                s.set_link_delete(delete.into());
            }
        });
    }
}

#[cfg(test)]
impl Gallery {
    pub fn show_photo_now(&mut self, index: usize) {
        self.show_photo(index);
        let path = self.photos[index].path.clone();
        self.photo_loaded(self.viewer.generation, load(&path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gif_frames_and_still_fallback() {
        let dir = std::env::temp_dir().join(format!("viewshot-gallery-gif-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let gif = dir.join("anim.gif");
        {
            let file = std::fs::File::create(&gif).unwrap();
            let mut enc = image::codecs::gif::GifEncoder::new(file);
            let frames = (0..3u8).map(|i| {
                let img = image::RgbaImage::from_pixel(8, 6, image::Rgba([i * 80, 0, 0, 255]));
                image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(50, 1))
            });
            enc.encode_frames(frames).unwrap();
        }
        let frames = decode_gif(&gif);
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0].1, Duration::from_millis(50));
        assert!(matches!(load(&gif), Loaded::Gif(f) if f.len() == 3));
        let png = dir.join("big.png");
        image::RgbaImage::new(3000, 100).save(&png).unwrap();
        match load(&png) {
            Loaded::Still(b) => assert_eq!((b.width(), b.height()), (2560, 85)),
            _ => panic!("still"),
        }
        assert!(matches!(load(&dir.join("missing.png")), Loaded::Failed));
        std::fs::remove_dir_all(&dir).ok();
    }
}

