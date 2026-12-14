mod folders;
mod grid;
mod info;
mod photo_actions;
mod state;
mod tagger;
mod thumbs;
mod uploads;
mod viewer;

use crate::ui::{AppWindow, GalleryState};
use slint::ComponentHandle;
use state::{with, Gallery, Source};
use std::path::PathBuf;

pub fn setup(window: &AppWindow) {
    if cfg!(test) {
        setup_with(window, Source::Folder(PathBuf::new()), std::env::temp_dir().join("viewshot-gallery-test-tags.json"));
    } else {
        setup_with(window, Source::Config, viewshot_core::tags::tags_file());
    }
}

pub fn setup_with(window: &AppWindow, source: Source, tags_file: PathBuf) {
    state::install(Gallery::new(window, source, tags_file));
    connect_grid(&window.global::<GalleryState>());
    connect_viewer(&window.global::<GalleryState>());
    connect_dialogs(&window.global::<GalleryState>());
}

pub fn on_edit(window: &AppWindow, path: &str) {
    crate::pages::editor::trim::open_file(window, std::path::PathBuf::from(path));
    window.global::<crate::ui::Nav>().set_page(3);
}

fn index(value: i32) -> usize {
    value.max(0) as usize
}

fn connect_grid(s: &GalleryState) {
    s.on_opened(|| with(|g| g.refresh()));
    s.on_set_columns(|n| with(move |g| g.set_columns(index(n))));
    s.on_row_shown(|r| with(move |g| g.row_shown(index(r))));
    s.on_size_moved(|v| with(move |g| g.size_moved(v)));
    s.on_refresh(|| with(|g| g.refresh()));
    s.on_set_filter(|key| with(move |g| g.set_filter(&key)));
    s.on_tile_clicked(|i| with(move |g| g.tile_clicked(index(i))));
    s.on_set_selecting(|on| with(move |g| g.set_selecting(on)));
    s.on_check_all(|| with(|g| g.check_all()));
    s.on_set_type_checked(|tag| with(move |g| g.set_type_checked(&tag)));
    s.on_delete_checked(|| with(|g| g.delete_checked()));
}

fn connect_viewer(s: &GalleryState) {
    s.on_step(|d| with(move |g| g.step(d)));
    s.on_show_grid(|| with(|g| g.show_grid()));
    s.on_open_external(|| with(|g| g.open_external()));
    s.on_copy_photo(|| with(|g| g.copy_photo()));
    s.on_load_share_targets(|| with(|g| g.load_share_targets()));
    s.on_share_to(|key| with(move |g| g.share_to(key.to_string())));
    s.on_upload(|| with(|g| g.upload()));
    s.on_check_upload(|| with(|g| g.check_upload()));
    s.on_compress(|| with(|g| g.compress()));
    s.on_edit_requested(|path| {
        with(move |g| {
            if let Some(window) = g.window.upgrade() {
                on_edit(&window, &path);
            }
        })
    });
    s.on_delete_photo(|| with(|g| g.delete_photo()));
    s.on_copy_text(|text| with(move |g| g.copy_text(text.to_string())));
}

fn connect_dialogs(s: &GalleryState) {
    s.on_show_info(|| with(|g| g.show_info()));
    s.on_info_toggle(|tag| with(move |g| g.info_toggle(&tag)));
    s.on_info_redo(|| with(|g| g.info_redo()));
    s.on_info_close(|| with(|g| g.info_close()));
    s.on_confirm_answer(|choice| with(move |g| g.confirm_answer(choice)));
    s.on_open_folders(|| with(|g| g.open_folders()));
    s.on_folder_sub(|i, on| with(move |g| g.folder_sub(i, on)));
    s.on_folder_add(|| with(|g| g.folder_add()));
    s.on_folder_change(|i| with(move |g| g.folder_change(i)));
    s.on_folder_remove(|i| with(move |g| g.folder_remove(i)));
    s.on_folders_close(|| with(|g| g.folders_close()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render, shot};
    use std::time::{Duration, SystemTime};

    fn picture(path: &std::path::Path, w: u32, h: u32, seed: u32) {
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            let r = ((x * 255 / w) + seed * 40) % 256;
            let g = ((y * 255 / h) + seed * 90) % 256;
            image::Rgb([r as u8, g as u8, ((seed * 70 + 60) % 256) as u8])
        });
        img.save(path).unwrap();
    }

    fn sample_folder() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("viewshot-gallery-shots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let now = SystemTime::now();
        let names = [
            ("ViewShot_2026-12-10_20-15-03.120.png", 960, 540),
            ("ViewShot_2026-12-09_18-02-44.511.png", 540, 960),
            ("ViewShot_2026-12-08_22-40-10.007.png", 800, 800),
            ("ViewShot_2026-12-07_19-11-59.300.gif", 480, 270),
            ("ViewShot_2026-12-06_21-30-00.000.mp4", 640, 360),
            ("VRChat_2026-11-28_23-01-12.png", 1280, 720),
            ("VRChat_2026-11-20_20-45-31.jpg", 1024, 576),
            ("ViewShot_2026-11-12_17-05-22.900.png", 720, 720),
        ];
        let tags_file = dir.join("tags.json");
        for (i, (name, w, h)) in names.iter().enumerate() {
            let path = dir.join(name);
            match path.extension().and_then(|e| e.to_str()) {
                Some("mp4") => {
                    std::fs::write(&path, b"video").unwrap();
                    picture(&viewshot_core::paths::preview_of(&path), *w, *h, i as u32);
                }
                Some("gif") => {
                    let file = std::fs::File::create(&path).unwrap();
                    let mut enc = image::codecs::gif::GifEncoder::new(file);
                    let frames = (0..3u8).map(|f| {
                        let img = image::RgbaImage::from_fn(*w, *h, |x, _| image::Rgba([(x as u8).wrapping_add(f * 60), 120, 200, 255]));
                        image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(100, 1))
                    });
                    enc.encode_frames(frames).unwrap();
                }
                _ => picture(&path, *w, *h, i as u32),
            }
            let days = if i < 5 { i as u64 } else { 20 + i as u64 };
            let file = std::fs::File::options().write(true).open(&path).unwrap();
            file.set_modified(now - Duration::from_secs(86_400 * days)).unwrap();
        }
        viewshot_core::tags::set_in(&tags_file, &dir.join(names[0].0), &["text"], true);
        viewshot_core::tags::set_in(&tags_file, &dir.join(names[1].0), &["qr", "text"], false);
        viewshot_core::tags::set_in(&tags_file, &dir.join(names[2].0), &["image"], false);
        dir
    }

    #[test]
    fn gallery_shots() {
        let dir = sample_folder();
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            setup_with(&w, Source::Folder(dir.clone()), dir.join("tags.json"));
            shot(&w, 1, "warmup");
            render(1200, 780);
            with(|g| g.load_thumbs_now());
            with(|g| assert_eq!(g.photos.len(), 8));
            w.global::<GalleryState>().set_last_tile(1);
            shot(&w, 1, &format!("gallery_{lang}_{mode}"));

            with(|g| {
                g.set_selecting(true);
                g.tile_clicked(0);
                g.tile_clicked(2);
                g.load_thumbs_now();
            });
            with(|g| assert_eq!(g.checked.len(), 2));
            shot(&w, 1, &format!("gallery_select_{lang}_{mode}"));
            with(|g| g.set_selecting(false));

            with(|g| g.show_photo_now(0));
            let s = w.global::<GalleryState>();
            s.set_has_links(true);
            s.set_link_view("https://www.directupload.eu/file/d/9420/9ke32u3k_png.htm".into());
            s.set_link_delete("https://www.directupload.eu/delfile/QUEzZ3dT/".into());
            s.set_toast("✔ Link kopiert".into());
            shot(&w, 1, &format!("gallery_viewer_{lang}_{mode}"));

            with(|g| g.show_photo_now(3));
            shot(&w, 1, &format!("gallery_viewer_gif_{lang}_{mode}"));

            with(|g| g.show_info());
            shot(&w, 1, &format!("gallery_info_{lang}_{mode}"));
            with(|g| {
                g.info_close();
                g.delete_photo();
            });
            shot(&w, 1, &format!("gallery_confirm_{lang}_{mode}"));
            with(|g| {
                g.confirm_answer(0);
                g.show_grid();
                g.open_folders();
            });
            shot(&w, 1, &format!("gallery_folders_{lang}_{mode}"));
            with(|g| g.ui(|s| s.set_folders_open(false)));
            w.hide().ok();
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
