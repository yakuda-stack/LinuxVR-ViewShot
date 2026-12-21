mod choices;
mod ctl;
mod history;
// mod install;
pub mod install;
mod live;
mod lock;
mod photos;
pub mod popout;
pub mod service;
mod stream;
mod translation;
mod work;

use crate::ui::{AppWindow, MainState};
use ctl::Main;
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::time::Duration;

#[allow(unused_imports)]
pub use lock::hold_app_lock;

const POLL: Duration = Duration::from_secs(1);

thread_local! {
    static MAIN: RefCell<Option<Main>> = const { RefCell::new(None) };
    static POLL_TIMER: Timer = Timer::default();
}

fn with<R>(f: impl FnOnce(&mut Main) -> R) -> Option<R> {
    MAIN.with(|m| m.try_borrow_mut().ok().and_then(|mut m| m.as_mut().map(f)))
}

fn on<A>(f: impl Fn(&mut Main, A) + 'static) -> impl Fn(A) + 'static {
    move |a| {
        with(|m| f(m, a));
    }
}

pub fn setup(window: &AppWindow) {
    MAIN.with(|m| *m.borrow_mut() = Some(Main::new(window)));
    wire(&window.global::<MainState>());
    popout::setup(window);
    with(|m| {
        m.init_live();
        m.sync_all();
    });
    if cfg!(test) {
        return;
    }
    with(|m| {
        m.refresh();
        m.start();
    });
    POLL_TIMER.with(|t| {
        t.start(TimerMode::Repeated, POLL, || {
            with(Main::poll);
        })
    });
}

pub fn needs_changed() {
    with(|m| m.sync_translation_widgets());
}

pub fn needs_install() -> bool {
    !viewshot_core::layer_install::installed() || install::current().needs_update()
}

fn wire(s: &MainState) {
    s.on_open_update(|| ctl::open(viewshot_core::app_update::RELEASE_URL));
    s.on_open_folder(|| {
        with(|m| m.open_folder());
    });
    s.on_install(|| {
        with(Main::run_install);
    });
    s.on_uninstall(|| {
        with(|m| {
            if !m.installing {
                m.state(|s| s.set_confirm_open(true));
            }
        });
    });
    s.on_uninstall_confirmed(|| {
        with(Main::uninstall);
    });
    s.on_close_panel(|| {
        with(|m| m.state(|s| s.set_panel_visible(false)));
    });
    s.on_pick_file(|| {
        with(|m| m.pick_file());
    });
    s.on_pick_gallery(|| {
        with(Main::open_picker);
    });
    s.on_picker_chosen(on(|m, i| m.picker_chosen(i)));
    s.on_info(|| {
        with(|m| m.show_info());
    });
    s.on_reset_chosen(|| {
        with(|m| m.set_chosen(None));
    });
    s.on_detect_changed(on(|m, i| m.detect_changed(i)));
    s.on_history_clicked(on(|m, i| m.show_history(i)));
    s.on_history_clear(|| {
        with(Main::clear_history);
    });
    s.on_toggle_rec(|| {
        with(Main::toggle_rec);
    });
    s.on_stream_limit_changed(on(|m, i| m.stream_limit_changed(i)));
    s.on_stream_toggle(|| {
        with(Main::stream_toggle);
    });
    s.on_stream_setup(|| {
        with(Main::stream_setup);
    });
    s.on_stream_forget(|| {
        with(Main::stream_forget);
    });
    s.on_translate(|| {
        with(|m| m.start_translation(true));
    });
    s.on_refresh(|| {
        with(|m| m.start_translation(true));
    });
    s.on_src_changed(on(|m, i| {
        let v = m.combos.src.value(i);
        m.combo_changed("tr_source", v);
    }));
    s.on_dst_changed(on(|m, i| {
        let v = m.combos.dst.value(i);
        m.combo_changed("tr_target", v);
    }));
    s.on_method_changed(on(|m, i| {
        let v = m.combos.methods.value(i);
        m.combo_changed("tr_method", v);
    }));
    s.on_model_changed(on(|m, i| m.model_changed(i)));
    s.on_model_typed(on(|m, text: slint::SharedString| m.model_typed(&text)));
    s.on_mode_changed(on(|m, i| m.mode_changed(i)));
    s.on_copy(|| {
        with(|m| m.copy_translation());
    });
    s.on_open_qr(on(|m, i| m.open_qr(i)));
    s.on_copy_qr(on(|m, i| m.copy_qr(i)));
    s.on_toggle_ocr(|| {
        with(Main::toggle_ocr);
    });
    s.on_ocr_edited(on(|m, text: slint::SharedString| m.ocr_edited(&text)));
    s.on_retranslate(|| {
        with(Main::translate_corrected);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, shot};
    use crate::ui::{MainHistoryRow, MainQr, MainThumb};
    use slint::{Model, ModelRc, SharedString, VecModel};

    fn strings(list: &[&str]) -> ModelRc<SharedString> {
        ModelRc::new(VecModel::from(list.iter().map(|s| SharedString::from(*s)).collect::<Vec<_>>()))
    }

    fn sample_photo() -> slint::Image {
        let mut img = image::RgbaImage::new(640, 400);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgba([(x / 3) as u8, (y / 2) as u8, 140, 255]);
        }
        for x in 120..520 {
            for y in 150..250 {
                img.put_pixel(x, y, image::Rgba([245, 245, 235, 255]));
            }
        }
        slint::Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(img.as_raw(), 640, 400))
    }

    fn fill(w: &AppWindow, lang: &str) {
        let s = w.global::<MainState>();
        let de = lang == "de";
        s.set_update_version("9.9.9".into());
        s.set_layer_text(crate::texts::t("layer_ok", lang).into());
        s.set_layer_ok(true);
        s.set_layer_hint(crate::texts::t_args("layer_outdated", lang, &[("old", "1.2.0"), ("new", "1.2.2"), ("button", "Neu bauen")]).into());
        s.set_count_text(crate::texts::t_args("photo_count", lang, &[("n", "50")]).into());
        s.set_install_visible(true);
        s.set_install_text(format!("🔧  {}", crate::texts::t("reinstall", lang)).into());
        s.set_uninstall_visible(true);
        s.set_panel_visible(true);
        s.set_log_visible(true);
        s.set_result_text(crate::texts::t("install_ok", lang).into());
        s.set_result_ok(true);
        s.set_log_text("   Compiling linuxvr-viewshot-layer v1.2.2\n   Compiling viewshot-daemon v1.2.2\n    Finished release [optimized]\n✔ Layer installiert\n".into());
        s.set_photo(sample_photo());
        s.set_has_photo(true);
        s.set_info_enabled(true);
        s.set_chosen(true);
        s.set_photo_title(crate::texts::t("chosen_photo", lang).into());
        s.set_src_langs(strings(&[if de { "Automatisch erkennen" } else { "Detect automatically" }]));
        s.set_dst_langs(strings(&[if de { "Deutsch" } else { "German" }]));
        s.set_methods(strings(&["Lingva (anonym, kein Key)"]));
        s.set_model_visible(true);
        s.set_models(strings(&["qwen2.5vl:7b"]));
        s.set_modes(strings(&["🌐 Übersetzen"]));
        s.set_last_ai("Lingva".into());
        s.set_status("🤖 → 🌐 Übersetzen · Lingva".into());
        s.set_copy_enabled(true);
        s.set_text("Welcome to the hotel!\nPlease take off your shoes.".into());
        s.set_qr(ModelRc::new(VecModel::from(vec![
            MainQr { text: "https://vrchat.com/home/world/wrld_123".into(), link: true },
            MainQr { text: "WIFI:S:Hotel;;".into(), link: false },
        ])));
        s.set_ocr_visible(true);
        s.set_ocr_expanded(true);
        s.set_ocr_dirty(true);
        s.set_ocr_text("ホテルへようこそ！\n靴を脱いでください。".into());
        s.set_translate_enabled(true);
        s.set_history_on(true);
        s.set_history(ModelRc::new(VecModel::from(vec![
            MainHistoryRow { line: "14:32   Welcome to the hotel!".into(), tip: "".into() },
            MainHistoryRow { line: "2026-12-01 09:00   Menu: ramen, gyoza".into(), tip: "".into() },
        ])));
    }

    #[test]
    fn main_page_screenshots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            fill(&w, lang);
            shot(&w, 0, &format!("main_{lang}_{mode}"));
            let s = w.global::<MainState>();
            s.set_panel_visible(false);
            s.set_layer_hint("".into());
            s.set_update_version("".into());
            shot(&w, 0, &format!("main_compact_{lang}_{mode}"));
            let thumbs: Vec<MainThumb> = (0..7).map(|i| MainThumb { picture: sample_photo(), name: format!("2026-12-12_14-3{i}").into() }).collect();
            s.set_picker(ModelRc::new(VecModel::from(thumbs)));
            s.set_picker_open(true);
            shot(&w, 0, &format!("main_picker_{lang}_{mode}"));
            s.set_picker_open(false);
            s.set_confirm_open(true);
            shot(&w, 0, &format!("main_confirm_{lang}_{mode}"));
            s.set_confirm_open(false);
            w.hide().ok();
        }
    }

    #[test]
    fn setup_fills_state_without_starting_work() {
        let w = app_window("en", "dark");
        let s = w.global::<MainState>();
        assert!(!s.get_stream_msg().is_empty());
        assert!(s.get_methods().row_count() > 1);
        assert!(s.get_modes().row_count() >= 2);
        assert_eq!(s.get_app_version(), viewshot_core::app_update::VERSION);
        assert!(with(|m| m.worker.is_none()).unwrap_or(false));
        w.hide().ok();
    }
}
