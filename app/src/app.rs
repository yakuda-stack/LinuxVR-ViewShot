use crate::ui::{AppWindow, Texts};
// use crate::{pages, texts, theme, tour};
// use crate::{pages, renderer, texts, theme, tour};
use crate::{pages, prompt, renderer, texts, theme, tour, tutorial, welcome};
use crate::{launch, mirror, needs, notice};
use slint::ComponentHandle;
use viewshot_core::settings;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// fn logo() -> slint::Image {
pub fn logo() -> slint::Image {
    let bytes = include_bytes!("../assets/linuxvr-viewshot.png");
    match image::load_from_memory(bytes) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
            );
            slint::Image::from_rgba8(buffer)
        }
        Err(_) => slint::Image::default(),
    }
}

pub fn set_language(window: &AppWindow, lang: &str) {
    window.global::<Texts>().set_lang(lang.into());
    settings::update_file(&settings::ui_file(), &[("language", lang.into())]).ok();
}

pub fn set_first_language(window: &AppWindow, lang: &str) {
    let cfg = settings::load_ui();
    if cfg.s("tr_target") == cfg.s("language") {
        settings::update_file(&settings::ui_file(), &[("tr_target", lang.into())]).ok();
    }
    set_language(window, lang);
}

pub fn init(window: &AppWindow, lang: &str, mode: &str) {
    window.set_logo(logo());
    window.set_version(VERSION.into());
    let tx = window.global::<Texts>();
    tx.on_lookup(|key, lang| texts::t(&key, &lang).into());
    tx.on_format(|key, lang, name, value| texts::t_args(&key, &lang, &[(&name, &value)]).into());
    tx.set_lang(if lang.is_empty() { "en" } else { lang }.into());
    theme::apply(window, if mode.is_empty() { "dark" } else { mode });
    pages::setup(window);
    tour::setup(window);
    tutorial::setup(window);
    prompt::setup(window);
    needs::setup(window);
}

pub fn run() {
    if launch::helper_requested(&std::env::args().collect::<Vec<_>>()) {
        std::process::exit(launch::refuse_helper());
    }
    if let Some(source) = mirror::switch::requested(&std::env::args().collect::<Vec<_>>()) {
        std::process::exit(mirror::switch::run(source));
    }
    if mirror::requested(&std::env::args().collect::<Vec<_>>()) {
        std::process::exit(mirror::run());
    }
    settings::seed_new_install(&settings::ui_file()).ok();
    let cfg = settings::load_ui();
    renderer::apply(&cfg);
    let window = AppWindow::new().expect("Fenster");
    launch::register();
    init(&window, &cfg.s("language"), &cfg.s("theme"));
    // tour::maybe_offer(&window);
    welcome::maybe_start(&window);
    notice::maybe_show(&window);
    window.run().expect("Fenster");
}
