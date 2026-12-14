use super::state::Gallery;
use chrono::{DateTime, Local, NaiveDateTime};
use std::path::Path;
use viewshot_core::{paths, tags};

pub struct Info {
    pub taken: String,
    pub resolution: String,
    pub size: String,
}

pub fn photo_taken(photo: &Path) -> Option<NaiveDateTime> {
    let stem = photo.file_stem()?.to_string_lossy().into_owned();
    let stamp = stem.strip_prefix("ViewShot_").unwrap_or(&stem);
    NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d_%H-%M-%S%.f").ok()
}

pub fn read(photo: &Path) -> Info {
    let taken = photo_taken(photo).or_else(|| {
        let mtime = std::fs::metadata(photo).and_then(|m| m.modified()).ok()?;
        Some(DateTime::<Local>::from(mtime).naive_local())
    });
    let (w, h) = image::image_dimensions(paths::preview_of(photo)).unwrap_or((0, 0));
    let bytes = std::fs::metadata(photo).map(|m| m.len()).unwrap_or(0);
    Info {
        taken: taken.map(|t| t.format("%d.%m.%Y  %H:%M:%S").to_string()).unwrap_or_default(),
        resolution: format!("{w} × {h} px"),
        size: format!("{:.2} MB", bytes as f64 / 1024.0 / 1024.0),
    }
}

impl Gallery {
    pub fn show_info(&mut self) {
        let Some(photo) = self.photo() else { return };
        let info = read(&photo);
        self.ui(|s| {
            s.set_info_taken(info.taken.into());
            s.set_info_resolution(info.resolution.into());
            s.set_info_size(info.size.into());
            s.set_info_path(photo.to_string_lossy().to_string().into());
            s.set_info_open(true);
        });
        self.info_photo = Some(photo);
        self.load_info_tags();
    }

    pub fn load_info_tags(&mut self) {
        let Some(photo) = self.info_photo.clone() else { return };
        let entry = tags::get_in(&self.tags_file, &photo);
        let has = |tag: &str| entry.as_ref().is_some_and(|e| e.tags.iter().any(|t| t == tag));
        self.ui(|s| {
            s.set_info_known(entry.is_some());
            s.set_info_manual(entry.as_ref().is_some_and(|e| e.manual));
            s.set_info_text(has("text"));
            s.set_info_qr(has("qr"));
            s.set_info_image(has("image"));
        });
        if entry.is_none() {
            self.tagger.urgent(&photo);
        }
    }

    pub fn info_toggle(&mut self, tag: &str) {
        let Some(photo) = self.info_photo.clone() else { return };
        let Some(entry) = tags::get_in(&self.tags_file, &photo) else { return };
        let mut chosen: Vec<&str> = tags::ALL.iter().copied().filter(|t| entry.tags.iter().any(|e| e == t)).collect();
        if let Some(pos) = chosen.iter().position(|t| *t == tag) {
            chosen.remove(pos);
        } else {
            chosen.push(tag);
        }
        tags::set_in(&self.tags_file, &photo, &chosen, true);
        self.on_tagged(photo);
    }

    pub fn info_redo(&mut self) {
        let Some(photo) = self.info_photo.clone() else { return };
        tags::forget_in(&self.tags_file, &photo);
        self.load_info_tags();
        self.update_tile(&photo);
    }

    pub fn info_close(&mut self) {
        self.info_photo = None;
        self.ui(|s| s.set_info_open(false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taken_from_name_or_file_time() {
        let t = photo_taken(Path::new("/x/ViewShot_2026-09-26_19-10-00.994.png")).unwrap();
        assert_eq!(t.format("%d.%m.%Y  %H:%M:%S").to_string(), "26.09.2026  19:10:00");
        assert!(photo_taken(Path::new("/x/ViewShot_2026-09-26_19-10-00.png")).is_some());
        assert!(photo_taken(Path::new("/x/VRChat_2026.png")).is_none());
        let dir = std::env::temp_dir().join(format!("viewshot-gallery-info-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("pic.png");
        image::RgbaImage::new(64, 32).save(&png).unwrap();
        let info = read(&png);
        assert_eq!(info.resolution, "64 × 32 px");
        assert!(info.size.ends_with(" MB") && !info.taken.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }
}
