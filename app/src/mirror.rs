#[allow(dead_code)]
#[path = "../../layer/src/mirror/shm.rs"]
mod shm;
pub mod desktop;
pub mod switch;

use crate::renderer;
use crate::texts;
use crate::ui::{MirrorWindow, Texts};
use desktop::Desktop;
use shm::Shared;
use slint::{ComponentHandle, Image, Rgb8Pixel, SharedPixelBuffer, Weak};
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use switch::{Source, State};
use viewshot_core::settings;

pub const FLAG: &str = "--mirror";
pub const ALREADY_OPEN: i32 = 3;
const CHILD_ENV: &str = "VIEWSHOT_MIRROR_CHILD";
const POLL: Duration = Duration::from_millis(2);
const SOURCE_EVERY: Duration = Duration::from_millis(100);
const STATUS_EVERY: Duration = Duration::from_millis(250);
const PICTURE_STALE: Duration = Duration::from_secs(2);
static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::Release);
}

pub fn requested(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == FLAG)
}

pub fn spawn() -> std::io::Result<Child> {
    Command::new(std::env::current_exe()?)
        .arg(FLAG)
        .env(renderer::ENV, renderer::backend("gpu"))
        .env(CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .spawn()
}

pub fn run() -> i32 {
    if std::env::var_os(renderer::ENV).is_none() {
        std::env::set_var(renderer::ENV, renderer::backend("gpu"));
    }
    let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        unsafe { libc::signal(signal, handler) };
    }
    let shared = match Shared::create(&shm::path()) {
        Ok(s) => Arc::new(s),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            eprintln!("{}", texts::t("mirror_already_open", &settings::load_ui().s("language")));
            return ALREADY_OPEN;
        }
        Err(e) => {
            eprintln!("VR mirror: {}: {e}", shm::path().display());
            return 1;
        }
    };
    switch::save(&State::only(Source::Vr));
    switch::lamp(false);
    let shown = show(&shared);
    shared.close();
    switch::save(&State::only(Source::Vr));
    let Err(e) = shown else { return 0 };
    eprintln!("VR mirror: {e}");
    let software = renderer::backend("software");
    if std::env::var(renderer::ENV).is_ok_and(|b| b == software) {
        return 1;
    }
    let Ok(exe) = std::env::current_exe() else { return 1 };
    let e = Command::new(exe).arg(FLAG).env(renderer::ENV, software).exec();
    eprintln!("VR mirror: {e}");
    1
}

fn show(shared: &Arc<Shared>) -> Result<(), slint::PlatformError> {
    let window = MirrorWindow::new()?;
    slint::set_xdg_app_id(crate::launch::APP_ID).ok();
    init(&window, &settings::load_ui().s("language"));
    if std::env::var_os(CHILD_ENV).is_some() {
        quit_with_parent();
    }
    let running = Arc::new(AtomicBool::new(true));
    let reader = {
        let (weak, shared, running) = (window.as_weak(), shared.clone(), running.clone());
        std::thread::spawn(move || read(weak, shared, running))
    };
    let result = window.run();
    running.store(false, Ordering::Release);
    reader.join().ok();
    result
}

pub fn init(window: &MirrorWindow, lang: &str) {
    window.set_logo(crate::app::logo());
    let tx = window.global::<Texts>();
    tx.on_lookup(|key, lang| texts::t(&key, &lang).into());
    tx.on_format(|key, lang, name, value| texts::t_args(&key, &lang, &[(&name, &value)]).into());
    tx.set_lang(lang.into());
    set_status(window, shm::STATUS_WAITING);
    let weak = window.as_weak();
    window.on_toggle_fullscreen(move || {
        if let Some(w) = weak.upgrade() {
            w.window().set_fullscreen(!w.window().is_fullscreen());
        }
    });
    let weak = window.as_weak();
    window.on_leave_fullscreen(move || {
        if let Some(w) = weak.upgrade() {
            w.window().set_fullscreen(false);
        }
    });
}

fn quit_with_parent() {
    std::thread::spawn(|| {
        let mut buf = [0u8; 16];
        while std::io::stdin().read(&mut buf).is_ok_and(|n| n > 0) {}
        quit();
    });
}

fn quit() {
    slint::invoke_from_event_loop(|| {
        slint::quit_event_loop().ok();
    })
    .ok();
}

pub fn status_key(status: u32) -> &'static str {
    match status {
        shm::STATUS_NO_VULKAN => "mirror_no_vulkan",
        shm::STATUS_UNSUPPORTED => "mirror_unsupported",
        shm::STATUS_GPU_ERROR => "mirror_gpu_error",
        _ => "mirror_waiting",
    }
}

pub fn set_status(window: &MirrorWindow, status: u32) {
    let lang = window.global::<Texts>().get_lang();
    window.set_message(texts::t(status_key(status), &lang).into());
    window.set_hint(texts::t(if status == shm::STATUS_WAITING { "mirror_old_layer" } else { "mirror_keys" }, &lang).into());
}

fn read(window: Weak<MirrorWindow>, shared: Arc<Shared>, running: Arc<AtomicBool>) {
    let busy = Arc::new(AtomicBool::new(false));
    let (mut seq, mut last, mut checked) = (0, None::<Instant>, None::<Instant>);
    let (mut desktop, mut asked) = (Desktop::new(window.clone()), None::<Instant>);
    while running.load(Ordering::Acquire) {
        shared.beat();
        if STOP.swap(false, Ordering::AcqRel) {
            quit();
        }
        if asked.is_none_or(|t| t.elapsed() >= SOURCE_EVERY) {
            asked = Some(Instant::now());
            desktop.clean_up();
            desktop.want(switch::load().source);
        }
        if desktop.showing() {
            last = Some(Instant::now());
            std::thread::sleep(POLL);
            continue;
        }
        if !busy.load(Ordering::Acquire) {
            let picture = shared.read(&mut seq, |w, h, px| SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(px, w, h));
            if let Some(picture) = picture {
                last = Some(Instant::now());
                busy.store(true, Ordering::Release);
                let done = busy.clone();
                let sent = window.upgrade_in_event_loop(move |w| {
                    w.set_picture(Image::from_rgb8(picture));
                    w.set_has_picture(true);
                    done.store(false, Ordering::Release);
                });
                if sent.is_err() {
                    busy.store(false, Ordering::Release);
                }
            }
        }
        if checked.is_none_or(|t| t.elapsed() >= STATUS_EVERY) {
            checked = Some(Instant::now());
            let (status, stale) = (shared.status(), last.is_none_or(|t| t.elapsed() >= PICTURE_STALE));
            window
                .upgrade_in_event_loop(move |w| {
                    set_status(&w, status);
                    if stale && w.get_has_picture() {
                        w.set_has_picture(false);
                        w.set_picture(Image::default());
                    }
                })
                .ok();
        }
        std::thread::sleep(POLL);
    }
    desktop.finish();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render};

    #[test]
    fn flag_only_after_program_name() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(requested(&args(&["linuxvr-viewshot", "--mirror"])));
        assert!(!requested(&args(&["--mirror"])));
    }

    #[test]
    fn window_shows_status_and_picture() {
        app_window("de", "dark").hide().ok();
        let w = MirrorWindow::new().unwrap();
        init(&w, "de");
        w.show().unwrap();
        for status in 0..5 {
            assert!(texts::has(status_key(status)));
        }
        set_status(&w, shm::STATUS_NO_VULKAN);
        let empty = render(1280, 720);
        let picture = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&[200u8, 40, 10].repeat(64 * 36), 64, 36);
        w.set_picture(Image::from_rgb8(picture));
        w.set_has_picture(true);
        assert_eq!(render(1280, 720).get_pixel(640, 360).0, [200, 40, 10]);
        if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
            empty.save(std::path::Path::new(&dir).join("mirror_window_de.png")).ok();
        }
        w.hide().ok();
    }
}
