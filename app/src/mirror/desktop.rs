use super::switch::{self, Source, State};
use crate::ui::MirrorWindow;
use slint::{Image, Rgb8Pixel, SharedPixelBuffer, Weak};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use viewshot_core::portal::PortalError;
use viewshot_core::screencast::ScreenCast;
use viewshot_core::{convert, paths, settings, stream_rec};

const WAIT_MS: libc::c_int = 100;
const MAX_FPS: u32 = 60;
const ELEMENTS: [(&str, &str); 4] = [
    ("pipewiresrc", "gst-plugin-pipewire"),
    ("videoconvert", "gst-plugins-base"),
    ("videoscale", "gst-plugins-base"),
    ("videorate", "gst-plugins-base"),
];

pub fn token_file() -> PathBuf {
    paths::config_dir().join("mirror_token")
}

pub fn has_window() -> bool {
    std::fs::read_to_string(token_file()).is_ok_and(|t| !t.trim().is_empty())
}

pub fn pick() -> Result<(), PortalError> {
    ScreenCast::new(Arc::new(AtomicBool::new(false))).with_token(token_file()).pick_again().open()
}

pub fn missing_packages() -> Vec<&'static str> {
    if convert::which("gst-launch-1.0").is_none() {
        return vec!["gstreamer", "gst-plugins-base", "gst-plugin-pipewire"];
    }
    let mut packages: Vec<&str> = ELEMENTS.iter().filter(|(e, _)| !stream_rec::has_element(e)).map(|(_, p)| *p).collect();
    packages.dedup();
    packages
}

fn picture_size(height: i64) -> (u32, u32) {
    match height {
        ..=720 => (1280, 720),
        721..=1080 => (1920, 1080),
        1081..=1440 => (2560, 1440),
        _ => (3840, 2160),
    }
}

fn pipeline(source: &[String], (width, height): (u32, u32), fps: u32) -> Vec<String> {
    let rate = format!("max-rate={fps}");
    let caps = format!("video/x-raw,format=RGB,width={width},height={height},pixel-aspect-ratio=1/1");
    let mut args = vec!["-q".to_string()];
    args.extend_from_slice(source);
    args.extend(
        ["!", "videorate", "drop-only=true", &rate, "!", "videoconvert", "!", "videoscale", "add-borders=true", "!", &caps]
            .map(String::from),
    );
    args.extend(["!", "queue", "leaky=downstream", "max-size-buffers=2", "!", "fdsink", "fd=1", "sync=false"].map(String::from));
    args
}

fn cast_source(fd: i32, node: u32) -> Vec<String> {
    vec![
        "pipewiresrc".into(),
        format!("fd={fd}"),
        format!("path={node}"),
        "do-timestamp=true".into(),
        "keepalive-time=1000".into(),
    ]
}

enum Fill {
    Full,
    Ended,
    Stopped,
}

fn fill(pipe: &mut (impl Read + AsRawFd), buffer: &mut [u8], stop: &AtomicBool) -> Fill {
    let mut done = 0;
    while done < buffer.len() {
        if stop.load(Ordering::Acquire) {
            return Fill::Stopped;
        }
        let mut poll = libc::pollfd { fd: pipe.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        if unsafe { libc::poll(&mut poll, 1, WAIT_MS) } <= 0 {
            continue;
        }
        match pipe.read(&mut buffer[done..]) {
            Ok(0) => return Fill::Ended,
            Ok(n) => done += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Fill::Ended,
        }
    }
    Fill::Full
}

fn frames(
    child: &mut Child,
    (width, height): (u32, u32),
    stop: &AtomicBool,
    mut on_picture: impl FnMut(SharedPixelBuffer<Rgb8Pixel>),
) -> Result<(), String> {
    let mut pipe = child.stdout.take().ok_or("no pipe")?;
    loop {
        let mut picture = SharedPixelBuffer::<Rgb8Pixel>::new(width, height);
        match fill(&mut pipe, picture.make_mut_bytes(), stop) {
            Fill::Full => on_picture(picture),
            Fill::Stopped => return Ok(()),
            Fill::Ended => return Err("gst-launch-1.0".into()),
        }
    }
}

struct Job {
    stop: Arc<AtomicBool>,
    showing: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

pub struct Desktop {
    window: Weak<MirrorWindow>,
    job: Option<Job>,
}

impl Desktop {
    pub fn new(window: Weak<MirrorWindow>) -> Desktop {
        Desktop { window, job: None }
    }

    pub fn showing(&self) -> bool {
        self.job.as_ref().is_some_and(|j| j.showing.load(Ordering::Acquire) && !j.stop.load(Ordering::Acquire))
    }

    pub fn clean_up(&mut self) {
        if self.job.as_ref().is_some_and(|j| j.thread.is_finished()) {
            self.finish();
        }
    }

    pub fn want(&mut self, source: Source) {
        match (source, &self.job) {
            (Source::Desktop, None) => self.job = Some(start(self.window.clone())),
            (Source::Vr, Some(job)) => job.stop.store(true, Ordering::Release),
            _ => {}
        }
    }

    pub fn finish(&mut self) {
        if let Some(job) = self.job.take() {
            job.stop.store(true, Ordering::Release);
            job.thread.join().ok();
        }
    }
}

fn start(window: Weak<MirrorWindow>) -> Job {
    let (stop, showing) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let (stopped, shown) = (stop.clone(), showing.clone());
    let thread = std::thread::spawn(move || {
        let result = show(window, &stopped, &shown);
        if shown.swap(false, Ordering::AcqRel) {
            switch::lamp(false);
        }
        if stopped.load(Ordering::Acquire) {
            return;
        }
        if let Err((note, detail)) = result {
            eprintln!("VR mirror, desktop: {note} {detail}");
            switch::save(&State { source: Source::Vr, note: note.into(), detail });
        }
    });
    Job { stop, showing, thread }
}

fn show(window: Weak<MirrorWindow>, stop: &Arc<AtomicBool>, showing: &AtomicBool) -> Result<(), (&'static str, String)> {
    let missing = missing_packages();
    if !missing.is_empty() {
        return Err(("mirror_desktop_missing", missing.join(", ")));
    }
    let mut cast = ScreenCast::new(stop.clone()).with_token(token_file());
    cast.open().map_err(|e| match e {
        PortalError::Cancelled(e) => ("mirror_desktop_cancelled", e),
        PortalError::Failed(e) => ("mirror_desktop_failed", e),
    })?;
    let failed = |e: String| ("mirror_desktop_failed", e);
    let fd = cast.fd().ok_or_else(|| failed("OpenPipeWireRemote".into()))?;
    let cfg = settings::load_layer();
    let size = picture_size(cfg.f("mirror_height", 1080.0) as i64);
    let fps = (cfg.f("mirror_fps", 60.0) as u32).clamp(15, MAX_FPS);
    let mut command = Command::new("gst-launch-1.0");
    command.args(pipeline(&cast_source(fd, cast.node), size, fps)).stdin(Stdio::null()).stdout(Stdio::piped());
    unsafe {
        command.pre_exec(move || stream_rec::keep_fd_open(fd));
    }
    let mut child = command.spawn().map_err(|e| failed(e.to_string()))?;
    let busy = Arc::new(AtomicBool::new(false));
    let result = frames(&mut child, size, stop, |picture| {
        if !showing.swap(true, Ordering::AcqRel) {
            switch::lamp(true);
        }
        if busy.swap(true, Ordering::AcqRel) {
            return;
        }
        let (done, stop) = (busy.clone(), stop.clone());
        let sent = window.upgrade_in_event_loop(move |w| {
            if !stop.load(Ordering::Acquire) {
                w.set_picture(Image::from_rgb8(picture));
                w.set_has_picture(true);
            }
            done.store(false, Ordering::Release);
        });
        if sent.is_err() {
            busy.store(false, Ordering::Release);
        }
    });
    child.kill().ok();
    child.wait().ok();
    cast.close();
    result.map_err(|e| ("mirror_desktop_ended", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_follow_the_mirror_quality() {
        assert_eq!([720, 1080, 1440, 2160].map(picture_size), [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)]);
    }

    fn test_run(buffers: &str) -> Option<Child> {
        convert::which("gst-launch-1.0").filter(|_| stream_rec::has_element("videotestsrc"))?;
        let source = ["videotestsrc", "pattern=red", buffers, "!", "video/x-raw,format=BGRx,width=400,height=400,framerate=30/1"]
            .map(String::from);
        Command::new("gst-launch-1.0").args(pipeline(&source, (1280, 720), 60)).stdout(Stdio::piped()).spawn().ok()
    }

    #[test]
    fn window_keeps_its_shape_and_the_end_is_noticed() {
        let Some(mut child) = test_run("num-buffers=2") else { return };
        let mut seen = Vec::new();
        let result = frames(&mut child, (1280, 720), &AtomicBool::new(false), |p| seen.push(p));
        child.wait().unwrap();
        assert!(result.is_err());
        let picture = seen.first().unwrap();
        let at = |x: usize| picture.as_slice()[360 * 1280 + x];
        assert!(at(640).r > 200 && at(640).g < 40 && at(640).b < 40);
        assert!(at(20).r < 20 && at(1260).r < 20);
    }

    #[test]
    fn stop_ends_the_stream() {
        let Some(mut child) = test_run("is-live=true") else { return };
        let stop = AtomicBool::new(false);
        let mut n = 0;
        let result = frames(&mut child, (1280, 720), &stop, |_| {
            n += 1;
            stop.store(n >= 3, Ordering::Release);
        });
        child.kill().ok();
        child.wait().unwrap();
        assert!(result.is_ok());
        assert_eq!(n, 3);
    }
}
