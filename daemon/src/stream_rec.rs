use crate::convert::{self, which};
use crate::portal::PortalError;
use crate::screencast::ScreenCast;
use crate::{i18n, log, paths, settings, stream};
use chrono::{DateTime, Local};
use std::io::{BufRead, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const ENDLESS: i64 = -1;
pub const LIMITS: [i64; 5] = [5, 10, 15, 0, ENDLESS];
pub const DEFAULT_LIMIT: i64 = 10;
pub const MANUAL_MAX_S: i64 = 15;
pub const COUNTDOWN_S: i64 = 3;
pub const MIN_PART_S: f64 = 1.0;
pub const SETUP_S: i64 = 1;
pub const FPS: u32 = 30;
pub const MAX_W: u32 = 1920;
pub const ENDLESS_MAX_S: i64 = 300;
pub const NAME_PREFIX: &str = "Stream_";
pub const LOG_NAME: &str = "stream.log";

pub const IDLE: &str = "idle";
pub const PREPARE: &str = "prepare";
pub const COUNTDOWN: &str = "countdown";
pub const RECORDING: &str = "rec";
pub const SAVING: &str = "save";

pub fn status_file() -> PathBuf {
    paths::config_dir().join("stream_status.json")
}

pub fn limits(endless: bool) -> Vec<i64> {
    LIMITS.iter().copied().filter(|v| endless || *v != ENDLESS).collect()
}

pub fn limit_of(value: f64, endless: bool) -> i64 {
    let whole = value.fract() == 0.0 && value.is_finite();
    if whole && limits(endless).contains(&(value as i64)) {
        value as i64
    } else {
        DEFAULT_LIMIT
    }
}

pub fn limit_label(value: i64) -> String {
    match value {
        0 => "✋".to_string(),
        ENDLESS => "♾".to_string(),
        v => format!("{v} s"),
    }
}

pub fn segment_s(gif_max_s: f64) -> i64 {
    (gif_max_s.trunc() as i64).clamp(1, 15)
}

pub fn total_s(limit: i64) -> i64 {
    match limit {
        0 => MANUAL_MAX_S,
        ENDLESS => ENDLESS_MAX_S,
        v => v,
    }
}

pub fn endless_on() -> bool {
    settings::load_layer().b("gif_endless")
}

pub const ELEMENTS: [(&str, &str); 4] = [
    ("pipewiresrc", "gst-plugin-pipewire"),
    ("videoconvert", "gst-plugins-base"),
    ("videorate", "gst-plugins-base"),
    ("y4menc", "gst-plugins-good"),
];

pub fn has_element(name: &str) -> bool {
    let Some(inspect) = which("gst-inspect-1.0") else { return true };
    Command::new(inspect)
        .arg(name)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(true)
}

pub fn missing_packages() -> Vec<&'static str> {
    let mut packages = Vec::new();
    let launcher = which("gst-launch-1.0").is_some();
    if !launcher {
        packages.push("gstreamer");
    }
    for (element, package) in ELEMENTS {
        if !packages.contains(&package) && (!launcher || !has_element(element)) {
            packages.push(package);
        }
    }
    if which("ffmpeg").is_none() {
        packages.push("ffmpeg");
    }
    packages
}

pub fn status_json(state: &str, seconds: i64, limit: i64, seg: i64) -> String {
    format!(
        "{{\"state\": {}, \"seconds\": {seconds}, \"limit\": {limit}, \"seg\": {seg}, \"max\": {ENDLESS_MAX_S}}}",
        serde_json::to_string(state).unwrap_or_default()
    )
}

pub fn write_status_to(file: &Path, state: &str, seconds: i64, limit: i64, seg: i64) {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).ok();
    }
    let tmp = file.with_extension("tmp");
    if std::fs::write(&tmp, status_json(state, seconds, limit, seg)).is_ok() {
        std::fs::rename(&tmp, file).ok();
    }
}

pub fn set_gesture_paused(paused: bool) {
    settings::update_file(&settings::layer_file(), &[("stream_rec", paused.into())]).ok();
}

pub fn out_name(now: DateTime<Local>) -> String {
    format!("{NAME_PREFIX}{}", now.format("%Y-%m-%d_%H-%M-%S"))
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

pub fn gst_command(fd: i32, node: u32) -> Vec<String> {
    let mut cmd = strings(&["gst-launch-1.0", "-q", "-e", "pipewiresrc"]);
    cmd.extend([format!("fd={fd}"), format!("path={node}")]);
    cmd.extend(strings(&["do-timestamp=true", "keepalive-time=1000", "!", "videoconvert", "!", "videorate", "!"]));
    cmd.push(format!("video/x-raw,format=I420,framerate={FPS}/1"));
    cmd.extend(strings(&["!", "y4menc", "!", "fdsink", "fd=1"]));
    cmd
}

pub fn ffmpeg_command(out: &Path, seg: i64) -> Vec<String> {
    let scale = format!("scale='2*trunc(min({MAX_W},iw)/2)':-2");
    let mut cmd = strings(&["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-f", "yuv4mpegpipe", "-i", "-"]);
    cmd.extend(["-vf".to_string(), scale]);
    cmd.extend(crate::convert::h264_args(23));
    if seg != 0 {
        cmd.extend(["-force_key_frames".to_string(), format!("expr:gte(t,n_forced*{seg})")]);
    }
    cmd.extend(strings(&["-pix_fmt", "yuv420p", "-movflags", "+faststart"]));
    cmd.push(out.to_string_lossy().into_owned());
    cmd
}

pub fn split_command(src: &Path, seg: i64, pattern: &Path) -> Vec<String> {
    let mut cmd = strings(&["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i"]);
    cmd.push(src.to_string_lossy().into_owned());
    cmd.extend(strings(&["-map", "0", "-c", "copy", "-f", "segment", "-segment_time"]));
    cmd.push(seg.to_string());
    cmd.extend(strings(&["-segment_time_delta", "0.05", "-reset_timestamps", "1"]));
    cmd.push(pattern.to_string_lossy().into_owned());
    cmd
}

pub fn split_pattern(src: &Path) -> PathBuf {
    let stem = src.file_stem().unwrap_or_default().to_string_lossy();
    src.with_file_name(format!("{stem}_%02d.mp4"))
}

pub fn is_part_of(stem: &str, name: &str) -> bool {
    name.strip_prefix(stem)
        .and_then(|rest| rest.strip_prefix('_'))
        .and_then(|rest| rest.strip_suffix(".mp4"))
        .is_some_and(|n| n.len() == 2 && n.chars().all(|c| c.is_ascii_digit()))
}

pub fn find_parts(src: &Path) -> Vec<PathBuf> {
    let stem = src.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let dir = src.parent().unwrap_or(Path::new("."));
    let mut parts: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.file_name().is_some_and(|n| is_part_of(&stem, &n.to_string_lossy())))
                .collect()
        })
        .unwrap_or_default();
    parts.sort();
    parts
}

pub fn drop_last_part(count: usize, recorded: f64, seg: i64) -> bool {
    count > 1 && seg > 0 && recorded % (seg as f64) < MIN_PART_S
}

pub fn last_line(text: &str) -> Option<String> {
    text.trim().lines().last().map(str::to_string)
}

pub fn split_video(src: &Path, seg: i64, recorded: f64) -> Result<Vec<PathBuf>, String> {
    let cmd = split_command(src, seg, &split_pattern(src));
    let run = Command::new(&cmd[0]).args(&cmd[1..]).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    let mut parts = find_parts(src);
    if !run.status.success() || parts.is_empty() {
        let stderr = String::from_utf8_lossy(&run.stderr);
        return Err(last_line(&stderr).unwrap_or_else(|| format!("ffmpeg: Code {}", run.status.code().unwrap_or(-1))));
    }
    if drop_last_part(parts.len(), recorded, seg) {
        if let Some(last) = parts.pop() {
            std::fs::remove_file(last).ok();
        }
    }
    Ok(parts)
}

pub fn move_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    std::fs::copy(src, dst)?;
    std::fs::remove_file(src)
}

pub fn keep_fd_open(fd: i32) -> std::io::Result<()> {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn wait_stop(stop: &AtomicBool, time: Duration) -> bool {
    let end = Instant::now() + time;
    loop {
        if stop.load(Ordering::SeqCst) {
            return true;
        }
        let now = Instant::now();
        if now >= end {
            return false;
        }
        std::thread::sleep((end - now).min(Duration::from_millis(50)));
    }
}

fn wait_for(child: &mut Child, name: &str, timeout: Duration) -> Result<ExitStatus, String> {
    let end = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(status);
        }
        if Instant::now() >= end {
            return Err(format!("{name} timed out after {} seconds", timeout.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn read_all(child: &mut Child) -> std::thread::JoinHandle<Vec<u8>> {
    let err = child.stderr.take();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut err) = err {
            let _ = err.read_to_end(&mut buf);
        }
        buf
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum RecError {
    Cancelled(String),
    Portal(String),
    Failed(String),
}

impl From<PortalError> for RecError {
    fn from(e: PortalError) -> Self {
        match e {
            PortalError::Cancelled(s) => RecError::Cancelled(s),
            PortalError::Failed(s) => RecError::Portal(s),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub state: &'static str,
    pub seconds: i64,
    pub limit: i64,
    pub seg: i64,
    pub message: String,
    pub setup: bool,
}

impl Default for Snapshot {
    fn default() -> Self {
        Snapshot { state: IDLE, seconds: 0, limit: DEFAULT_LIMIT, seg: 0, message: String::new(), setup: false }
    }
}

impl Snapshot {
    pub fn busy(&self) -> bool {
        self.state != IDLE
    }
}

pub fn label(s: &Snapshot, short: bool, lang: &str) -> String {
    let t = |key: &str| i18n::tr(lang, key, &[]);
    match s.state {
        PREPARE if !s.message.is_empty() => format!("👀  {}", t("stream_look_desktop")),
        PREPARE => format!("⏳  {}", t("stream_prepare")),
        RECORDING if s.setup => format!("⏳  {}", t("stream_setup_check")),
        COUNTDOWN => format!("⏹  {} …", s.seconds),
        RECORDING if s.seg != 0 => {
            let left = s.seg - s.seconds.rem_euclid(s.seg);
            let soon = left <= COUNTDOWN_S && s.seconds + left < ENDLESS_MAX_S;
            let next = if soon { format!("  ⏭ {left}") } else { String::new() };
            format!("🔴  {} s ♾{next}  ⏹", s.seconds)
        }
        RECORDING => {
            let total = if s.limit != 0 { s.limit } else { MANUAL_MAX_S };
            format!("🔴  {} / {total} s  ⏹", s.seconds)
        }
        SAVING => format!("⏳  {}", t("stream_saving")),
        _ => format!("🎥  {}", t(if short { "stream_go" } else { "stream_start" })),
    }
}

pub fn report_line(s: &Snapshot, lang: &str) -> String {
    let text = |v: &str| serde_json::to_string(v).unwrap_or_default();
    format!(
        "{{\"state\": {}, \"label\": {}, \"message\": {}, \"busy\": {}}}",
        text(s.state),
        text(&label(s, true, lang)),
        text(&s.message),
        s.busy()
    )
}

pub fn cut(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

pub struct Recorder {
    pub snap: Snapshot,
    pub recorded: f64,
    pub lang: String,
    stop: Arc<AtomicBool>,
    on_change: Box<dyn FnMut(&Snapshot)>,
}

impl Recorder {
    pub fn new(lang: &str, stop: Arc<AtomicBool>, on_change: impl FnMut(&Snapshot) + 'static) -> Recorder {
        Recorder { snap: Snapshot::default(), recorded: 0.0, lang: lang.to_string(), stop, on_change: Box::new(on_change) }
    }

    fn tr(&self, key: &str, args: &[(&str, &str)]) -> String {
        i18n::tr(&self.lang, key, args)
    }

    fn set(&mut self, state: &'static str, seconds: i64, message: Option<String>) {
        self.snap.state = state;
        self.snap.seconds = seconds;
        if let Some(message) = message {
            self.snap.message = message;
        }
        if !self.snap.setup {
            write_status_to(&status_file(), state, seconds, self.snap.limit, self.snap.seg);
        }
        (self.on_change)(&self.snap);
    }

    pub fn start(&mut self, setup: bool) {
        if self.snap.busy() {
            return;
        }
        let missing = missing_packages();
        if !missing.is_empty() {
            let text = self.tr("stream_missing", &[("packages", &missing.join(", "))]);
            self.set(IDLE, 0, Some(text));
            return;
        }
        self.snap.setup = setup;
        if setup {
            stream::forget_window();
            self.snap.limit = SETUP_S;
            self.snap.seg = 0;
        } else {
            self.snap.limit = limit_of(settings::load_ui().f("stream_limit", DEFAULT_LIMIT as f64), endless_on());
            self.snap.seg = if self.snap.limit == ENDLESS {
                segment_s(settings::load_layer().f("gif_max_s", 15.0))
            } else {
                0
            };
        }
        let hint = if stream::has_window() { String::new() } else { self.tr("stream_pick_hint", &[]) };
        self.set(PREPARE, 0, Some(hint));
    }

    pub fn run(&mut self) {
        if !self.snap.busy() {
            return;
        }
        let mut cast = ScreenCast::new(self.stop.clone());
        let tmp = std::env::temp_dir().join(format!("viewshot-stream-{}-{}", std::process::id(), crate::portal::token_hex(4)));
        let result = std::fs::create_dir_all(&tmp)
            .map_err(|e| RecError::Failed(e.to_string()))
            .and_then(|_| self.work(&mut cast, &tmp));
        match result {
            Ok(()) => {}
            Err(RecError::Cancelled(e)) => {
                log::line(&format!("Desktop-GIF: {e}"));
                let text = if stream::has_window() { String::new() } else { self.tr("stream_setup_needed", &[]) };
                self.set(IDLE, 0, Some(text));
            }
            Err(RecError::Portal(e)) => {
                log::line(&format!("Desktop-GIF: {e}"));
                let text = self.tr("stream_no_portal", &[]);
                self.set(IDLE, 0, Some(text));
            }
            Err(RecError::Failed(e)) => {
                log::line(&format!("Desktop-GIF fehlgeschlagen: {e}"));
                let text = self.tr("stream_failed", &[("error", &cut(&e, 120))]);
                self.set(IDLE, 0, Some(text));
            }
        }
        cast.close();
        set_gesture_paused(false);
        std::fs::remove_dir_all(&tmp).ok();
    }

    fn work(&mut self, cast: &mut ScreenCast, tmp: &Path) -> Result<(), RecError> {
        cast.open()?;
        if self.snap.setup {
            self.record(cast, &tmp.join("setup.mp4"))?;
            let text = self.tr("stream_setup_done", &[]);
            self.set(IDLE, 0, Some(text));
            return Ok(());
        }
        set_gesture_paused(true);
        for left in (1..=COUNTDOWN_S).rev() {
            self.set(COUNTDOWN, left, None);
            if wait_stop(&self.stop, Duration::from_secs(1)) {
                return Err(RecError::Cancelled("Countdown abgebrochen".into()));
            }
        }
        let video = tmp.join(format!("{}.mp4", out_name(Local::now())));
        self.record(cast, &video)?;
        cast.close();
        set_gesture_paused(false);
        self.set(SAVING, 0, None);
        let saved = self.save(&video).map_err(RecError::Failed)?;
        let name = saved.first().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let text = if saved.len() == 1 {
            self.tr("stream_saved", &[("name", &name)])
        } else {
            self.tr("stream_saved_parts", &[("n", &saved.len().to_string()), ("name", &name)])
        };
        self.set(IDLE, 0, Some(text));
        Ok(())
    }

    fn record(&mut self, cast: &ScreenCast, video: &Path) -> Result<(), RecError> {
        let total = total_s(self.snap.limit) as f64;
        let fd = cast.fd().ok_or_else(|| RecError::Portal("OpenPipeWireRemote: kein fd".into()))?;
        let g = gst_command(fd, cast.node);
        let mut gst_cmd = Command::new(&g[0]);
        gst_cmd.args(&g[1..]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        unsafe {
            gst_cmd.pre_exec(move || keep_fd_open(fd));
        }
        let mut gst = gst_cmd.spawn().map_err(|e| RecError::Failed(format!("gst-launch-1.0: {e}")))?;
        let pipe = gst.stdout.take().map(Stdio::from).unwrap_or_else(Stdio::null);
        let f = ffmpeg_command(video, self.snap.seg);
        let mut ff = match Command::new(&f[0]).args(&f[1..]).stdin(pipe).stdout(Stdio::null()).stderr(Stdio::piped()).spawn() {
            Ok(ff) => ff,
            Err(e) => {
                let _ = gst.kill();
                let _ = gst.wait();
                return Err(RecError::Failed(format!("ffmpeg: {e}")));
            }
        };
        let gst_err = read_all(&mut gst);
        let ff_err = read_all(&mut ff);
        let started = Instant::now();
        loop {
            let elapsed = started.elapsed().as_secs_f64();
            self.set(RECORDING, elapsed as i64, None);
            let ended = matches!(gst.try_wait(), Ok(Some(_))) || matches!(ff.try_wait(), Ok(Some(_)));
            if elapsed >= total || ended {
                break;
            }
            if wait_stop(&self.stop, Duration::from_millis(250)) {
                break;
            }
        }
        self.recorded = started.elapsed().as_secs_f64();
        if matches!(gst.try_wait(), Ok(None)) {
            unsafe {
                libc::kill(gst.id() as i32, libc::SIGINT);
            }
        }
        let waited = wait_for(&mut gst, "gst-launch-1.0", Duration::from_secs(10))
            .and_then(|_| wait_for(&mut ff, "ffmpeg", Duration::from_secs(60)));
        for proc in [&mut gst, &mut ff] {
            if matches!(proc.try_wait(), Ok(None)) {
                let _ = proc.kill();
                let _ = proc.wait();
            }
        }
        let ff_text = String::from_utf8_lossy(&ff_err.join().unwrap_or_default()).to_string();
        let gst_text = String::from_utf8_lossy(&gst_err.join().unwrap_or_default()).to_string();
        let status = waited.map_err(RecError::Failed)?;
        let size = std::fs::metadata(video).map(|m| if m.is_file() { m.len() } else { 0 }).unwrap_or(0);
        if !status.success() || size == 0 {
            let err = if ff_text.trim().is_empty() { gst_text } else { ff_text };
            return Err(RecError::Failed(
                last_line(&err).unwrap_or_else(|| format!("ffmpeg: Code {}", status.code().unwrap_or(-1))),
            ));
        }
        Ok(())
    }

    fn save(&mut self, video: &Path) -> Result<Vec<PathBuf>, String> {
        let folder = paths::gif_vid_dir();
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let layer = settings::load_layer();
        let video_mode = layer.b("rec_video");
        let split = self.snap.seg != 0 && (!video_mode || layer.b("video_split"));
        let parts = if split { split_video(video, self.snap.seg, self.recorded)? } else { vec![video.to_path_buf()] };
        let mut saved = Vec::new();
        if video_mode {
            for part in parts {
                let stem = part.file_stem().unwrap_or_default().to_string_lossy().to_string();
                let target = convert::free_name(&folder, &stem, ".mp4");
                move_file(&part, &target).map_err(|e| e.to_string())?;
                saved.push(target);
            }
            return Ok(saved);
        }
        let cfg = settings::load_ui();
        let shrink_on = cfg.0.get("conv_shrink").map(|v| settings::truthy(Some(v))).unwrap_or(true);
        let shrink = shrink_on.then(|| cfg.f("conv_target_mb", 10.0) as u32);
        let fps = cfg.f("conv_fps", 12.0) as u32;
        let side = cfg.f("conv_side", 480.0) as u32;
        for part in parts {
            let result = convert::video_to_gif(&part, fps, side, 0.0, shrink, Some(&folder))?;
            saved.push(result.path);
        }
        Ok(saved)
    }
}

pub fn main(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--check") {
        return 0;
    }
    run_helper(args.iter().any(|a| a == "--setup"))
}

pub fn run_helper(setup: bool) -> i32 {
    log::start_named(LOG_NAME);
    let stop = Arc::new(AtomicBool::new(false));
    let stdin_stop = stop.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if line.trim() == "stop" {
                stdin_stop.store(true, Ordering::SeqCst);
            }
        }
    });
    let lang = settings::load_ui().s("language");
    let report_lang = lang.clone();
    let mut last = String::new();
    let mut rec = Recorder::new(&lang, stop, move |snap| {
        let line = report_line(snap, &report_lang);
        if line != last {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{line}");
            let _ = out.flush();
            last = line;
        }
    });
    set_gesture_paused(false);
    rec.start(setup);
    rec.run();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn commands_like_python() {
        assert_eq!(
            gst_command(7, 42).join(" "),
            "gst-launch-1.0 -q -e pipewiresrc fd=7 path=42 do-timestamp=true keepalive-time=1000 ! videoconvert ! videorate ! video/x-raw,format=I420,framerate=30/1 ! y4menc ! fdsink fd=1"
        );
        assert_eq!(
            ffmpeg_command(Path::new("/t/a.mp4"), 0).join(" "),
            "ffmpeg -hide_banner -loglevel error -y -f yuv4mpegpipe -i - -vf scale='2*trunc(min(1920,iw)/2)':-2 -c:v libx264 -preset veryfast -crf 23 -pix_fmt yuv420p -movflags +faststart /t/a.mp4"
        );
        assert_eq!(
            ffmpeg_command(Path::new("/t/a.mp4"), 10).join(" "),
            "ffmpeg -hide_banner -loglevel error -y -f yuv4mpegpipe -i - -vf scale='2*trunc(min(1920,iw)/2)':-2 -c:v libx264 -preset veryfast -crf 23 -force_key_frames expr:gte(t,n_forced*10) -pix_fmt yuv420p -movflags +faststart /t/a.mp4"
        );
        let src = Path::new("/t/Stream_x.mp4");
        assert_eq!(split_pattern(src), Path::new("/t/Stream_x_%02d.mp4"));
        assert_eq!(
            split_command(src, 10, &split_pattern(src)).join(" "),
            "ffmpeg -hide_banner -loglevel error -y -i /t/Stream_x.mp4 -map 0 -c copy -f segment -segment_time 10 -segment_time_delta 0.05 -reset_timestamps 1 /t/Stream_x_%02d.mp4"
        );
    }

    #[test]
    fn names_limits_and_segments() {
        let t = Local.with_ymd_and_hms(2026, 12, 14, 9, 5, 7).unwrap();
        assert_eq!(out_name(t), "Stream_2026-12-14_09-05-07");
        assert_eq!(limits(false), vec![5, 10, 15, 0]);
        assert_eq!(limits(true), vec![5, 10, 15, 0, -1]);
        assert_eq!(limit_of(15.0, false), 15);
        assert_eq!(limit_of(-1.0, false), DEFAULT_LIMIT);
        assert_eq!(limit_of(-1.0, true), ENDLESS);
        assert_eq!(limit_of(0.0, false), 0);
        assert_eq!(limit_of(7.0, true), DEFAULT_LIMIT);
        assert_eq!(limit_of(5.5, true), DEFAULT_LIMIT);
        assert_eq!((limit_label(0), limit_label(-1), limit_label(10)), ("✋".into(), "♾".into(), "10 s".into()));
        assert_eq!((segment_s(0.0), segment_s(7.9), segment_s(40.0)), (1, 7, 15));
        assert_eq!((total_s(0), total_s(ENDLESS), total_s(5)), (15, 300, 5));
        assert!(drop_last_part(3, 20.5, 10));
        assert!(!drop_last_part(3, 21.0, 10));
        assert!(!drop_last_part(1, 0.5, 10));
        assert_eq!(cut("äöü", 2), "äö");
    }

    #[test]
    fn parts_are_found_and_sorted() {
        let dir = std::env::temp_dir().join(format!("viewshot-streamrec-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["S_02.mp4", "S_01.mp4", "S_1.mp4", "S_001.mp4", "S.mp4", "T_01.mp4", "S_ab.mp4"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        assert_eq!(find_parts(&dir.join("S.mp4")), vec![dir.join("S_01.mp4"), dir.join("S_02.mp4")]);
        move_file(&dir.join("S.mp4"), &dir.join("moved.mp4")).unwrap();
        assert!(dir.join("moved.mp4").is_file() && !dir.join("S.mp4").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn status_and_protocol_lines() {
        assert_eq!(status_json("rec", 3, 10, 0), r#"{"state": "rec", "seconds": 3, "limit": 10, "seg": 0, "max": 300}"#);
        let dir = std::env::temp_dir().join(format!("viewshot-streamstatus-{}", std::process::id()));
        let file = dir.join("stream_status.json");
        write_status_to(&file, "countdown", 2, -1, 15);
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!((v["state"].as_str(), v["limit"].as_i64(), v["seg"].as_i64()), (Some("countdown"), Some(-1), Some(15)));
        assert!(!dir.join("stream_status.tmp").exists());
        std::fs::remove_dir_all(&dir).ok();

        let mut s = Snapshot { state: RECORDING, seconds: 3, ..Snapshot::default() };
        assert_eq!(report_line(&s, "en"), r#"{"state": "rec", "label": "🔴  3 / 10 s  ⏹", "message": "", "busy": true}"#);
        let parsed = stream::parse(&report_line(&s, "en")).unwrap();
        assert_eq!(parsed.label, "🔴  3 / 10 s  ⏹");
        assert_eq!(stream::state_of(&report_line(&s, "en")).as_deref(), Some("rec"));
        s.limit = 0;
        assert_eq!(label(&s, true, "en"), "🔴  3 / 15 s  ⏹");
        s.seg = 10;
        s.seconds = 7;
        assert_eq!(label(&s, true, "en"), "🔴  7 s ♾  ⏭ 3  ⏹");
        s.seconds = 4;
        assert_eq!(label(&s, true, "en"), "🔴  4 s ♾  ⏹");
        s.seconds = 297;
        assert_eq!(label(&s, true, "en"), "🔴  297 s ♾  ⏹");
        s.setup = true;
        assert_eq!(label(&s, true, "en"), "⏳  Checking …");
        let c = Snapshot { state: COUNTDOWN, seconds: 2, ..Snapshot::default() };
        assert_eq!(label(&c, true, "de"), "⏹  2 …");
        let mut p = Snapshot { state: PREPARE, ..Snapshot::default() };
        assert_eq!(label(&p, true, "en"), "⏳  Choosing window …");
        p.message = "x".into();
        assert_eq!(label(&p, true, "en"), "👀  Desktop: pick VRChat");
        let idle = Snapshot { message: "✔ Saved: \"a\".gif".into(), ..Snapshot::default() };
        assert_eq!(label(&idle, true, "en"), "🎥  Start");
        assert_eq!(label(&idle, false, "en"), "🎥  Record desktop GIF");
        assert_eq!(
            report_line(&idle, "en"),
            r#"{"state": "idle", "label": "🎥  Start", "message": "✔ Saved: \"a\".gif", "busy": false}"#
        );
        assert_eq!(label(&Snapshot { state: SAVING, ..Snapshot::default() }, true, "de"), "⏳  Speichert …");
    }

    #[test]
    fn missing_never_names_python() {
        assert!(missing_packages().iter().all(|p| !p.contains("python")));
        assert_eq!(main(&["--check".to_string()]), 0);
    }

    #[test]
    fn fd_stays_open_for_child() {
        let (r, w) = std::os::unix::net::UnixStream::pair().unwrap();
        use std::os::fd::AsRawFd;
        let fd = r.as_raw_fd();
        keep_fd_open(fd).unwrap();
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
        assert_eq!(flags & libc::FD_CLOEXEC, 0);
        assert!(keep_fd_open(-1).is_err());
        drop(w);
    }
}
