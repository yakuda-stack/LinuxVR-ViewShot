use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};

pub const MAGIC: u32 = 0x5653_4d31;
pub const VERSION: u32 = 1;
pub const SLOTS: usize = 3;
pub const MAX_WIDTH: u32 = 3840;
pub const MAX_HEIGHT: u32 = 2160;
pub const SLOT_BYTES: usize = MAX_WIDTH as usize * MAX_HEIGHT as usize * 3;
pub const NONE: u32 = u32::MAX;
pub const APP_STALE_MS: u64 = 2000;
pub const WRITER_STALE_MS: u64 = 1500;

pub const STATUS_WAITING: u32 = 0;
pub const STATUS_RUNNING: u32 = 1;
pub const STATUS_NO_VULKAN: u32 = 2;
pub const STATUS_UNSUPPORTED: u32 = 3;
pub const STATUS_GPU_ERROR: u32 = 4;

const DATA_OFFSET: usize = 4096;
const TOTAL: usize = DATA_OFFSET + SLOTS * SLOT_BYTES;

#[repr(C)]
pub struct Header {
    magic: AtomicU32,
    version: AtomicU32,
    app_beat: AtomicU64,
    writer: AtomicU64,
    writer_beat: AtomicU64,
    seq: AtomicU64,
    status: AtomicU32,
    latest: AtomicU32,
    reading: AtomicU32,
    pad: AtomicU32,
    sizes: [AtomicU64; SLOTS],
}

pub fn now_ms() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1000 + ts.tv_nsec as u64 / 1_000_000
}

fn uid() -> u32 {
    unsafe { libc::getuid() }
}

pub fn path() -> PathBuf {
    PathBuf::from(format!("/dev/shm/linuxvr-viewshot-mirror-{}", uid()))
}

pub struct Shared {
    base: *mut u8,
    path: PathBuf,
    ino: u64,
}

unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

#[allow(dead_code)]
impl Shared {
    pub fn create(path: &Path) -> std::io::Result<Shared> {
        let mut options = File::options();
        options.read(true).write(true).create(true).mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC);
        let mut file = options.open(path)?;
        let size = file.metadata()?.len();
        if size != 0 && size != TOTAL as u64 {
            drop(file);
            std::fs::remove_file(path)?;
            file = options.open(path)?;
        }
        if file.metadata()?.uid() != uid() {
            return Err(std::io::Error::other("wrong owner"));
        }
        file.set_len(TOTAL as u64)?;
        let shared = Self::map(&file, path)?;
        let h = shared.header();
        if h.magic.load(SeqCst) == MAGIC && shared.app_alive() {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        h.magic.store(0, SeqCst);
        h.version.store(VERSION, SeqCst);
        h.writer.store(0, SeqCst);
        h.writer_beat.store(0, SeqCst);
        h.seq.store(0, SeqCst);
        h.status.store(STATUS_WAITING, SeqCst);
        h.latest.store(NONE, SeqCst);
        h.reading.store(NONE, SeqCst);
        shared.beat();
        h.magic.store(MAGIC, SeqCst);
        Ok(shared)
    }

    pub fn open(path: &Path) -> Option<Shared> {
        let file = File::options()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(path)
            .ok()?;
        let meta = file.metadata().ok()?;
        if meta.uid() != uid() || meta.len() != TOTAL as u64 {
            return None;
        }
        let shared = Self::map(&file, path).ok()?;
        let h = shared.header();
        (h.magic.load(SeqCst) == MAGIC && h.version.load(SeqCst) == VERSION && shared.app_alive()).then_some(shared)
    }

    fn map(file: &File, path: &Path) -> std::io::Result<Shared> {
        let base = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                TOTAL,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if base == libc::MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Shared { base: base as *mut u8, path: path.to_path_buf(), ino: file.metadata()?.ino() })
    }

    fn header(&self) -> &Header {
        unsafe { &*(self.base as *const Header) }
    }

    fn slot(&self, i: usize) -> *mut u8 {
        unsafe { self.base.add(DATA_OFFSET + i * SLOT_BYTES) }
    }

    pub fn beat(&self) {
        self.header().app_beat.store(now_ms(), SeqCst);
    }

    pub fn app_alive(&self) -> bool {
        let beat = self.header().app_beat.load(SeqCst);
        beat != 0 && now_ms().saturating_sub(beat) < APP_STALE_MS
    }

    pub fn close(&self) {
        self.header().app_beat.store(0, SeqCst);
        if std::fs::metadata(&self.path).is_ok_and(|m| m.ino() == self.ino) {
            std::fs::remove_file(&self.path).ok();
        }
    }

    pub fn status(&self) -> u32 {
        let h = self.header();
        if now_ms().saturating_sub(h.writer_beat.load(SeqCst)) >= WRITER_STALE_MS {
            return STATUS_WAITING;
        }
        h.status.load(SeqCst)
    }

    pub fn claim(&self, id: u64) -> bool {
        let h = self.header();
        let now = now_ms();
        let owner = h.writer.load(SeqCst);
        if owner != id {
            let free = owner == 0 || now.saturating_sub(h.writer_beat.load(SeqCst)) >= WRITER_STALE_MS;
            if !free || h.writer.compare_exchange(owner, id, SeqCst, SeqCst).is_err() {
                return false;
            }
        }
        h.writer_beat.store(now, SeqCst);
        true
    }

    pub fn release(&self, id: u64) {
        if self.header().writer.compare_exchange(id, 0, SeqCst, SeqCst).is_ok() {
            self.header().writer_beat.store(0, SeqCst);
        }
    }

    pub fn set_status(&self, status: u32) {
        self.header().status.store(status, SeqCst);
    }

    pub fn publish(&self, width: u32, height: u32, pixels: &[u8]) {
        let bytes = width as usize * height as usize * 3;
        if bytes == 0 || bytes > SLOT_BYTES || pixels.len() < bytes {
            return;
        }
        let h = self.header();
        let (latest, reading) = (h.latest.load(SeqCst), h.reading.load(SeqCst));
        let Some(i) = (0..SLOTS as u32).find(|i| *i != latest && *i != reading) else { return };
        unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), self.slot(i as usize), bytes) };
        h.sizes[i as usize].store((width as u64) << 32 | height as u64, SeqCst);
        h.latest.store(i, SeqCst);
        h.seq.fetch_add(1, SeqCst);
    }

    pub fn read<R>(&self, last_seq: &mut u64, f: impl FnOnce(u32, u32, &[u8]) -> R) -> Option<R> {
        let h = self.header();
        let seq = h.seq.load(SeqCst);
        if seq == *last_seq {
            return None;
        }
        let i = loop {
            let i = h.latest.load(SeqCst);
            if i as usize >= SLOTS {
                return None;
            }
            h.reading.store(i, SeqCst);
            if h.latest.load(SeqCst) == i {
                break i as usize;
            }
        };
        let size = h.sizes[i].load(SeqCst);
        let (w, hgt) = ((size >> 32) as u32, size as u32);
        let valid = w > 0 && hgt > 0 && w <= MAX_WIDTH && hgt <= MAX_HEIGHT;
        let out = valid.then(|| {
            let bytes = w as usize * hgt as usize * 3;
            f(w, hgt, unsafe { std::slice::from_raw_parts(self.slot(i), bytes) })
        });
        h.reading.store(NONE, SeqCst);
        *last_seq = seq;
        out
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.base as *mut libc::c_void, TOTAL) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        PathBuf::from(format!("/dev/shm/viewshot-test-{name}-{}", std::process::id()))
    }

    #[test]
    fn picture_goes_from_writer_to_reader_once() {
        let file = temp("roundtrip");
        let app = Shared::create(&file).unwrap();
        assert_eq!(Shared::create(&file).err().map(|e| e.kind()), Some(std::io::ErrorKind::AlreadyExists));
        let layer = Shared::open(&file).unwrap();
        assert_eq!(app.status(), STATUS_WAITING);
        assert!(layer.claim(7));
        assert!(!layer.claim(8));
        layer.set_status(STATUS_RUNNING);
        assert_eq!(app.status(), STATUS_RUNNING);
        let mut seq = 0;
        assert!(app.read(&mut seq, |_, _, _| ()).is_none());
        for v in 1..=5u8 {
            layer.publish(4, 2, &[v; 24]);
        }
        assert_eq!(app.read(&mut seq, |w, h, px| (w, h, px.to_vec())), Some((4, 2, vec![5; 24])));
        assert!(app.read(&mut seq, |_, _, _| ()).is_none());
        layer.release(7);
        assert!(layer.claim(8));
        app.close();
        assert!(!layer.app_alive());
        assert!(!file.exists());
        assert!(Shared::open(&file).is_none());
    }

    #[test]
    fn reader_never_sees_half_a_picture() {
        let file = temp("tear");
        let app = Shared::create(&file).unwrap();
        let layer = Shared::open(&file).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = stop.clone();
        let writer = std::thread::spawn(move || {
            let mut v = 0u32;
            while !stopped.load(SeqCst) {
                layer.publish(64, 64, &[(v % 251) as u8; 64 * 64 * 3]);
                v += 1;
            }
        });
        let (mut seq, mut seen) = (0, 0);
        while seen < 2000 {
            if let Some(same) = app.read(&mut seq, |_, _, px| px.iter().all(|p| *p == px[0])) {
                assert!(same);
                seen += 1;
            }
        }
        stop.store(true, SeqCst);
        writer.join().unwrap();
        app.close();
    }
}
