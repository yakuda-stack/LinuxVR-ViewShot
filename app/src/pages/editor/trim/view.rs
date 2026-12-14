use super::model::Pixels;
use super::state::Trim;
use crate::ui::{AppWindow, EditorTrimState, TrimClip};
use slint::{ComponentHandle, Image, Model, VecModel};
use std::rc::Rc;
use viewshot_core::editor;

thread_local! {
    static CLIPS: Rc<VecModel<TrimClip>> = Rc::new(VecModel::default());
}

pub fn image(pixels: &Option<Pixels>) -> Image {
    pixels.clone().map(Image::from_rgba8).unwrap_or_default()
}

pub fn init(w: &AppWindow) {
    let s = w.global::<EditorTrimState>();
    CLIPS.with(|model| s.set_clips(model.clone().into()));
    s.set_strip_count(editor::STRIP_COUNT as i32);
    s.set_gif_max(editor::GIF_MAX_S as i32);
    s.set_video_max_min((editor::VIDEO_MAX_S / 60) as i32);
}

fn sync_clips(t: &Trim) -> f64 {
    let (boxes, add_x) = t.boxes();
    let rows: Vec<TrimClip> = t
        .clips
        .iter()
        .zip(&boxes)
        .enumerate()
        .map(|(i, (clip, (x, w)))| TrimClip {
            label: clip.label(i).into(),
            strip: image(&clip.strip),
            has_strip: clip.strip.is_some(),
            x: *x as f32,
            w: *w as f32,
        })
        .collect();
    CLIPS.with(|model| {
        if model.row_count() == rows.len() {
            for (i, row) in rows.into_iter().enumerate() {
                model.set_row_data(i, row);
            }
        } else {
            model.set_vec(rows);
        }
    });
    add_x
}

fn info(t: &Trim) -> String {
    match t.clip() {
        None => String::new(),
        Some(_) if t.multi() => format!("({} · {:.2} s)", t.clips.len(), t.total()),
        Some(clip) => format!("({:.2} → {:.2} s)", clip.length, clip.keep()),
    }
}

pub fn sync(w: &AppWindow, t: &Trim) {
    let s = w.global::<EditorTrimState>();
    let clip = t.clip();
    let ready = clip.is_some() && t.ffmpeg;
    s.set_has_src(clip.is_some());
    s.set_ready(ready);
    s.set_file_label(clip.map(|c| format!("{}  ·  {:.2} s", c.name, c.length)).unwrap_or_default().into());
    s.set_length(clip.map(|c| c.length as f32).unwrap_or(0.0));
    s.set_start(clip.map(|c| c.start as f32).unwrap_or(0.0));
    s.set_end(clip.map(|c| c.end as f32).unwrap_or(0.0));
    s.set_start_text(clip.map(|c| format!("{:.2}", c.start)).unwrap_or_default().into());
    s.set_end_text(clip.map(|c| format!("{:.2}", c.end)).unwrap_or_default().into());
    let strip = clip.and_then(|c| c.strip.clone());
    s.set_has_strip(strip.is_some());
    s.set_strip(image(&strip));
    sync_frame(w, t);
    s.set_playing(t.playing);
    s.set_play_busy(t.play_busy);
    s.set_add_x(sync_clips(t) as f32);
    s.set_current(t.current.map(|i| i as i32).unwrap_or(-1));
    let multi = t.multi();
    s.set_multi(multi);
    s.set_out_index(if t.as_gif { 0 } else { 1 });
    s.set_shrink_visible(if multi { t.as_gif } else { clip.is_some_and(|c| editor::is_gif(&c.path)) });
    s.set_total_text(format!("{:.1}", t.total()).into());
    s.set_limit(editor::limit_s(t.as_gif) as i32);
    s.set_too_long(t.too_long());
    s.set_info(info(t).into());
    s.set_can_start(ready && !t.too_long() && !t.working);
    let i = t.current;
    s.set_can_left(i.is_some_and(|i| i > 0));
    s.set_can_right(i.is_some_and(|i| i + 1 < t.clips.len()));
    s.set_can_remove(i.is_some());
    s.set_status(t.status.clone().into());
}

pub fn sync_frame(w: &AppWindow, t: &Trim) {
    let s = w.global::<EditorTrimState>();
    s.set_preview(image(&t.preview));
    s.set_playhead(t.playhead.map(|p| p as f32).unwrap_or(-1.0));
}
