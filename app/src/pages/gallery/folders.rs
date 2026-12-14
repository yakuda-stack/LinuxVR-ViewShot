use super::state::{background, Gallery, Source};
use crate::ui::GalleryFolder;
use serde_json::{json, Value};
use slint::{ModelRc, VecModel};
use std::path::PathBuf;
use std::rc::Rc;
use viewshot_core::{paths, settings};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FolderList {
    pub main: PathBuf,
    pub main_sub: bool,
    pub extra: Vec<(PathBuf, bool)>,
}

impl FolderList {
    pub fn from_cfg(main: PathBuf, cfg: &settings::Cfg) -> FolderList {
        let extra = cfg
            .0
            .get("gallery_folders")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|f| Some((PathBuf::from(f["path"].as_str()?), f["subfolders"].as_bool().unwrap_or(false))))
                    .collect()
            })
            .unwrap_or_default();
        FolderList { main, main_sub: cfg.b("gallery_main_subfolders"), extra }
    }

    pub fn load(source: &Source) -> FolderList {
        match source {
            Source::Config => FolderList::from_cfg(paths::photo_dir(), &settings::load_ui()),
            Source::Folder(folder) => FolderList { main: folder.clone(), ..FolderList::default() },
        }
    }

    pub fn changes(&self) -> Vec<(&'static str, Value)> {
        let list: Vec<Value> =
            self.extra.iter().map(|(p, sub)| json!({"path": p.to_string_lossy(), "subfolders": sub})).collect();
        vec![("gallery_folders", Value::Array(list)), ("gallery_main_subfolders", Value::Bool(self.main_sub))]
    }

    pub fn set_sub(&mut self, index: i32, on: bool) {
        match usize::try_from(index).ok().and_then(|i| self.extra.get_mut(i)) {
            Some(entry) => entry.1 = on,
            None => self.main_sub = on,
        }
    }

    pub fn add(&mut self, folder: PathBuf) -> bool {
        if folder == self.main || self.extra.iter().any(|(p, _)| *p == folder) {
            return false;
        }
        self.extra.push((folder, true));
        true
    }

    pub fn change(&mut self, index: usize, folder: PathBuf) {
        if let Some(entry) = self.extra.get_mut(index) {
            entry.0 = folder;
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.extra.len() {
            self.extra.remove(index);
        }
    }

    pub fn rows(&self) -> Vec<GalleryFolder> {
        let main = GalleryFolder { path: self.main.to_string_lossy().to_string().into(), subfolders: self.main_sub, main: true };
        let extra = self.extra.iter().map(|(p, sub)| GalleryFolder {
            path: p.to_string_lossy().to_string().into(),
            subfolders: *sub,
            main: false,
        });
        std::iter::once(main).chain(extra).collect()
    }
}

fn pick(title: String, start: PathBuf) -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(title).set_directory(start).pick_folder()
}

fn add_start() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let pictures = home.join("Bilder");
    if pictures.is_dir() {
        pictures
    } else {
        home
    }
}

impl Gallery {
    pub fn open_folders(&mut self) {
        self.folders = FolderList::load(&self.source);
        self.show_folders();
        self.ui(|s| s.set_folders_open(true));
    }

    fn show_folders(&self) {
        let rows = self.folders.rows();
        self.ui(|s| s.set_folders(ModelRc::from(Rc::new(VecModel::from(rows)))));
    }

    fn save_folders(&self) {
        self.save_ui(&self.folders.changes());
        self.show_folders();
    }

    pub fn folder_sub(&mut self, index: i32, on: bool) {
        self.folders.set_sub(index, on);
        self.save_folders();
    }

    pub fn folder_add(&mut self) {
        let title = self.tr("gallery_add_folder");
        background(move || pick(title, add_start()), |g, folder| {
            if folder.is_some_and(|f| g.folders.add(f)) {
                g.save_folders();
            }
        });
    }

    pub fn folder_change(&mut self, index: i32) {
        let Ok(index) = usize::try_from(index) else { return };
        let Some((start, _)) = self.folders.extra.get(index).cloned() else { return };
        let title = self.tr("gallery_add_folder");
        background(move || pick(title, start), move |g, folder| {
            if let Some(folder) = folder {
                g.folders.change(index, folder);
                g.save_folders();
            }
        });
    }

    pub fn folder_remove(&mut self, index: i32) {
        if let Ok(index) = usize::try_from(index) {
            self.folders.remove(index);
            self.save_folders();
        }
    }

    pub fn folders_close(&mut self) {
        self.ui(|s| s.set_folders_open(false));
        self.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_list_edits_and_saves_like_python() {
        let mut cfg = settings::Cfg::default();
        cfg.set("gallery_main_subfolders", true);
        cfg.set("gallery_folders", json!([{"path": "/home/u/Bilder/VRChat", "subfolders": false}, {"bad": 1}]));
        let mut list = FolderList::from_cfg(PathBuf::from("/p"), &cfg);
        assert_eq!(list.extra, vec![(PathBuf::from("/home/u/Bilder/VRChat"), false)]);
        assert!(!list.add(PathBuf::from("/p")) && !list.add(PathBuf::from("/home/u/Bilder/VRChat")));
        assert!(list.add(PathBuf::from("/x")));
        list.set_sub(0, true);
        list.set_sub(-1, false);
        list.change(1, PathBuf::from("/y"));
        assert_eq!(list.rows().len(), 3);
        let changes = list.changes();
        assert_eq!(changes[0].1, json!([{"path": "/home/u/Bilder/VRChat", "subfolders": true}, {"path": "/y", "subfolders": true}]));
        assert_eq!(changes[1].1, json!(false));
        list.remove(0);
        list.remove(9);
        assert_eq!(list.extra, vec![(PathBuf::from("/y"), true)]);
    }
}
