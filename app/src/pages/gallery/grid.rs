use super::state::{background, display_name, Confirm, Gallery, Source, THUMB_MAX, THUMB_MIN};
use crate::ui::{GalleryRow, GalleryTile};
use serde_json::{Map, Value};
use slint::{Model, ModelRc, TimerMode, VecModel};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;
use viewshot_core::paths::{self, GalleryPhoto};
use viewshot_core::{settings, tags};

#[derive(Debug, PartialEq)]
pub enum Plan {
    Header(i32, u32),
    Tiles(Vec<usize>),
}

const PHOTO_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "mp4"];

pub fn scan_folder(folder: &Path) -> Vec<GalleryPhoto> {
    use chrono::Datelike;
    let mut found: Vec<GalleryPhoto> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .filter(|e| {
            let ext = e.path().extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            PHOTO_EXTS.contains(&ext.as_str())
        })
        .filter_map(|e| {
            let mtime = e.metadata().ok()?.modified().ok()?;
            let local: chrono::DateTime<chrono::Local> = mtime.into();
            Some(GalleryPhoto { path: e.path(), mtime, month: (local.year(), local.month()) })
        })
        .collect();
    found.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.path.cmp(&b.path)));
    found
}

pub fn scan(source: &Source) -> Vec<GalleryPhoto> {
    match source {
        Source::Config => paths::gallery_photos(&settings::load_ui()),
        Source::Folder(folder) => scan_folder(folder),
    }
}

pub fn filtered(photos: Vec<GalleryPhoto>, tags_file: &Path, filter: &str) -> Vec<GalleryPhoto> {
    if filter.is_empty() {
        return photos;
    }
    let list: Vec<PathBuf> = photos.iter().map(|p| p.path.clone()).collect();
    let keep: std::collections::HashSet<PathBuf> = tags::filter_in(tags_file, &list, Some(filter)).into_iter().collect();
    photos.into_iter().filter(|p| keep.contains(&p.path)).collect()
}

pub fn layout(photos: &[GalleryPhoto], columns: usize) -> Vec<Plan> {
    let columns = columns.max(1);
    let mut plan = Vec::new();
    let mut month = None;
    for (i, photo) in photos.iter().enumerate() {
        if month != Some(photo.month) {
            month = Some(photo.month);
            plan.push(Plan::Header(photo.month.0, photo.month.1));
            plan.push(Plan::Tiles(Vec::new()));
        }
        match plan.last_mut() {
            Some(Plan::Tiles(row)) if row.len() < columns => row.push(i),
            _ => plan.push(Plan::Tiles(vec![i])),
        }
    }
    plan
}

pub fn load_tags(file: &Path) -> Map<String, Value> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

pub fn entry_in(map: &Map<String, Value>, photo: &Path) -> Option<tags::Entry> {
    let name = photo.file_name()?.to_string_lossy().into_owned();
    let value = map.get(&name)?;
    let found = value["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect());
    Some(tags::Entry { tags: found.unwrap_or_default(), manual: value["manual"].as_bool().unwrap_or(false) })
}

pub fn tile_label(photo: &Path, entry: Option<&tags::Entry>) -> String {
    let name = display_name(photo);
    let found = tags::tags_of(photo, entry);
    if found.is_empty() {
        return name;
    }
    let icons: Vec<&str> = found.iter().map(|t| tags::icon(t)).collect();
    format!("{}  {name}", icons.join(" "))
}

impl Gallery {
    pub fn refresh(&mut self) {
        if !self.selecting {
            self.checked.clear();
        }
        self.photos = filtered(scan(&self.source), &self.tags_file, &self.filter);
        self.rebuild();
        self.tagger.scan(&self.vr_photos());
        if self.page() == 1 {
            if self.photos.is_empty() {
                self.show_grid();
            } else {
                self.show_photo(self.current.min(self.photos.len() - 1));
            }
        }
    }

    fn vr_photos(&self) -> Vec<PathBuf> {
        let folders = match &self.source {
            Source::Config if settings::load_layer().b("photo_only") => return Vec::new(),
            Source::Config => vec![paths::picture_dir(), paths::photo_dir()],
            Source::Folder(folder) => vec![folder.clone()],
        };
        self.photos
            .iter()
            .map(|p| p.path.clone())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
            .filter(|p| p.parent().is_some_and(|d| folders.iter().any(|f| f == d)))
            .collect()
    }

    fn tile(&self, index: usize, tag_map: &Map<String, Value>) -> GalleryTile {
        let photo = &self.photos[index];
        let image = self.thumb_key(index).and_then(|k| self.thumbs.get(&k)).unwrap_or_default();
        GalleryTile {
            index: index as i32,
            label: tile_label(&photo.path, entry_in(tag_map, &photo.path).as_ref()).into(),
            path: photo.path.to_string_lossy().to_string().into(),
            image,
            video: paths::is_video(&photo.path),
            checked: self.checked.contains(&photo.path),
        }
    }

    pub fn rebuild(&mut self) {
        let tag_map = load_tags(&self.tags_file);
        self.places.clear();
        self.tiles.clear();
        self.row_photos.clear();
        self.thumbs.forget_queue();
        let mut rows = Vec::new();
        for (r, item) in layout(&self.photos, self.columns).into_iter().enumerate() {
            let (header, (year, month), ids) = match item {
                Plan::Header(y, m) => (true, (y, m), Vec::new()),
                Plan::Tiles(ids) => (false, (0, 0), ids),
            };
            for (c, &i) in ids.iter().enumerate() {
                self.places.insert(self.photos[i].path.clone(), (r, c));
            }
            let model = Rc::new(VecModel::from(ids.iter().map(|&i| self.tile(i, &tag_map)).collect::<Vec<_>>()));
            rows.push(GalleryRow { header, year, month: month as i32, tiles: ModelRc::from(model.clone()) });
            self.tiles.push(model);
            self.row_photos.push(ids);
        }
        self.rows.set_vec(rows);
        self.sync_select_bar();
    }

    pub fn update_tile(&mut self, photo: &Path) {
        let Some(&(row, col)) = self.places.get(photo) else { return };
        let Some(index) = self.photos.iter().position(|p| p.path == photo) else { return };
        let tile = self.tile(index, &load_tags(&self.tags_file));
        if let Some(model) = self.tiles.get(row) {
            model.set_row_data(col, tile);
        }
    }

    fn update_all_tiles(&mut self) {
        let tag_map = load_tags(&self.tags_file);
        for (row, ids) in self.row_photos.iter().enumerate() {
            for (col, &i) in ids.iter().enumerate() {
                self.tiles[row].set_row_data(col, self.tile(i, &tag_map));
            }
        }
    }

    pub fn set_columns(&mut self, columns: usize) {
        if columns.max(1) != self.columns {
            self.columns = columns.max(1);
            self.rebuild();
        }
    }

    pub fn size_moved(&mut self, value: i32) {
        self.resize_timer.start(TimerMode::SingleShot, Duration::from_millis(250), move || {
            super::state::with(move |g| g.apply_thumb(value));
        });
    }

    pub fn apply_thumb(&mut self, value: i32) {
        self.thumb = (value.max(0) as u32).clamp(THUMB_MIN, THUMB_MAX);
        self.ui(|s| s.set_thumb(self.thumb as i32));
        self.save_ui(&[("thumb_size", self.thumb.into())]);
        self.refresh();
    }

    pub fn set_filter(&mut self, key: &str) {
        self.filter = key.to_string();
        self.ui(|s| s.set_filter(key.into()));
        self.refresh();
    }

    pub fn set_selecting(&mut self, on: bool) {
        self.selecting = on;
        self.ui(|s| s.set_selecting(on));
        self.refresh();
    }

    pub fn checked_photos(&self) -> Vec<PathBuf> {
        self.photos.iter().filter(|p| self.checked.contains(&p.path)).map(|p| p.path.clone()).collect()
    }

    pub fn sync_select_bar(&self) {
        let n = if self.selecting { self.checked_photos().len() } else { 0 };
        self.ui(|s| s.set_checked_count(n as i32));
    }

    pub fn tile_clicked(&mut self, index: usize) {
        let Some(photo) = self.photos.get(index).map(|p| p.path.clone()) else { return };
        if !self.selecting {
            self.show_photo(index);
            return;
        }
        if !self.checked.remove(&photo) {
            self.checked.insert(photo.clone());
        }
        self.update_tile(&photo);
        self.sync_select_bar();
    }

    pub fn check_all(&mut self) {
        if self.checked_photos().len() == self.photos.len() {
            self.checked.clear();
        } else {
            self.checked.extend(self.photos.iter().map(|p| p.path.clone()));
        }
        self.update_all_tiles();
        self.sync_select_bar();
    }

    pub fn set_type_checked(&mut self, tag: &str) {
        let photos = self.checked_photos();
        for photo in &photos {
            tags::set_in(&self.tags_file, photo, &[tag], true);
        }
        self.refresh();
        let name = format!("{} {}", tags::icon(tag), self.tr(&format!("tag_{tag}")));
        let text = self.tr_args("type_set", &[("n", &photos.len().to_string()), ("tag", &name)]);
        self.notify(text);
    }

    pub fn delete_checked(&mut self) {
        let photos = self.checked_photos();
        if photos.is_empty() {
            return;
        }
        let text = self.tr_args("delete_many_question", &[("n", &photos.len().to_string())]);
        self.ask(Confirm::DeleteMany(photos), "delete_title", text);
    }

    pub fn delete_many_confirmed(&mut self, photos: Vec<PathBuf>) {
        self.selecting = false;
        self.ui(|s| s.set_selecting(false));
        self.checked.clear();
        self.refresh();
        self.photos.retain(|p| !photos.contains(&p.path));
        self.rebuild();
        let text = self.tr_args("deleted_many", &[("n", &photos.len().to_string())]);
        self.notify(text);
        for photo in photos {
            background(move || paths::trash(&photo), Gallery::on_trashed);
        }
    }

    pub fn on_trashed(&mut self, ok: bool) {
        if !ok {
            let text = self.tr("delete_failed");
            self.notify(text);
            self.refresh();
        }
    }

    pub fn on_tagged(&mut self, photo: PathBuf) {
        if !self.filter.is_empty() && self.page() == 0 {
            self.refresh();
        } else {
            self.update_tile(&photo);
        }
        if self.info_photo.as_ref() == Some(&photo) {
            self.load_info_tags();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    fn photo(name: &str, month: (i32, u32)) -> GalleryPhoto {
        GalleryPhoto { path: PathBuf::from(name), mtime: SystemTime::UNIX_EPOCH, month }
    }

    #[test]
    fn layout_months_and_columns() {
        let list = [photo("a", (2026, 10)), photo("b", (2026, 10)), photo("c", (2026, 10)), photo("d", (2026, 9))];
        assert_eq!(
            layout(&list, 2),
            vec![
                Plan::Header(2026, 10),
                Plan::Tiles(vec![0, 1]),
                Plan::Tiles(vec![2]),
                Plan::Header(2026, 9),
                Plan::Tiles(vec![3]),
            ]
        );
        assert_eq!(layout(&list[..1], 0), vec![Plan::Header(2026, 10), Plan::Tiles(vec![0])]);
        assert!(layout(&[], 4).is_empty());
    }

    #[test]
    fn labels_with_tag_icons() {
        let entry = tags::Entry { tags: vec!["text".into(), "qr".into()], manual: false };
        assert_eq!(tile_label(Path::new("/x/ViewShot_2026-10-01_10-00-00.123.png"), Some(&entry)), "📝 🔳  2026-10-01_10-00-00.123");
        assert_eq!(tile_label(Path::new("/x/clip.mp4"), None), "🎞  clip");
        assert_eq!(tile_label(Path::new("/x/VRChat_1.png"), None), "VRChat_1");
    }

    #[test]
    fn scan_and_filter_folder() {
        let dir = std::env::temp_dir().join(format!("viewshot-gallery-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["a.png", "b.gif", ".c.mp4.png", "d.txt", "e.JPG"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let names: Vec<String> = {
            let mut n: Vec<String> = scan_folder(&dir).iter().map(|p| p.path.file_name().unwrap().to_string_lossy().into()).collect();
            n.sort();
            n
        };
        assert_eq!(names, ["a.png", "b.gif", "e.JPG"]);
        let file = dir.join("tags.json");
        tags::set_in(&file, &dir.join("a.png"), &["qr"], true);
        let only_qr = filtered(scan_folder(&dir), &file, "qr");
        assert_eq!(only_qr.len(), 1);
        assert_eq!(filtered(scan_folder(&dir), &file, "gif_vid").len(), 1);
        assert_eq!(entry_in(&load_tags(&file), &dir.join("a.png")).unwrap().tags, vec!["qr"]);
        std::fs::remove_dir_all(&dir).ok();
    }
}
