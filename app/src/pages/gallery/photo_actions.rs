use super::state::{background, display_name, Confirm, Gallery};
use super::uploads;
use crate::ui::GalleryShareTarget;
use slint::{ModelRc, VecModel};
use std::path::PathBuf;
use std::rc::Rc;
use viewshot_core::{actions, gifshrink, paths};

fn megabytes(photo: &std::path::Path) -> String {
    let size = std::fs::metadata(photo).map(|m| m.len()).unwrap_or(0);
    format!("{:.1}", size as f64 / 1e6)
}

impl Gallery {
    pub fn ask(&mut self, confirm: Confirm, title: &str, text: String) {
        let kind = match confirm {
            Confirm::Delete(_) => "delete",
            Confirm::DeleteMany(_) => "delete-many",
            Confirm::Compress(_) => "compress",
        };
        let title = self.tr(title);
        self.confirm = Some(confirm);
        self.ui(|s| {
            s.set_confirm_title(title.into());
            s.set_confirm_text(text.into());
            s.set_confirm_kind(kind.into());
        });
    }

    pub fn confirm_answer(&mut self, choice: i32) {
        self.ui(|s| s.set_confirm_kind("".into()));
        let Some(confirm) = self.confirm.take() else { return };
        if choice == 0 {
            return;
        }
        match confirm {
            Confirm::Delete(photo) => self.delete_confirmed(photo),
            Confirm::DeleteMany(photos) => self.delete_many_confirmed(photos),
            Confirm::Compress(photo) => self.compress_confirmed(photo, choice == 2),
        }
    }

    pub fn open_external(&self) {
        if let Some(photo) = self.photo() {
            std::process::Command::new("xdg-open").arg(photo).spawn().ok();
        }
    }

    pub fn copy_text(&mut self, text: String) {
        background(move || actions::copy_text(&text), |g, _| {
            let text = g.tr("copied_link");
            g.notify(text);
        });
    }

    pub fn copy_photo(&mut self) {
        let Some(photo) = self.photo() else { return };
        background(move || actions::copy_image(&photo), |g, _| {
            let text = g.tr("copied_image");
            g.notify(text);
        });
    }

    pub fn load_share_targets(&mut self) {
        self.ui(|s| {
            s.set_share_loading(true);
            s.set_share_targets(ModelRc::default());
        });
        background(actions::share_targets, |g, targets| {
            let list: Vec<GalleryShareTarget> =
                targets.into_iter().map(|(key, name)| GalleryShareTarget { key: key.into(), name: name.into() }).collect();
            g.ui(|s| {
                s.set_share_targets(ModelRc::from(Rc::new(VecModel::from(list))));
                s.set_share_loading(false);
            });
        });
    }

    pub fn share_to(&mut self, key: String) {
        let Some(photo) = self.photo() else { return };
        background(move || actions::share(&key, &photo), |g, result| {
            let text = match result {
                Ok("paste") => g.tr("share_paste"),
                Ok(_) => g.tr("share_opened"),
                Err(e) => format!("{}: {e}", g.tr("share_failed")),
            };
            g.notify(text);
        });
    }

    pub fn upload(&mut self) {
        let Some(photo) = self.photo() else { return };
        if let Some((view, _)) = actions::saved_links(&photo) {
            self.copy_text(view);
            return;
        }
        if !self.busy.uploading.insert(photo.clone()) {
            return;
        }
        self.sync_viewer();
        let target = photo.clone();
        background(move || actions::upload(&target), move |g, result| g.uploaded(photo, result));
    }

    fn uploaded(&mut self, photo: PathBuf, result: Result<(String, String), String>) {
        self.busy.uploading.remove(&photo);
        match result {
            Ok((view, _)) if self.photo().as_ref() == Some(&photo) => {
                std::thread::spawn(move || actions::copy_text(&view));
                let text = self.tr("upload_done");
                self.notify(text);
            }
            Ok(_) => {}
            Err(e) => {
                let text = format!("{}: {e}", self.tr("upload_failed"));
                self.notify(text);
            }
        }
        self.sync_viewer();
    }

    pub fn check_upload(&mut self) {
        let Some(photo) = self.photo() else { return };
        let Some((view, _)) = actions::saved_links(&photo) else { return };
        if !self.busy.checking.insert(photo.clone()) {
            return;
        }
        self.sync_viewer();
        background(move || uploads::is_online(&view), move |g, result| g.upload_checked(photo, result));
    }

    fn upload_checked(&mut self, photo: PathBuf, result: Result<bool, String>) {
        self.busy.checking.remove(&photo);
        let text = match result {
            Ok(true) => self.tr("still_online"),
            Ok(false) => {
                uploads::forget(&uploads::uploads_file(), &photo);
                self.tr("was_deleted")
            }
            Err(e) => format!("{}: {e}", self.tr("check_failed")),
        };
        self.notify(text);
        self.sync_viewer();
    }

    pub fn compress(&mut self) {
        let Some(photo) = self.photo() else { return };
        if self.busy.compressing.contains(&photo) || !photo.is_file() {
            return;
        }
        let mb = megabytes(&photo);
        if gifshrink::small_enough(&photo) {
            let text = self.tr_args("gif_small_enough", &[("mb", &mb)]);
            self.notify(text);
            return;
        }
        let name = photo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let text = self.tr_args("gif_compress_question", &[("name", &name), ("mb", &mb)]);
        self.ask(Confirm::Compress(photo), "gif_compress_title", text);
    }

    fn compress_confirmed(&mut self, photo: PathBuf, keep: bool) {
        self.busy.compressing.insert(photo.clone());
        self.sync_viewer();
        let target = photo.clone();
        background(
            move || gifshrink::compress(&target, keep, gifshrink::DEFAULT_MAX),
            move |g, result| g.compressed(photo, result),
        );
    }

    fn compressed(&mut self, photo: PathBuf, result: Result<gifshrink::Compressed, String>) {
        self.busy.compressing.remove(&photo);
        match result {
            Ok(res) => {
                let mut text = self.tr_args(
                    "gif_compressed",
                    &[
                        ("old", &format!("{:.1}", res.old as f64 / 1e6)),
                        ("new", &format!("{:.1}", res.new as f64 / 1e6)),
                        ("w", &res.w.to_string()),
                        ("h", &res.h.to_string()),
                        ("fps", &res.fps.to_string()),
                    ],
                );
                if res.backup.is_some() {
                    text = format!("{text}  ·  {}", self.tr("gif_backup_saved"));
                }
                self.notify(text);
                if self.photo().as_ref() == Some(&photo) && self.page() == 1 {
                    self.show_photo(self.current);
                }
            }
            Err(e) => {
                let text = format!("{}: {e}", self.tr("gif_compress_failed"));
                self.notify(text);
            }
        }
        self.sync_viewer();
    }

    pub fn delete_photo(&mut self) {
        let Some(photo) = self.photo() else { return };
        let name = photo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let text = self.tr_args("delete_question", &[("name", &name)]);
        self.ask(Confirm::Delete(photo), "delete_title", text);
    }

    fn delete_confirmed(&mut self, photo: PathBuf) {
        let Some(index) = self.photos.iter().position(|p| p.path == photo) else { return };
        self.photos.remove(index);
        self.rebuild();
        if self.photos.is_empty() {
            self.show_grid();
        } else {
            self.show_photo(index.min(self.photos.len() - 1));
        }
        let text = self.tr_args("deleted", &[("name", &display_name(&photo))]);
        self.notify(text);
        background(move || paths::trash(&photo), Gallery::on_trashed);
    }
}
