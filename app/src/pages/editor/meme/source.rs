use std::path::PathBuf;
use viewshot_core::editor;

pub const CROP_MIN: u32 = 16;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Cut {
    pub top: u32,
    pub bottom: u32,
    pub left: u32,
    pub right: u32,
}

impl Cut {
    pub fn any(&self) -> bool {
        self.top + self.bottom + self.left + self.right > 0
    }
}

pub struct Source {
    pub path: PathBuf,
    pub raw: (u32, u32),
    pub rot: i32,
    pub src_size: (u32, u32),
    pub cut: Cut,
    pub length_text: String,
}

impl Source {
    pub fn new(path: PathBuf, info: &editor::Info) -> Source {
        let raw = (if info.w == 0 { 480 } else { info.w }, if info.h == 0 { 270 } else { info.h });
        let length_text = if editor::is_still(&path) { String::new() } else { format!("  ·  {:.1} s", info.duration) };
        Source { path, raw, rot: 0, src_size: raw, cut: Cut::default(), length_text }
    }

    pub fn is_gif(&self) -> bool {
        editor::is_gif(&self.path)
    }

    pub fn is_still(&self) -> bool {
        editor::is_still(&self.path)
    }

    pub fn crop_box(&self) -> (u32, u32, u32, u32) {
        let (sw, sh) = self.src_size;
        let c = self.cut;
        let w = CROP_MIN.max(sw.saturating_sub(c.left + c.right));
        let h = CROP_MIN.max(sh.saturating_sub(c.top + c.bottom));
        (c.left.min(sw.saturating_sub(w)), c.top.min(sh.saturating_sub(h)), w, h)
    }

    pub fn out_size(&self) -> (u32, u32) {
        let (_, _, w, h) = self.crop_box();
        editor::meme_size(w, h, self.is_gif())
    }

    pub fn full_size(&self) -> (u32, u32) {
        editor::meme_size(self.src_size.0, self.src_size.1, self.is_gif())
    }

    pub fn rotate(&mut self, step: i32) {
        self.rot = (self.rot + step).rem_euclid(360);
        let (w, h) = self.raw;
        self.src_size = if matches!(self.rot, 90 | 270) { (h, w) } else { (w, h) };
        self.cut = Cut::default();
    }

    pub fn name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    pub fn suffix(&self, plain: bool) -> &'static str {
        let cropped = self.cut.any();
        if !plain || (!cropped && self.rot == 0) {
            "_meme"
        } else if self.rot == 0 {
            "_crop"
        } else if !cropped {
            "_rot"
        } else {
            "_edit"
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pin {
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
    Move,
}

impl Pin {
    const EDGES: [Pin; 8] =
        [Pin::TopLeft, Pin::Top, Pin::TopRight, Pin::Right, Pin::BottomRight, Pin::Bottom, Pin::BottomLeft, Pin::Left];

    fn has(self, side: char) -> bool {
        let sides = match self {
            Pin::TopLeft => "tl",
            Pin::Top => "t",
            Pin::TopRight => "tr",
            Pin::Right => "r",
            Pin::BottomRight => "br",
            Pin::Bottom => "b",
            Pin::BottomLeft => "bl",
            Pin::Left => "l",
            Pin::Move => "",
        };
        sides.contains(side)
    }

    pub fn cursor(self) -> i32 {
        match self {
            Pin::TopLeft | Pin::BottomRight => 2,
            Pin::TopRight | Pin::BottomLeft => 3,
            Pin::Top | Pin::Bottom => 4,
            Pin::Left | Pin::Right => 5,
            Pin::Move => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

pub struct CropFrame {
    pub w: f32,
    pub h: f32,
    pub rect: Frame,
    pub min: f32,
    pub before: Cut,
    drag: Option<(Pin, (f32, f32), Frame)>,
}

impl CropFrame {
    pub fn open(src: &Source) -> CropFrame {
        let (fw, fh) = src.full_size();
        let (sw, sh) = src.src_size;
        let (fx, fy) = (fw as f32 / sw as f32, fh as f32 / sh as f32);
        let (x, y, w, h) = src.crop_box();
        let (x, y, w, h) = (x as f32 * fx, y as f32 * fy, w as f32 * fx, h as f32 * fy);
        CropFrame {
            w: fw as f32,
            h: fh as f32,
            rect: Frame { left: x, top: y, right: x + w, bottom: y + h },
            min: CROP_MIN as f32 * fx,
            before: src.cut,
            drag: None,
        }
    }

    pub fn pin_size(&self) -> f32 {
        (self.w.min(self.h) * 0.04).max(8.0)
    }

    pub fn pins(&self) -> [(Pin, (f32, f32)); 8] {
        let r = self.rect;
        let (cx, cy) = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
        let spots = [
            (r.left, r.top),
            (cx, r.top),
            (r.right, r.top),
            (r.right, cy),
            (r.right, r.bottom),
            (cx, r.bottom),
            (r.left, r.bottom),
            (r.left, cy),
        ];
        std::array::from_fn(|i| (Pin::EDGES[i], spots[i]))
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<Pin> {
        let grab = self.pin_size();
        if let Some((pin, _)) = self.pins().into_iter().find(|(_, p)| (x - p.0).abs() <= grab && (y - p.1).abs() <= grab) {
            return Some(pin);
        }
        let r = self.rect;
        (x >= r.left && x <= r.right && y >= r.top && y <= r.bottom).then_some(Pin::Move)
    }

    pub fn press(&mut self, x: f32, y: f32) -> bool {
        self.drag = self.hit(x, y).map(|pin| (pin, (x, y), self.rect));
        self.drag.is_some()
    }

    pub fn drag_to(&mut self, x: f32, y: f32) -> bool {
        let Some((pin, start, old)) = self.drag else { return false };
        self.move_pin(pin, old, x - start.0, y - start.1);
        true
    }

    pub fn release(&mut self) {
        self.drag = None;
    }

    pub fn move_pin(&mut self, pin: Pin, old: Frame, dx: f32, dy: f32) {
        let Frame { mut left, mut top, mut right, mut bottom } = old;
        let m = self.min;
        if pin == Pin::Move {
            let dx = dx.min(self.w - right).max(-left);
            let dy = dy.min(self.h - bottom).max(-top);
            left += dx;
            right += dx;
            top += dy;
            bottom += dy;
        } else {
            if pin.has('l') {
                left = (left + dx).min(right - m).max(0.0);
            }
            if pin.has('r') {
                right = (right + dx).max(left + m).min(self.w);
            }
            if pin.has('t') {
                top = (top + dy).min(bottom - m).max(0.0);
            }
            if pin.has('b') {
                bottom = (bottom + dy).max(top + m).min(self.h);
            }
        }
        self.rect = Frame { left, top, right, bottom };
    }

    pub fn reset(&mut self) {
        self.rect = Frame { left: 0.0, top: 0.0, right: self.w, bottom: self.h };
    }

    pub fn cut(&self, src_size: (u32, u32)) -> Cut {
        let (sw, sh) = (src_size.0 as f32, src_size.1 as f32);
        let r = self.rect;
        let px = |v: f32| v.round().max(0.0) as u32;
        Cut {
            top: px(r.top * sh / self.h),
            bottom: px((self.h - r.bottom) * sh / self.h),
            left: px(r.left * sw / self.w),
            right: px((self.w - r.right) * sw / self.w),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(name: &str, w: u32, h: u32) -> Source {
        Source::new(PathBuf::from(name), &editor::Info { duration: 2.0, w, h, fps: 10.0 })
    }

    #[test]
    fn crop_box_rotation_and_suffix() {
        let mut s = src("/x/a.gif", 1280, 720);
        assert_eq!(s.out_size(), (640, 360));
        assert_eq!(s.length_text, "  ·  2.0 s");
        s.cut = Cut { top: 100, bottom: 20, left: 0, right: 1270 };
        assert_eq!(s.crop_box(), (0, 100, 16, 600));
        assert_eq!(s.suffix(true), "_crop");
        assert_eq!(s.suffix(false), "_meme");
        s.rotate(90);
        assert_eq!((s.src_size, s.cut), ((720, 1280), Cut::default()));
        assert_eq!(s.suffix(true), "_rot");
        s.rotate(-90);
        assert_eq!(s.rot, 0);
        assert_eq!(src("/x/b.png", 100, 50).length_text, "");
    }

    #[test]
    fn frame_pins_stay_inside_and_give_cut() {
        let s = src("/x/a.mp4", 1920, 1080);
        let mut f = CropFrame::open(&s);
        assert_eq!((f.w, f.h), (1920.0, 1080.0));
        assert_eq!(f.hit(0.0, 0.0), Some(Pin::TopLeft));
        assert_eq!(f.hit(960.0, 540.0), Some(Pin::Move));
        assert!(f.press(960.0, 0.0));
        f.drag_to(960.0, 100.0);
        f.release();
        assert_eq!(f.cut(s.src_size), Cut { top: 100, ..Cut::default() });
        f.press(500.0, 500.0);
        f.drag_to(-400.0, 2000.0);
        assert_eq!(f.rect, Frame { left: 0.0, top: 100.0, right: 1920.0, bottom: 1080.0 });
        f.move_pin(Pin::Left, f.rect, 5000.0, 0.0);
        assert_eq!(f.rect.left, 1920.0 - 16.0);
        f.reset();
        assert!(!f.cut(s.src_size).any());
    }
}
