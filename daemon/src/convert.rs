use crate::{gifshrink, paths};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub const VIDEO_EXTS: [&str; 6] = [".mp4", ".mkv", ".webm", ".mov", ".avi", ".m4v"];
pub const FPS_CHOICES: [u32; 5] = [8, 10, 12, 15, 20];
pub const SIDE_CHOICES: [u32; 4] = [320, 480, 640, 800];
pub const TARGET_MB_CHOICES: [u32; 3] = [10, 8, 5];

#[derive(Debug, Clone, PartialEq)]
pub struct Converted {
    pub path: PathBuf,
    pub size: u64,
    pub shrunk: bool,
}

pub fn which(name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    std::env::var_os("PATH")?.to_string_lossy().split(':').filter(|d| !d.is_empty()).find_map(|dir| {
        let path = Path::new(dir).join(name);
        let meta = std::fs::metadata(&path).ok()?;
        (meta.is_file() && meta.permissions().mode() & 0o111 != 0).then_some(path)
    })
}

pub fn ffmpeg() -> Option<PathBuf> {
    which("ffmpeg")
}

pub fn encoder_args(encoder: &str, crf: u32) -> Vec<String> {
    let args: Vec<String> = match encoder {
        "libopenh264" => ["-c:v", "libopenh264", "-b:v", "6M"].map(String::from).to_vec(),
        "mpeg4" => ["-c:v", "mpeg4", "-q:v", "4"].map(String::from).to_vec(),
        _ => ["-c:v", "libx264", "-preset", "veryfast", "-crf", &crf.to_string()].map(String::from).to_vec(),
    };
    args
}

fn encoder_works(tool: &Path, encoder: &str) -> bool {
    Command::new(tool)
        .args(["-hide_banner", "-loglevel", "quiet", "-f", "lavfi", "-i", "color=black:s=128x128:r=5", "-frames:v", "2"])
        .args(["-pix_fmt", "yuv420p", "-c:v", encoder, "-f", "null", "-"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn h264_args(crf: u32) -> Vec<String> {
    static ENCODER: OnceLock<&'static str> = OnceLock::new();
    let Some(tool) = ffmpeg() else { return encoder_args("libx264", crf) };
    let encoder = ENCODER.get_or_init(|| {
        ["libx264", "libopenh264", "mpeg4"].into_iter().find(|e| encoder_works(&tool, e)).unwrap_or("libx264")
    });
    encoder_args(encoder, crf)
}

pub fn target_bytes(mb: u32) -> u64 {
    mb as u64 * 950_000
}

pub fn gif_filter(fps: u32, side: u32) -> String {
    let scale = format!(
        "scale=w='if(gte(iw,ih),min({side},iw),-1)':h='if(gte(iw,ih),-1,min({side},ih))':flags=lanczos"
    );
    format!(
        "fps={fps},{scale},split[a][b];[a]palettegen=stats_mode=diff[p];\
         [b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle"
    )
}

pub fn command(tool: &Path, src: &Path, out: &Path, fps: u32, side: u32, max_s: f64) -> Vec<String> {
    let mut cmd: Vec<String> =
        [tool.to_string_lossy().as_ref(), "-hide_banner", "-loglevel", "error", "-y"].map(String::from).to_vec();
    if max_s > 0.0 {
        cmd.extend(["-t".to_string(), format!("{max_s}")]);
    }
    cmd.extend(["-i".to_string(), src.to_string_lossy().into_owned(), "-vf".to_string(), gif_filter(fps, side)]);
    cmd.extend(["-loop", "0", "-f", "gif"].map(String::from));
    cmd.push(out.to_string_lossy().into_owned());
    cmd
}

pub fn free_name(folder: &Path, stem: &str, suffix: &str) -> PathBuf {
    let mut target = folder.join(format!("{stem}{suffix}"));
    let mut n = 1;
    while target.exists() {
        target = folder.join(format!("{stem}_{n}{suffix}"));
        n += 1;
    }
    target
}

pub fn part_file(out: &Path) -> PathBuf {
    let name = out.file_name().unwrap_or_default().to_string_lossy();
    out.with_file_name(format!(".{name}.part"))
}

pub fn run_ffmpeg(cmd: &[String], out: &Path, tmp: &Path) -> Result<(), String> {
    let result = Command::new(&cmd[0]).args(&cmd[1..]).output();
    let done = match result {
        Err(e) => Err(e.to_string()),
        Ok(run) => {
            let size = std::fs::metadata(tmp).map(|m| m.len()).unwrap_or(0);
            if !run.status.success() || size == 0 {
                let stderr = String::from_utf8_lossy(&run.stderr);
                Err(stderr.trim().lines().last().map(str::to_string).unwrap_or_else(|| {
                    format!("ffmpeg: Code {}", run.status.code().unwrap_or(-1))
                }))
            } else {
                std::fs::rename(tmp, out).map_err(|e| e.to_string())
            }
        }
    };
    std::fs::remove_file(tmp).ok();
    done
}

pub fn video_to_gif(
    src: &Path,
    fps: u32,
    side: u32,
    max_s: f64,
    shrink_mb: Option<u32>,
    folder: Option<&Path>,
) -> Result<Converted, String> {
    let tool = ffmpeg().ok_or("ffmpeg")?;
    let folder = folder.map(Path::to_path_buf).unwrap_or_else(paths::convert_dir);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let stem = src.file_stem().unwrap_or_default().to_string_lossy();
    let out = free_name(&folder, &stem, ".gif");
    let tmp = part_file(&out);
    run_ffmpeg(&command(&tool, src, &tmp, fps, side, max_s), &out, &tmp)?;
    let mut shrunk = false;
    if let Some(mb) = shrink_mb.filter(|mb| *mb > 0) {
        let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
        if size > target_bytes(mb) {
            gifshrink::compress(&out, false, target_bytes(mb))?;
            shrunk = true;
        }
    }
    let size = std::fs::metadata(&out).map(|m| m.len()).map_err(|e| e.to_string())?;
    Ok(Converted { path: out, size, shrunk })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_encoder_fallback() {
        assert_eq!(encoder_args("libx264", 20).join(" "), "-c:v libx264 -preset veryfast -crf 20");
        assert_eq!(encoder_args("libopenh264", 20)[1], "libopenh264");
        assert_eq!(encoder_args("mpeg4", 20)[1], "mpeg4");
        if let Some(tool) = ffmpeg() {
            assert!(!encoder_works(&tool, "does_not_exist"));
            assert!(encoder_works(&tool, "mpeg4"));
        }
    }

    #[test]
    fn command_like_python() {
        let cmd = command(Path::new("ffmpeg"), Path::new("/v/a.mp4"), Path::new("/o/.a.gif.part"), 12, 480, 15.0);
        let t = cmd.iter().position(|a| a == "-t").unwrap();
        let i = cmd.iter().position(|a| a == "-i").unwrap();
        assert!(cmd[t + 1] == "15" && t < i);
        let vf = &cmd[cmd.iter().position(|a| a == "-vf").unwrap() + 1];
        assert!(vf.starts_with("fps=12,") && vf.contains("min(480,iw)") && vf.contains("paletteuse"));
        assert!(!vf.contains(' '));
        assert!(!command(Path::new("ffmpeg"), Path::new("a"), Path::new("b"), 10, 320, 0.0).contains(&"-t".to_string()));
        assert_eq!(command(Path::new("ffmpeg"), Path::new("a"), Path::new("b"), 10, 320, 7.5)[6], "7.5");
        assert_eq!(
            gif_filter(12, 480),
            "fps=12,scale=w='if(gte(iw,ih),min(480,iw),-1)':h='if(gte(iw,ih),-1,min(480,ih))':flags=lanczos,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle"
        );
        assert_eq!(target_bytes(10), 9_500_000);
        assert_eq!(part_file(Path::new("/o/a.gif")), Path::new("/o/.a.gif.part"));
    }

    #[test]
    fn free_name_counts_up() {
        let dir = std::env::temp_dir().join(format!("viewshot_free_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_name(&dir, "clip", ".gif"), dir.join("clip.gif"));
        std::fs::write(dir.join("clip.gif"), b"x").unwrap();
        assert_eq!(free_name(&dir, "clip", ".gif"), dir.join("clip_1.gif"));
        std::fs::write(dir.join("clip_1.gif"), b"x").unwrap();
        assert_eq!(free_name(&dir, "clip", ".gif"), dir.join("clip_2.gif"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn video_to_gif_with_real_ffmpeg() {
        let Some(tool) = ffmpeg() else { return };
        let dir = std::env::temp_dir().join(format!("viewshot_conv_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("test.mp4");
        let made = Command::new(tool)
            .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=640x360:rate=25:duration=2"])
            .arg(&src)
            .status()
            .unwrap();
        assert!(made.success());
        let res = video_to_gif(&src, 10, 320, 1.0, Some(10), Some(&dir)).unwrap();
        assert_eq!(res.path, dir.join("test.gif"));
        assert!(res.size > 0 && !res.shrunk);
        let img = image::open(&res.path).unwrap();
        assert_eq!((img.width(), img.height()), (320, 180));
        let again = video_to_gif(&src, 10, 320, 1.0, None, Some(&dir)).unwrap();
        assert_eq!(again.path, dir.join("test_1.gif"));
        assert!(!dir.join(".test_1.gif.part").exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
