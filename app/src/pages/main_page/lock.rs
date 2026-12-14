use std::fs::{File, OpenOptions};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

static APP_LOCK: OnceLock<File> = OnceLock::new();

#[allow(dead_code)]
pub fn hold_app_lock() -> bool {
    match lock(&viewshot_core::paths::app_lock_file(), 40) {
        Some(file) => APP_LOCK.set(file).is_ok(),
        None => false,
    }
}

pub fn lock(path: &Path, tries: u32) -> Option<File> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).ok()?;
    }
    let file = OpenOptions::new().create(true).append(true).open(path).ok()?;
    for attempt in 0..tries {
        if file.try_lock().is_ok() {
            return Some(file);
        }
        if attempt + 1 < tries {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_lock_waits_until_first_is_gone() {
        let dir = std::env::temp_dir().join(format!("vs-main-lock-{}", std::process::id()));
        let path = dir.join("state/app.lock");
        let first = lock(&path, 1).expect("first lock");
        assert!(lock(&path, 2).is_none());
        drop(first);
        assert!(lock(&path, 1).is_some());
        std::fs::remove_dir_all(&dir).ok();
    }
}
