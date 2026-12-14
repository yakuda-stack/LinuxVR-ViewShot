use super::state::{with, Gallery};
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::SystemTime;
use viewshot_core::paths;

pub type Key = (PathBuf, SystemTime, u32);
pub type Buffer = SharedPixelBuffer<Rgba8Pixel>;

const MAX_CACHE: usize = 2500;

pub fn render(path: &Path, size: u32) -> Option<Buffer> {
    let img = image::ImageReader::open(paths::preview_of(path)).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let small = img.thumbnail(size, size).to_rgba8();
    Some(Buffer::clone_from_slice(small.as_raw(), small.width(), small.height()))
}

pub fn to_image(buffer: Buffer) -> slint::Image {
    slint::Image::from_rgba8(buffer)
}

#[derive(Default)]
struct Jobs {
    stack: Vec<Key>,
    alive: bool,
}

struct Shared {
    jobs: Mutex<Jobs>,
    wake: Condvar,
}

pub struct Thumbs {
    shared: Arc<Shared>,
    cache: HashMap<Key, slint::Image>,
    order: VecDeque<Key>,
    queued: HashSet<Key>,
}

impl Thumbs {
    pub fn new() -> Thumbs {
        let shared = Arc::new(Shared { jobs: Mutex::new(Jobs { stack: Vec::new(), alive: true }), wake: Condvar::new() });
        let worker = shared.clone();
        std::thread::spawn(move || work(&worker));
        Thumbs { shared, cache: HashMap::new(), order: VecDeque::new(), queued: HashSet::new() }
    }

    pub fn get(&self, key: &Key) -> Option<slint::Image> {
        self.cache.get(key).cloned()
    }

    pub fn insert(&mut self, key: Key, image: slint::Image) {
        self.queued.remove(&key);
        if self.cache.insert(key.clone(), image).is_none() {
            self.order.push_back(key);
        }
        while self.order.len() > MAX_CACHE {
            if let Some(old) = self.order.pop_front() {
                self.cache.remove(&old);
            }
        }
    }

    pub fn forget_queue(&mut self) {
        self.queued.clear();
        self.shared.jobs.lock().unwrap_or_else(|e| e.into_inner()).stack.clear();
    }

    pub fn request(&mut self, keys: Vec<Key>) {
        let fresh: Vec<Key> =
            keys.into_iter().filter(|k| !self.cache.contains_key(k) && self.queued.insert(k.clone())).collect();
        if fresh.is_empty() {
            return;
        }
        let mut jobs = self.shared.jobs.lock().unwrap_or_else(|e| e.into_inner());
        jobs.stack.extend(fresh.into_iter().rev());
        self.shared.wake.notify_one();
    }
}

impl Drop for Thumbs {
    fn drop(&mut self) {
        self.shared.jobs.lock().unwrap_or_else(|e| e.into_inner()).alive = false;
        self.shared.wake.notify_all();
    }
}

fn next_job(shared: &Shared) -> Option<Key> {
    let mut jobs = shared.jobs.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if !jobs.alive {
            return None;
        }
        if let Some(key) = jobs.stack.pop() {
            return Some(key);
        }
        jobs = shared.wake.wait(jobs).unwrap_or_else(|e| e.into_inner());
    }
}

fn work(shared: &Shared) {
    while let Some(key) = next_job(shared) {
        let Some(buffer) = render(&key.0, key.2) else { continue };
        let _ = slint::invoke_from_event_loop(move || with(move |g| g.thumb_loaded(key, buffer)));
    }
}

impl Gallery {
    pub fn thumb_key(&self, index: usize) -> Option<Key> {
        self.photos.get(index).map(|p| (p.path.clone(), p.mtime, self.thumb))
    }

    pub fn thumb_loaded(&mut self, key: Key, buffer: Buffer) {
        let image = to_image(buffer);
        self.thumbs.insert(key.clone(), image.clone());
        if key.2 != self.thumb {
            return;
        }
        let Some(&(row, col)) = self.places.get(&key.0) else { return };
        let Some(model) = self.tiles.get(row) else { return };
        if let Some(mut tile) = slint::Model::row_data(model.as_ref(), col) {
            tile.image = image;
            slint::Model::set_row_data(model.as_ref(), col, tile);
        }
    }

    pub fn row_shown(&mut self, row: usize) {
        let keys: Vec<Key> = self
            .row_photos
            .iter()
            .skip(row)
            .take(3)
            .flatten()
            .filter_map(|&i| self.thumb_key(i))
            .collect();
        self.thumbs.request(keys);
    }
}

#[cfg(test)]
impl Gallery {
    pub fn load_thumbs_now(&mut self) {
        for i in 0..self.photos.len() {
            if let Some(key) = self.thumb_key(i) {
                if let Some(buffer) = render(&key.0, key.2) {
                    self.thumb_loaded(key, buffer);
                }
            }
        }
    }
}
