use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const PROBE: (u32, u32) = (256, 32);
pub const PROBE_BYTES: usize = PROBE.0 as usize * PROBE.1 as usize * 4;
const MAX_CROP: f32 = 0.25;
const BLACK: u8 = 2;
const BRIGHT: u8 = 10;
const SAME: f32 = 2.5 / PROBE.0 as f32;
const GROW_AFTER: u32 = 3;
const SHRINK_AFTER: Duration = Duration::from_secs(2);

pub type Crop = [f32; 2];

fn edge(rows: &[u8], from_right: bool) -> Option<f32> {
    let width = PROBE.0 as usize;
    let limit = (width as f32 * MAX_CROP) as usize;
    let mut runs: Vec<usize> = rows
        .chunks_exact(width * 4)
        .filter_map(|row| {
            let light = |i: usize| {
                let x = if from_right { width - 1 - i } else { i };
                row[x * 4..x * 4 + 3].iter().copied().max().unwrap_or(0)
            };
            let run = (0..=limit).find(|i| light(*i) > BLACK)?;
            (light(run).max(light(run + 1)) >= BRIGHT).then_some(run)
        })
        .collect();
    if runs.len() < PROBE.1 as usize / 4 {
        return None;
    }
    runs.sort_unstable();
    let middle = runs[runs.len() / 2];
    let near: Vec<usize> = runs.iter().copied().filter(|r| r.abs_diff(middle) <= 1).collect();
    if near.len() * 4 < runs.len() * 3 {
        return None;
    }
    let run = near.last().copied().unwrap_or(0);
    Some(if run == 0 { 0.0 } else { (run + 1) as f32 / width as f32 })
}

pub fn measure(rows: &[u8]) -> [Option<f32>; 2] {
    [edge(rows, false), edge(rows, true)]
}

#[derive(Clone, Copy, Default)]
struct Track {
    now: f32,
    grow: (u32, f32),
    shrink: Option<(Instant, f32)>,
}

impl Track {
    fn update(&mut self, seen: Option<f32>, at: Instant) -> bool {
        let Some(seen) = seen else { return false };
        let before = self.now;
        if seen > self.now + SAME || (self.now == 0.0 && seen > 0.0) {
            self.shrink = None;
            self.grow = if self.grow.0 == 0 { (1, seen) } else { (self.grow.0 + 1, self.grow.1.min(seen)) };
            if self.grow.0 >= GROW_AFTER {
                self.now = self.grow.1;
                self.grow = (0, 0.0);
            }
        } else if seen < self.now - SAME || (self.now > 0.0 && seen == 0.0) {
            self.grow = (0, 0.0);
            let (since, most) = self.shrink.map_or((at, seen), |(t, m)| (t, m.max(seen)));
            self.shrink = Some((since, most));
            if at.saturating_duration_since(since) >= SHRINK_AFTER {
                self.now = most;
                self.shrink = None;
            }
        } else {
            self.grow = (0, 0.0);
            self.shrink = None;
            self.now = self.now.max(seen);
        }
        self.now != before
    }
}

#[derive(Default)]
pub struct Borders {
    eyes: Mutex<[[Track; 2]; 2]>,
}

impl Borders {
    pub fn crop(&self, eye: usize) -> Crop {
        let eyes = self.eyes.lock().unwrap_or_else(|e| e.into_inner());
        eyes[eye].map(|t| t.now)
    }

    pub fn update(&self, eye: usize, rows: &[u8], at: Instant) -> Option<Crop> {
        let seen = measure(rows);
        let mut eyes = self.eyes.lock().unwrap_or_else(|e| e.into_inner());
        let mut changed = false;
        for (track, seen) in eyes[eye].iter_mut().zip(seen) {
            changed |= track.update(seen, at);
        }
        changed.then(|| eyes[eye].map(|t| t.now))
    }
}

pub fn cut(rect: (i32, i32, u32, u32), crop: Crop) -> (i32, i32, u32, u32) {
    let (x, y, w, h) = rect;
    let part = |c: f32| (c.clamp(0.0, MAX_CROP + 0.01) * w as f32).round() as u32;
    let (left, right) = (part(crop[0]), part(crop[1]));
    (x + left as i32, y, w.saturating_sub(left + right).max(1), h)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(left: usize, right: usize, light: u8) -> Vec<u8> {
        let width = PROBE.0 as usize;
        let pixel = |i: usize| {
            let x = i % width;
            let v = if x < left || x >= width - right { 0 } else { light };
            [v, v / 2, v, 255]
        };
        (0..width * PROBE.1 as usize).flat_map(pixel).collect()
    }

    #[test]
    fn finds_straight_black_edges() {
        assert_eq!(measure(&rows(0, 0, 90)), [Some(0.0), Some(0.0)]);
        assert_eq!(measure(&rows(20, 0, 90)), [Some(21.0 / 256.0), Some(0.0)]);
        assert_eq!(measure(&rows(0, 7, 90)), [Some(0.0), Some(8.0 / 256.0)]);
    }

    #[test]
    fn dark_scenes_and_dark_things_are_not_an_edge() {
        assert_eq!(measure(&rows(0, 0, 0)), [None, None]);
        assert_eq!(measure(&rows(20, 0, 5)), [None, None]);
        assert_eq!(measure(&rows(100, 0, 90))[0], None);
        let mut slope = rows(0, 0, 90);
        for (y, row) in slope.as_chunks_mut::<{ PROBE.0 as usize * 4 }>().0.iter_mut().enumerate() {
            row[..y * 4].fill(0);
        }
        assert_eq!(measure(&slope), [None, Some(0.0)]);
    }

    #[test]
    fn grows_fast_and_shrinks_slowly() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let b = Borders::default();
        let band = rows(20, 0, 90);
        assert!(b.update(1, &band, at(0)).is_none());
        assert!(b.update(1, &band, at(16)).is_none());
        assert!(b.update(1, &band, at(32)).is_some());
        assert_eq!((b.crop(0), b.crop(1)), ([0.0, 0.0], [21.0 / 256.0, 0.0]));
        for i in 0..200 {
            assert!(b.update(1, &rows(0, 0, 0), at(50 + i * 16)).is_none());
        }
        assert!(b.update(1, &rows(0, 0, 90), at(4000)).is_none());
        assert!(b.update(1, &rows(0, 0, 90), at(5000)).is_none());
        assert_eq!(b.update(1, &rows(0, 0, 90), at(6001)), Some([0.0, 0.0]));
    }

    #[test]
    fn cut_keeps_the_rest() {
        assert_eq!(cut((10, 5, 1000, 800), [0.1, 0.05]), (110, 5, 850, 800));
        assert_eq!(cut((10, 5, 1000, 800), [0.0, 0.0]), (10, 5, 1000, 800));
    }
}
