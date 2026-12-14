use super::state::Trim;
use crate::texts::{t, t_args};
use std::path::{Path, PathBuf};
use viewshot_core::convert::Converted;
use viewshot_core::editor::{self, EditError};
use viewshot_core::settings::{self, Cfg};

pub struct ConvCfg {
    pub shrink: bool,
    pub target_mb: u32,
    pub fps: u32,
    pub side: u32,
}

impl ConvCfg {
    pub fn from(cfg: &Cfg) -> ConvCfg {
        ConvCfg {
            shrink: cfg.0.get("conv_shrink").map(|v| settings::truthy(Some(v))).unwrap_or(true),
            target_mb: cfg.f("conv_target_mb", 10.0) as u32,
            fps: cfg.f("conv_fps", 12.0) as u32,
            side: cfg.f("conv_side", 480.0) as u32,
        }
    }

    pub fn load() -> ConvCfg {
        ConvCfg::from(&settings::load_ui())
    }
}

pub enum Job {
    Trim { src: PathBuf, start: f64, end: f64, shrink: Option<u32> },
    Join { files: Vec<PathBuf>, cuts: Vec<(f64, f64)>, as_gif: bool, fps: u32, side: u32, shrink: Option<u32> },
}

impl Job {
    pub fn from(trim: &Trim, shrink: bool, cfg: &ConvCfg) -> Option<Job> {
        let shrink_mb = shrink.then_some(cfg.target_mb);
        if trim.multi() {
            let clips: Vec<_> = trim.clips.iter().filter(|c| c.path.is_file()).collect();
            if clips.len() < 2 {
                return None;
            }
            return Some(Job::Join {
                files: clips.iter().map(|c| c.path.clone()).collect(),
                cuts: clips.iter().map(|c| (c.start, c.end)).collect(),
                as_gif: trim.as_gif,
                fps: cfg.fps,
                side: cfg.side,
                shrink: shrink_mb.filter(|_| trim.as_gif),
            });
        }
        let clip = trim.clip().filter(|c| c.path.is_file())?;
        Some(Job::Trim { src: clip.path.clone(), start: clip.start, end: clip.end, shrink: shrink_mb })
    }

    pub fn run(&self, folder: Option<&Path>) -> Result<Converted, EditError> {
        match self {
            Job::Trim { src, start, end, shrink } => editor::trim(src, *start, *end, *shrink, folder),
            Job::Join { files, cuts, as_gif, fps, side, shrink } => {
                editor::merge(files, *as_gif, *fps, *side, *shrink, Some(cuts), folder)
            }
        }
    }
}

pub fn error_text(error: &EditError, lang: &str) -> String {
    match error {
        EditError::NoFfmpeg => t("conv_no_ffmpeg", lang),
        EditError::TooLong { limit, .. } => t_args("edit_too_long", lang, &[("max", &limit.to_string())]),
        EditError::Failed(text) if text == "viewshot-daemon" => t("gif_no_tool", lang),
        other => format!("{}: {other}", t("edit_failed", lang)),
    }
}

pub fn result_text(result: &Result<Converted, EditError>, lang: &str) -> String {
    match result {
        Ok(done) => {
            let name = done.path.file_name().unwrap_or_default().to_string_lossy();
            let mb = format!("{:.1}", done.size as f64 / 1e6);
            t_args("conv_done", lang, &[("name", &name), ("mb", &mb)])
        }
        Err(error) => error_text(error, lang),
    }
}

pub fn probe_text(path: &Path, error: &EditError, lang: &str) -> String {
    match error {
        EditError::NoFfmpeg => t("conv_no_ffmpeg", lang),
        other => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            format!("{}: {name}: {other}", t("edit_failed", lang))
        }
    }
}

pub fn extensions() -> Vec<&'static str> {
    std::iter::once("gif").chain(viewshot_core::convert::VIDEO_EXTS.iter().map(|e| e.trim_start_matches('.'))).collect()
}

pub fn open_folder() {
    let dir = viewshot_core::paths::convert_dir();
    std::fs::create_dir_all(&dir).ok();
    std::process::Command::new("xdg-open").arg(dir).spawn().ok();
}

#[cfg(test)]
mod tests {
    use super::super::media::tests::{make_clip, test_dir};
    use super::*;
    use serde_json::json;

    fn cfg() -> ConvCfg {
        ConvCfg { shrink: true, target_mb: 10, fps: 8, side: 160 }
    }

    #[test]
    fn config_defaults() {
        let c = ConvCfg::from(&Cfg::default());
        assert!(c.shrink);
        assert_eq!((c.target_mb, c.fps, c.side), (10, 12, 480));
        let mut user = Cfg::default();
        user.set("conv_shrink", json!(false));
        user.set("conv_target_mb", json!(5));
        let c = ConvCfg::from(&user);
        assert!(!c.shrink);
        assert_eq!(c.target_mb, 5);
    }

    #[test]
    fn trim_and_join_write_files() {
        let dir = test_dir("jobs");
        let out = dir.join("out");
        let a = make_clip(&dir, "a.mp4", 3);
        let b = make_clip(&dir, "b.gif", 2);
        let mut trim = Trim::new(dir.clone());
        let info = editor::probe(&a).unwrap();
        trim.add(a.clone(), &info);
        trim.select(0);
        trim.set_time(super::super::model::Which::Start, 1.0);
        let job = Job::from(&trim, true, &cfg()).unwrap();
        let done = job.run(Some(&out)).unwrap();
        assert_eq!(done.path.file_name().unwrap(), "a_cut.mp4");
        let length = editor::duration(&done.path).unwrap();
        assert!((length - 2.0).abs() < 0.2, "{length}");
        assert!(result_text(&Ok(done), "en").starts_with("✔ Done: a_cut.mp4"));

        trim.add(b.clone(), &editor::probe(&b).unwrap());
        trim.as_gif = true;
        let Some(Job::Join { cuts, shrink, .. }) = Job::from(&trim, true, &cfg()) else { panic!("join") };
        assert_eq!(cuts, vec![(1.0, 3.0), (0.0, 2.0)]);
        assert_eq!(shrink, Some(10));
        let done = Job::from(&trim, false, &cfg()).unwrap().run(Some(&out)).unwrap();
        assert!(done.path.extension().unwrap() == "gif");
        let length = editor::duration(&done.path).unwrap();
        assert!((length - 4.0).abs() < 0.3, "{length}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn texts_for_errors() {
        assert_eq!(error_text(&EditError::NoFfmpeg, "en"), t("conv_no_ffmpeg", "en"));
        assert!(error_text(&EditError::TooLong { total: 70.0, limit: 60 }, "en").contains("60 s"));
        assert_eq!(error_text(&EditError::Failed("viewshot-daemon".into()), "de"), t("gif_no_tool", "de"));
        assert_eq!(error_text(&EditError::Failed("boom".into()), "en"), "Failed: boom");
        assert_eq!(probe_text(Path::new("/x/a.mp4"), &EditError::Failed("bad".into()), "en"), "Failed: a.mp4: bad");
        assert_eq!(extensions(), vec!["gif", "mp4", "mkv", "webm", "mov", "avi", "m4v"]);
    }
}
