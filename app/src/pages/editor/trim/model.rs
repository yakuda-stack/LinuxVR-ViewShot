use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::path::PathBuf;
use std::rc::Rc;
use viewshot_core::editor::{self, Info, MIN_LEN_S, TRIM_DECIMALS};

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

pub const CLIP_MIN_W: f64 = 84.0;
pub const CLIP_GAP: f64 = 6.0;
pub const ADD_W: f64 = 64.0;
pub const ROW_PAD: f64 = 6.0;
pub const DRAG_START_PX: f64 = 8.0;

#[derive(Clone)]
pub struct Frame {
    pub pixels: Pixels,
    pub t: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    Start,
    End,
}

impl Which {
    pub fn parse(text: &str) -> Which {
        if text == "end" {
            Which::End
        } else {
            Which::Start
        }
    }
}

pub struct Clip {
    pub id: u64,
    pub path: PathBuf,
    pub name: String,
    pub length: f64,
    pub fps: f64,
    pub start: f64,
    pub end: f64,
    pub strip: Option<Pixels>,
    pub frames: Option<Rc<Vec<Frame>>>,
}

impl Clip {
    pub fn new(id: u64, path: PathBuf, info: &Info) -> Clip {
        let length = round_t(info.duration);
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        Clip { id, path, name, length, fps: info.fps, start: 0.0, end: length, strip: None, frames: None }
    }

    pub fn keep(&self) -> f64 {
        self.end - self.start
    }

    pub fn label(&self, index: usize) -> String {
        format!("{}. {}  ·  {:.2} s", index + 1, self.name, self.keep())
    }

    pub fn set_time(&mut self, which: Which, t: f64) {
        let t = round_t(t.clamp(0.0, self.length));
        match which {
            Which::Start => {
                self.start = t;
                if self.end - self.start < MIN_LEN_S - 1e-9 {
                    self.end = round_t((self.start + MIN_LEN_S).min(self.length));
                    self.start = round_t(self.start.min((self.end - MIN_LEN_S).max(0.0)));
                }
            }
            Which::End => {
                self.end = t;
                if self.end - self.start < MIN_LEN_S - 1e-9 {
                    self.start = round_t((self.end - MIN_LEN_S).max(0.0));
                    self.end = round_t(self.end.max((self.start + MIN_LEN_S).min(self.length)));
                }
            }
        }
    }

    pub fn time(&self, which: Which) -> f64 {
        match which {
            Which::Start => self.start,
            Which::End => self.end,
        }
    }
}

pub fn round_t(t: f64) -> f64 {
    let scale = 10f64.powi(TRIM_DECIMALS as i32);
    (t * scale).round() / scale
}

pub fn frame_step(fps: f64) -> f64 {
    if fps <= 0.0 || fps > 1000.0 {
        return 0.1;
    }
    round_t(1.0 / fps).max(0.01)
}

pub fn parse_time(text: &str) -> Option<f64> {
    let text = text.trim().trim_end_matches('s').trim().replace(',', ".");
    text.parse::<f64>().ok().filter(|t| t.is_finite())
}

pub fn frame_at(frames: &[Frame], t: f64) -> usize {
    frames.iter().take_while(|f| f.t <= t + 1e-6).count().saturating_sub(1)
}

pub fn boxes(width: f64, keeps: &[f64]) -> (Vec<(f64, f64)>, f64) {
    let area_w = width - 2.0 * ROW_PAD;
    let free = area_w - ADD_W - CLIP_GAP * keeps.len() as f64;
    let keeps: Vec<f64> = keeps.iter().map(|k| k.max(0.01)).collect();
    let total: f64 = keeps.iter().sum::<f64>().max(1e-9);
    let mut widths: Vec<f64> = keeps.iter().map(|k| CLIP_MIN_W.max(free * k / total)).collect();
    let sum: f64 = widths.iter().sum();
    if !widths.is_empty() && sum > free && free > 0.0 {
        let scale = free / sum;
        widths = widths.iter().map(|w| (w * scale).max(40.0)).collect();
    }
    let mut x = ROW_PAD;
    let mut out = Vec::with_capacity(widths.len());
    for w in widths {
        out.push((x, w));
        x += w + CLIP_GAP;
    }
    (out, x)
}

pub fn drag_target(boxes: &[(f64, f64)], index: usize, x: f64) -> Option<usize> {
    let center = |i: usize| boxes[i].0 + boxes[i].1 / 2.0;
    if index + 1 < boxes.len() && x > center(index + 1) {
        Some(index + 1)
    } else if index > 0 && index < boxes.len() && x < center(index - 1) {
        Some(index - 1)
    } else {
        None
    }
}

pub fn too_long(total: f64, as_gif: bool) -> bool {
    total > editor::limit_s(as_gif) as f64 + 0.05
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(length: f64) -> Clip {
        Clip::new(1, PathBuf::from("/x/a.mp4"), &Info { duration: length, w: 640, h: 360, fps: 30.0 })
    }

    fn frames(times: &[f64]) -> Vec<Frame> {
        times.iter().map(|&t| Frame { pixels: Pixels::new(1, 1), t }).collect()
    }

    #[test]
    fn step_follows_fps() {
        assert_eq!(frame_step(10.0), 0.1);
        assert_eq!(frame_step(30.0), 0.03);
        assert_eq!(frame_step(0.0), 0.1);
        assert_eq!(frame_step(5000.0), 0.1);
        assert_eq!(frame_step(240.0), 0.01);
    }

    #[test]
    fn times_keep_min_length_and_range() {
        let mut c = clip(5.004);
        assert_eq!(c.length, 5.0);
        c.set_time(Which::Start, 2.0);
        c.set_time(Which::End, 1.0);
        assert_eq!((c.start, c.end), (0.9, 1.0));
        c.set_time(Which::Start, 3.0);
        assert_eq!((c.start, c.end), (3.0, 3.1));
        c.set_time(Which::Start, 9.0);
        assert_eq!((c.start, c.end), (4.9, 5.0));
        c.set_time(Which::End, -2.0);
        assert_eq!((c.start, c.end), (0.0, 0.1));
        c.set_time(Which::End, 2.345);
        assert_eq!(c.end, 2.35);
        assert_eq!(c.label(0), "1. a.mp4  ·  2.35 s");
    }

    #[test]
    fn parse_accepts_comma_and_suffix() {
        assert_eq!(parse_time("1,25 s"), Some(1.25));
        assert_eq!(parse_time(" 3.5"), Some(3.5));
        assert_eq!(parse_time("x"), None);
        assert_eq!(parse_time(""), None);
    }

    #[test]
    fn frame_lookup() {
        let f = frames(&[0.0, 0.1, 0.2, 0.3]);
        assert_eq!(frame_at(&f, 0.0), 0);
        assert_eq!(frame_at(&f, 0.15), 1);
        assert_eq!(frame_at(&f, 0.2), 2);
        assert_eq!(frame_at(&f, 9.0), 3);
        assert_eq!(frame_at(&[], 1.0), 0);
    }

    #[test]
    fn boxes_share_width_by_kept_time() {
        let (b, add) = boxes(1000.0, &[]);
        assert!(b.is_empty());
        assert_eq!(add, 6.0);
        let (b, add) = boxes(1000.0, &[3.0, 1.0]);
        let free = 1000.0 - 12.0 - ADD_W - 2.0 * CLIP_GAP;
        assert!((b[0].1 - free * 0.75).abs() < 1e-6);
        assert!((b[1].1 - free * 0.25).abs() < 1e-6);
        assert!((add + ADD_W - (1000.0 - 6.0)).abs() < 1e-6);
        let (b, _) = boxes(1000.0, &[100.0, 0.5]);
        assert!(b[1].1 >= 40.0 && b[1].1 < CLIP_MIN_W);
        let (b, _) = boxes(300.0, &[1.0; 8]);
        assert!(b.iter().all(|(_, w)| *w == 40.0));
    }

    #[test]
    fn drag_swaps_past_neighbour_center() {
        let b = [(6.0, 100.0), (112.0, 100.0), (218.0, 100.0)];
        assert_eq!(drag_target(&b, 0, 150.0), None);
        assert_eq!(drag_target(&b, 0, 170.0), Some(1));
        assert_eq!(drag_target(&b, 2, 150.0), Some(1));
        assert_eq!(drag_target(&b, 1, 30.0), Some(0));
        assert_eq!(drag_target(&b, 2, 400.0), None);
    }

    #[test]
    fn limits() {
        assert!(!too_long(60.04, true));
        assert!(too_long(60.1, true));
        assert!(!too_long(200.0, false));
    }
}
