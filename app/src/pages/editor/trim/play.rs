use super::model::{self, Frame};
use super::state::Trim;
use super::{lang, media, refresh, view, with, TRIM};
use crate::texts::t;
use crate::ui::AppWindow;
use slint::{ComponentHandle, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

const PREVIEW_DELAY_MS: u64 = 150;

thread_local! {
    static PLAY_TIMER: Timer = Timer::default();
    static PREVIEW_TIMER: Timer = Timer::default();
}

enum Next {
    Nothing,
    Stop,
    All,
    Single,
    Load(u64, PathBuf, f64, PathBuf),
}

enum Step {
    Nothing,
    Show,
    Enter,
    Stop,
}

pub fn halt(trim: &mut Trim) -> bool {
    if !trim.playing {
        return false;
    }
    trim.playing = false;
    trim.seq = None;
    trim.playhead = None;
    PLAY_TIMER.with(Timer::stop);
    true
}

fn frames(trim: &Trim) -> Option<Rc<Vec<Frame>>> {
    trim.clip().and_then(|c| c.frames.clone()).filter(|f| !f.is_empty())
}

pub fn stop(w: &AppWindow) {
    if with(halt) {
        refresh(w);
        load_preview(w);
    }
}

pub fn toggle(w: &AppWindow) {
    let next = with(|trim| {
        if trim.playing {
            return Next::Stop;
        }
        let Some(clip) = trim.clip() else { return Next::Nothing };
        if trim.multi() {
            return Next::All;
        }
        if frames(trim).is_some() {
            return Next::Single;
        }
        if trim.play_busy {
            return Next::Nothing;
        }
        let out = trim.tmp.join(format!("play_{}.gif", clip.id));
        let next = Next::Load(clip.id, clip.path.clone(), clip.length, out);
        trim.play_busy = true;
        next
    });
    match next {
        Next::Nothing => {}
        Next::Stop => stop(w),
        Next::All => play_all(w),
        Next::Single => start_single(w),
        Next::Load(id, src, length, out) => {
            refresh(w);
            let weak = w.as_weak();
            std::thread::spawn(move || {
                let frames = media::play_frames(&src, length, &out);
                std::fs::remove_file(&out).ok();
                weak.upgrade_in_event_loop(move |w| single_loaded(&w, id, frames)).ok();
            });
        }
    }
}

fn single_loaded(w: &AppWindow, id: u64, frames: Vec<Frame>) {
    let failed = t("edit_failed", &lang(w));
    let start = with(|trim| {
        trim.play_busy = false;
        if frames.is_empty() {
            trim.status = failed;
            return false;
        }
        if let Some(clip) = trim.clip_by_id(id) {
            clip.frames = Some(Rc::new(frames));
        }
        trim.clip().is_some_and(|c| c.id == id) && !trim.playing
    });
    if start {
        start_single(w);
    } else {
        refresh(w);
    }
}

fn start_single(w: &AppWindow) {
    let ok = with(|trim| {
        let Some(frames) = frames(trim) else { return false };
        let start = trim.clip().map(|c| c.start).unwrap_or(0.0);
        trim.seq = None;
        trim.playing = true;
        trim.frame_i = model::frame_at(&frames, start);
        true
    });
    refresh(w);
    if ok {
        show_frame(w);
    }
}

fn play_all(w: &AppWindow) {
    let missing: Vec<(u64, PathBuf, f64, PathBuf)> = with(|trim| {
        trim.clips
            .iter()
            .filter(|c| c.frames.is_none())
            .map(|c| (c.id, c.path.clone(), c.length, trim.tmp.join(format!("play_c{}.gif", c.id))))
            .collect()
    });
    if missing.is_empty() {
        start_seq(w);
        return;
    }
    let ticket = with(|trim| {
        trim.play_busy = true;
        trim.seq_ticket += 1;
        trim.seq_ticket
    });
    refresh(w);
    let weak = w.as_weak();
    std::thread::spawn(move || {
        for (id, src, length, out) in missing {
            let frames = media::play_frames(&src, length, &out);
            std::fs::remove_file(&out).ok();
            weak.upgrade_in_event_loop(move |_| {
                with(|trim| {
                    if trim.seq_ticket == ticket {
                        if let Some(clip) = trim.clip_by_id(id) {
                            clip.frames = Some(Rc::new(frames));
                        }
                    }
                })
            })
            .ok();
        }
        weak.upgrade_in_event_loop(move |w| {
            if with(|trim| trim.seq_ticket == ticket) {
                with(|trim| trim.play_busy = false);
                start_seq(&w);
            }
        })
        .ok();
    });
}

fn enter_seq(trim: &mut Trim, pos: usize) -> bool {
    let Some(id) = trim.seq.as_ref().and_then(|seq| seq.get(pos)).copied() else { return false };
    let Some(index) = trim.clips.iter().position(|c| c.id == id) else { return false };
    trim.current = Some(index);
    trim.seq_pos = pos;
    trim.scrub = None;
    let start = trim.clips[index].start;
    trim.frame_i = frames(trim).map(|f| model::frame_at(&f, start)).unwrap_or(0);
    true
}

fn start_seq(w: &AppWindow) {
    let failed = t("edit_failed", &lang(w));
    let ok = with(|trim| {
        let order: Vec<u64> =
            trim.clips.iter().filter(|c| c.frames.as_ref().is_some_and(|f| !f.is_empty())).map(|c| c.id).collect();
        if order.is_empty() {
            trim.status = failed;
            return false;
        }
        trim.seq = Some(order);
        trim.playing = true;
        if !enter_seq(trim, 0) {
            halt(trim);
            return false;
        }
        true
    });
    refresh(w);
    if ok {
        show_frame(w);
    }
}

fn show_frame(w: &AppWindow) {
    let delay = with(|trim| {
        let frames = frames(trim)?;
        let frame = frames.get(trim.frame_i)?;
        trim.preview = Some(frame.pixels.clone());
        trim.playhead = Some(frame.t);
        let next = frames.get(trim.frame_i + 1).map(|f| f.t).unwrap_or(frame.t + 0.1);
        Some(((next - frame.t) * 1000.0).round().max(10.0) as u64)
    });
    TRIM.with_borrow(|trim| view::sync_frame(w, trim));
    let Some(delay) = delay else { return };
    let weak = w.as_weak();
    PLAY_TIMER.with(|timer| {
        timer.start(TimerMode::SingleShot, Duration::from_millis(delay), move || {
            if let Some(w) = weak.upgrade() {
                tick(&w);
            }
        })
    });
}

fn advance(trim: &mut Trim) -> Step {
    if !trim.playing {
        return Step::Nothing;
    }
    let (Some(frames), Some(clip)) = (frames(trim), trim.clip()) else { return Step::Stop };
    let (start, end) = (clip.start, clip.end);
    trim.frame_i += 1;
    let past = trim.frame_i >= frames.len() || frames[trim.frame_i].t >= end;
    if !past {
        return Step::Show;
    }
    let Some(seq_len) = trim.seq.as_ref().map(Vec::len) else {
        trim.frame_i = model::frame_at(&frames, start);
        return Step::Show;
    };
    if trim.seq_pos + 1 >= seq_len || !enter_seq(trim, trim.seq_pos + 1) {
        return Step::Stop;
    }
    Step::Enter
}

fn tick(w: &AppWindow) {
    match with(advance) {
        Step::Nothing => {}
        Step::Show => show_frame(w),
        Step::Enter => {
            refresh(w);
            show_frame(w);
        }
        Step::Stop => stop(w),
    }
}

pub fn schedule_preview(w: &AppWindow) {
    let weak = w.as_weak();
    PREVIEW_TIMER.with(|timer| {
        timer.start(TimerMode::SingleShot, Duration::from_millis(PREVIEW_DELAY_MS), move || {
            if let Some(w) = weak.upgrade() {
                load_preview(&w);
            }
        })
    });
}

pub fn load_preview(w: &AppWindow) {
    let job = with(|trim| {
        if trim.playing {
            return None;
        }
        let (src, time) = trim.preview_time()?;
        trim.preview_ticket += 1;
        let ticket = trim.preview_ticket;
        Some((src, time, ticket, trim.tmp.join(format!("preview_{ticket}.png"))))
    });
    let Some((src, time, ticket, out)) = job else { return };
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let pixels = media::frame(&src, time, &out);
        std::fs::remove_file(&out).ok();
        let Some(pixels) = pixels else { return };
        weak.upgrade_in_event_loop(move |w| {
            with(|trim| {
                if trim.preview_ticket == ticket && !trim.playing {
                    trim.preview = Some(pixels);
                }
            });
            TRIM.with_borrow(|trim| view::sync_frame(&w, trim));
        })
        .ok();
    });
}
