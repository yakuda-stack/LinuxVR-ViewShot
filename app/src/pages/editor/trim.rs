mod jobs;
mod media;
mod model;
mod play;
mod state;
mod view;

use crate::texts::{t, t_args};
use crate::ui::{AppWindow, EditorTrimState, Texts};
use jobs::{ConvCfg, Job};
use model::Which;
use slint::{ComponentHandle, Weak};
use state::Trim;
use std::cell::RefCell;
use std::path::PathBuf;
use viewshot_core::editor::{self, EditError, Info};

thread_local! {
    static TRIM: RefCell<Trim> = RefCell::new(Trim::new(media::temp_dir()));
}

fn with<R>(f: impl FnOnce(&mut Trim) -> R) -> R {
    TRIM.with_borrow_mut(f)
}

fn lang(w: &AppWindow) -> String {
    w.global::<Texts>().get_lang().to_string()
}

fn refresh(w: &AppWindow) {
    let lang = lang(w);
    with(|trim| {
        trim.check_length(|max| t_args("edit_too_long", &lang, &[("max", &max.to_string())]));
        if !trim.ffmpeg {
            trim.status = t("conv_no_ffmpeg", &lang);
        }
    });
    TRIM.with_borrow(|trim| view::sync(w, trim));
}

pub fn needs_changed(w: &AppWindow) {
    let hint = t("conv_no_ffmpeg", &lang(w));
    with(|trim| {
        trim.ffmpeg = viewshot_core::convert::ffmpeg().is_some();
        if trim.ffmpeg && trim.status == hint {
            trim.status.clear();
        }
    });
    refresh(w);
}

fn on0(w: &AppWindow, f: impl Fn(&AppWindow) + 'static) -> impl Fn() + 'static {
    let weak = w.as_weak();
    move || {
        if let Some(w) = weak.upgrade() {
            f(&w);
        }
    }
}

fn on<A>(w: &AppWindow, f: impl Fn(&AppWindow, A) + 'static) -> impl Fn(A) + 'static {
    let weak = w.as_weak();
    move |args| {
        if let Some(w) = weak.upgrade() {
            f(&w, args);
        }
    }
}

pub fn setup(window: &AppWindow) {
    view::init(window);
    let s = window.global::<EditorTrimState>();
    let cfg = ConvCfg::load();
    s.set_shrink(cfg.shrink);
    s.set_shrink_mb(cfg.target_mb.to_string().into());
    s.on_fmt2(|key, lang, a, av, b, bv| t_args(&key, &lang, &[(&a, &av), (&b, &bv)]).into());
    let set_time_cb = on(window, |w, (which, t): (Which, f64)| set_time(w, which, t));
    s.on_set_time(move |which, t| set_time_cb((Which::parse(&which), t as f64)));
    let type_cb = on(window, |w, (which, text): (Which, String)| {
        if let Some(t) = model::parse_time(&text) {
            set_time(w, which, t);
        }
    });
    s.on_type_time(move |which, text| type_cb((Which::parse(&which), text.to_string())));
    let step_cb = on(window, |w, (which, dir): (Which, i32)| {
        with(|trim| trim.step_time(which, dir));
        times_changed(w);
    });
    s.on_step_time(move |which, dir| step_cb((Which::parse(&which), dir)));
    s.on_scrub(on(window, |w, t: f32| scrub(w, t as f64)));
    s.on_toggle_play(on0(window, play::toggle));
    let press_cb = on(window, |w, (i, x): (usize, f64)| {
        select(w, i);
        with(|trim| trim.press(i, x));
    });
    s.on_clip_pressed(move |i, x| press_cb((i.max(0) as usize, x as f64)));
    s.on_clip_dragged(on(window, |w, x: f32| {
        if with(|trim| trim.drag_to(x as f64)) {
            refresh(w);
        }
    }));
    s.on_row_resized(on(window, |w, width: f32| {
        with(|trim| trim.row_width = width as f64);
        refresh(w);
    }));
    s.on_add_clips(on0(window, pick_files));
    s.on_add_gallery(on0(window, crate::pages::converter::open_for_trim));
    s.on_move_clip(on(window, |w, step: i32| {
        with(|trim| trim.move_current(step));
        refresh(w);
    }));
    s.on_remove_clip(on0(window, remove));
    s.on_out_changed(on0(window, |w| {
        let as_gif = w.global::<EditorTrimState>().get_out_index() == 0;
        with(|trim| trim.as_gif = as_gif);
        refresh(w);
    }));
    s.on_start_job(on0(window, start_job));
    s.on_open_folder(jobs::open_folder);
    refresh(window);
}

pub fn open_file(window: &AppWindow, path: PathBuf) {
    with(|trim| {
        play::halt(trim);
        trim.clear();
    });
    add_paths(window, vec![path]);
}

pub fn add_from_gallery(window: &AppWindow, paths: Vec<PathBuf>) {
    if !paths.is_empty() {
        add_paths(window, paths);
    }
}

fn set_time(w: &AppWindow, which: Which, t: f64) {
    with(|trim| trim.set_time(which, t));
    times_changed(w);
}

fn times_changed(w: &AppWindow) {
    refresh(w);
    play::schedule_preview(w);
}

fn scrub(w: &AppWindow, t: f64) {
    with(|trim| {
        play::halt(trim);
        if trim.clip().is_some() {
            trim.scrub = Some(t);
            trim.playhead = Some(t);
        }
    });
    refresh(w);
    play::schedule_preview(w);
}

fn select(w: &AppWindow, index: usize) {
    let changed = with(|trim| {
        let new = trim.current != Some(index) && index < trim.clips.len();
        if new {
            play::halt(trim);
            trim.select(index);
        }
        new
    });
    refresh(w);
    if changed {
        play::load_preview(w);
    }
}

fn remove(w: &AppWindow) {
    let next = with(|trim| {
        play::halt(trim);
        trim.remove_current()
    });
    match next {
        Some(i) => select(w, i),
        None => refresh(w),
    }
}

fn pick_files(w: &AppWindow) {
    let lang = lang(w);
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let files = rfd::FileDialog::new()
            .set_title(t("edit_add", &lang))
            .set_directory(viewshot_core::paths::gif_vid_dir())
            .add_filter(t("edit_files", &lang), &jobs::extensions())
            .pick_files()
            .unwrap_or_default();
        if !files.is_empty() {
            weak.upgrade_in_event_loop(move |w| add_paths(&w, files)).ok();
        }
    });
}

fn add_paths(w: &AppWindow, paths: Vec<PathBuf>) {
    with(|trim| trim.status.clear());
    refresh(w);
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let probed: Vec<(PathBuf, Result<Info, EditError>)> =
            paths.into_iter().map(|path| (path.clone(), editor::probe(&path))).collect();
        weak.upgrade_in_event_loop(move |w| add_probed(&w, probed)).ok();
    });
}

fn add_probed(w: &AppWindow, probed: Vec<(PathBuf, Result<Info, EditError>)>) {
    let lang = lang(w);
    let (first, added, tmp) = with(|trim| {
        let mut first = None;
        let mut added = Vec::new();
        for (path, result) in probed {
            match result {
                Ok(info) => {
                    let id = trim.add(path.clone(), &info);
                    first.get_or_insert(trim.clips.len() - 1);
                    added.push((id, path, info.duration));
                }
                Err(error) => trim.status = jobs::probe_text(&path, &error, &lang),
            }
        }
        (first, added, trim.tmp.clone())
    });
    for (id, path, length) in added {
        load_strip(w.as_weak(), id, path, length, tmp.join(format!("clip_{id}.png")));
    }
    match first {
        Some(i) => select(w, i),
        None => refresh(w),
    }
}

fn load_strip(weak: Weak<AppWindow>, id: u64, path: PathBuf, length: f64, out: PathBuf) {
    std::thread::spawn(move || {
        let pixels = media::strip(&path, length, &out);
        std::fs::remove_file(&out).ok();
        let Some(pixels) = pixels else { return };
        weak.upgrade_in_event_loop(move |w| {
            with(|trim| {
                if let Some(clip) = trim.clip_by_id(id) {
                    clip.strip = Some(pixels);
                }
            });
            refresh(&w);
        })
        .ok();
    });
}

fn start_job(w: &AppWindow) {
    let lang = lang(w);
    let shrink = w.global::<EditorTrimState>().get_shrink();
    let cfg = ConvCfg::load();
    let Some(job) = with(|trim| Job::from(trim, shrink, &cfg)) else { return };
    with(|trim| {
        trim.working = true;
        trim.status = t("edit_busy", &lang);
    });
    refresh(w);
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let text = jobs::result_text(&job.run(None), &lang);
        weak.upgrade_in_event_loop(move |w| {
            with(|trim| {
                trim.working = false;
                trim.status = text;
            });
            refresh(&w);
        })
        .ok();
    });
}

#[cfg(test)]
mod tests;
