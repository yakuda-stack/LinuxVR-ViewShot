use super::media::tests::{make_clip, test_dir};
use super::*;
use crate::shots::{app_window, render, shot};
use slint::Model;

fn fill(w: &AppWindow, files: &[PathBuf]) {
    let dir = with(|trim| trim.tmp.clone());
    with(|trim| {
        trim.clear();
        for path in files {
            let info = editor::probe(path).unwrap();
            let id = trim.add(path.clone(), &info);
            let strip = media::strip(path, info.duration, &dir.join(format!("test_strip_{id}.png")));
            trim.clips.last_mut().unwrap().strip = strip;
        }
        trim.select(0);
        trim.set_time(Which::Start, 0.8);
        trim.set_time(Which::End, 2.4);
        trim.playhead = Some(1.3);
        trim.preview = media::frame(&files[0], 1.3, &dir.join("test_frame.png"));
    });
    refresh(w);
}

#[test]
fn trim_card_screenshots() {
    let dir = test_dir("shots");
    let a = make_clip(&dir, "Clip_2026-12-12_18-30-00.mp4", 3);
    let b = make_clip(&dir, "b.gif", 2);
    for (lang, mode) in [("de", "dark"), ("en", "light")] {
        let w = app_window(lang, mode);
        fill(&w, std::slice::from_ref(&a));
        shot(&w, 3, &format!("trim_single_{lang}_{mode}"));
        fill(&w, &[a.clone(), b.clone()]);
        with(|trim| trim.as_gif = true);
        refresh(&w);
        shot(&w, 3, &format!("trim_join_{lang}_{mode}"));
        let s = w.global::<EditorTrimState>();
        assert!(s.get_multi() && s.get_shrink_visible());
        assert_eq!(s.get_info(), "(2 · 3.60 s)");
        assert_eq!(s.get_clips().row_count(), 2);
        s.set_add_menu_open(true);
        shot(&w, 3, &format!("trim_add_menu_{lang}_{mode}"));
        s.set_add_menu_open(false);
        s.invoke_add_gallery();
        let c = w.global::<crate::ui::ConverterState>();
        assert!(c.get_pick_open() && c.get_pick_multi());
        assert_eq!(c.get_pick_for(), "trim");
        shot(&w, 3, &format!("trim_gallery_{lang}_{mode}"));
        c.invoke_pick_cancel();
        assert!(!c.get_pick_open());
        assert_eq!(c.get_pick_for(), "");
        w.hide().ok();
    }
    with(Trim::clear);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn callbacks_change_state() {
    let dir = test_dir("cb");
    let a = make_clip(&dir, "a.mp4", 3);
    let w = app_window("en", "dark");
    shot(&w, 3, "trim_cb");
    fill(&w, &[a.clone(), a.clone()]);
    let s = w.global::<EditorTrimState>();
    s.invoke_set_time("start".into(), 1.234);
    assert_eq!(s.get_start_text(), "1.23");
    s.invoke_type_time("end".into(), "1,25".into());
    assert_eq!((s.get_start_text().as_str(), s.get_end_text().as_str()), ("1.15", "1.25"));
    s.invoke_step_time("end".into(), 1);
    assert_eq!(s.get_end_text(), "1.35");
    s.invoke_move_clip(1);
    assert_eq!(s.get_current(), 1);
    assert!(s.get_can_left() && !s.get_can_right());
    s.set_out_index(1);
    s.invoke_out_changed();
    assert!(!s.get_shrink_visible());
    assert_eq!(s.get_limit(), 300);
    s.invoke_remove_clip();
    assert_eq!(s.get_current(), 0);
    assert!(!s.get_multi());
    s.invoke_scrub(2.0);
    assert_eq!(s.get_playhead(), 2.0);
    render(1200, 780);
    s.invoke_remove_clip();
    assert!(!s.get_has_src());
    assert_eq!(s.get_clips().row_count(), 0);
    w.hide().ok();
    std::fs::remove_dir_all(&dir).ok();
}
