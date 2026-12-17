use super::choices::Choice;
use super::install::{self, Setup};
use super::stream::StreamRun;
use super::work::{Job, Msg, Worker};
use super::{history, photos, service, with};
use crate::texts;
use crate::ui::{AppWindow, MainHistoryRow, MainState, MainThumb, Texts};
use serde_json::Value;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};
use viewshot_core::settings::{self, Cfg};
use viewshot_core::{app_update, layer_install, paths};

const NOT_READY_RETRIES: u32 = 40;
const NOT_READY_WAIT: Duration = Duration::from_millis(250);

#[derive(Clone, Debug, PartialEq)]
pub enum Busy {
    Photo { id: u64, path: PathBuf, key: String },
    Text { id: u64 },
}

#[derive(Default)]
pub struct Live {
    pub id: Option<u64>,
    pub mtime: Option<SystemTime>,
    pub interval_s: f64,
    pub shown: bool,
    pub busy: bool,
    pub text: String,
    pub result: Option<(String, String)>,
}

#[derive(Default)]
pub struct Combos {
    pub src: Choice,
    pub dst: Choice,
    pub methods: Choice,
    pub models: Choice,
    pub modes: Choice,
    pub limits: Vec<i64>,
}

pub struct Main {
    pub weak: Weak<AppWindow>,
    pub cfg: Cfg,
    pub lcfg: Cfg,
    pub setup: Setup,
    pub worker: Option<Worker>,
    pub next_id: u64,
    pub photos_sig: Option<(usize, Option<PathBuf>, Option<SystemTime>)>,
    pub last_photo: Option<PathBuf>,
    pub chosen: Option<PathBuf>,
    pub not_ready: u32,
    pub translating: Option<Busy>,
    pub tr_result: String,
    pub qr_codes: Vec<String>,
    pub history_entry: Option<Value>,
    pub history_entries: Vec<Value>,
    pub has_ocr_text: bool,
    pub ocr_dirty: bool,
    pub ocr_text: String,
    pub auto_task: String,
    pub awaiting: Option<PathBuf>,
    pub live: Live,
    pub installing: bool,
    pub build_percent: Option<u32>,
    pub log: String,
    pub combos: Combos,
    pub ui_mtime: Option<SystemTime>,
    pub layer_mtime: Option<SystemTime>,
    pub lang: String,
    pub picker: Vec<PathBuf>,
    pub picker_model: Rc<VecModel<MainThumb>>,
    pub stream: StreamRun,
}

pub fn deliver(msg: Msg) {
    let _ = slint::invoke_from_event_loop(move || {
        with(|m| m.on_msg(msg));
    });
}

impl Main {
    pub fn new(window: &AppWindow) -> Main {
        Main {
            weak: window.as_weak(),
            cfg: settings::load_ui(),
            lcfg: settings::load_layer(),
            setup: install::current(),
            worker: None,
            next_id: 0,
            photos_sig: None,
            last_photo: None,
            chosen: None,
            not_ready: 0,
            translating: None,
            tr_result: String::new(),
            qr_codes: Vec::new(),
            history_entry: None,
            history_entries: Vec::new(),
            has_ocr_text: false,
            ocr_dirty: false,
            ocr_text: String::new(),
            auto_task: String::new(),
            awaiting: None,
            live: Live::default(),
            installing: false,
            build_percent: None,
            log: String::new(),
            combos: Combos::default(),
            ui_mtime: photos::mtime(&settings::ui_file()),
            layer_mtime: photos::mtime(&settings::layer_file()),
            lang: window.global::<Texts>().get_lang().to_string(),
            picker: Vec::new(),
            picker_model: Rc::new(VecModel::default()),
            stream: StreamRun::default(),
        }
    }

    pub fn state<R>(&self, f: impl FnOnce(&MainState) -> R) -> Option<R> {
        self.weak.upgrade().map(|w| f(&w.global::<MainState>()))
    }

    pub fn t(&self, key: &str) -> String {
        texts::t(key, &self.lang)
    }

    pub fn t_args(&self, key: &str, args: &[(&str, &str)]) -> String {
        texts::t_args(key, &self.lang, args)
    }

    pub fn send(&mut self, job: Job) {
        self.worker.get_or_insert_with(|| Worker::start(Box::new(deliver))).send(job);
    }

    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn save_ui(&mut self, keys: &[&str]) {
        let changes: Vec<(&str, Value)> = keys.iter().map(|k| (*k, self.cfg.0.get(*k).cloned().unwrap_or(Value::Null))).collect();
        if let Err(e) = settings::update_file(&settings::ui_file(), &changes) {
            viewshot_core::log::line(&format!("ui.json: {e}"));
        }
        self.ui_mtime = photos::mtime(&settings::ui_file());
    }

    pub fn save_layer(&mut self, key: &str, value: Value) {
        if let Err(e) = settings::update_file(&settings::layer_file(), &[(key, value)]) {
            viewshot_core::log::line(&format!("layer.json: {e}"));
        }
        self.lcfg = settings::load_layer();
        self.layer_mtime = photos::mtime(&settings::layer_file());
    }

    pub fn sync_all(&mut self) {
        self.state(|s| s.set_app_version(app_update::VERSION.into()));
        self.sync_detect();
        self.sync_translation_widgets();
        self.sync_history();
    }

    pub fn refresh(&mut self) {
        self.sync_status();
        let list = photos::list_photos(&paths::photo_dir());
        self.photos_sig = Some(photo_signature(&list));
        let count = self.t_args("photo_count", &[("n", &list.len().to_string())]);
        if self.chosen.as_ref().is_some_and(|c| !c.is_file()) {
            self.chosen = None;
        }
        let shown = self.chosen.clone().or_else(|| list.first().cloned());
        let title = self.t(if self.chosen.is_some() { "chosen_photo" } else { "last_photo" });
        let chosen = self.chosen.is_some();
        let has_shown = shown.is_some();
        self.state(|s| {
            s.set_count_text(count.into());
            s.set_chosen(chosen);
            s.set_info_enabled(has_shown);
            if !s.get_photo_title().starts_with("🔁") {
                s.set_photo_title(title.into());
            }
        });
        if self.live.shown {
            return;
        }
        if shown.as_ref().is_some_and(|p| !photos::ready(p)) {
            self.not_ready += 1;
            if self.not_ready <= NOT_READY_RETRIES {
                slint::Timer::single_shot(NOT_READY_WAIT, || {
                    with(|m| m.refresh());
                });
            }
            return;
        }
        self.not_ready = 0;
        if shown != self.last_photo {
            self.show_picture(shown.as_deref());
            self.last_photo = shown;
            self.update_translation();
            self.scan_qr();
        }
    }

    pub fn show_picture(&self, path: Option<&Path>) {
        let title = self.t(if self.chosen.is_some() { "chosen_photo" } else { "last_photo" });
        self.state(|s| {
            s.set_photo_title(title.into());
            s.set_has_photo(path.is_some());
        });
        if let Some(path) = path {
            self.load_picture(path.to_path_buf());
        }
    }

    pub fn load_picture(&self, path: PathBuf) {
        let weak = self.weak.clone();
        std::thread::spawn(move || {
            let Some(buffer) = photos::load(&path, photos::PHOTO_MAX) else { return };
            let _ = weak.upgrade_in_event_loop(move |w| {
                let wanted = with(|m| m.displayed() == Some(path.clone())).unwrap_or(false);
                if wanted {
                    let s = w.global::<MainState>();
                    s.set_photo(slint::Image::from_rgba8(buffer));
                    s.set_has_photo(true);
                }
            });
        });
    }

    pub fn displayed(&self) -> Option<PathBuf> {
        if self.live.shown {
            Some(paths::live_file())
        } else {
            self.last_photo.clone()
        }
    }

    pub fn poll(&mut self) {
        let lang = self.weak.upgrade().map(|w| w.global::<Texts>().get_lang().to_string()).unwrap_or_default();
        if lang != self.lang {
            self.lang = lang;
            self.sync_all();
            self.sync_status();
            self.last_photo = None;
            self.refresh();
        }
        self.poll_settings();
        let list = photos::list_photos(&paths::photo_dir());
        if self.photos_sig.as_ref() != Some(&photo_signature(&list)) || self.chosen.as_ref().is_some_and(|c| !c.is_file()) {
            self.refresh();
        }
        self.check_awaited();
        self.check_live();
    }

    fn poll_settings(&mut self) {
        let layer_m = photos::mtime(&settings::layer_file());
        if layer_m != self.layer_mtime {
            self.layer_mtime = layer_m;
            self.lcfg = settings::load_layer();
            self.sync_detect();
            self.sync_layer_widgets();
        }
        let ui_m = photos::mtime(&settings::ui_file());
        if ui_m != self.ui_mtime {
            self.ui_mtime = ui_m;
            let before = translation_signature(&self.cfg);
            self.cfg = settings::load_ui();
            self.sync_history();
            if translation_signature(&self.cfg) != before {
                self.on_options_changed();
            }
        }
    }

    pub fn sync_status(&mut self) {
        let installed = layer_install::installed();
        let mut text = self.t(if installed { "layer_ok" } else { "layer_missing" });
        let mut ok = installed;
        if install::legacy_system_layer() {
            text = format!("{text}   {}", self.t("layer_legacy"));
            ok = false;
        }
        self.state(|s| {
            s.set_layer_text(text.into());
            s.set_layer_ok(ok);
        });
        if self.installing {
            return;
        }
        let label = if self.setup.copies_layer() {
            if !installed {
                format!("🔧  {}", self.t("install"))
            } else if self.setup.needs_update() {
                format!("⬆  {}", self.t("layer_update"))
            } else {
                format!("🔧  {}", self.t("layer_reinstall"))
            }
        } else {
            format!("🔧  {}", self.t(if installed { "reinstall" } else { "install" }))
        };
        let can = self.setup.can_install();
        let (hint, explain) = self.outdated_texts();
        self.state(|s| {
            s.set_install_text(label.into());
            s.set_install_visible(can);
            s.set_install_enabled(can);
            s.set_uninstall_visible(installed);
            s.set_layer_hint(hint.into());
            s.set_outdated_text(explain.into());
        });
    }

    fn outdated_texts(&self) -> (String, String) {
        if !layer_install::outdated() {
            return (String::new(), String::new());
        }
        let old = layer_install::installed_version();
        let old = if old.is_empty() { "?".to_string() } else { old };
        let button = self.t(if self.setup.copies_layer() { "layer_update" } else { "reinstall" });
        let args = [("old", old.as_str()), ("new", app_update::VERSION), ("button", button.as_str())];
        let hint = self.t_args("layer_outdated", &args);
        let explain = format!("{}\n\n{}", self.t_args("layer_old_short", &args), self.t_args("layer_old_steps", &args));
        (hint, explain)
    }

    pub fn show_result(&mut self, text: String, ok: bool, with_log: bool) {
        self.state(|s| {
            s.set_result_text(text.into());
            s.set_result_ok(ok);
            s.set_log_visible(with_log);
            s.set_panel_visible(true);
        });
    }

    pub fn run_install(&mut self) {
        if self.installing {
            return;
        }
        if self.setup.copies_layer() {
            self.install_bundled(false);
            return;
        }
        let (Some(script), Some(project)) = (self.setup.script(), self.setup.project.clone()) else { return };
        self.installing = true;
        self.build_percent = None;
        self.log.clear();
        let label = format!("⏳  {}", self.t("installing"));
        self.state(|s| {
            s.set_log_text(SharedString::new());
            s.set_result_text(SharedString::new());
            s.set_log_visible(true);
            s.set_panel_visible(true);
            s.set_install_enabled(false);
            s.set_install_text(label.into());
        });
        std::thread::spawn(move || {
            let ok = install::run_script(&script, &project, |chunk| {
                let chunk = chunk.to_string();
                let _ = slint::invoke_from_event_loop(move || {
                    with(|m| m.on_install_output(&chunk));
                });
            });
            let _ = slint::invoke_from_event_loop(move || {
                with(|m| m.on_install_finished(ok));
            });
        });
    }

    pub fn on_install_output(&mut self, chunk: &str) {
        let (percent, text) = install::build_progress(chunk);
        if percent.is_some() && percent != self.build_percent {
            self.build_percent = percent;
            let label = format!("⏳  {}  {} %", self.t("installing"), percent.unwrap_or(0));
            self.state(|s| s.set_install_text(label.into()));
        }
        if !text.is_empty() {
            self.log.push_str(&text);
            let log = self.log.clone();
            self.state(|s| s.set_log_text(log.into()));
        }
    }

    pub fn on_install_finished(&mut self, ok: bool) {
        self.installing = false;
        if ok {
            self.start_service_setup();
        }
        let text = self.t(if ok { "install_ok" } else { "install_failed" });
        self.show_result(text, ok, true);
        self.refresh();
    }

    pub fn install_bundled(&mut self, updated: bool) {
        let ok = match (&self.setup.bundled, &self.setup.template) {
            (Some(layer), Some(template)) => layer_install::install_bundled(layer, template).is_ok(),
            _ => false,
        };
        self.start_service_setup();
        let text = if !ok {
            self.t("install_failed_copy")
        } else if updated {
            self.t_args("layer_updated", &[("v", app_update::VERSION)])
        } else {
            self.t("install_ok")
        };
        self.show_result(text, ok, false);
        self.refresh();
    }

    pub fn start_service_setup(&self) {
        let setup = self.setup.clone();
        std::thread::spawn(move || service::setup(&setup));
    }

    pub fn uninstall(&mut self) {
        let ok = install::uninstall_user_layer(&paths::layer_manifest(), &paths::layer_lib(), &paths::layer_version_file()).is_ok();
        std::thread::spawn(service::uninstall);
        let text = self.t(if ok { "uninstall_ok" } else { "uninstall_failed" });
        self.show_result(text, ok, false);
        self.refresh();
    }

    pub fn open_folder(&self) {
        let folder = paths::photo_dir();
        std::fs::create_dir_all(&folder).ok();
        open(&folder.to_string_lossy());
    }

    pub fn sync_detect(&mut self) {
        let manual = self.lcfg.s("detect_mode") == "manual";
        let howto = self.t(if manual { "howto_4" } else { "howto_4_auto" });
        self.state(|s| {
            s.set_detect_index(i32::from(manual));
            s.set_howto_4(howto.into());
        });
    }

    pub fn detect_changed(&mut self, index: i32) {
        self.save_layer("detect_mode", Value::from(if index == 1 { "manual" } else { "auto" }));
        self.sync_detect();
    }

    pub fn set_chosen(&mut self, photo: Option<PathBuf>) {
        self.chosen = photo;
        if self.live.shown {
            self.live.shown = false;
        }
        self.last_photo = None;
        self.refresh();
    }

    pub fn pick_file(&self) {
        let start = self.last_photo.as_deref().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_else(paths::photo_dir);
        let (title, filter) = (self.t("pick_file"), self.t("image_files"));
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new().set_title(title).set_directory(start).add_filter(filter, &photos::IMAGE_EXTS).pick_file();
            if let Some(path) = picked {
                let _ = slint::invoke_from_event_loop(move || {
                    with(|m| m.set_chosen(Some(path)));
                });
            }
        });
    }

    pub fn open_picker(&mut self) {
        self.picker = photos::list_photos(&paths::photo_dir()).into_iter().take(photos::PICKER_MAX).collect();
        let rows: Vec<MainThumb> =
            self.picker.iter().map(|p| MainThumb { picture: slint::Image::default(), name: photos::short_name(p).into() }).collect();
        self.picker_model = Rc::new(VecModel::from(rows));
        let model = ModelRc::from(self.picker_model.clone());
        self.state(|s| {
            s.set_picker(model);
            s.set_picker_open(true);
        });
        let list = self.picker.clone();
        std::thread::spawn(move || {
            for (i, path) in list.into_iter().enumerate() {
                let Some(buffer) = photos::load(&path, photos::THUMB) else { continue };
                let open = slint::invoke_from_event_loop(move || {
                    with(|m| m.set_thumb(i, &path, buffer));
                });
                if open.is_err() {
                    return;
                }
            }
        });
    }

    fn set_thumb(&self, i: usize, path: &Path, buffer: slint::SharedPixelBuffer<slint::Rgba8Pixel>) {
        if self.picker.get(i).map(PathBuf::as_path) != Some(path) {
            return;
        }
        if let Some(mut row) = self.picker_model.row_data(i) {
            row.picture = slint::Image::from_rgba8(buffer);
            self.picker_model.set_row_data(i, row);
        }
    }

    pub fn picker_chosen(&mut self, index: i32) {
        let photo = usize::try_from(index).ok().and_then(|i| self.picker.get(i).cloned());
        self.state(|s| s.set_picker_open(false));
        if photo.is_some() {
            self.set_chosen(photo);
        }
    }

    pub fn show_info(&self) {
        let Some(photo) = self.last_photo.clone() else { return };
        let info = photos::info(&photo);
        let size = info.size.map(|(w, h)| format!("{w} × {h} px")).unwrap_or_else(|| "?".into());
        let text = format!(
            "{}: {}\n{}: {size}\n{}: {:.2} MB",
            self.t("info_taken"),
            info.taken,
            self.t("info_resolution"),
            self.t("info_size"),
            info.megabytes
        );
        self.state(|s| {
            s.set_info_text(text.into());
            s.set_info_path(photo.to_string_lossy().to_string().into());
            s.set_info_open(true);
        });
    }

    pub fn sync_history(&mut self) {
        let on = self.cfg.b("history");
        self.history_entries = if on { history::load(&history::file()) } else { Vec::new() };
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let rows: Vec<MainHistoryRow> = self
            .history_entries
            .iter()
            .map(|e| MainHistoryRow { line: history::row(e, &today).into(), tip: e["tr"].as_str().unwrap_or("").into() })
            .collect();
        self.state(|s| {
            s.set_history_on(on);
            s.set_history(ModelRc::new(VecModel::from(rows)));
        });
    }

    pub fn add_history(&mut self, photo: &str, ocr: &str, translated: &str, method: &str) {
        if !self.cfg.b("history") {
            return;
        }
        let name = Path::new(photo).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
        if history::add(&history::file(), &name, ocr, translated, method, self.cfg.f("history_keep", 0.0), &now) {
            self.sync_history();
        }
    }

    pub fn clear_history(&mut self) {
        history::clear(&history::file());
        self.sync_history();
    }

    pub fn check_update(&self) {
        let weak = self.weak.clone();
        std::thread::spawn(move || {
            if let Some(version) = app_update::newer_version() {
                let _ = weak.upgrade_in_event_loop(move |w| w.global::<MainState>().set_update_version(version.into()));
            }
        });
    }

    pub fn start(&mut self) {
        if self.setup.needs_update() {
            self.install_bundled(true);
        } else if layer_install::installed() {
            self.start_service_setup();
        }
        self.check_update();
    }
}

pub fn photo_signature(list: &[PathBuf]) -> (usize, Option<PathBuf>, Option<SystemTime>) {
    let first = list.first().cloned();
    let m = first.as_deref().and_then(photos::mtime);
    (list.len(), first, m)
}

fn translation_signature(cfg: &Cfg) -> String {
    let keys = ["tr_method", "tr_source", "tr_target", "tr_auto", "tr_favorites", "tr_route", "tr_llm_mode", "tr_classify"];
    let mut sig: Vec<String> = keys.iter().map(|k| cfg.s(k)).collect();
    sig.push(viewshot_core::tr::key(&viewshot_core::tr::task_cfg(cfg)));
    sig.push(super::choices::menu_methods(cfg).join(","));
    sig.join("|")
}

pub fn open(target: &str) {
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
}
