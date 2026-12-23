use crate::ui::{AppWindow, Texts, TutorialVideo};
use openh264::decoder::Decoder;
use openh264::formats::YUVSource;
use slint::{ComponentHandle, Image, Rgb8Pixel, SharedPixelBuffer, Weak};
use std::cell::RefCell;
use std::error::Error;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use viewshot_core::log;

type Res<T> = Result<T, Box<dyn Error>>;
type Pixels = SharedPixelBuffer<Rgb8Pixel>;

const VIDEO_DE: &[u8] = include_bytes!("../assets/tutorial_de.mp4");
const VIDEO_EN: &[u8] = include_bytes!("../assets/tutorial_en.mp4");
const START_CODE: [u8; 4] = [0, 0, 0, 1];

enum Cmd {
    Toggle,
    Seek(f32),
}

thread_local! {
    static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
}

struct Player {
    tx: Sender<Cmd>,
    alive: Arc<AtomicBool>,
}

struct Movie {
    samples: Vec<(Vec<u8>, bool)>,
    fps: f64,
    decoder: Decoder,
    next: usize,
}

fn video(lang: &str) -> &'static [u8] {
    if lang == "de" {
        VIDEO_DE
    } else {
        VIDEO_EN
    }
}

fn annex_b(sample: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(sample.len() + 8);
    let mut rest = sample;
    while let Some((head, tail)) = rest.split_first_chunk::<4>() {
        let len = (u32::from_be_bytes(*head) as usize).min(tail.len());
        out.extend(START_CODE);
        out.extend(&tail[..len]);
        rest = &tail[len..];
    }
    out
}

impl Movie {
    fn open(data: &[u8]) -> Res<Self> {
        let mut reader = mp4::Mp4Reader::read_header(Cursor::new(data), data.len() as u64)?;
        let track = reader.tracks().values().next().ok_or("mp4")?;
        let (id, fps, count) = (track.track_id(), track.frame_rate(), track.sample_count());
        let mut header = Vec::new();
        for set in [track.sequence_parameter_set()?, track.picture_parameter_set()?] {
            header.extend(START_CODE);
            header.extend(set);
        }
        let mut samples = Vec::with_capacity(count as usize);
        for i in 1..=count {
            let Some(sample) = reader.read_sample(id, i)? else { continue };
            let mut packet = if sample.is_sync { header.clone() } else { Vec::new() };
            packet.extend(annex_b(&sample.bytes));
            samples.push((packet, sample.is_sync));
        }
        if samples.is_empty() || fps <= 0.0 {
            return Err("mp4".into());
        }
        Ok(Self { samples, fps, decoder: Decoder::new()?, next: 0 })
    }

    fn len(&self) -> usize {
        self.samples.len()
    }

    fn step(&mut self, show: bool) -> Res<Option<Pixels>> {
        let Some((packet, _)) = self.samples.get(self.next) else { return Ok(None) };
        self.next += 1;
        let Some(yuv) = self.decoder.decode(packet)? else { return Ok(None) };
        if !show {
            return Ok(None);
        }
        let (w, h) = yuv.dimensions();
        let mut pixels = Pixels::new(w as u32, h as u32);
        yuv.write_rgb8(pixels.make_mut_bytes());
        Ok(Some(pixels))
    }

    fn seek(&mut self, index: usize) -> Res<Option<Pixels>> {
        let index = index.min(self.len() - 1);
        self.next = (0..=index).rev().find(|i| self.samples[*i].1).unwrap_or(0);
        while self.next < index {
            self.step(false)?;
        }
        self.step(true)
    }
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

struct Screen {
    weak: Weak<AppWindow>,
    busy: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
}

impl Screen {
    fn show(&self, movie: &Movie, pixels: Option<Pixels>, playing: bool) {
        let progress = movie.next as f32 / movie.len() as f32;
        let time = format!("{} / {}", clock(movie.next as f64 / movie.fps), clock(movie.len() as f64 / movie.fps));
        let (busy, alive) = (self.busy.clone(), self.alive.clone());
        busy.store(true, Ordering::Release);
        let sent = self.weak.upgrade_in_event_loop(move |w| {
            busy.store(false, Ordering::Release);
            if !alive.load(Ordering::Acquire) {
                return;
            }
            let v = w.global::<TutorialVideo>();
            if let Some(pixels) = pixels {
                v.set_frame(Image::from_rgb8(pixels));
            }
            v.set_progress(progress);
            v.set_time(time.into());
            v.set_playing(playing);
        });
        if sent.is_err() {
            self.busy.store(false, Ordering::Release);
        }
    }

    fn ready(&self) -> bool {
        !self.busy.load(Ordering::Acquire)
    }
}

fn play(data: &[u8], rx: &Receiver<Cmd>, screen: &Screen) -> Res<()> {
    let mut movie = Movie::open(data)?;
    let mut playing = true;
    let mut start = Instant::now();
    loop {
        let due = start + Duration::from_secs_f64(movie.next as f64 / movie.fps);
        let cmd = if playing {
            match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
                Ok(cmd) => Some(cmd),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        } else {
            match rx.recv() {
                Ok(cmd) => Some(cmd),
                Err(_) => return Ok(()),
            }
        };
        let pixels = match cmd {
            Some(Cmd::Toggle) if movie.next >= movie.len() => {
                playing = true;
                movie.seek(0)?
            }
            Some(Cmd::Toggle) => {
                playing = !playing;
                None
            }
            Some(Cmd::Seek(to)) => movie.seek((to.clamp(0.0, 1.0) as f64 * movie.len() as f64) as usize)?,
            None => {
                let last = movie.next + 1 >= movie.len();
                let show = last || (screen.ready() && due.elapsed().as_secs_f64() < 2.0 / movie.fps);
                let pixels = movie.step(show)?;
                if !show {
                    if due.elapsed() > Duration::from_secs(1) {
                        start = Instant::now() - Duration::from_secs_f64(movie.next as f64 / movie.fps);
                    }
                    continue;
                }
                pixels
            }
        };
        if cmd.is_some() {
            start = Instant::now() - Duration::from_secs_f64(movie.next as f64 / movie.fps);
        }
        if movie.next >= movie.len() {
            playing = false;
        }
        screen.show(&movie, pixels, playing);
    }
}

pub fn start(window: &AppWindow) {
    stop(window);
    let (tx, rx) = channel();
    let alive = Arc::new(AtomicBool::new(true));
    let screen = Screen { weak: window.as_weak(), busy: Arc::default(), alive: alive.clone() };
    let data = video(&window.global::<Texts>().get_lang());
    PLAYER.with(|p| *p.borrow_mut() = Some(Player { tx, alive }));
    std::thread::spawn(move || {
        if let Err(e) = play(data, &rx, &screen) {
            log::line(&format!("tutorial: {e}"));
        }
    });
}

pub fn stop(window: &AppWindow) {
    if let Some(player) = PLAYER.with(|p| p.borrow_mut().take()) {
        player.alive.store(false, Ordering::Release);
    }
    let v = window.global::<TutorialVideo>();
    v.set_playing(false);
    v.set_progress(0.0);
    v.set_time("".into());
    v.set_frame(Image::default());
}

fn send(cmd: Cmd) {
    PLAYER.with(|p| {
        if let Some(player) = p.borrow().as_ref() {
            player.tx.send(cmd).ok();
        }
    });
}

pub fn setup(window: &AppWindow) {
    let v = window.global::<TutorialVideo>();
    v.on_toggle(|| send(Cmd::Toggle));
    v.on_seek(|to| send(Cmd::Seek(to)));
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn picture(lang: &str, seconds: f64) -> Image {
        let mut movie = Movie::open(video(lang)).unwrap();
        let index = (seconds * movie.fps) as usize;
        Image::from_rgb8(movie.seek(index).unwrap().unwrap())
    }

    #[test]
    fn videos_decode_and_seek() {
        for lang in ["de", "en"] {
            let mut movie = Movie::open(video(lang)).unwrap();
            assert!((movie.fps - 30.0).abs() < 0.1);
            let last = movie.len() - 1;
            assert!(last > 1000);
            for index in [0, 1, last] {
                let pixels = movie.seek(index).unwrap().unwrap();
                assert_eq!((pixels.width(), pixels.height()), (1280, 720));
                assert_eq!(movie.next, index + 1);
            }
            assert!(movie.step(true).unwrap().is_none());
        }
        assert_eq!(video("fr"), VIDEO_EN);
        assert_eq!(clock(84.0), "1:24");
    }
}
