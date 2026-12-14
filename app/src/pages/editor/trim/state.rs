use super::model::{self, Clip, Pixels, Which, DRAG_START_PX};
use std::path::PathBuf;
use viewshot_core::editor::{self, Info};

pub struct Trim {
    pub clips: Vec<Clip>,
    pub current: Option<usize>,
    pub next_id: u64,
    pub last_moved: Which,
    pub scrub: Option<f64>,
    pub preview: Option<Pixels>,
    pub preview_ticket: u64,
    pub seq_ticket: u64,
    pub playing: bool,
    pub play_busy: bool,
    pub seq: Option<Vec<u64>>,
    pub seq_pos: usize,
    pub frame_i: usize,
    pub playhead: Option<f64>,
    pub row_width: f64,
    pub drag: Option<usize>,
    pub press_x: f64,
    pub dragged: bool,
    pub as_gif: bool,
    pub working: bool,
    pub status: String,
    pub warned: bool,
    pub ffmpeg: bool,
    pub tmp: PathBuf,
}

impl Trim {
    pub fn new(tmp: PathBuf) -> Trim {
        Trim {
            clips: Vec::new(),
            current: None,
            next_id: 0,
            last_moved: Which::Start,
            scrub: None,
            preview: None,
            preview_ticket: 0,
            seq_ticket: 0,
            playing: false,
            play_busy: false,
            seq: None,
            seq_pos: 0,
            frame_i: 0,
            playhead: None,
            row_width: 0.0,
            drag: None,
            press_x: 0.0,
            dragged: false,
            as_gif: true,
            working: false,
            status: String::new(),
            warned: false,
            ffmpeg: viewshot_core::convert::ffmpeg().is_some(),
            tmp,
        }
    }

    pub fn clip(&self) -> Option<&Clip> {
        self.current.and_then(|i| self.clips.get(i))
    }

    pub fn clip_mut(&mut self) -> Option<&mut Clip> {
        self.current.and_then(|i| self.clips.get_mut(i))
    }

    pub fn clip_by_id(&mut self, id: u64) -> Option<&mut Clip> {
        self.clips.iter_mut().find(|c| c.id == id)
    }

    pub fn multi(&self) -> bool {
        self.clips.len() >= 2
    }

    pub fn total(&self) -> f64 {
        self.clips.iter().map(Clip::keep).sum()
    }

    pub fn too_long(&self) -> bool {
        self.multi() && model::too_long(self.total(), self.as_gif)
    }

    pub fn add(&mut self, path: PathBuf, info: &Info) -> u64 {
        if self.clips.is_empty() {
            self.as_gif = editor::is_gif(&path);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.clips.push(Clip::new(id, path, info));
        id
    }

    pub fn clear(&mut self) {
        self.clips.clear();
        self.current = None;
    }

    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.clips.len() || self.current == Some(index) {
            return false;
        }
        self.current = Some(index);
        self.scrub = None;
        self.last_moved = Which::Start;
        self.playhead = None;
        true
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        self.clips.swap(a, b);
        if self.current == Some(a) {
            self.current = Some(b);
        } else if self.current == Some(b) {
            self.current = Some(a);
        }
    }

    pub fn move_current(&mut self, step: i32) {
        let Some(i) = self.current else { return };
        let new = i as i64 + step as i64;
        if new >= 0 && (new as usize) < self.clips.len() {
            self.swap(i, new as usize);
        }
    }

    pub fn remove_current(&mut self) -> Option<usize> {
        let i = self.current.filter(|i| *i < self.clips.len())?;
        self.clips.remove(i);
        self.current = None;
        if self.clips.is_empty() {
            self.preview = None;
            self.playhead = None;
            return None;
        }
        Some(i.min(self.clips.len() - 1))
    }

    pub fn set_time(&mut self, which: Which, t: f64) {
        if let Some(clip) = self.clip_mut() {
            clip.set_time(which, t);
            self.last_moved = which;
            self.scrub = None;
        }
    }

    pub fn step_time(&mut self, which: Which, dir: i32) {
        if let Some(clip) = self.clip() {
            let t = clip.time(which) + model::frame_step(clip.fps) * dir as f64;
            self.set_time(which, t);
        }
    }

    pub fn boxes(&self) -> (Vec<(f64, f64)>, f64) {
        let keeps: Vec<f64> = self.clips.iter().map(Clip::keep).collect();
        model::boxes(self.row_width, &keeps)
    }

    pub fn press(&mut self, index: usize, x: f64) {
        self.drag = Some(index);
        self.press_x = x;
        self.dragged = false;
    }

    pub fn drag_to(&mut self, x: f64) -> bool {
        let Some(i) = self.drag else { return false };
        if !self.dragged && (x - self.press_x).abs() < DRAG_START_PX {
            return false;
        }
        self.dragged = true;
        let (boxes, _) = self.boxes();
        match model::drag_target(&boxes, i, x) {
            Some(j) => {
                self.swap(i, j);
                self.drag = Some(j);
                true
            }
            None => false,
        }
    }

    pub fn preview_time(&self) -> Option<(PathBuf, f64)> {
        let clip = self.clip()?;
        let t = match (self.scrub, self.last_moved) {
            (Some(t), _) => t.min((clip.length - 0.05).max(0.0)),
            (None, Which::End) => (clip.end - 0.05).max(0.0),
            (None, Which::Start) => clip.start,
        };
        Some((clip.path.clone(), t))
    }

    pub fn check_length(&mut self, too_long_text: impl FnOnce(u32) -> String) {
        if self.too_long() {
            self.status = too_long_text(editor::limit_s(self.as_gif));
            self.warned = true;
        } else if self.warned {
            self.status.clear();
            self.warned = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(duration: f64) -> Info {
        Info { duration, w: 320, h: 240, fps: 10.0 }
    }

    fn trim_with(lengths: &[f64]) -> Trim {
        let mut t = Trim::new(PathBuf::from("/tmp"));
        for (i, l) in lengths.iter().enumerate() {
            t.add(PathBuf::from(format!("/v/c{i}.mp4")), &info(*l));
        }
        t
    }

    #[test]
    fn first_clip_sets_output_kind() {
        let mut t = Trim::new(PathBuf::from("/tmp"));
        t.add(PathBuf::from("/v/a.mp4"), &info(2.0));
        assert!(!t.as_gif);
        t.as_gif = true;
        t.add(PathBuf::from("/v/b.mp4"), &info(2.0));
        assert!(t.as_gif);
    }

    #[test]
    fn reorder_keeps_selection() {
        let mut t = trim_with(&[1.0, 2.0, 3.0]);
        assert!(t.select(0));
        assert!(!t.select(0));
        t.move_current(1);
        assert_eq!(t.current, Some(1));
        assert_eq!(t.clips[1].name, "c0.mp4");
        t.move_current(5);
        assert_eq!(t.current, Some(1));
        t.swap(0, 1);
        assert_eq!(t.current, Some(0));
    }

    #[test]
    fn remove_selects_neighbour() {
        let mut t = trim_with(&[1.0, 2.0]);
        t.select(1);
        assert_eq!(t.remove_current(), Some(0));
        t.select(0);
        assert_eq!(t.remove_current(), None);
        assert!(t.clips.is_empty() && t.current.is_none());
    }

    #[test]
    fn steps_by_one_frame() {
        let mut t = trim_with(&[2.0]);
        t.select(0);
        t.step_time(Which::Start, 1);
        assert_eq!(t.clips[0].start, 0.1);
        t.step_time(Which::End, -1);
        assert_eq!(t.clips[0].end, 1.9);
        assert_eq!(t.last_moved, Which::End);
        assert!((t.preview_time().unwrap().1 - 1.85).abs() < 1e-9);
        t.scrub = Some(5.0);
        assert!((t.preview_time().unwrap().1 - 1.95).abs() < 1e-9);
    }

    #[test]
    fn drag_reorders_after_threshold() {
        let mut t = trim_with(&[1.0, 1.0, 1.0]);
        t.row_width = 400.0;
        t.select(0);
        t.press(0, 20.0);
        assert!(!t.drag_to(25.0));
        let (boxes, _) = t.boxes();
        assert!(t.drag_to(boxes[1].0 + boxes[1].1 / 2.0 + 1.0));
        assert_eq!(t.drag, Some(1));
        assert_eq!(t.current, Some(1));
    }

    #[test]
    fn too_long_warning_comes_and_goes() {
        let mut t = trim_with(&[40.0, 30.0]);
        t.as_gif = true;
        t.check_length(|m| format!("max {m}"));
        assert_eq!(t.status, "max 60");
        t.as_gif = false;
        t.check_length(|m| format!("max {m}"));
        assert!(t.status.is_empty());
    }
}
