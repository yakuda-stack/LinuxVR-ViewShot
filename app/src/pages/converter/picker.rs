use super::work;
use crate::ui::{AppWindow, ConverterState, PickItem};
use slint::{ComponentHandle, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use viewshot_core::{paths, settings};

const THUMB: u32 = 160;

thread_local! {
    static MODEL: Rc<VecModel<PickItem>> = Rc::new(VecModel::default());
    static GENERATION: Cell<u64> = const { Cell::new(0) };
}

pub fn model() -> ModelRc<PickItem> {
    MODEL.with(|m| ModelRc::from(m.clone()))
}

pub fn display_name(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    stem.strip_prefix("ViewShot_").map(str::to_string).unwrap_or(stem)
}

pub fn item(path: &Path) -> PickItem {
    PickItem {
        path: path.to_string_lossy().as_ref().into(),
        name: display_name(path).into(),
        thumb: slint::Image::default(),
        video: paths::is_video(path) || work::has_ext(path, &viewshot_core::convert::VIDEO_EXTS),
        order: 0,
    }
}

fn thumbnail(path: &Path) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let img = image::open(paths::preview_of(path)).ok()?.thumbnail(THUMB, THUMB).to_rgba8();
    Some(SharedPixelBuffer::clone_from_slice(img.as_raw(), img.width(), img.height()))
}

pub fn fill(media: &[PathBuf]) {
    MODEL.with(|m| m.set_vec(media.iter().map(|p| item(p)).collect::<Vec<_>>()));
}

pub fn open(window: &AppWindow, multi: bool, exts: &'static [&'static str]) {
    let generation = GENERATION.with(|g| {
        g.set(g.get() + 1);
        g.get()
    });
    fill(&[]);
    let state = window.global::<ConverterState>();
    state.set_pick_multi(multi);
    state.set_pick_count(0);
    state.set_pick_loading(true);
    state.set_pick_open(true);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let photos: Vec<PathBuf> =
            paths::gallery_photos(&settings::load_ui()).into_iter().map(|p| p.path).collect();
        let media = work::gallery_media(&photos, exts);
        let list = media.clone();
        weak.upgrade_in_event_loop(move |w| {
            if is_current(generation) {
                fill(&list);
                w.global::<ConverterState>().set_pick_loading(false);
            }
        })
        .ok();
        for (i, path) in media.iter().enumerate() {
            let Some(buffer) = thumbnail(path) else { continue };
            let sent = weak.upgrade_in_event_loop(move |_| {
                if is_current(generation) {
                    set_thumb(i, buffer);
                }
            });
            if sent.is_err() {
                break;
            }
        }
    });
}

fn is_current(generation: u64) -> bool {
    GENERATION.with(|g| g.get()) == generation
}

fn set_thumb(i: usize, buffer: SharedPixelBuffer<Rgba8Pixel>) {
    MODEL.with(|m| {
        if let Some(mut row) = m.row_data(i) {
            row.thumb = slint::Image::from_rgba8(buffer);
            m.set_row_data(i, row);
        }
    });
}

pub fn close(window: &AppWindow) {
    GENERATION.with(|g| g.set(g.get() + 1));
    window.global::<ConverterState>().set_pick_open(false);
    window.global::<ConverterState>().set_pick_for("".into());
    fill(&[]);
}

pub fn toggle(index: usize) -> i32 {
    MODEL.with(|m| {
        let Some(mut row) = m.row_data(index) else { return chosen_count(m) };
        let old = row.order;
        if old > 0 {
            row.order = 0;
            m.set_row_data(index, row);
            for i in 0..m.row_count() {
                let mut other = m.row_data(i).unwrap();
                if other.order > old {
                    other.order -= 1;
                    m.set_row_data(i, other);
                }
            }
        } else {
            row.order = chosen_count(m) + 1;
            m.set_row_data(index, row);
        }
        chosen_count(m)
    })
}

fn chosen_count(m: &VecModel<PickItem>) -> i32 {
    m.iter().filter(|r| r.order > 0).count() as i32
}

pub fn path_at(index: usize) -> Option<PathBuf> {
    MODEL.with(|m| m.row_data(index).map(|r| PathBuf::from(r.path.as_str())))
}

pub fn picked() -> Vec<PathBuf> {
    MODEL.with(|m| {
        let mut rows: Vec<PickItem> = m.iter().filter(|r| r.order > 0).collect();
        rows.sort_by_key(|r| r.order);
        rows.iter().map(|r| PathBuf::from(r.path.as_str())).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_keeps_click_order() {
        let media: Vec<PathBuf> = ["/g/ViewShot_a.gif", "/g/b.gif", "/g/c.gif"].iter().map(PathBuf::from).collect();
        fill(&media);
        assert_eq!(model().row_data(0).unwrap().name, "a");
        assert_eq!(toggle(2), 1);
        assert_eq!(toggle(0), 2);
        assert_eq!(toggle(1), 3);
        assert_eq!(picked(), vec![media[2].clone(), media[0].clone(), media[1].clone()]);
        assert_eq!(toggle(2), 2);
        assert_eq!(picked(), vec![media[0].clone(), media[1].clone()]);
        assert_eq!(model().row_data(1).unwrap().order, 2);
        assert_eq!(toggle(7), 2);
        assert_eq!(path_at(1), Some(media[1].clone()));
        fill(&[]);
    }
}
