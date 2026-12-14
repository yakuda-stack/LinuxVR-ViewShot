mod daemon;
mod feedback;
mod history;

use crate::texts::{t, t_args};
use crate::ui::{AppWindow, GeneralFolder, GeneralGame, OptionsGeneralState, Texts};
use serde_json::Value;
use slint::{ComponentHandle, ModelRc, VecModel, Weak};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use viewshot_core::settings::{self, Cfg};
use viewshot_core::{output, paths, sort_folder};

const LINKS: [(&str, &str); 4] = [
    ("discord", "https://discord.gg/ShNKvvZu74"),
    ("kofi", "https://ko-fi.com/yakuda_"),
    ("vrchat", "https://vrchat.com/home/group/grp_829b7777-430d-48b2-8bf3-4e348d0dac9b"),
    ("github", "https://github.com/yakuda-stack/LinuxVR-ViewShot"),
];
const OSC_HOST: &str = "127.0.0.1";
const OSC_PORT: i32 = 9025;

fn state(w: &AppWindow) -> OptionsGeneralState<'_> {
    w.global::<OptionsGeneralState>()
}

fn lang(w: &AppWindow) -> String {
    w.global::<Texts>().get_lang().to_string()
}

fn save(key: &str, value: Value) {
    settings::update_file(&settings::ui_file(), &[(key, value)]).ok();
}

fn open(target: &Path) {
    std::process::Command::new("xdg-open").arg(target).spawn().ok();
}

fn folders() -> Vec<(&'static str, PathBuf)> {
    vec![
        ("photo_folder", paths::photo_dir()),
        ("log_file", daemon::layer_log()),
        ("daemon_log", paths::log_file()),
        ("settings_folder", paths::config_dir()),
    ]
}

fn on(weak: &Weak<AppWindow>, f: impl Fn(&AppWindow) + 'static) -> impl Fn() + 'static {
    let weak = weak.clone();
    move || {
        if let Some(w) = weak.upgrade() {
            f(&w);
        }
    }
}

fn on1<A>(weak: &Weak<AppWindow>, f: impl Fn(&AppWindow, A) + 'static) -> impl Fn(A) + 'static {
    let weak = weak.clone();
    move |a| {
        if let Some(w) = weak.upgrade() {
            f(&w, a);
        }
    }
}

fn on2<A, B>(weak: &Weak<AppWindow>, f: impl Fn(&AppWindow, A, B) + 'static) -> impl Fn(A, B) + 'static {
    let weak = weak.clone();
    move |a, b| {
        if let Some(w) = weak.upgrade() {
            f(&w, a, b);
        }
    }
}

pub fn setup(window: &AppWindow) {
    let s = state(window);
    let weak = window.as_weak();
    s.on_refresh(on(&weak, refresh));
    s.on_open_link(|name| {
        if let Some((_, url)) = LINKS.iter().find(|(n, _)| *n == name.as_str()) {
            open(Path::new(url));
        }
    });
    s.on_start_tour(on(&weak, crate::tour::start));
    s.on_pick_language(on1(&weak, |w, code: slint::SharedString| {
        crate::app::set_language(w, &code);
        refresh(w);
    }));
    s.on_pick_theme(on1(&weak, |w, mode: slint::SharedString| crate::theme::choose(w, &mode)));
    s.on_pick_renderer(on1(&weak, |w, mode: slint::SharedString| {
        crate::renderer::choose(&mode);
        state(w).set_renderer(crate::renderer::mode(&settings::load_ui()).into());
    }));
    s.set_renderer_start(crate::renderer::mode(&settings::load_ui()).into());
    s.on_history_toggled(|on| save("history", on.into()));
    s.on_keep_chosen(|i| {
        let keep = history::KEEP_CHOICES.get(i as usize).copied().unwrap_or(0);
        save("history_keep", keep.into());
        history::trim(&history::file(), keep);
    });
    s.on_cleanup_toggled(|key, on| save(&key, on.into()));
    s.on_out_toggled(|key, on| save(&key, on.into()));
    s.on_out_host_edited(|host| {
        let host = host.trim();
        save("out_osc_host", if host.is_empty() { OSC_HOST } else { host }.into());
    });
    s.on_out_port_edited(|port| save("out_osc_port", port.into()));
    s.on_out_path_edited(|path| save("out_file_path", path.trim().into()));
    s.on_out_open_folder(|| {
        let file = output::file_path(&settings::load_ui());
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).ok();
            open(dir);
        }
    });
    s.on_out_test(on(&weak, out_test));
    s.on_daemon_chosen(on1(&weak, |w, i: i32| {
        daemon::save_layer("daemon", daemon::MODES.get(i as usize).copied().unwrap_or("all").into());
        push_daemon(w);
    }));
    s.on_game_toggled(on2(&weak, game_toggled));
    s.on_game_add(on1(&weak, |w, name: slint::SharedString| game_add(w, &name)));
    s.on_open_folder(|i| {
        if let Some((_, path)) = folders().get(i as usize) {
            open(path);
        }
    });
    s.on_sort_ask(on(&weak, sort_ask));
    s.on_sort_now(on(&weak, sort_now));
    s.on_sort_later(on(&weak, |w| state(w).set_sort_asking(false)));
    feedback::setup(window);
}

pub fn refresh(w: &AppWindow) {
    let cfg = settings::load_ui();
    let lang = lang(w);
    let s = state(w);
    s.set_version(crate::app::VERSION.into());
    s.set_history(cfg.b("history"));
    s.set_keep_index(history::keep_index(&cfg) as i32);
    s.set_cleanup_qr(cfg.b("cleanup_qr"));
    s.set_cleanup_text(cfg.b("cleanup_text"));
    s.set_renderer(crate::renderer::mode(&cfg).into());
    push_output(&s, &cfg);
    s.set_out_result("".into());
    let rows: Vec<GeneralFolder> = folders()
        .into_iter()
        .map(|(key, path)| GeneralFolder { label: t(key, &lang).into(), path: path.to_string_lossy().to_string().into() })
        .collect();
    s.set_folders(ModelRc::new(VecModel::from(rows)));
    s.set_sort_asking(false);
    s.set_sort_result("".into());
    push_daemon(w);
}

fn push_output(s: &OptionsGeneralState, cfg: &Cfg) {
    s.set_out_osc(cfg.b("out_osc"));
    let host = cfg.s("out_osc_host");
    s.set_out_osc_host(if host.is_empty() { OSC_HOST.into() } else { host.into() });
    s.set_out_osc_port(match cfg.f("out_osc_port", 0.0) as i32 {
        p if (1..=65535).contains(&p) => p,
        _ => OSC_PORT,
    });
    s.set_out_vrchat(cfg.b("out_vrchat"));
    s.set_out_file(cfg.b("out_file"));
    s.set_out_file_path(cfg.s("out_file_path").into());
    s.set_out_file_default(output::file_path(&cfg.with(&[("out_file_path", "")])).to_string_lossy().to_string().into());
    s.set_out_osc_address(output::OSC_ADDRESS.into());
}

fn push_daemon(w: &AppWindow) {
    let layer = settings::load_layer();
    let lang = lang(w);
    let s = state(w);
    let index = daemon::mode_index(&layer);
    s.set_daemon_index(index as i32);
    let games: Vec<GeneralGame> = daemon::games(&layer, &daemon::layer_log())
        .into_iter()
        .map(|(name, checked)| GeneralGame { name: name.into(), checked })
        .collect();
    s.set_games(ModelRc::new(VecModel::from(games)));
    let (prefix, key) = daemon::status_key(daemon::MODES[index]);
    s.set_daemon_status(format!("{prefix}{}", t(key, &lang)).into());
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let running = daemon::running();
        weak.upgrade_in_event_loop(move |w| state(&w).set_daemon_running(running)).ok();
    });
}

fn game_toggled(w: &AppWindow, index: i32, on: bool) {
    let layer = settings::load_layer();
    let games = daemon::games(&layer, &daemon::layer_log());
    if let Some((name, _)) = games.get(index as usize) {
        daemon::save_layer("daemon_apps", Value::from(daemon::toggled(daemon::selected(&layer), name, on)));
    }
    push_daemon(w);
}

fn game_add(w: &AppWindow, name: &str) {
    let name = name.trim();
    let chosen = daemon::selected(&settings::load_layer());
    if name.is_empty() || chosen.iter().any(|g| g == name) {
        return;
    }
    daemon::save_layer("daemon_apps", Value::from(daemon::toggled(chosen, name, true)));
    push_daemon(w);
}

fn send_osc(cfg: &Cfg, text: &str) -> Result<(), String> {
    let host = cfg.s("out_osc_host");
    let host = if host.trim().is_empty() { OSC_HOST.to_string() } else { host.trim().to_string() };
    let port = cfg.f("out_osc_port", f64::from(OSC_PORT)) as u16;
    let msg = output::osc_message(output::OSC_ADDRESS, &[text, "", "test"]);
    UdpSocket::bind(("0.0.0.0", 0)).and_then(|s| s.send_to(&msg, (host.as_str(), port))).map(|_| ()).map_err(|e| e.to_string())
}

fn write_test_file(cfg: &Cfg, text: &str) -> Result<(), String> {
    let path = output::file_path(cfg);
    // output::publish(&cfg.with(&[("out_osc", "")]), text, "", "test");
    output::publish(&cfg.with(&[("out_osc", ""), ("out_vrchat", "")]), text, "", "test");
    let written = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match written {
        Some(v) if v["translation"] == text => Ok(()),
        _ => Err(path.display().to_string()),
    }
}

pub fn test_output(cfg: &Cfg, text: &str) -> Result<(), String> {
    if cfg.b("out_osc") {
        send_osc(cfg, text)?;
    }
    if cfg.b("out_vrchat") {
        output::send_vrchat(text).map_err(|e| format!("VRChat: {e}"))?;
    }
    if cfg.b("out_file") {
        write_test_file(cfg, text)?;
    }
    Ok(())
}

fn out_test(w: &AppWindow) {
    let lang = lang(w);
    let cfg = settings::load_ui();
    let s = state(w);
    // if !(cfg.b("out_osc") || cfg.b("out_file")) {
    if !(cfg.b("out_osc") || cfg.b("out_vrchat") || cfg.b("out_file")) {
        s.set_out_result_kind(0);
        s.set_out_result(t("out_test_off", &lang).into());
        return;
    }
    match test_output(&cfg, &t("out_test_text", &lang)) {
        Ok(()) => {
            s.set_out_result_kind(1);
            s.set_out_result(format!("✔  {}", t("out_test_ok", &lang)).into());
        }
        Err(e) => {
            s.set_out_result_kind(2);
            s.set_out_result(format!("✘  {e}").into());
        }
    }
}

// fn loose_files(root: &Path) -> usize {
pub fn loose_files(root: &Path) -> usize {
    sort_folder::pending_in(root)
        .iter()
        .filter(|(src, _)| !src.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
        .count()
}

fn sort_ask(w: &AppWindow) {
    let lang = lang(w);
    let s = state(w);
    let n = loose_files(&paths::photo_dir());
    s.set_sort_result("".into());
    if n == 0 {
        s.set_sort_asking(false);
        s.set_sort_result(t("sort_nothing", &lang).into());
        return;
    }
    s.set_sort_question(t_args("sort_question", &lang, &[("n", &n.to_string())]).into());
    s.set_sort_asking(true);
}

pub fn sort_text(counts: &sort_folder::Counts, lang: &str) -> String {
    let mut text = t_args("sort_done", lang, &[("p", &counts.pictures.to_string()), ("g", &counts.gif_vid.to_string())]);
    if counts.skipped > 0 {
        text.push('\n');
        text.push_str(&t_args("sort_skipped", lang, &[("n", &counts.skipped.to_string())]));
    }
    text
}

fn sort_now(w: &AppWindow) {
    let lang = lang(w);
    state(w).set_sort_asking(false);
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let text = sort_text(&sort_folder::sort_now(), &lang);
        weak.upgrade_in_event_loop(move |w| state(&w).set_sort_result(text.into())).ok();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render, shot};
    use crate::ui::{Nav, OptionsState};
    use viewshot_core::settings::UI_DEFAULTS;

    #[test]
    fn output_test_writes_file_and_sends_osc() {
        let dir = std::env::temp_dir().join(format!("vs-out-{}", std::process::id()));
        let file = dir.join("t.json");
        let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = receiver.local_addr().unwrap().port().to_string();
        let cfg = Cfg::with_defaults(UI_DEFAULTS, None).with(&[
            ("out_osc", "1"),
            ("out_osc_port", &port),
            ("out_file", "1"),
            ("out_file_path", &file.to_string_lossy()),
        ]);
        assert_eq!(test_output(&cfg, "Hallo ✔"), Ok(()));
        let mut buf = [0u8; 256];
        receiver.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
        let n = receiver.recv(&mut buf).unwrap();
        assert!(buf[..n].starts_with(b"/viewshot/translation"));
        assert!(std::fs::read_to_string(&file).unwrap().contains("Hallo ✔"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn sort_counts_and_text() {
        let root = std::env::temp_dir().join(format!("vs-sort-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for name in ["a.png", "b.gif", ".c.mp4.png"] {
            std::fs::write(root.join(name), b"x").unwrap();
        }
        assert_eq!(loose_files(&root), 2);
        let counts = sort_folder::sort_in(&root);
        assert_eq!(sort_text(&counts, "en"), "✔ Sorted: 1 photos → picture/, 1 GIFs/videos → gif_vid/");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn general_tab_screenshots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            w.global::<OptionsState>().set_tab(0);
            shot(&w, 4, &format!("options_general_{lang}_{mode}"));
            let s = state(&w);
            s.set_daemon_index(2);
            s.set_games(ModelRc::new(VecModel::from(vec![
                GeneralGame { name: "VRChat".into(), checked: true },
                GeneralGame { name: "Beat Saber".into(), checked: false },
            ])));
            s.set_sort_asking(true);
            s.set_sort_question(t_args("sort_question", lang, &[("n", "7")]).into());
            w.global::<Nav>().set_page(4);
            if let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") {
                render(1200, 2600).save(Path::new(&dir).join(format!("options_general_full_{lang}_{mode}.png"))).ok();
            }
            w.hide().ok();
        }
    }
}
