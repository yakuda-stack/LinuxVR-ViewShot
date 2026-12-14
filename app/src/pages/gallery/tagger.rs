use super::grid::load_tags;
use super::state::with;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use viewshot_core::{paths, tags, tr};

#[derive(Default)]
struct Queue {
    items: VecDeque<PathBuf>,
    pending: HashSet<PathBuf>,
    stopped: bool,
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
}

pub struct Tagger {
    shared: Arc<Shared>,
    file: PathBuf,
}

pub fn ready(photo: &Path) -> bool {
    if photo.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        paths::photo_ready(photo)
    } else {
        photo.is_file()
    }
}

fn cached_text(photo: &Path) -> Option<Vec<String>> {
    let name = photo.file_name()?.to_string_lossy().into_owned();
    let lines: Vec<String> = tr::cached_lines(&name).into_iter().map(|l| l.text).collect();
    (!lines.is_empty()).then_some(lines)
}

pub fn tag_photo(file: &Path, photo: &Path) -> bool {
    for _ in 0..40 {
        if !photo.is_file() || ready(photo) {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !photo.is_file() || !ready(photo) {
        return false;
    }
    match tags::vr_type(photo) {
        Some(chosen) => tags::set_in(file, photo, &[chosen.as_str()], true),
        None => tags::set_in(file, photo, &tags::classify(photo, cached_text(photo).as_deref()), false),
    }
    true
}

impl Tagger {
    pub fn new(file: PathBuf) -> Tagger {
        let shared = Arc::new(Shared { queue: Mutex::new(Queue::default()), wake: Condvar::new() });
        let worker = shared.clone();
        let target = file.clone();
        std::thread::spawn(move || work(&worker, &target));
        Tagger { shared, file }
    }

    fn push(&self, photos: &[PathBuf], front: bool) {
        let known = load_tags(&self.file);
        let mut queue = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        for photo in photos {
            let name = photo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if known.contains_key(&name) || !queue.pending.insert(photo.clone()) {
                continue;
            }
            if front {
                queue.items.push_front(photo.clone());
            } else {
                queue.items.push_back(photo.clone());
            }
        }
        self.shared.wake.notify_one();
    }

    pub fn scan(&self, photos: &[PathBuf]) {
        self.push(photos, false);
    }

    pub fn urgent(&self, photo: &Path) {
        let mut queue = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        if queue.pending.contains(photo) {
            queue.items.retain(|p| p != photo);
            queue.items.push_front(photo.to_path_buf());
            return;
        }
        drop(queue);
        self.push(&[photo.to_path_buf()], true);
    }
}

impl Drop for Tagger {
    fn drop(&mut self) {
        self.shared.queue.lock().unwrap_or_else(|e| e.into_inner()).stopped = true;
        self.shared.wake.notify_all();
    }
}

fn next(shared: &Shared) -> Option<PathBuf> {
    let mut queue = shared.queue.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        if queue.stopped {
            return None;
        }
        if let Some(photo) = queue.items.pop_front() {
            return Some(photo);
        }
        queue = shared.wake.wait(queue).unwrap_or_else(|e| e.into_inner());
    }
}

fn work(shared: &Shared, file: &Path) {
    while let Some(photo) = next(shared) {
        let done = tag_photo(file, &photo);
        shared.queue.lock().unwrap_or_else(|e| e.into_inner()).pending.remove(&photo);
        if done {
            let _ = slint::invoke_from_event_loop(move || with(move |g| g.on_tagged(photo)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_vr_choice_and_plain_image() {
        let dir = std::env::temp_dir().join(format!("viewshot-gallery-tagger-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tags.json");
        let plain = dir.join("plain.png");
        image::RgbaImage::from_pixel(16, 16, image::Rgba([90, 90, 90, 255])).save(&plain).unwrap();
        let jpg = dir.join("photo.jpg");
        image::RgbImage::from_pixel(16, 16, image::Rgb([10, 10, 10])).save(&jpg).unwrap();
        assert!(tag_photo(&file, &plain) && tag_photo(&file, &jpg));
        assert_eq!(tags::get_in(&file, &plain), Some(tags::Entry { tags: vec!["image".into()], manual: false }));
        assert_eq!(tags::get_in(&file, &jpg).unwrap().tags, vec!["image"]);
        assert!(!tag_photo(&file, &dir.join("gone.png")));
        std::fs::remove_dir_all(&dir).ok();
    }
}
