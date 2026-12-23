mod controller;
mod draw;
mod fonts;
mod media;
mod render;
mod scene;
mod source;
mod style;
mod text;

use crate::ui::{AppWindow, EditorMemeState};
use controller::{tr, Meme, Target};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;
use viewshot_core::{paths, settings};

const IMAGE_EXTS: [&str; 6] = ["png", "webp", "jpg", "jpeg", "bmp", "gif"];

thread_local! {
    static MEME: RefCell<Option<Meme>> = const { RefCell::new(None) };
}

fn with<R: Default>(f: impl FnOnce(&mut Meme) -> R) -> R {
    MEME.with(|cell| cell.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f)).unwrap_or_default())
}

fn on_ui(weak: &slint::Weak<AppWindow>, f: impl FnOnce(&mut Meme, &AppWindow) + Send + 'static) {
    weak.upgrade_in_event_loop(move |w| with(|m| f(m, &w))).ok();
}

pub fn setup(window: &AppWindow) {
    let meme = Meme::new(settings::load_ui(), true);
    MEME.with(|cell| *cell.borrow_mut() = Some(meme));
    with(|m| m.fill_ui(window));
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let system = cosmic_text::FontSystem::new();
        on_ui(&weak, move |m, w| {
            m.install_engine(w, Some(text::TextEngine::from_system(system)));
            m.sync(w);
        });
    });
    connect(window);
}

pub fn needs_changed(window: &AppWindow) {
    let st = window.global::<EditorMemeState>();
    if st.get_status() == tr(window, "conv_no_ffmpeg").as_str() {
        st.set_status("".into());
    }
    with(|m| m.sync(window));
}

fn connect(window: &AppWindow) {
    let st = window.global::<EditorMemeState>();
    macro_rules! on {
        ($setter:ident, |$m:ident, $w:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = window.as_weak();
            st.$setter(move |$($arg),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                with(|$m| $body)
            });
        }};
    }
    on!(on_bar_changed, |m, w, i| m.bar_changed(&w, i));
    on!(on_color_changed, |m, w, i| m.color_changed(&w, i));
    on!(on_bar_text_changed, |m, w| m.bar_text_changed(&w));
    on!(on_size_changed, |m, w, which, v| m.size_changed(&w, &which, v));
    on!(on_font_changed, |m, w, family| m.font_changed(&w, &family));
    on!(on_style_changed, |m, w, style| m.style_changed(&w, &style));
    on!(on_text_typed, |m, w, text| m.text_typed(&w, &text));
    on!(on_new_text, |m, w| m.new_text(&w));
    on!(on_place, |m, w, r, c| m.place(&w, r, c));
    on!(on_remove_selected, |m, w| m.remove_selected(&w));
    on!(on_open_style, |m, w, target| m.open_style(&w, Target::from_key(&target)));
    on!(on_style_outline, |m, w, on| m.edit_style(&w, |s| s.outline = on));
    on!(on_style_fill, |m, w, hex| m.edit_style(&w, |s| s.fill = color(&hex, s.fill)));
    on!(on_style_edge, |m, w, hex| m.edit_style(&w, |s| s.edge = color(&hex, s.edge)));
    on!(on_style_width, |m, w, v| m.edit_style(&w, |s| s.width = v));
    on!(on_style_soft, |m, w, v| m.edit_style(&w, |s| s.soft = v));
    on!(on_style_remove, |m, w| m.style_remove(&w));
    on!(on_rotate, |m, w, step| m.rotate(&w, step));
    on!(on_enter_crop, |m, w| m.enter_crop(&w));
    on!(on_finish_crop, |m, w, apply| m.finish_crop(&w, apply));
    on!(on_reset_crop, |m, w| m.reset_crop(&w));
    on!(on_pointer_down, |m, w, x, y| m.pointer_down(&w, x, y));
    on!(on_pointer_move, |m, w, x, y| m.pointer_move(&w, x, y));
    on!(on_pointer_up, |m, _w| m.pointer_up());
    on!(on_wheel, |m, w, x, y, dy| m.wheel(&w, x, y, dy));
    on!(on_double_click, |m, w, x, y| m.double_click(&w, x, y));
    on!(on_edit_done, |m, w, text| m.edit_done(&w, &text));
    on!(on_delete_key, |m, w| m.delete_key(&w));
    on!(on_set_pick_filter, |m, w, key| {
        w.global::<EditorMemeState>().set_pick_filter(key.clone());
        m.show_picks(&key)
    });
    st.on_cursor_at(|x, y| MEME.with(|cell| cell.try_borrow().ok().and_then(|m| m.as_ref().map(|m| m.cursor_at(x, y))).unwrap_or(0)));
    st.on_shrink_toggled({
        let weak = window.as_weak();
        move |on| {
            if let Some(w) = weak.upgrade() {
                w.global::<EditorMemeState>().set_shrink(on);
            }
        }
    });
    st.on_open_folder(|| {
        let dir = paths::convert_dir();
        std::fs::create_dir_all(&dir).ok();
        std::process::Command::new("xdg-open").arg(dir).spawn().ok();
    });
    connect_files(window);
    connect_jobs(window);
}

fn color(hex: &str, old: Option<style::Rgba>) -> Option<style::Rgba> {
    if hex.trim().is_empty() {
        return None;
    }
    style::Rgba::parse(hex).or(old)
}

fn connect_files(window: &AppWindow) {
    let st = window.global::<EditorMemeState>();
    let weak = window.as_weak();
    st.on_pick_file(move || {
        let Some(w) = weak.upgrade() else { return };
        let exts: Vec<String> = media::meme_exts().iter().map(|e| e.trim_start_matches('.').to_string()).collect();
        let file = rfd::FileDialog::new()
            .set_title(tr(&w, "edit_meme_pick"))
            .set_directory(paths::gif_vid_dir())
            .add_filter(tr(&w, "edit_meme_files"), &exts)
            .pick_file();
        if let Some(path) = file {
            open_file(&w, &path);
        }
    });
    let weak = window.as_weak();
    st.on_choose(move |path| {
        if let Some(w) = weak.upgrade() {
            open_file(&w, Path::new(path.as_str()));
        }
    });
    let weak = window.as_weak();
    st.on_add_image(move || {
        let Some(w) = weak.upgrade() else { return };
        let file = rfd::FileDialog::new()
            .set_title(tr(&w, "edit_meme_add_image"))
            .set_directory(paths::gif_vid_dir())
            .add_filter(tr(&w, "edit_meme_images"), &IMAGE_EXTS)
            .pick_file();
        if let Some(path) = file {
            with(|m| m.add_image_file(&w, &path));
        }
    });
    let weak = window.as_weak();
    st.on_open_gallery(move || {
        if let Some(w) = weak.upgrade() {
            open_gallery(&w);
        }
    });
}

pub fn open_file(window: &AppWindow, path: &Path) {
    let Some((ticket, out)) = with(|m| m.open_file(window, path)) else { return };
    let weak = window.as_weak();
    let src = path.to_path_buf();
    std::thread::spawn(move || {
        let frame = media::first_frame(&src, &out);
        on_ui(&weak, move |m, w| m.on_frame(w, frame, ticket));
    });
}

fn open_gallery(window: &AppWindow) {
    let st = window.global::<EditorMemeState>();
    st.set_picks_loading(true);
    let (ticket, cfg) = with(|m| {
        m.pick_ticket += 1;
        m.picks.clear();
        m.show_picks("all");
        (m.pick_ticket, m.cfg.clone())
    });
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let list = media::gallery_media(&cfg);
        let paths: Vec<PathBuf> = list.clone();
        on_ui(&weak, move |m, w| {
            if m.pick_ticket != ticket {
                return;
            }
            let gifs = paths.iter().filter(|p| viewshot_core::editor::is_gif(p)).count();
            let st = w.global::<EditorMemeState>();
            st.set_pick_mixed(gifs > 0 && gifs < paths.len());
            st.set_picks_loading(false);
            m.picks = paths.into_iter().map(|p| (p, None)).collect();
            let filter = if st.get_pick_mixed() { st.get_pick_filter().to_string() } else { "all".into() };
            m.show_picks(&filter);
        });
        for (i, path) in list.iter().enumerate() {
            let Some(img) = media::thumbnail(path) else { continue };
            let buffer =
                slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(img.as_raw(), img.width(), img.height());
            on_ui(&weak, move |m, _| {
                if m.pick_ticket == ticket {
                    m.set_thumb(i, buffer);
                }
            });
        }
    });
}

fn connect_jobs(window: &AppWindow) {
    let st = window.global::<EditorMemeState>();
    let weak = window.as_weak();
    st.on_toggle_play(move || {
        let Some(w) = weak.upgrade() else { return };
        let Some((ticket, src, raw, out)) = with(|m| m.play_request(&w)) else { return };
        let weak = weak.clone();
        std::thread::spawn(move || {
            let frames = media::play_frames(&src, raw, &out);
            on_ui(&weak, move |m, w| {
                if let Some((serial, delay)) = m.on_movie(w, frames, ticket) {
                    schedule_tick(w, serial, delay);
                }
            });
        });
    });
    let weak = window.as_weak();
    st.on_install_fonts(move || {
        let Some(w) = weak.upgrade() else { return };
        let st = w.global::<EditorMemeState>();
        st.set_fonts_busy(true);
        st.set_font_note("".into());
        st.set_font_note_key("edit_meme_fonts_busy".into());
        let weak = weak.clone();
        std::thread::spawn(move || {
            let result = fonts::install(&fonts::font_dir());
            on_ui(&weak, move |m, w| m.fonts_done(w, result));
        });
    });
    let weak = window.as_weak();
    st.on_start(move || {
        let Some(w) = weak.upgrade() else { return };
        let Some(job) = with(|m| m.save_job(&w)) else { return };
        let weak = weak.clone();
        std::thread::spawn(move || {
            let result = job.run(None);
            on_ui(&weak, move |m, w| m.saved(w, result));
        });
    });
}

fn schedule_tick(window: &AppWindow, serial: u64, delay: Duration) {
    let weak = window.as_weak();
    slint::Timer::single_shot(delay, move || {
        let Some(w) = weak.upgrade() else { return };
        if let Some(next) = with(|m| m.tick(&w, serial)) {
            schedule_tick(&w, serial, next);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, shot};

    fn sample(dir: &Path) -> PathBuf {
        let img = image::RgbaImage::from_fn(960, 540, |x, y| {
            image::Rgba([(x / 4) as u8, (y / 3) as u8, 160, 255])
        });
        let path = dir.join("sample.png");
        img.save(&path).unwrap();
        path
    }

    fn fill(w: &AppWindow, path: &Path, crop: bool) {
        let mut meme = Meme::new(settings::Cfg::default(), false);
        meme.fill_ui(w);
        meme.install_engine(w, None);
        MEME.with(|cell| *cell.borrow_mut() = Some(meme));
        let Some((ticket, _)) = with(|m| m.open_file(w, path)) else { panic!("probe") };
        let frame = image::open(path).ok().map(|i| i.to_rgba8());
        with(|m| {
            m.on_frame(w, frame, ticket);
            w.global::<EditorMemeState>().set_top_text("WHEN THE RUST PORT COMPILES".into());
            m.bar_text_changed(w);
            m.text_typed(w, "FIRST TRY");
            m.add_image_file(w, path);
            m.place(w, 0, 2);
            if crop {
                m.enter_crop(w);
            }
        });
    }

    fn click(w: &AppWindow, x: f32, y: f32) {
        use slint::platform::{PointerEventButton, WindowEvent};
        let position = slint::LogicalPosition::new(x, y);
        let button = PointerEventButton::Left;
        w.window().dispatch_event(WindowEvent::PointerMoved { position });
        w.window().dispatch_event(WindowEvent::PointerPressed { position, button });
        w.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    }

    #[test]
    fn meme_card_shots_and_save() {
        let dir = std::env::temp_dir().join(format!("meme-shot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = sample(&dir);
        for (lang, mode, crop) in [("de", "dark", false), ("en", "light", true)] {
            let w = app_window(lang, mode);
            fill(&w, &path, crop);
            let st = w.global::<EditorMemeState>();
            assert!(st.get_has_src() && st.get_file_label().contains("960×540"));
            assert_eq!(st.get_cropping(), crop);
            if let Some(file) = shot(&w, 3, &format!("editor_meme_{lang}_{mode}")) {
                crate::shots::render(1200, 2000).save(file.with_extension("tall.png")).unwrap();
                if !crop {
                    click(&w, 505.0, 1455.0);
                    crate::shots::render(1200, 2000).save(file.with_extension("fonts.png")).unwrap();
                    click(&w, 60.0, 1900.0);
                }
            }
            if !crop {
                let job = with(|m| m.save_job(&w)).unwrap();
                assert_eq!((job.size, job.suffix), ((960, 540), "_meme"));
                assert!(job.total > 540 && job.top > 0);
                let done = job.run(Some(&dir)).unwrap();
                let out = image::open(&done.path).unwrap();
                assert_eq!(out.height(), with(|m| m.scene.total_h()));
            }
            w.hide().ok();
        }
        std::fs::remove_dir_all(dir).ok();
    }
}
