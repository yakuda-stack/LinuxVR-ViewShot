mod picker;
mod work;

use crate::ui::{AppWindow, ConverterState, Texts};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use viewshot_core::{convert, paths, settings};

#[derive(Default)]
struct Chosen {
    video: Option<PathBuf>,
    gifs: Vec<PathBuf>,
}

thread_local! {
    static CHOSEN: RefCell<Chosen> = RefCell::default();
}

pub fn setup(window: &AppWindow) {
    load_settings(window);
    let state = window.global::<ConverterState>();
    state.set_pick_items(picker::model());
    sync_ffmpeg(window);
    let weak = window.as_weak();
    state.on_choose(|key, index| save(&key, work::value_at(&key, index).into()));
    state.on_save_max(|v| save("conv_max_s", v.into()));
    state.on_save_bool(|key, on| save(&key, on.into()));
    state.on_open_folder(open_folder);
    state.on_pick_video(with(&weak, pick_video));
    state.on_pick_gifs(with(&weak, pick_gifs));
    state.on_pick_video_gallery(with(&weak, |w| picker::open(w, false, &convert::VIDEO_EXTS)));
    state.on_pick_gifs_gallery(with(&weak, |w| picker::open(w, true, &[".gif"])));
    state.on_start_convert(with(&weak, start_convert));
    state.on_start_compress(with(&weak, start_compress));
    state.on_pick_cancel(with(&weak, picker::close));
    state.on_pick_take(with(&weak, take_picked));
    let w = weak.clone();
    state.on_pick_clicked(move |i| {
        if let Some(window) = w.upgrade() {
            clicked(&window, i.max(0) as usize);
        }
    });
}

fn with(weak: &slint::Weak<AppWindow>, f: impl Fn(&AppWindow) + 'static) -> impl Fn() + 'static {
    let weak = weak.clone();
    move || {
        if let Some(window) = weak.upgrade() {
            f(&window);
        }
    }
}

fn lang(window: &AppWindow) -> String {
    window.global::<Texts>().get_lang().to_string()
}

fn strings(list: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::from(Rc::new(VecModel::from(list.into_iter().map(SharedString::from).collect::<Vec<_>>())))
}

fn load_settings(window: &AppWindow) {
    let cfg = settings::load_ui();
    let state = window.global::<ConverterState>();
    let index = |key: &str| work::index_of(key, cfg.f(key, work::default_of(key) as f64));
    state.set_fps_choices(strings(work::labels("conv_fps", "")));
    state.set_side_choices(strings(work::labels("conv_side", " px")));
    state.set_target_choices(strings(work::labels("conv_target_mb", " MB")));
    state.set_fps_index(index("conv_fps"));
    state.set_side_index(index("conv_side"));
    state.set_target_index(index("conv_target_mb"));
    state.set_max_s(cfg.f("conv_max_s", 15.0).clamp(1.0, 120.0) as i32);
    state.set_shrink(cfg.0.get("conv_shrink").is_none_or(|_| cfg.b("conv_shrink")));
    state.set_backup(cfg.0.get("conv_backup").is_none_or(|_| cfg.b("conv_backup")));
}

fn save(key: &str, value: serde_json::Value) {
    settings::update_file(&settings::ui_file(), &[(key, value)]).ok();
}

fn open_folder() {
    let dir = paths::convert_dir();
    std::fs::create_dir_all(&dir).ok();
    std::process::Command::new("xdg-open").arg(dir).spawn().ok();
}

pub fn sync_ffmpeg(window: &AppWindow) {
    let ok = convert::ffmpeg().is_some();
    let state = window.global::<ConverterState>();
    state.set_has_ffmpeg(ok);
    let hint = crate::texts::t("conv_no_ffmpeg", &lang(window));
    if !ok {
        state.set_convert_status(hint.into());
    } else if state.get_convert_status() == hint.as_str() {
        state.set_convert_status("".into());
    }
}

fn set_video(window: &AppWindow, path: PathBuf) {
    let state = window.global::<ConverterState>();
    state.set_video_name(work::file_name(&path).into());
    state.set_convert_status("".into());
    CHOSEN.with(|c| c.borrow_mut().video = Some(path));
    sync_ffmpeg(window);
}

fn set_gifs(window: &AppWindow, gifs: Vec<PathBuf>) {
    if gifs.is_empty() {
        return;
    }
    let state = window.global::<ConverterState>();
    state.set_gifs_count(gifs.len() as i32);
    state.set_gifs_names(work::names_preview(&gifs).into());
    state.set_compress_status("".into());
    CHOSEN.with(|c| c.borrow_mut().gifs = gifs);
}

fn dialog(window: &AppWindow, title: &str, filter: &str, exts: &[&str]) -> rfd::FileDialog {
    let exts: Vec<&str> = exts.iter().map(|e| e.trim_start_matches('.')).collect();
    let lang = lang(window);
    rfd::FileDialog::new()
        .set_title(crate::texts::t(title, &lang))
        .set_directory(paths::photo_dir())
        .add_filter(crate::texts::t(filter, &lang), &exts)
}

fn pick_video(window: &AppWindow) {
    let dialog = dialog(window, "conv_pick_video", "conv_video_files", &convert::VIDEO_EXTS);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        if let Some(file) = dialog.pick_file() {
            weak.upgrade_in_event_loop(move |w| set_video(&w, file)).ok();
        }
    });
}

fn pick_gifs(window: &AppWindow) {
    let dialog = dialog(window, "conv_pick_gifs", "conv_gif_files", &[".gif"]);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        if let Some(files) = dialog.pick_files() {
            weak.upgrade_in_event_loop(move |w| set_gifs(&w, files)).ok();
        }
    });
}

fn clicked(window: &AppWindow, index: usize) {
    let state = window.global::<ConverterState>();
    if state.get_pick_multi() {
        state.set_pick_count(picker::toggle(index));
    } else if let Some(path) = picker::path_at(index) {
        picker::close(window);
        set_video(window, path);
    }
}

fn take_picked(window: &AppWindow) {
    let gifs = picker::picked();
    let for_trim = window.global::<ConverterState>().get_pick_for() == "trim";
    picker::close(window);
    if for_trim {
        crate::pages::editor::trim::add_from_gallery(window, gifs);
        return;
    }
    set_gifs(window, gifs);
}

pub fn open_for_trim(window: &AppWindow) {
    static CLIP_EXTS: std::sync::LazyLock<Vec<&'static str>> =
        std::sync::LazyLock::new(|| std::iter::once(".gif").chain(convert::VIDEO_EXTS).collect());
    window.global::<ConverterState>().set_pick_for("trim".into());
    picker::open(window, true, &CLIP_EXTS);
}

fn start_convert(window: &AppWindow) {
    let Some(src) = CHOSEN.with(|c| c.borrow().video.clone()).filter(|p| p.is_file()) else { return };
    let state = window.global::<ConverterState>();
    let fps = work::value_at("conv_fps", state.get_fps_index());
    let side = work::value_at("conv_side", state.get_side_index());
    let max_s = state.get_max_s() as f64;
    let shrink = state.get_shrink().then(|| work::value_at("conv_target_mb", state.get_target_index()));
    let lang = lang(window);
    state.set_converting(true);
    state.set_convert_status(crate::texts::t("conv_busy", &lang).into());
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let text = match convert::video_to_gif(&src, fps, side, max_s, shrink, None) {
            Ok(done) => work::converted_text(&lang, &done),
            Err(e) => work::convert_error_text(&lang, &e),
        };
        weak.upgrade_in_event_loop(move |w| {
            let state = w.global::<ConverterState>();
            state.set_converting(false);
            state.set_convert_status(text.into());
            sync_ffmpeg(&w);
        })
        .ok();
    });
}

fn start_compress(window: &AppWindow) {
    let gifs: Vec<PathBuf> = CHOSEN.with(|c| c.borrow().gifs.iter().filter(|g| g.is_file()).cloned().collect());
    if gifs.is_empty() {
        return;
    }
    let state = window.global::<ConverterState>();
    let target = convert::target_bytes(work::value_at("conv_target_mb", state.get_target_index()));
    let keep = state.get_backup();
    let lang = lang(window);
    state.set_compressing(true);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let progress_weak = weak.clone();
        let progress_lang = lang.clone();
        let result = work::compress_all(&gifs, keep, target, |i, n| {
            let text = crate::texts::t_args(
                "conv_compress_busy",
                &progress_lang,
                &[("i", &i.to_string()), ("n", &n.to_string())],
            );
            progress_weak
                .upgrade_in_event_loop(move |w| w.global::<ConverterState>().set_compress_status(text.into()))
                .ok();
        });
        let text = match result {
            Ok(res) => work::shrunk_text(&lang, &res),
            Err(e) => work::compress_error_text(&lang, &e),
        };
        weak.upgrade_in_event_loop(move |w| {
            let state = w.global::<ConverterState>();
            state.set_compressing(false);
            state.set_compress_status(text.into());
        })
        .ok();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, shot};
    use slint::Model;

    fn fill_demo(window: &AppWindow) {
        let state = window.global::<ConverterState>();
        state.set_has_ffmpeg(true);
        state.set_video_name("VRChat_2026-12-01_20-14-03.mp4".into());
        state.set_convert_status("✔ Fertig: VRChat_2026-12-01_20-14-03.gif (8.7 MB) – liegt in der Galerie".into());
        state.set_gifs_count(4);
        state.set_gifs_names("ViewShot_001.gif, ViewShot_002.gif, party.gif …".into());
        state.set_compress_status("⏳  Komprimiere 2/4 …".into());
    }

    fn fill_picker(window: &AppWindow) {
        let media: Vec<PathBuf> = (1..=9).map(|i| PathBuf::from(format!("/g/ViewShot_2026-12-0{i}.gif"))).collect();
        picker::fill(&media);
        let colors = [[91u8, 141, 201], [111, 174, 114], [201, 91, 91], [232, 163, 61]];
        for (i, rgb) in colors.iter().enumerate() {
            let img = image::RgbaImage::from_pixel(160, 100, image::Rgba([rgb[0], rgb[1], rgb[2], 255]));
            let buffer = slint::SharedPixelBuffer::clone_from_slice(img.as_raw(), 160, 100);
            let model = picker::model();
            let mut row = model.row_data(i).unwrap();
            row.thumb = slint::Image::from_rgba8(buffer);
            model.set_row_data(i, row);
        }
        picker::toggle(2);
        picker::toggle(0);
        let state = window.global::<ConverterState>();
        state.set_pick_multi(true);
        state.set_pick_count(2);
        state.set_pick_open(true);
    }

    #[test]
    fn page_shots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let window = app_window(lang, mode);
            let state = window.global::<ConverterState>();
            assert_eq!(state.get_fps_choices().row_count(), convert::FPS_CHOICES.len());
            assert_eq!(state.get_target_choices().row_data(0).unwrap(), "10 MB");
            shot(&window, 2, &format!("converter_empty_{lang}_{mode}"));
            fill_demo(&window);
            shot(&window, 2, &format!("converter_{lang}_{mode}"));
            fill_picker(&window);
            shot(&window, 2, &format!("converter_picker_{lang}_{mode}"));
            take_picked(&window);
            assert!(!state.get_pick_open());
            assert_eq!(state.get_gifs_count(), 2);
            assert_eq!(state.get_gifs_names(), "ViewShot_2026-12-03.gif, ViewShot_2026-12-01.gif");
            window.hide().ok();
        }
    }
}
