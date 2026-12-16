use crate::convert::{self, Converted};
use crate::{gifshrink, paths};
use serde_json::Value;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const GIF_MAX_S: u32 = 60;
pub const VIDEO_MAX_S: u32 = 300;
pub const VIDEO_MAX_SIDE: u32 = 1920;
pub const VIDEO_FPS: u32 = 30;
pub const MIN_LEN_S: f64 = 0.1;
pub const TRIM_DECIMALS: u32 = 2;
pub const MEME_GIF_SIDE: u32 = 640;
pub const STILL_EXTS: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];
pub const PREVIEW_FPS: f64 = 12.0;
pub const PREVIEW_MAX_S: f64 = 15.0;
pub const STRIP_COUNT: u32 = 12;
pub const STRIP_H: u32 = 60;
pub const STRIP_PLAY_FRAMES: f64 = 300.0;
pub const PALETTE: &str =
    "split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle";

#[derive(Debug, Clone, PartialEq)]
pub enum EditError {
    NoFfmpeg,
    TooLong { total: f64, limit: u32 },
    TooShort,
    Failed(String),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EditError::NoFfmpeg => write!(f, "ffmpeg"),
            EditError::TooLong { total, limit } => write!(f, "{total:.1} s > {limit} s"),
            EditError::TooShort => write!(f, "zu kurz"),
            EditError::Failed(text) => write!(f, "{text}"),
        }
    }
}

impl From<String> for EditError {
    fn from(text: String) -> Self {
        if text == "ffmpeg" {
            EditError::NoFfmpeg
        } else {
            EditError::Failed(text)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Info {
    pub duration: f64,
    pub w: u32,
    pub h: u32,
    pub fps: f64,
}

pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

pub fn fmt_g(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let digits = (5 - x.abs().log10().floor() as i32).max(0) as usize;
    let text = format!("{x:.digits$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

fn s(text: impl AsRef<str>) -> String {
    text.as_ref().to_string()
}

fn p(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn ext(path: &Path) -> String {
    path.extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default()
}

pub fn ffprobe() -> Option<PathBuf> {
    convert::which("ffprobe")
}

pub fn is_gif(path: &Path) -> bool {
    ext(path) == ".gif"
}

pub fn is_still(path: &Path) -> bool {
    STILL_EXTS.contains(&ext(path).as_str())
}

pub fn is_editable(path: &Path) -> bool {
    is_gif(path) || convert::VIDEO_EXTS.contains(&ext(path).as_str())
}

pub fn rotation(stream: &Value) -> i32 {
    let mut values = vec![stream.get("tags").and_then(|t| t.get("rotate")).cloned()];
    if let Some(list) = stream.get("side_data_list").and_then(Value::as_array) {
        values.extend(list.iter().map(|side| side.get("rotation").cloned()));
    }
    for value in values.into_iter().flatten() {
        let number = match &value {
            Value::Number(n) => n.as_f64(),
            Value::String(text) => text.trim().parse::<f64>().ok(),
            _ => None,
        };
        if let Some(n) = number {
            return (n as i32).rem_euclid(360);
        }
    }
    0
}

pub fn parse_probe(json: &str) -> Info {
    let data: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let stream = data.get("streams").and_then(|s| s.get(0)).cloned().unwrap_or(Value::Null);
    let rate = stream.get("avg_frame_rate").and_then(Value::as_str).unwrap_or("0/1");
    let (num, den) = rate.split_once('/').unwrap_or((rate, "1"));
    let den: f64 = if den.is_empty() { 1.0 } else { den.parse().unwrap_or(0.0) };
    let fps = num.parse::<f64>().ok().filter(|_| den != 0.0).map(|n| n / den).unwrap_or(0.0);
    let duration = match data.get("format").and_then(|f| f.get("duration")) {
        Some(Value::String(text)) => text.parse().unwrap_or(0.0),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        _ => 0.0,
    };
    let dim = |key: &str| stream.get(key).and_then(Value::as_u64).unwrap_or(0) as u32;
    let (mut w, mut h) = (dim("width"), dim("height"));
    if matches!(rotation(&stream), 90 | 270) {
        std::mem::swap(&mut w, &mut h);
    }
    Info { duration, w, h, fps }
}

pub fn probe(path: &Path) -> Result<Info, EditError> {
    let tool = ffprobe().ok_or(EditError::NoFfmpeg)?;
    let run = Command::new(tool)
        .args(["-v", "error", "-select_streams", "v:0", "-show_streams", "-show_entries", "format=duration"])
        .args(["-of", "json"])
        .arg(path)
        .output()
        .map_err(|e| EditError::Failed(e.to_string()))?;
    if !run.status.success() {
        let stderr = String::from_utf8_lossy(&run.stderr);
        return Err(EditError::Failed(stderr.trim().lines().last().unwrap_or("ffprobe").to_string()));
    }
    Ok(parse_probe(&String::from_utf8_lossy(&run.stdout)))
}

pub fn duration(path: &Path) -> Result<f64, EditError> {
    probe(path).map(|info| info.duration)
}

pub fn frame_png(path: &Path, t: f64, out: &Path) -> bool {
    let Some(tool) = convert::ffmpeg() else { return false };
    Command::new(tool)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-ss", &format!("{:.3}", t.max(0.0)), "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-vf", "scale='min(480,iw)':-2"])
        .arg(out)
        .output()
        .map(|run| run.status.success() && out.is_file())
        .unwrap_or(false)
}

fn base(tool: &Path) -> Vec<String> {
    vec![p(tool), s("-hide_banner"), s("-loglevel"), s("error"), s("-y")]
}

fn mp4_tail() -> Vec<String> {
    let mut tail = convert::h264_args(20);
    tail.extend(["-pix_fmt", "yuv420p"].map(s));
    tail
}

pub fn trim_command(tool: &Path, src: &Path, start: f64, end: f64, out: &Path) -> Vec<String> {
    let length = format!("{:.3}", end - start);
    let mut cmd = base(tool);
    cmd.extend([s("-ss"), format!("{start:.3}")]);
    if is_gif(src) {
        cmd.extend([s("-t"), length, s("-i"), p(src), s("-filter_complex"), s(PALETTE)]);
        cmd.extend(["-loop", "0", "-f", "gif"].map(s));
    } else {
        cmd.extend([s("-i"), p(src), s("-t"), length]);
        cmd.extend(mp4_tail());
        cmd.extend(["-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", "-f", "mp4"].map(s));
    }
    cmd.push(p(out));
    cmd
}

pub fn fit(w: u32, h: u32, side: u32) -> (u32, u32) {
    let scale = (side as f64 / w.max(h).max(1) as f64).min(1.0);
    let even = |v: u32| (((v as f64 * scale) as u32) / 2 * 2).max(2);
    (even(w), even(h))
}

pub fn merge_command(
    tool: &Path,
    srcs: &[PathBuf],
    out: &Path,
    as_gif: bool,
    size: (u32, u32),
    fps: f64,
    cuts: Option<&[(f64, f64)]>,
) -> Vec<String> {
    let (w, h) = size;
    let mut cmd = base(tool);
    for (i, src) in srcs.iter().enumerate() {
        if let Some((start, end)) = cuts.and_then(|c| c.get(i)) {
            cmd.extend([s("-ss"), format!("{start:.3}"), s("-t"), format!("{:.3}", end - start)]);
        }
        cmd.extend([s("-i"), p(src)]);
    }
    let parts: Vec<String> = (0..srcs.len())
        .map(|i| {
            format!(
                "[{i}:v]scale={w}:{h}:force_original_aspect_ratio=decrease,\
                 pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps={},format=yuv420p[v{i}]",
                fmt_g(fps)
            )
        })
        .collect();
    let inputs: String = (0..srcs.len()).map(|i| format!("[v{i}]")).collect();
    let chain = format!("{};{inputs}concat=n={}:v=1:a=0", parts.join(";"), srcs.len());
    if as_gif {
        cmd.extend([s("-filter_complex"), format!("{chain}[v];[v]{PALETTE}")]);
        cmd.extend(["-loop", "0", "-f", "gif"].map(s));
    } else {
        cmd.extend([s("-filter_complex"), format!("{chain}[v]"), s("-map"), s("[v]")]);
        cmd.extend(mp4_tail());
        cmd.extend(["-movflags", "+faststart", "-f", "mp4"].map(s));
    }
    cmd.push(p(out));
    cmd
}

pub fn meme_size(w: u32, h: u32, as_gif: bool) -> (u32, u32) {
    fit(w, h, if as_gif { MEME_GIF_SIDE } else { VIDEO_MAX_SIDE })
}

pub fn rotate_filter(rotate: i32) -> &'static str {
    match rotate.rem_euclid(360) {
        90 => "transpose=1,",
        180 => "transpose=1,transpose=1,",
        270 => "transpose=2,",
        _ => "",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn meme_command(
    tool: &Path,
    src: &Path,
    overlay: &Path,
    out: &Path,
    size: (u32, u32),
    top: u32,
    total_h: u32,
    crop: Option<&Crop>,
    rotate: i32,
) -> Vec<String> {
    let (w, h) = size;
    let cut = crop.map(|c| format!("crop={}:{}:{}:{},", c.w, c.h, c.x, c.y)).unwrap_or_default();
    let chain = format!(
        "[0:v]{}{cut}scale={w}:{h}:flags=lanczos,setsar=1,pad={w}:{total_h}:0:{top}:color=black[b];\
         [b][1:v]overlay=0:0:format=auto",
        rotate_filter(rotate)
    );
    let mut cmd = base(tool);
    cmd.extend([s("-i"), p(src), s("-i"), p(overlay)]);
    if is_gif(src) {
        cmd.extend([s("-filter_complex"), format!("{chain},{PALETTE}")]);
        cmd.extend(["-loop", "0", "-f", "gif"].map(s));
    } else if is_still(src) {
        cmd.extend([s("-filter_complex"), chain]);
        cmd.extend(["-frames:v", "1", "-update", "1", "-f", "image2", "-c:v", "png"].map(s));
    } else {
        cmd.extend([s("-filter_complex"), format!("{chain},format=yuv420p[v]"), s("-map"), s("[v]")]);
        cmd.extend(["-map", "0:a?"].map(s));
        cmd.extend(mp4_tail());
        cmd.extend(["-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", "-f", "mp4"].map(s));
    }
    cmd.push(p(out));
    cmd
}

pub fn limit_s(as_gif: bool) -> u32 {
    if as_gif {
        GIF_MAX_S
    } else {
        VIDEO_MAX_S
    }
}

pub fn finish(out: &Path, shrink_mb: Option<u32>) -> Result<Converted, EditError> {
    let size = |path: &Path| std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut shrunk = false;
    if let Some(mb) = shrink_mb.filter(|mb| *mb > 0) {
        if is_gif(out) && size(out) > convert::target_bytes(mb) {
            gifshrink::compress(out, false, convert::target_bytes(mb))?;
            shrunk = true;
        }
    }
    Ok(Converted { path: out.to_path_buf(), size: size(out), shrunk })
}

fn out_folder(folder: Option<&Path>) -> Result<PathBuf, EditError> {
    let folder = folder.map(Path::to_path_buf).unwrap_or_else(paths::convert_dir);
    std::fs::create_dir_all(&folder).map_err(|e| EditError::Failed(e.to_string()))?;
    Ok(folder)
}

fn stem(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn trim(
    src: &Path,
    start: f64,
    end: f64,
    shrink_mb: Option<u32>,
    folder: Option<&Path>,
) -> Result<Converted, EditError> {
    let tool = convert::ffmpeg().ok_or(EditError::NoFfmpeg)?;
    if end - start < MIN_LEN_S {
        return Err(EditError::TooShort);
    }
    let out = convert::free_name(&out_folder(folder)?, &format!("{}_cut", stem(src)), &ext(src));
    let tmp = convert::part_file(&out);
    convert::run_ffmpeg(&trim_command(&tool, src, start, end, &tmp), &out, &tmp)?;
    finish(&out, shrink_mb)
}

pub fn merge(
    srcs: &[PathBuf],
    as_gif: bool,
    gif_fps: u32,
    gif_side: u32,
    shrink_mb: Option<u32>,
    cuts: Option<&[(f64, f64)]>,
    folder: Option<&Path>,
) -> Result<Converted, EditError> {
    let tool = convert::ffmpeg().ok_or(EditError::NoFfmpeg)?;
    let infos = srcs.iter().map(|src| probe(src)).collect::<Result<Vec<_>, _>>()?;
    let total: f64 = match cuts {
        Some(cuts) => cuts.iter().map(|(start, end)| end - start).sum(),
        None => infos.iter().map(|info| info.duration).sum(),
    };
    let limit = limit_s(as_gif);
    if total > limit as f64 + 0.05 {
        return Err(EditError::TooLong { total, limit });
    }
    let first = infos.first().ok_or(EditError::Failed(s("nichts gewählt")))?;
    let (size, fps) = if as_gif {
        (fit(first.w, first.h, gif_side), gif_fps)
    } else {
        (fit(first.w, first.h, VIDEO_MAX_SIDE), VIDEO_FPS)
    };
    let name = format!("Merge_{}", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
    let out = convert::free_name(&out_folder(folder)?, &name, if as_gif { ".gif" } else { ".mp4" });
    let tmp = convert::part_file(&out);
    convert::run_ffmpeg(&merge_command(&tool, srcs, &tmp, as_gif, size, fps as f64, cuts), &out, &tmp)?;
    finish(&out, shrink_mb)
}

#[allow(clippy::too_many_arguments)]
pub fn meme(
    src: &Path,
    overlay: &Path,
    size: (u32, u32),
    top: u32,
    total_h: u32,
    shrink_mb: Option<u32>,
    crop: Option<&Crop>,
    suffix: &str,
    rotate: i32,
    folder: Option<&Path>,
) -> Result<Converted, EditError> {
    let tool = convert::ffmpeg().ok_or(EditError::NoFfmpeg)?;
    let out_ext = if is_gif(src) {
        ".gif"
    } else if is_still(src) {
        ".png"
    } else {
        ".mp4"
    };
    let out = convert::free_name(&out_folder(folder)?, &format!("{}{suffix}", stem(src)), out_ext);
    let tmp = convert::part_file(&out);
    let cmd = meme_command(&tool, src, overlay, &tmp, size, top, total_h, crop, rotate);
    convert::run_ffmpeg(&cmd, &out, &tmp)?;
    finish(&out, shrink_mb)
}

pub fn preview_gif(src: &Path, out: &Path, size: (u32, u32), fps: f64, max_s: f64) -> bool {
    let Some(tool) = convert::ffmpeg() else { return false };
    let (w, h) = size;
    Command::new(tool)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-t", &fmt_g(max_s), "-i"])
        .arg(src)
        .args(["-filter_complex", &format!("fps={},scale={w}:{h},{PALETTE}", fmt_g(fps))])
        .args(["-loop", "0", "-f", "gif"])
        .arg(out)
        .output()
        .map(|run| run.status.success() && out.is_file())
        .unwrap_or(false)
}

pub fn trim_preview_fps(length: f64) -> f64 {
    (STRIP_PLAY_FRAMES / length.max(0.1)).clamp(2.0, PREVIEW_FPS)
}

pub fn filmstrip_command(tool: &Path, src: &Path, out: &Path, length: f64, count: u32, height: u32) -> Vec<String> {
    let rate = count as f64 / length.max(0.1);
    let mut cmd = vec![p(tool), s("-hide_banner"), s("-loglevel"), s("error"), s("-y"), s("-i"), p(src)];
    cmd.extend([s("-vf"), format!("fps={rate:.5},scale=-2:{height},tile={count}x1"), s("-frames:v"), s("1")]);
    cmd.push(p(out));
    cmd
}

pub fn filmstrip(src: &Path, out: &Path, length: f64) -> bool {
    let Some(tool) = convert::ffmpeg() else { return false };
    let cmd = filmstrip_command(&tool, src, out, length, STRIP_COUNT, STRIP_H);
    Command::new(&cmd[0])
        .args(&cmd[1..])
        .output()
        .map(|run| run.status.success() && out.is_file())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PYTHON: &str = r#"{"trim_gif": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-ss", "1.000", "-t", "2.500", "-i", "a.gif", "-filter_complex", "split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle", "-loop", "0", "-f", "gif", "o.part"], "trim_vid": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-ss", "2.000", "-i", "a.mp4", "-t", "3.000", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", "-f", "mp4", "o.part"], "merge_gif": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", "a.gif", "-i", "b.mp4", "-filter_complex", "[0:v]scale=320:240:force_original_aspect_ratio=decrease,pad=320:240:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps=12,format=yuv420p[v0];[1:v]scale=320:240:force_original_aspect_ratio=decrease,pad=320:240:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps=12,format=yuv420p[v1];[v0][v1]concat=n=2:v=1:a=0[v];[v]split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle", "-loop", "0", "-f", "gif", "o"], "merge_cut": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-ss", "0.500", "-t", "1.500", "-i", "a.gif", "-ss", "0.000", "-t", "3.000", "-i", "b.mp4", "-filter_complex", "[0:v]scale=320:240:force_original_aspect_ratio=decrease,pad=320:240:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps=30,format=yuv420p[v0];[1:v]scale=320:240:force_original_aspect_ratio=decrease,pad=320:240:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps=30,format=yuv420p[v1];[v0][v1]concat=n=2:v=1:a=0[v]", "-map", "[v]", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-f", "mp4", "o"], "meme_gif": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", "a.gif", "-i", "o.png", "-filter_complex", "[0:v]scale=320:240:flags=lanczos,setsar=1,pad=320:320:0:40:color=black[b];[b][1:v]overlay=0:0:format=auto,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle", "-loop", "0", "-f", "gif", "o"], "meme_vid": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", "a.mp4", "-i", "o.png", "-filter_complex", "[0:v]scale=320:240:flags=lanczos,setsar=1,pad=320:280:0:0:color=black[b];[b][1:v]overlay=0:0:format=auto,format=yuv420p[v]", "-map", "[v]", "-map", "0:a?", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", "-f", "mp4", "o"], "meme_still": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", "a.png", "-i", "o.png", "-filter_complex", "[0:v]scale=320:240:flags=lanczos,setsar=1,pad=320:240:0:0:color=black[b];[b][1:v]overlay=0:0:format=auto", "-frames:v", "1", "-update", "1", "-f", "image2", "-c:v", "png", "o"], "meme_rot_cut": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", "a.gif", "-i", "o.png", "-filter_complex", "[0:v]transpose=1,crop=320:140:0:40,scale=180:320:flags=lanczos,setsar=1,pad=180:320:0:0:color=black[b];[b][1:v]overlay=0:0:format=auto,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle", "-loop", "0", "-f", "gif", "o"], "strip": ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", "a.gif", "-vf", "fps=2.00000,scale=-2:60,tile=12x1", "-frames:v", "1", "s.png"], "pfps": [12.0, 2.0, 4.285714285714286]}"#;

    fn expect(key: &str) -> Vec<String> {
        let all: Value = serde_json::from_str(PYTHON).unwrap();
        all[key].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
    }

    fn pb(text: &str) -> PathBuf {
        PathBuf::from(text)
    }

    #[test]
    fn commands_like_python() {
        let ff = pb("ffmpeg");
        assert_eq!(trim_command(&ff, &pb("a.gif"), 1.0, 3.5, &pb("o.part")), expect("trim_gif"));
        assert_eq!(trim_command(&ff, &pb("a.mp4"), 2.0, 5.0, &pb("o.part")), expect("trim_vid"));
        let two = [pb("a.gif"), pb("b.mp4")];
        assert_eq!(merge_command(&ff, &two, &pb("o"), true, (320, 240), 12.0, None), expect("merge_gif"));
        let cuts = [(0.5, 2.0), (0.0, 3.0)];
        assert_eq!(merge_command(&ff, &two, &pb("o"), false, (320, 240), 30.0, Some(&cuts)), expect("merge_cut"));
        let png = pb("o.png");
        assert_eq!(meme_command(&ff, &pb("a.gif"), &png, &pb("o"), (320, 240), 40, 320, None, 0), expect("meme_gif"));
        assert_eq!(meme_command(&ff, &pb("a.mp4"), &png, &pb("o"), (320, 240), 0, 280, None, 0), expect("meme_vid"));
        assert_eq!(meme_command(&ff, &pb("a.png"), &png, &pb("o"), (320, 240), 0, 240, None, 0), expect("meme_still"));
        let crop = Crop { x: 0, y: 40, w: 320, h: 140 };
        let rot = meme_command(&ff, &pb("a.gif"), &png, &pb("o"), (180, 320), 0, 320, Some(&crop), 90);
        assert_eq!(rot, expect("meme_rot_cut"));
        assert_eq!(filmstrip_command(&ff, &pb("a.gif"), &pb("s.png"), 6.0, STRIP_COUNT, STRIP_H), expect("strip"));
    }

    #[test]
    fn sizes_limits_and_numbers() {
        assert_eq!(fit(1281, 721, 1920), (1280, 720));
        assert_eq!(fit(3840, 2160, 1920), (1920, 1080));
        assert_eq!((limit_s(true), limit_s(false)), (60, 300));
        assert_eq!(meme_size(1920, 1080, true), (640, 360));
        assert_eq!(meme_size(1920, 1080, false), (1920, 1080));
        assert_eq!(trim_preview_fps(2.0), 12.0);
        assert_eq!(trim_preview_fps(300.0), 2.0);
        assert_eq!(fmt_g(4.285714285714286), "4.28571");
        assert_eq!(fmt_g(12.0), "12");
        assert_eq!(fmt_g(15.0), "15");
        assert_eq!(fmt_g(0.5), "0.5");
        assert!(is_gif(&pb("A.GIF")) && is_still(&pb("x.webp")) && is_editable(&pb("v.mkv")) && !is_editable(&pb("x.png")));
    }

    #[test]
    fn rotation_and_probe_parsing() {
        assert_eq!(rotation(&serde_json::json!({"tags": {"rotate": "90"}})), 90);
        assert_eq!(rotation(&serde_json::json!({"side_data_list": [{"rotation": -90}]})), 270);
        assert_eq!(rotation(&serde_json::json!({"tags": {"rotate": "x"}})), 0);
        assert_eq!(rotation(&serde_json::json!({})), 0);
        let json = r#"{"streams":[{"width":1920,"height":1080,"avg_frame_rate":"30000/1001",
            "side_data_list":[{"rotation":-90}]}],"format":{"duration":"3.5"}}"#;
        let info = parse_probe(json);
        assert_eq!((info.w, info.h, info.duration), (1080, 1920, 3.5));
        assert!((info.fps - 29.97).abs() < 0.01);
        let still = parse_probe(r#"{"streams":[{"width":10,"height":20,"avg_frame_rate":"0/0"}],"format":{"duration":"N/A"}}"#);
        assert_eq!((still.w, still.h, still.duration, still.fps), (10, 20, 0.0, 0.0));
    }

    #[test]
    fn real_ffmpeg_trim_merge_meme() {
        if convert::ffmpeg().is_none() || ffprobe().is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("viewshot_editor_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let make = |name: &str| {
            let path = dir.join(name);
            let ok = Command::new(convert::ffmpeg().unwrap())
                .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=320x180:rate=10:duration=3"])
                .arg(&path)
                .status()
                .unwrap()
                .success();
            assert!(ok);
            path
        };
        let gif = make("a.gif");
        let mp4 = make("b.mp4");
        let info = probe(&mp4).unwrap();
        assert_eq!((info.w, info.h), (320, 180));
        assert!((info.duration - 3.0).abs() < 0.2 && (info.fps - 10.0).abs() < 0.01);
        let out = dir.join("convert");
        let cut = trim(&gif, 1.0, 2.0, None, Some(&out)).unwrap();
        assert_eq!(cut.path, out.join("a_cut.gif"));
        assert!((probe(&cut.path).unwrap().duration - 1.0).abs() < 0.15);
        assert!(matches!(trim(&gif, 1.0, 1.05, None, Some(&out)), Err(EditError::TooShort)));
        let joined = merge(&[gif.clone(), mp4.clone()], false, 12, 480, None, Some(&[(0.5, 2.0), (0.0, 3.0)]), Some(&out)).unwrap();
        assert!((probe(&joined.path).unwrap().duration - 4.5).abs() < 0.2);
        let long = merge(&[gif.clone(), mp4.clone()], true, 12, 480, None, Some(&[(0.0, 40.0), (0.0, 40.0)]), Some(&out));
        assert!(matches!(long, Err(EditError::TooLong { limit: 60, .. })));
        let overlay = dir.join("o.png");
        image::RgbaImage::new(320, 220).save(&overlay).unwrap();
        let made = meme(&gif, &overlay, (320, 180), 40, 220, None, None, "_meme", 0, Some(&out)).unwrap();
        assert_eq!(made.path, out.join("a_meme.gif"));
        assert_eq!(probe(&made.path).unwrap().h, 220);
        let strip = dir.join("s.png");
        assert!(filmstrip(&gif, &strip, 3.0));
        assert_eq!(image::open(&strip).unwrap().height(), STRIP_H);
        let png = dir.join("f.png");
        assert!(frame_png(&mp4, 1.0, &png) && png.is_file());
        let prev = dir.join("p.gif");
        assert!(preview_gif(&mp4, &prev, (160, 90), PREVIEW_FPS, 2.0));
        std::fs::remove_dir_all(&dir).ok();
    }
}
