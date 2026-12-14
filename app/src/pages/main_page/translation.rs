use super::choices::{self, Choice, CUSTOM_MODEL};
use super::ctl::{Busy, Main};
use super::work::{Job, Msg};
use super::with;
use crate::ui::MainQr;
use serde_json::Value;
use slint::{ModelRc, SharedString, VecModel};
use std::path::{Path, PathBuf};
use viewshot_core::settings::Cfg;
use viewshot_core::tr::{self as trn, llm, PhotoResult};
use viewshot_core::{actions, ocr, output, paths, qr};

const OCR_INSTALL_HINT: &str = "pip install rapidocr onnxruntime";

fn strings(list: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(list.iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

pub fn ocr_available() -> bool {
    ocr::find_onnxruntime().is_some() && ocr::find_models().is_some()
}

pub fn request_panel_open() {
    std::fs::write(paths::config_dir().join("panel_open_request"), "1\n").ok();
}

impl Main {
    pub fn photo_only(&self) -> bool {
        self.lcfg.b("photo_only")
    }

    pub fn photo_cfg(&mut self, photo: Option<&Path>) -> Cfg {
        let name = photo.map(name_of).unwrap_or_default();
        let (cfg, changed) = trn::photo_task_cfg(&mut self.cfg, &name);
        if changed {
            self.save_ui(&["tr_auto_once", "tr_auto_once_photo", "tr_auto_once_next"]);
            self.sync_modes();
        }
        cfg
    }

    pub fn sync_translation_widgets(&mut self) {
        self.sync_combos();
        self.sync_layer_widgets();
        self.sync_ocr();
        self.render_translation();
    }

    pub fn sync_layer_widgets(&mut self) {
        let rec = if self.lcfg.b("rec_video") { "🎬 VID" } else { "🎞 GIF" };
        let endless = self.lcfg.b("gif_endless");
        self.combos.limits = choices::limits(endless);
        let labels: Vec<String> = self.combos.limits.iter().map(|v| choices::limit_label(*v)).collect();
        let current = choices::limit_of(&self.cfg, endless);
        let index = self.combos.limits.iter().position(|v| *v == current).unwrap_or(0) as i32;
        // let stream = format!("🎥  {}", self.t("stream_start"));
        // let msg = self.t("main_stream_missing");
        self.state(|s| {
            s.set_rec_label(rec.into());
            // s.set_stream_label(stream.into());
            s.set_stream_limits(strings(&labels));
            s.set_stream_limit_index(index);
            // s.set_stream_msg(msg.into());
        });
        self.sync_stream();
        self.sync_modes();
        if self.photo_only() {
            let status = self.t("tr_photo_only_status");
            self.state(|s| {
                s.set_translate_enabled(false);
                s.set_refresh_enabled(false);
                s.set_status(status.into());
            });
        }
    }

    pub fn sync_combos(&mut self) {
        self.combos.src = choices::languages(&self.lang, true, &self.cfg.s("tr_source"));
        self.combos.dst = choices::languages(&self.lang, false, &self.cfg.s("tr_target"));
        self.combos.methods = choices::methods(&self.cfg, &self.lang);
        let (src, dst, methods) = (self.combos.src.clone(), self.combos.dst.clone(), self.combos.methods.clone());
        self.state(|s| {
            s.set_src_langs(strings(&src.labels));
            s.set_src_index(src.index as i32);
            s.set_dst_langs(strings(&dst.labels));
            s.set_dst_index(dst.index as i32);
            s.set_methods(strings(&methods.labels));
            s.set_method_index(methods.index as i32);
        });
        self.sync_modes();
        self.sync_models(Vec::new());
    }

    pub fn sync_modes(&mut self) {
        self.combos.modes = choices::modes(&self.cfg, self.photo_only(), &self.lang);
        let modes = self.combos.modes.clone();
        self.state(|s| {
            s.set_modes(strings(&modes.labels));
            s.set_mode_index(modes.index as i32);
        });
    }

    pub fn sync_models(&mut self, found: Vec<String>) {
        let visible = choices::has_model(&self.cfg);
        let method = self.cfg.s("tr_method");
        let listed = if found.is_empty() { viewshot_core::i18n::models(&method) } else { found.clone() };
        self.combos.models = if visible { choices::models(&self.cfg, &self.lang, listed) } else { Choice::default() };
        let models = self.combos.models.clone();
        self.state(|s| {
            s.set_model_visible(visible);
            s.set_model_editing(false);
            s.set_models(strings(&models.labels));
            s.set_model_index(models.index as i32);
        });
        if visible && found.is_empty() && !cfg!(test) && [llm::VISION, llm::LLM_CUSTOM].contains(&method.as_str()) {
            let cfg = self.cfg.clone();
            std::thread::spawn(move || {
                let list = viewshot_core::tr::vision::models_for(&method, &cfg);
                if list.is_empty() {
                    return;
                }
                let _ = slint::invoke_from_event_loop(move || {
                    with(|m| {
                        if m.cfg.s("tr_method") == method {
                            m.sync_models(list);
                        }
                    });
                });
            });
        }
    }

    pub fn on_options_changed(&mut self) {
        self.sync_combos();
        self.sync_history();
        self.update_translation();
    }

    pub fn combo_changed(&mut self, key: &str, value: Option<String>) {
        let Some(value) = value else {
            self.sync_combos();
            return;
        };
        if key == "tr_method" {
            choices::set_main(&mut self.cfg, &value);
            self.save_ui(&["tr_method", "tr_llm_mode"]);
            self.sync_combos();
        } else {
            self.cfg.set(key, value);
            self.save_ui(&[key]);
        }
        self.clear_translation();
        self.start_translation(false);
    }

    pub fn model_changed(&mut self, index: i32) {
        match self.combos.models.value(index) {
            Some(m) if m == CUSTOM_MODEL => {
                self.state(|s| s.set_model_editing(true));
            }
            Some(m) => self.apply_model(&m),
            None => {}
        }
    }

    pub fn model_typed(&mut self, text: &str) {
        let model = text.trim().to_string();
        if model.is_empty() {
            self.sync_models(Vec::new());
        } else {
            self.apply_model(&model);
        }
    }

    fn apply_model(&mut self, model: &str) {
        let method = self.cfg.s("tr_method");
        let Some(key) = llm::model_key(&method) else { return };
        if model.is_empty() || model == llm::model_of(&method, &self.cfg) {
            self.sync_models(Vec::new());
            return;
        }
        self.cfg.set(key, model);
        self.save_ui(&[key]);
        self.sync_models(Vec::new());
        self.clear_translation();
        self.start_translation(false);
    }

    pub fn mode_changed(&mut self, index: i32) {
        let Some(mode) = self.combos.modes.value(index) else { return };
        if mode == llm::MODE_PHOTO {
            self.save_layer("photo_only", Value::Bool(true));
            self.update_translation();
            return;
        }
        if self.photo_only() {
            self.save_layer("photo_only", Value::Bool(false));
            self.state(|s| {
                s.set_translate_enabled(true);
                s.set_refresh_enabled(true);
            });
        }
        if trn::route_mode(&self.cfg) == trn::ROUTE_AUTO {
            let photo = match (&self.last_photo, mode.is_empty()) {
                (Some(p), false) => name_of(p),
                _ => String::new(),
            };
            self.cfg.set("tr_auto_once", mode);
            self.cfg.set("tr_auto_once_photo", photo);
            self.cfg.set("tr_auto_once_next", "");
            self.save_ui(&["tr_auto_once", "tr_auto_once_photo", "tr_auto_once_next"]);
        } else {
            self.cfg.set("tr_llm_mode", mode);
            self.save_ui(&["tr_llm_mode"]);
        }
        self.sync_modes();
        self.clear_translation();
        self.start_translation(false);
    }

    pub fn toggle_rec(&mut self) {
        let on = !self.lcfg.b("rec_video");
        self.save_layer("rec_video", Value::Bool(on));
        self.sync_layer_widgets();
    }

    pub fn stream_limit_changed(&mut self, index: i32) {
        let Some(value) = usize::try_from(index).ok().and_then(|i| self.combos.limits.get(i).copied()) else { return };
        self.cfg.set("stream_limit", value);
        self.save_ui(&["stream_limit"]);
    }

    pub fn set_status(&self, text: impl Into<SharedString>) {
        let text = text.into();
        self.state(|s| s.set_status(text));
    }

    fn set_busy_buttons(&self, busy: bool) {
        self.state(|s| {
            s.set_translate_enabled(!busy);
            s.set_refresh_enabled(!busy);
        });
    }

    pub fn clear_translation(&mut self) {
        self.tr_result.clear();
        self.history_entry = None;
        self.render_translation();
        self.set_ocr_text("");
        self.has_ocr_text = false;
        self.sync_ocr();
        let status = if self.translating.is_some() { format!("⏳  {}", self.t("translating")) } else { String::new() };
        self.set_status(status);
    }

    pub fn show_translation(&mut self, original: &str, translated: &str) {
        self.tr_result = translated.to_string();
        self.render_translation();
        self.set_ocr_text(original);
        self.has_ocr_text = true;
        self.sync_ocr();
        let status = if original.is_empty() && translated.is_empty() { self.t("no_text") } else { String::new() };
        self.set_status(status);
    }

    pub fn set_ocr_text(&mut self, text: &str) {
        self.ocr_text = text.to_string();
        self.ocr_dirty = false;
        let text = SharedString::from(text);
        self.state(|s| s.set_ocr_text(text));
        self.sync_ocr();
    }

    pub fn ocr_edited(&mut self, text: &str) {
        self.ocr_text = text.to_string();
        self.ocr_dirty = true;
        self.sync_ocr();
    }

    pub fn toggle_ocr(&mut self) {
        let expanded = !self.cfg.b("ocr_expanded");
        self.cfg.set("ocr_expanded", expanded);
        self.save_ui(&["ocr_expanded"]);
        self.sync_ocr();
    }

    pub fn sync_ocr(&self) {
        let (visible, expanded, dirty) = (self.has_ocr_text, self.cfg.b("ocr_expanded"), self.ocr_dirty);
        self.state(|s| {
            s.set_ocr_visible(visible);
            s.set_ocr_expanded(expanded);
            s.set_ocr_dirty(dirty);
        });
    }

    pub fn render_translation(&self) {
        let codes: Vec<MainQr> = if self.history_entry.is_some() {
            Vec::new()
        } else {
            self.qr_codes.iter().map(|c| MainQr { text: c.into(), link: qr::is_link(c) }).collect()
        };
        let (text, copy) = (SharedString::from(self.tr_result.as_str()), !self.tr_result.is_empty());
        self.state(|s| {
            s.set_text(text);
            s.set_copy_enabled(copy);
            s.set_qr(ModelRc::new(VecModel::from(codes)));
        });
    }

    pub fn copy_translation(&self) {
        if !self.tr_result.is_empty() && actions::copy_text(&self.tr_result) {
            self.set_status(self.t("tr_copied"));
        }
    }

    pub fn open_qr(&self, index: i32) {
        let Some(code) = usize::try_from(index).ok().and_then(|i| self.qr_codes.get(i)) else { return };
        let url = if code.contains("://") { code.clone() } else { format!("https://{code}") };
        super::ctl::open(&url);
    }

    pub fn copy_qr(&self, index: i32) {
        let Some(code) = usize::try_from(index).ok().and_then(|i| self.qr_codes.get(i)) else { return };
        if actions::copy_text(code) {
            self.set_status(self.t("qr_copied"));
        }
    }

    pub fn scan_qr(&mut self) {
        self.qr_codes.clear();
        self.render_translation();
        let Some(photo) = self.last_photo.clone() else { return };
        std::thread::spawn(move || {
            let codes = qr::find_codes(&photo);
            let _ = slint::invoke_from_event_loop(move || {
                with(|m| {
                    if m.last_photo.as_ref() == Some(&photo) && !m.live.shown {
                        m.qr_codes = codes;
                        m.render_translation();
                    }
                });
            });
        });
    }

    pub fn set_last_ai(&self, method: &str, task: &str) {
        let text = choices::last_ai(&self.cfg, method, task, &self.lang);
        self.state(|s| s.set_last_ai(text.into()));
    }

    pub fn last_task(&self, used: &str) -> String {
        if !trn::planned(&self.cfg).iter().any(|m| m == used) {
            return llm::MODE_TRANSLATE.into();
        }
        let task = if self.auto_task.is_empty() { trn::task_cfg(&self.cfg).s("tr_llm_mode") } else { self.auto_task.clone() };
        if task == llm::MODE_AUTO { llm::MODE_TRANSLATE.into() } else { task }
    }

    fn show_cached(&mut self, photo: &Path, hit: (String, String)) {
        self.show_translation(&hit.0, &hit.1);
        let cfg = self.photo_cfg(Some(photo));
        let (method, task) = trn::last_ai(&name_of(photo), &cfg).unwrap_or_default();
        self.set_last_ai(&method, &task);
        let main = self.cfg.s("tr_method");
        self.add_history(&photo.to_string_lossy(), &hit.0, &hit.1, &main);
    }

    pub fn update_translation(&mut self) {
        self.clear_translation();
        let photo = self.last_photo.clone();
        let has = photo.is_some();
        self.state(|s| {
            s.set_translate_enabled(has);
            s.set_refresh_enabled(true);
        });
        if self.photo_only() {
            self.set_busy_buttons(true);
            self.set_status(self.t("tr_photo_only_status"));
            return;
        }
        let Some(photo) = photo else { return };
        if !ocr_available() {
            self.set_status(self.t_args("ocr_missing", &[("cmd", OCR_INSTALL_HINT)]));
            self.state(|s| s.set_translate_enabled(false));
            return;
        }
        let cfg = self.photo_cfg(Some(&photo));
        if let Some(hit) = choices::cached(&name_of(&photo), &cfg) {
            self.show_cached(&photo, hit);
        } else if self.cfg.b("tr_auto") && super::service::handles_photos() {
            self.awaiting = Some(photo.clone());
            self.set_status(self.t("main_waiting_service"));
        } else if self.cfg.b("tr_auto") {
            self.start_translation(false);
        }
    }

    pub fn check_awaited(&mut self) {
        let Some(photo) = self.awaiting.clone() else { return };
        if self.last_photo.as_ref() != Some(&photo) || self.translating.is_some() {
            self.awaiting = None;
            return;
        }
        let cfg = self.photo_cfg(Some(&photo));
        if let Some(hit) = choices::cached(&name_of(&photo), &cfg) {
            self.awaiting = None;
            self.show_cached(&photo, hit);
        }
    }

    pub fn start_translation(&mut self, force: bool) {
        let Some(photo) = self.last_photo.clone() else { return };
        if self.photo_only() || self.live.shown {
            return;
        }
        self.history_entry = None;
        if self.translating.is_some() {
            self.set_status(format!("⏳  {}", self.t("translating")));
            return;
        }
        let cfg = self.photo_cfg(Some(&photo));
        if !force {
            if let Some(hit) = choices::cached(&name_of(&photo), &cfg) {
                self.show_cached(&photo, hit);
                return;
            }
        }
        let id = self.new_id();
        self.translating = Some(Busy::Photo { id, path: photo.clone(), key: trn::key(&cfg) });
        self.set_busy_buttons(true);
        self.set_status(format!("⏳  {}", self.t("translating")));
        self.send(Job::Photo { id, path: photo, cfg, force });
    }

    pub fn translate_corrected(&mut self) {
        let text = self.ocr_text.trim().to_string();
        if text.is_empty() || self.translating.is_some() {
            return;
        }
        if let (None, Some(photo)) = (&self.history_entry, self.last_photo.clone()) {
            let name = name_of(&photo);
            trn::update_entry(&name, |e| {
                e.clear();
                e.insert("ocr".into(), Value::from(text.clone()));
                e.insert("tr".into(), serde_json::json!({}));
                e.insert("lines".into(), serde_json::json!([]));
            });
            self.start_translation(true);
            return;
        }
        let id = self.new_id();
        self.translating = Some(Busy::Text { id });
        self.set_busy_buttons(true);
        self.set_status(format!("⏳  {}", self.t("translating")));
        let cfg = trn::task_cfg(&self.cfg);
        self.send(Job::Text { id, text, cfg });
    }

    pub fn show_history(&mut self, index: i32) {
        let Some(entry) = usize::try_from(index).ok().and_then(|i| self.history_entries.get(i).cloned()) else { return };
        if self.translating.is_some() {
            return;
        }
        let s = |k: &str| entry[k].as_str().unwrap_or("").to_string();
        self.show_translation(&s("ocr"), &s("tr"));
        self.history_entry = Some(entry.clone());
        self.render_translation();
        let method = s("method");
        let service = if method.is_empty() { String::new() } else { self.t(&format!("tr_m_{method}")) };
        self.set_status(self.t_args("history_showing", &[("time", &s("time")), ("service", &service)]));
    }

    pub fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Progress { id, step, arg } => self.on_progress(id, &step, &arg),
            Msg::Photo { id, path, res } => self.on_translated(id, path, res),
            Msg::Text { id, text, res } => self.on_text_translated(id, &text, res),
            Msg::Live { id, text, res } => self.on_live_done(id, &text, res),
        }
    }

    fn busy_id(&self) -> Option<u64> {
        match &self.translating {
            Some(Busy::Photo { id, .. }) | Some(Busy::Text { id }) => Some(*id),
            None => None,
        }
    }

    pub fn step_text(&mut self, step: &str, arg: &str) -> String {
        let method_name = |m: &Main, a: &str| m.t(&format!("tr_m_{a}"));
        match step {
            "service" => self.t_args("tr_step_service", &[("name", &method_name(self, arg))]),
            "classify" => self.t_args("tr_step_classify", &[("name", &method_name(self, arg))]),
            "auto" => {
                self.auto_task = arg.to_string();
                format!("🤖 → {}", self.t(&format!("tr_mode_{arg}")))
            }
            "retry" => {
                let (method, attempt) = arg.rsplit_once(':').unwrap_or((arg, ""));
                self.t_args("tr_step_retry", &[("name", &method_name(self, method)), ("n", attempt)])
            }
            other => self.t(&format!("tr_step_{other}")),
        }
    }

    fn on_progress(&mut self, id: u64, step: &str, arg: &str) {
        if self.live.busy && self.live.id == Some(id) {
            if step == "auto" {
                self.auto_task = arg.to_string();
            }
            return;
        }
        if self.busy_id() != Some(id) {
            return;
        }
        if step == "partial" {
            self.state(|s| s.set_text(arg.into()));
            self.set_status(format!("⏳  {}", self.t("tr_step_partial")));
            return;
        }
        let text = self.step_text(step, arg);
        self.set_status(format!("⏳  {text}"));
    }

    fn on_translated(&mut self, id: u64, path: PathBuf, res: Result<PhotoResult, String>) {
        let Some(Busy::Photo { id: busy, key, .. }) = self.translating.clone() else { return };
        if busy != id {
            return;
        }
        self.translating = None;
        self.set_busy_buttons(false);
        if self.photo_only() || self.live.shown {
            self.update_translation();
            return;
        }
        if Some(&path) != self.last_photo.as_ref() {
            self.update_translation();
            return;
        }
        if key != trn::key(&self.photo_cfg(Some(&path))) {
            self.start_translation(false);
            return;
        }
        let r = match res {
            Ok(r) => r,
            Err(e) => {
                self.set_status(format!("{}: {e}", self.t("tr_failed")));
                return;
            }
        };
        self.show_translation(&r.ocr, &r.translated);
        self.add_history(&path.to_string_lossy(), &r.ocr, &r.translated, &r.method);
        let main = self.cfg.s("tr_method");
        if !r.translated.is_empty() {
            self.set_last_ai(&r.method, &self.last_task(&r.method));
            output::publish(&self.cfg, &r.translated, &r.ocr, "photo");
            if !r.cached {
                request_panel_open();
            }
            if trn::route_mode(&self.cfg) == trn::ROUTE_AUTO && !self.auto_task.is_empty() {
                let text = format!("🤖 → {} · {}", self.t(&format!("tr_mode_{}", self.auto_task)), self.t(&format!("tr_m_{}", r.method)));
                self.set_status(text);
            } else if r.method != main {
                let task = trn::task_cfg(&self.cfg).s("tr_llm_mode");
                let text = format!("{} · {}", self.t(&format!("tr_mode_{task}")), self.t(&format!("tr_m_{}", r.method)));
                self.set_status(text);
            }
        }
        self.auto_task.clear();
        if !r.translated.is_empty() && !trn::planned(&self.cfg).contains(&r.method) {
            let text = self.t_args(
                "tr_fallback_once",
                &[
                    ("failed", &self.t(&format!("tr_m_{main}"))),
                    ("used", &self.t(&format!("tr_m_{}", r.method))),
                    ("error", &r.errors.join("; ")),
                ],
            );
            self.set_status(text);
        }
    }

    fn on_text_translated(&mut self, id: u64, text: &str, res: Result<(String, String), String>) {
        if self.busy_id() != Some(id) {
            return;
        }
        self.translating = None;
        self.set_busy_buttons(false);
        let (translated, used) = match res {
            Ok(r) => r,
            Err(e) => {
                self.set_status(format!("{}: {e}", self.t("tr_failed")));
                return;
            }
        };
        let entry = self.history_entry.clone();
        let photo = entry.as_ref().and_then(|e| e["photo"].as_str()).unwrap_or("").to_string();
        self.show_translation(text, &translated);
        self.set_last_ai(&used, &self.last_task(&used));
        self.history_entry = entry;
        self.add_history(&photo, text, &translated, &used);
    }
}
