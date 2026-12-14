use super::{folders::FolderList, tagger::Tagger, thumbs::Thumbs, viewer::Viewer};
use crate::ui::{AppWindow, GalleryRow, GalleryState, GalleryTile, Texts};
use slint::{ComponentHandle, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;
use viewshot_core::paths::GalleryPhoto;
use viewshot_core::settings;

pub const THUMB_MIN: u32 = 120;
pub const THUMB_MAX: u32 = 400;

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Config,
    Folder(PathBuf),
}

pub enum Confirm {
    Delete(PathBuf),
    DeleteMany(Vec<PathBuf>),
    Compress(PathBuf),
}

#[derive(Default)]
pub struct Busy {
    pub uploading: HashSet<PathBuf>,
    pub checking: HashSet<PathBuf>,
    pub compressing: HashSet<PathBuf>,
}

pub struct Gallery {
    pub window: slint::Weak<AppWindow>,
    pub source: Source,
    pub tags_file: PathBuf,
    pub photos: Vec<GalleryPhoto>,
    pub filter: String,
    pub selecting: bool,
    pub checked: HashSet<PathBuf>,
    pub current: usize,
    pub thumb: u32,
    pub columns: usize,
    pub rows: Rc<VecModel<GalleryRow>>,
    pub tiles: Vec<Rc<VecModel<GalleryTile>>>,
    pub row_photos: Vec<Vec<usize>>,
    pub places: HashMap<PathBuf, (usize, usize)>,
    pub thumbs: Thumbs,
    pub tagger: Tagger,
    pub busy: Busy,
    pub viewer: Viewer,
    pub info_photo: Option<PathBuf>,
    pub folders: FolderList,
    pub confirm: Option<Confirm>,
    toast_timer: Timer,
    pub resize_timer: Timer,
}

thread_local! {
    static STATE: RefCell<Option<Gallery>> = const { RefCell::new(None) };
}

pub fn install(gallery: Gallery) {
    let old = STATE.with(|s| s.replace(Some(gallery)));
    drop(old);
}

pub fn with<F: FnOnce(&mut Gallery) + 'static>(f: F) {
    let pending = STATE.with(|s| {
        let Ok(mut slot) = s.try_borrow_mut() else { return Some(f) };
        if let Some(g) = slot.as_mut() {
            f(g);
        }
        None
    });
    if let Some(f) = pending {
        Timer::single_shot(Duration::ZERO, move || with(f));
    }
}

pub fn background<T, W, D>(work: W, done: D)
where
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    D: FnOnce(&mut Gallery, T) + Send + 'static,
{
    std::thread::spawn(move || {
        let result = work();
        let _ = slint::invoke_from_event_loop(move || with(move |g| done(g, result)));
    });
}

pub fn display_name(photo: &Path) -> String {
    let stem = photo.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    stem.strip_prefix("ViewShot_").map(str::to_string).unwrap_or(stem)
}

impl Gallery {
    pub fn new(window: &AppWindow, source: Source, tags_file: PathBuf) -> Gallery {
        let thumb = match source {
            Source::Config => settings::load_ui().f("thumb_size", 180.0) as u32,
            Source::Folder(_) => 180,
        }
        .clamp(THUMB_MIN, THUMB_MAX);
        let rows = Rc::new(VecModel::default());
        let state = window.global::<GalleryState>();
        state.set_rows(rows.clone().into());
        state.set_thumb(thumb as i32);
        state.set_page(0);
        Gallery {
            window: window.as_weak(),
            folders: FolderList::load(&source),
            source,
            tagger: Tagger::new(tags_file.clone()),
            tags_file,
            photos: Vec::new(),
            filter: String::new(),
            selecting: false,
            checked: HashSet::new(),
            current: 0,
            thumb,
            columns: 1,
            rows,
            tiles: Vec::new(),
            row_photos: Vec::new(),
            places: HashMap::new(),
            thumbs: Thumbs::new(),
            busy: Busy::default(),
            viewer: Viewer::default(),
            info_photo: None,
            confirm: None,
            toast_timer: Timer::default(),
            resize_timer: Timer::default(),
        }
    }

    pub fn ui(&self, f: impl FnOnce(&GalleryState)) {
        if let Some(w) = self.window.upgrade() {
            f(&w.global::<GalleryState>());
        }
    }

    pub fn page(&self) -> i32 {
        self.window.upgrade().map(|w| w.global::<GalleryState>().get_page()).unwrap_or(0)
    }

    pub fn lang(&self) -> String {
        self.window.upgrade().map(|w| w.global::<Texts>().get_lang().to_string()).unwrap_or_else(|| "de".into())
    }

    pub fn tr(&self, key: &str) -> String {
        crate::texts::t(key, &self.lang())
    }

    pub fn tr_args(&self, key: &str, args: &[(&str, &str)]) -> String {
        crate::texts::t_args(key, &self.lang(), args)
    }

    pub fn notify(&mut self, text: String) {
        self.ui(|s| s.set_toast(text.into()));
        self.toast_timer.start(TimerMode::SingleShot, Duration::from_secs(3), || {
            with(|g| g.ui(|s| s.set_toast("".into())));
        });
    }

    pub fn photo(&self) -> Option<PathBuf> {
        self.photos.get(self.current).map(|p| p.path.clone())
    }

    pub fn save_ui(&self, changes: &[(&str, serde_json::Value)]) {
        if self.source == Source::Config {
            settings::update_file(&settings::ui_file(), changes).ok();
        }
    }
}
