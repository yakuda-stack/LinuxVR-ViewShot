pub mod border;
pub mod gpu;
pub mod shm;
pub mod view;

use crate::config::LayerConfig;
use border::Borders;
use gpu::{Fail, Gpu, Handles, Source};
use shm::Shared;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use view::{Eye, Shot, Smoother};

const LOOK_EVERY: Duration = Duration::from_millis(500);
const STATS_EVERY: Duration = Duration::from_secs(10);

pub struct Mirror {
    id: u64,
    shared: Option<Arc<Shared>>,
    looked: Option<Instant>,
    gpu: Option<Gpu>,
    borders: Arc<Borders>,
    failed: Option<u32>,
    next: Option<Instant>,
    last: Option<Instant>,
    smoother: Smoother,
    stats: (Instant, u32, Duration),
}

pub struct Input {
    pub handles: Option<Handles>,
    pub space: u64,
    pub eyes: [Eye; 2],
    pub sources: [Source; 2],
    pub right_exists: bool,
}

fn new_id() -> u64 {
    static COUNT: AtomicU64 = AtomicU64::new(1);
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    (time ^ ((std::process::id() as u64) << 40)).wrapping_add(COUNT.fetch_add(1, Ordering::Relaxed)) | 1
}

pub fn schedule(next: Option<Instant>, now: Instant, interval: Duration) -> Option<Instant> {
    match next {
        Some(n) if now < n => None,
        Some(n) if now < n + interval => Some(n + interval),
        _ => Some(now + interval),
    }
}

impl Default for Mirror {
    fn default() -> Self {
        Mirror {
            id: new_id(),
            shared: None,
            looked: None,
            gpu: None,
            borders: Arc::new(Borders::default()),
            failed: None,
            next: None,
            last: None,
            smoother: Smoother::default(),
            stats: (Instant::now(), 0, Duration::ZERO),
        }
    }
}

impl Mirror {
    pub fn wanted(&mut self, cfg: &LayerConfig, now: Instant) -> bool {
        if self.shared.as_ref().is_some_and(|s| !s.app_alive()) {
            self.stop();
            crate::log!("VR-Spiegel: Fenster zu – aus");
        }
        if self.shared.is_none() {
            if self.looked.is_some_and(|t| now < t + LOOK_EVERY) {
                return false;
            }
            self.looked = Some(now);
            self.shared = Shared::open(&shm::path()).map(Arc::new);
            if self.shared.is_none() {
                return false;
            }
            crate::log!("VR-Spiegel: Fenster offen – an ({:?}, {} fps)", cfg.mirror_size(), cfg.mirror_fps);
        }
        let Some(next) = schedule(self.next, now, cfg.mirror_interval()) else { return false };
        self.next = Some(next);
        true
    }

    pub fn stop(&mut self) {
        self.gpu = None;
        if let Some(s) = self.shared.take() {
            s.release(self.id);
        }
        self.failed = None;
        self.next = None;
        self.last = None;
    }

    pub fn status(&self, status: u32) {
        if let Some(s) = self.shared.as_ref().filter(|s| s.claim(self.id)) {
            s.set_status(status);
        }
    }

    pub unsafe fn frame(&mut self, cfg: &LayerConfig, input: Input, now: Instant) {
        if let Some(status) = self.failed {
            return self.status(status);
        }
        let Some(shared) = self.shared.clone().filter(|s| s.claim(self.id)) else { return };
        let done = self.draw(cfg, input, now, &shared);
        match done {
            Ok(drawn) => {
                shared.set_status(shm::STATUS_RUNNING);
                self.count(drawn, now.elapsed());
            }
            Err(e) => {
                crate::log!("VR-Spiegel: geht mit diesem Spiel nicht – {e:?}");
                let status = if matches!(e, Fail::Unsupported(_)) { shm::STATUS_UNSUPPORTED } else { shm::STATUS_GPU_ERROR };
                self.gpu = None;
                self.failed = Some(status);
                shared.set_status(status);
            }
        }
    }

    unsafe fn draw(&mut self, cfg: &LayerConfig, input: Input, now: Instant, shared: &Arc<Shared>) -> Result<bool, Fail> {
        if self.gpu.is_none() {
            let handles = input.handles.ok_or_else(|| Fail::Unsupported("kein Vulkan".into()))?;
            self.gpu = Some(Gpu::new(handles, shared.clone(), self.borders.clone())?);
        }
        let (right, both) = cfg.mirror_eyes();
        let (main, side) = if right && input.right_exists { (1, 0) } else { (0, 1) };
        let both = both && input.right_exists;
        let size = cfg.mirror_size();
        let shot = Shot {
            both,
            zoom: cfg.mirror_zoom / 100.0,
            shift: cfg.mirror_shift / 100.0,
            smooth: cfg.mirror_smooth / 100.0,
            aspect: size.0 as f32 / size.1 as f32,
        };
        let dt = self.last.map_or(1.0, |t| now.saturating_duration_since(t).as_secs_f32());
        self.last = Some(now);
        let crops = [self.borders.crop(0), self.borders.crop(1)];
        let eyes = [0, 1].map(|i| input.eyes[i].cropped(crops[i]));
        let (m, s) = (&eyes[main], &eyes[if input.right_exists { side } else { main }]);
        let push = view::push(m, s, &shot, size, &mut self.smoother, input.space, dt);
        let shown = push.window[2] * 2.0 / (input.eyes[main].right - input.eyes[main].left).abs();
        let density = input.sources[main].rect.2 as f32 * shown / size.0 as f32;
        let sources = [main, side].map(|i| Source { crop: crops[i], ..input.sources[i] });
        let used = if both { &sources[..] } else { &sources[..1] };
        let Some(gpu) = self.gpu.as_mut() else { return Ok(false) };
        gpu.frame(used, density, &push)
    }

    fn count(&mut self, drawn: bool, took: Duration) {
        self.stats.1 += drawn as u32;
        self.stats.2 += took;
        let t = self.stats.0.elapsed();
        if t >= STATS_EVERY {
            let n = self.stats.1.max(1);
            crate::log!("VR-Spiegel: {:.0} fps, {:?} pro Bild im Spiel", n as f32 / t.as_secs_f32(), self.stats.2 / n);
            self.stats = (Instant::now(), 0, Duration::ZERO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(game_hz: u64, fps: u64, seconds: u64) -> u32 {
        let start = Instant::now();
        let interval = Duration::from_secs_f64(1.0 / fps as f64);
        let (mut next, mut n) = (None, 0);
        for i in 0..game_hz * seconds {
            if let Some(t) = schedule(next, start + Duration::from_secs_f64(i as f64 / game_hz as f64), interval) {
                next = Some(t);
                n += 1;
            }
        }
        n
    }

    #[test]
    fn keeps_the_chosen_frame_rate() {
        assert!((598..=602).contains(&run(72, 60, 10)));
        assert!((298..=302).contains(&run(90, 30, 10)));
        assert!((718..=720).contains(&run(72, 120, 10)));
    }

    #[test]
    fn ids_differ() {
        assert_ne!(new_id(), new_id());
    }
}
