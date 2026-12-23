use super::render::{self, View};
use super::scene::{Bar, Scene, SIZE_RANGE, WHEEL_STEP};
use super::source::{CropFrame, Source};
use super::style::{Look, Rgba, TextStyle};
use super::text::{Font, TextEngine};
use super::{draw, media};
use crate::texts;
use crate::ui::{AppWindow, EditorMemeState, Texts};
use image::RgbaImage;
use serde_json::Value;
use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tiny_skia::Pixmap;
use viewshot_core::editor::{self, EditError};
use viewshot_core::settings::{self, Cfg};
use viewshot_core::convert;

const PREFERRED_STYLES: [&str; 3] = ["Bold", "Black", "Heavy"];
const DEFAULT_FONTS: [&str; 2] = ["Impact", "Anton"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Top,
    Bottom,
    Text,
}

impl Target {
    pub fn from_key(key: &str) -> Target {
        match key {
            "top" => Target::Top,
            "bottom" => Target::Bottom,
            _ => Target::Text,
        }
    }

    fn bar(self) -> Option<usize> {
        match self {
            Target::Top => Some(0),
            Target::Bottom => Some(1),
            Target::Text => None,
        }
    }
}

struct Movie {
    frames: Vec<(RgbaImage, Duration)>,
    idx: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BgKey {
    ticket: u64,
    frame: Option<usize>,
    rot: i32,
    cut: super::source::Cut,
    whole: bool,
    size: (u32, u32),
}

pub struct Meme {
    pub eng: Option<TextEngine>,
    pub scene: Scene,
    pub src: Option<Source>,
    pub crop: Option<CropFrame>,
    pub cfg: Cfg,
    pub persist: bool,
    first: Option<RgbaImage>,
    movie: Option<Movie>,
    movie_serial: u64,
    bg: Option<Pixmap>,
    bg_key: Option<BgKey>,
    text_style: TextStyle,
    popup: (Target, TextStyle, Rgba),
    ticket: u64,
    drag: Option<(f32, f32)>,
    edit_target: Option<u64>,
    counter: u64,
    tmp: PathBuf,
    pub picks: Vec<(PathBuf, Option<slint::SharedPixelBuffer<slint::Rgba8Pixel>>)>,
    pub pick_ticket: u64,
    pub pick_rows: std::rc::Rc<slint::VecModel<crate::ui::MemePick>>,
    pick_index: Vec<usize>,
}

fn int(cfg: &Cfg, key: &str, default: i32) -> i32 {
    (cfg.f(key, default as f64) as i32).clamp(SIZE_RANGE.0, SIZE_RANGE.1)
}

pub fn lang(w: &AppWindow) -> String {
    w.global::<Texts>().get_lang().to_string()
}

pub fn tr(w: &AppWindow, key: &str) -> String {
    texts::t(key, &lang(w))
}

impl Meme {
    pub fn new(cfg: Cfg, persist: bool) -> Meme {
        let mut scene = Scene::new(Font::new("", ""));
        scene.bar = Bar::from_key(&cfg.s("meme_bar"));
        scene.black = cfg.s("meme_bar_color") == "black";
        for (at, key) in ["top", "bottom"].iter().enumerate() {
            scene.bars[at].pct = int(&cfg, &format!("meme_{key}_size"), 9);
            scene.bars[at].style = Some(TextStyle::from_json(cfg.0.get(&format!("meme_{key}_style")), TextStyle::bar()));
        }
        let text_style = TextStyle::from_json(cfg.0.get("meme_text_style"), TextStyle::text());
        Meme {
            eng: None,
            scene,
            src: None,
            crop: None,
            cfg,
            persist,
            first: None,
            movie: None,
            movie_serial: 0,
            bg: None,
            bg_key: None,
            text_style: text_style.clone(),
            popup: (Target::Text, text_style, Rgba::WHITE),
            ticket: 0,
            drag: None,
            edit_target: None,
            counter: 0,
            tmp: media::tmp_dir(),
            picks: Vec::new(),
            pick_ticket: 0,
            pick_rows: std::rc::Rc::new(slint::VecModel::default()),
            pick_index: Vec::new(),
        }
    }

    fn save(&mut self, key: &str, value: Value) {
        self.cfg.set(key, value.clone());
        if self.persist {
            settings::update_file(&settings::ui_file(), &[(key, value)]).ok();
        }
    }

    fn engine(&mut self) -> &mut TextEngine {
        self.eng.get_or_insert_with(TextEngine::new)
    }

    pub fn fill_ui(&mut self, w: &AppWindow) {
        let st = w.global::<EditorMemeState>();
        st.set_bar_index(Bar::ALL.iter().position(|b| *b == self.scene.bar).unwrap_or(1) as i32);
        st.set_color_index(i32::from(self.scene.black));
        st.set_top_size(self.scene.bars[0].pct);
        st.set_bottom_size(self.scene.bars[1].pct);
        st.set_text_size(int(&self.cfg, "meme_text_size", 10));
        let shrink = self.cfg.0.get("conv_shrink").map(|v| settings::truthy(Some(v))).unwrap_or(true);
        st.set_shrink(shrink);
        st.set_shrink_mb(self.shrink_mb().to_string().into());
        st.set_file_label(tr(w, "edit_meme_none").into());
        st.set_picks(self.pick_rows.clone().into());
    }

    fn shrink_mb(&self) -> u32 {
        self.cfg.f("conv_target_mb", 10.0).max(1.0) as u32
    }

    pub fn install_engine(&mut self, w: &AppWindow, eng: Option<TextEngine>) {
        if self.eng.is_none() {
            self.eng = eng;
        }
        let eng = self.engine();
        let families = eng.families();
        let has = |name: &str| families.iter().any(|f| f == name);
        let mut want = self.cfg.s("meme_font");
        if want.is_empty() {
            want = "Impact".into();
        }
        if !has(&want) {
            want = DEFAULT_FONTS.iter().find(|f| has(f)).map(|f| f.to_string()).unwrap_or_else(|| self.engine().sans());
        }
        let key = if has("Impact") { "" } else { "edit_meme_no_impact" };
        let st = w.global::<EditorMemeState>();
        st.set_font_note("".into());
        st.set_font_note_key(key.into());
        self.fill_fonts(w, &families, &want);
        self.scene.font.family = want;
        self.fill_styles(w);
    }

    fn fill_fonts(&mut self, w: &AppWindow, families: &[String], chosen: &str) {
        let st = w.global::<EditorMemeState>();
        let model: Vec<slint::SharedString> = families.iter().map(|f| f.into()).collect();
        st.set_fonts(std::rc::Rc::new(slint::VecModel::from(model)).into());
        st.set_font_index(families.iter().position(|f| f == chosen).map(|i| i as i32).unwrap_or(-1));
    }

    fn fill_styles(&mut self, w: &AppWindow) {
        let family = self.scene.font.family.clone();
        let styles = self.engine().styles(&family);
        let saved = self.cfg.s("meme_font_style");
        let want = if styles.contains(&saved) {
            saved.clone()
        } else {
            PREFERRED_STYLES
                .iter()
                .find(|s| styles.iter().any(|x| x == *s))
                .map(|s| s.to_string())
                .or_else(|| styles.first().cloned())
                .unwrap_or_default()
        };
        let st = w.global::<EditorMemeState>();
        let model: Vec<slint::SharedString> = styles.iter().map(|s| s.into()).collect();
        st.set_styles(std::rc::Rc::new(slint::VecModel::from(model)).into());
        st.set_style_index(styles.iter().position(|s| *s == want).map(|i| i as i32).unwrap_or(-1));
        if want != saved {
            self.setting_changed(w, "meme_font_style", Value::String(want));
        } else {
            self.apply_font(w);
        }
    }

    fn apply_font(&mut self, w: &AppWindow) {
        self.scene.font = Font::new(&self.scene.font.family, &self.cfg.s("meme_font_style"));
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.refont(eng);
        self.relayout(w);
    }

    pub fn font_changed(&mut self, w: &AppWindow, family: &str) {
        self.save("meme_font", Value::String(family.to_string()));
        self.scene.font.family = family.to_string();
        self.fill_styles(w);
    }

    pub fn style_changed(&mut self, w: &AppWindow, style: &str) {
        self.setting_changed(w, "meme_font_style", Value::String(style.to_string()));
    }

    pub fn fonts_done(&mut self, w: &AppWindow, result: Result<Vec<PathBuf>, String>) {
        let st = w.global::<EditorMemeState>();
        st.set_fonts_busy(false);
        let files = match result {
            Ok(files) => files,
            Err(e) => {
                st.set_font_note_key("".into());
                st.set_font_note(format!("{}: {e}", tr(w, "edit_failed")).into());
                return;
            }
        };
        self.engine().load_files(&files);
        let note = texts::t_args("edit_meme_fonts_done", &lang(w), &[("names", &super::fonts::names())]);
        st.set_font_note_key("".into());
        st.set_font_note(note.into());
        let families = self.engine().families();
        let has = |name: &str| families.iter().any(|f| f == name);
        let chosen = if !has("Impact") && has("Anton") { "Anton".to_string() } else { self.scene.font.family.clone() };
        self.fill_fonts(w, &families, &chosen);
        if chosen != self.scene.font.family {
            self.font_changed(w, &chosen);
        }
    }

    fn setting_changed(&mut self, w: &AppWindow, key: &str, value: Value) {
        self.save(key, value);
        if key == "meme_font" || key == "meme_font_style" {
            self.apply_font(w);
        } else {
            self.relayout(w);
        }
    }

    pub fn bar_changed(&mut self, w: &AppWindow, index: i32) {
        self.scene.bar = Bar::ALL.get(index.max(0) as usize).copied().unwrap_or(Bar::Top);
        let key = self.scene.bar.key();
        self.setting_changed(w, "meme_bar", Value::String(key.into()));
    }

    pub fn color_changed(&mut self, w: &AppWindow, index: i32) {
        self.scene.black = index == 1;
        let key = if self.scene.black { "black" } else { "white" };
        self.setting_changed(w, "meme_bar_color", Value::String(key.into()));
    }

    pub fn bar_text_changed(&mut self, w: &AppWindow) {
        let st = w.global::<EditorMemeState>();
        self.scene.bars[0].text = st.get_top_text().to_string();
        self.scene.bars[1].text = st.get_bottom_text().to_string();
        self.relayout(w);
    }

    pub fn size_changed(&mut self, w: &AppWindow, which: &str, pct: i32) {
        let pct = pct.clamp(SIZE_RANGE.0, SIZE_RANGE.1);
        match Target::from_key(which).bar() {
            Some(at) => {
                self.scene.bars[at].pct = pct;
                self.setting_changed(w, &format!("meme_{which}_size"), pct.into());
            }
            None => self.text_size_changed(w, pct),
        }
    }

    pub fn relayout(&mut self, w: &AppWindow) {
        if self.crop.is_some() {
            return;
        }
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.relayout(eng);
        self.redraw(w);
    }

    pub fn redraw(&mut self, w: &AppWindow) {
        let view = View::of(&self.scene, self.crop.as_ref());
        self.ensure_bg(&view);
        let st = w.global::<EditorMemeState>();
        if let Some(pix) = render::preview(&self.scene, self.crop.as_ref(), self.bg.as_ref()) {
            st.set_preview(draw::to_slint(&pix));
        }
        st.set_scene_x0(view.x0);
        st.set_scene_y0(view.y0);
        st.set_scene_w(view.w);
        st.set_scene_h(view.h);
    }

    fn ensure_bg(&mut self, view: &View) {
        let frame = match &self.movie {
            Some(m) => m.frames.get(m.idx).map(|f| (&f.0, Some(m.idx))),
            None => self.first.as_ref().map(|f| (f, None)),
        };
        let (Some((frame, idx)), Some(src)) = (frame, &self.src) else {
            self.bg = None;
            self.bg_key = None;
            return;
        };
        let (_, _, pw, ph) = view.picture_area(&self.scene, self.crop.as_ref());
        let whole = self.crop.is_some();
        let key = BgKey { ticket: self.ticket, frame: idx, rot: src.rot, cut: src.cut, whole, size: (pw, ph) };
        if self.bg_key == Some(key) {
            return;
        }
        self.bg = render::picture(frame, src, whole, (pw, ph));
        self.bg_key = Some(key);
    }

    pub fn open_file(&mut self, w: &AppWindow, path: &Path) -> Option<(u64, PathBuf)> {
        let st = w.global::<EditorMemeState>();
        st.set_status("".into());
        if self.crop.is_some() {
            self.finish_crop(w, false);
        }
        self.stop_movie(w);
        let info = match editor::probe(path) {
            Ok(info) => info,
            Err(e) => {
                self.src = None;
                let text = match e {
                    EditError::NoFfmpeg => tr(w, "conv_no_ffmpeg"),
                    other => format!("{}: {other}", tr(w, "edit_failed")),
                };
                st.set_file_label(text.into());
                self.sync(w);
                return None;
            }
        };
        let old_w = self.scene.size.0;
        let src = Source::new(path.to_path_buf(), &info);
        self.scene.size = src.out_size();
        self.src = Some(src);
        self.show_name(w);
        let factor = self.scene.size.0 as f32 / old_w.max(1) as f32;
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.scale_positions(eng, factor);
        self.first = None;
        self.bg_key = None;
        self.ticket += 1;
        self.relayout(w);
        self.sync(w);
        Some((self.ticket, self.tmp.join(format!("meme_frame_{}.png", self.ticket))))
    }

    pub fn on_frame(&mut self, w: &AppWindow, frame: Option<RgbaImage>, ticket: u64) {
        if ticket != self.ticket {
            return;
        }
        if let Some(frame) = frame {
            self.first = Some(frame);
            self.bg_key = None;
            self.redraw(w);
        }
    }

    fn show_name(&self, w: &AppWindow) {
        if let Some(src) = &self.src {
            let (sw, sh) = self.scene.size;
            let label = format!("{}{}  ·  {sw}×{sh}", src.name(), src.length_text);
            w.global::<EditorMemeState>().set_file_label(label.into());
        }
    }

    pub fn rotate(&mut self, w: &AppWindow, step: i32) {
        if self.src.is_none() || self.crop.is_some() {
            return;
        }
        self.stop_movie(w);
        let old = self.scene.size;
        let Some(src) = self.src.as_mut() else { return };
        src.rotate(step);
        self.scene.size = src.out_size();
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.move_items(eng, old);
        self.show_name(w);
        self.relayout(w);
        self.sync(w);
    }

    fn apply_crop(&mut self, w: &AppWindow) {
        let Some(src) = &self.src else { return };
        let old = self.scene.size;
        self.scene.size = src.out_size();
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.move_items(eng, old);
        self.show_name(w);
        self.relayout(w);
    }

    pub fn reset_crop(&mut self, w: &AppWindow) {
        if let Some(frame) = self.crop.as_mut() {
            frame.reset();
            self.crop_moved(w);
            self.redraw(w);
            return;
        }
        if let Some(src) = self.src.as_mut() {
            src.cut = Default::default();
        }
        self.apply_crop(w);
        self.sync(w);
    }

    pub fn enter_crop(&mut self, w: &AppWindow) {
        if self.crop.is_some() {
            return;
        }
        let Some(src) = &self.src else { return };
        let frame = CropFrame::open(src);
        self.stop_movie(w);
        self.scene.selected.clear();
        self.crop = Some(frame);
        self.crop_moved(w);
        self.sync(w);
        self.redraw(w);
    }

    pub fn finish_crop(&mut self, w: &AppWindow, apply: bool) {
        let Some(frame) = self.crop.take() else { return };
        if let Some(src) = self.src.as_mut() {
            src.cut = if apply { frame.cut(src.src_size) } else { frame.before };
        }
        self.apply_crop(w);
        self.sync(w);
    }

    fn crop_moved(&self, w: &AppWindow) {
        let (Some(frame), Some(src)) = (&self.crop, &self.src) else { return };
        let c = frame.cut(src.src_size);
        let (sw, sh) = src.src_size;
        let min = super::source::CROP_MIN;
        let (cw, ch) = editor::meme_size(
            min.max(sw.saturating_sub(c.left + c.right)),
            min.max(sh.saturating_sub(c.top + c.bottom)),
            src.is_gif(),
        );
        let label = format!("{}{}  ·  ✂ {cw}×{ch}", src.name(), src.length_text);
        w.global::<EditorMemeState>().set_file_label(label.into());
    }

    pub fn play_request(&mut self, w: &AppWindow) -> Option<(u64, PathBuf, (u32, u32), PathBuf)> {
        if self.movie.is_some() {
            self.stop_movie(w);
            return None;
        }
        let src = self.src.as_ref()?;
        if src.is_still() || self.crop.is_some() {
            return None;
        }
        w.global::<EditorMemeState>().set_play_busy(true);
        let out = self.tmp.join(format!("meme_play_{}.gif", self.ticket));
        Some((self.ticket, src.path.clone(), src.raw, out))
    }

    pub fn on_movie(&mut self, w: &AppWindow, frames: Vec<(RgbaImage, Duration)>, ticket: u64) -> Option<(u64, Duration)> {
        w.global::<EditorMemeState>().set_play_busy(false);
        if frames.is_empty() || ticket != self.ticket || self.crop.is_some() {
            return None;
        }
        let delay = frames[0].1;
        self.movie = Some(Movie { frames, idx: 0 });
        self.movie_serial += 1;
        w.global::<EditorMemeState>().set_playing(true);
        self.redraw(w);
        Some((self.movie_serial, delay))
    }

    pub fn tick(&mut self, w: &AppWindow, serial: u64) -> Option<Duration> {
        if serial != self.movie_serial {
            return None;
        }
        let movie = self.movie.as_mut()?;
        movie.idx = (movie.idx + 1) % movie.frames.len().max(1);
        let delay = movie.frames[movie.idx].1;
        self.redraw(w);
        Some(delay)
    }

    pub fn stop_movie(&mut self, w: &AppWindow) {
        self.movie_serial += 1;
        w.global::<EditorMemeState>().set_playing(false);
        if self.movie.take().is_some() {
            self.redraw(w);
        }
    }

    pub fn text_typed(&mut self, w: &AppWindow, text: &str) {
        if let Some(id) = self.current() {
            let eng = self.eng.get_or_insert_with(TextEngine::new);
            self.scene.set_text(eng, id, text);
            self.redraw(w);
            return;
        }
        if text.trim().is_empty() {
            return;
        }
        let pct = w.global::<EditorMemeState>().get_text_size();
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.add_text(eng, text, pct, &self.text_style);
        self.sync_selection(w);
        self.redraw(w);
    }

    fn current(&self) -> Option<u64> {
        self.scene.current.filter(|_| self.scene.has(self.scene.current))
    }

    pub fn new_text(&mut self, w: &AppWindow) {
        self.scene.current = None;
        self.scene.selected.clear();
        w.global::<EditorMemeState>().set_text_input("".into());
        self.sync_selection(w);
        self.redraw(w);
    }

    fn text_size_changed(&mut self, w: &AppWindow, pct: i32) {
        self.save("meme_text_size", pct.into());
        let px = self.scene.px_of(pct).max(4);
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        for id in self.scene.target_texts() {
            self.scene.set_px(eng, id, px);
        }
        self.redraw(w);
    }

    pub fn place(&mut self, w: &AppWindow, row: i32, col: i32) {
        let ids = self.scene.targets();
        self.scene.place(row.max(0) as usize, col.max(0) as usize, &ids);
        self.redraw(w);
    }

    pub fn add_image_file(&mut self, w: &AppWindow, path: &Path) -> bool {
        let Some(pix) = media::load_picture(path, &self.tmp).as_ref().and_then(draw::from_rgba) else {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            w.global::<EditorMemeState>().set_status(format!("{}: {name}", tr(w, "edit_meme_bad_image")).into());
            return false;
        };
        self.scene.add_image(pix);
        self.sync(w);
        self.redraw(w);
        true
    }

    pub fn remove_selected(&mut self, w: &AppWindow) {
        let ids = self.scene.selected.clone();
        if self.scene.remove(&ids) {
            self.new_text(w);
        }
        self.sync(w);
        self.redraw(w);
    }

    pub fn open_style(&mut self, w: &AppWindow, target: Target) {
        let (style, auto, can_remove) = match target.bar() {
            None => {
                let texts = self.scene.target_texts();
                let style = texts
                    .first()
                    .and_then(|id| self.scene.look_of(*id))
                    .map(|look| look.style(Rgba::WHITE))
                    .unwrap_or_else(|| self.text_style.clone());
                (style, Rgba::WHITE, !texts.is_empty())
            }
            Some(at) => {
                let bar = &self.scene.bars[at];
                (bar.style.clone().unwrap_or_else(TextStyle::bar), self.scene.bar_auto_text(), !bar.text.is_empty())
            }
        };
        self.popup = (target, style, auto);
        self.load_popup(w);
        w.global::<EditorMemeState>().set_st_can_remove(can_remove);
    }

    fn load_popup(&self, w: &AppWindow) {
        let (_, style, auto) = &self.popup;
        let st = w.global::<EditorMemeState>();
        let fill = style.fill.unwrap_or(*auto);
        st.set_st_outline(style.outline);
        st.set_st_fill(fill.slint());
        st.set_st_edge(style.edge.unwrap_or_else(|| fill.auto_edge()).slint());
        st.set_st_width(style.width);
        st.set_st_soft(style.soft);
    }

    pub fn edit_style(&mut self, w: &AppWindow, change: impl FnOnce(&mut TextStyle)) {
        change(&mut self.popup.1);
        let (target, style, _) = self.popup.clone();
        self.load_popup(w);
        match target.bar() {
            None => {
                self.text_style = style.clone();
                self.save("meme_text_style", style.to_json());
                let eng = self.eng.get_or_insert_with(TextEngine::new);
                for id in self.scene.target_texts() {
                    self.scene.set_look(eng, id, Look::new(&style, Rgba::WHITE));
                }
                self.redraw(w);
            }
            Some(at) => {
                self.scene.bars[at].style = Some(style.clone());
                let key = if at == 0 { "meme_top_style" } else { "meme_bottom_style" };
                self.setting_changed(w, key, style.to_json());
            }
        }
    }

    pub fn style_remove(&mut self, w: &AppWindow) {
        match self.popup.0 {
            Target::Text => {
                let ids = self.scene.target_texts();
                self.scene.remove(&ids);
                self.new_text(w);
                self.sync(w);
            }
            Target::Top => {
                w.global::<EditorMemeState>().set_top_text("".into());
                self.bar_text_changed(w);
            }
            Target::Bottom => {
                w.global::<EditorMemeState>().set_bottom_text("".into());
                self.bar_text_changed(w);
            }
        }
    }

    pub fn sync_selection(&mut self, w: &AppWindow) {
        let st = w.global::<EditorMemeState>();
        let first_text = self.scene.selected.iter().copied().find(|id| self.scene.is_text(*id));
        if let Some(id) = first_text.filter(|id| Some(*id) != self.scene.current) {
            self.scene.current = Some(id);
            if let Some((text, pct)) = self.scene.text_of(id) {
                st.set_text_input(text.into());
                st.set_text_size(pct);
            }
        }
        st.set_can_place(!self.scene.selected.is_empty() || self.current().is_some());
        st.set_can_remove(!self.scene.selected.is_empty());
    }

    pub fn sync(&mut self, w: &AppWindow) {
        let st = w.global::<EditorMemeState>();
        let ffmpeg = convert::ffmpeg().is_some();
        let cropping = self.crop.is_some();
        let src = self.src.as_ref();
        st.set_has_src(src.is_some());
        st.set_cropping(cropping);
        st.set_cropped(src.is_some_and(|s| s.cut.any()));
        st.set_ready(src.is_some() && ffmpeg && !cropping);
        st.set_can_play(src.is_some_and(|s| !s.is_still()) && !cropping);
        st.set_show_shrink(src.is_some_and(Source::is_gif));
        if !ffmpeg {
            st.set_status(tr(w, "conv_no_ffmpeg").into());
        }
        self.sync_selection(w);
    }

    pub fn pointer_down(&mut self, w: &AppWindow, x: f32, y: f32) {
        if let Some(frame) = self.crop.as_mut() {
            frame.press(x, y);
            return;
        }
        match self.scene.item_at(x, y) {
            Some(id) => {
                if !self.scene.selected.contains(&id) {
                    self.scene.selected = vec![id];
                }
                self.drag = Some((x, y));
            }
            None => {
                self.scene.selected.clear();
                self.drag = None;
            }
        }
        self.sync_selection(w);
        self.redraw(w);
    }

    pub fn pointer_move(&mut self, w: &AppWindow, x: f32, y: f32) {
        if let Some(frame) = self.crop.as_mut() {
            if frame.drag_to(x, y) {
                self.crop_moved(w);
                self.redraw(w);
            }
            return;
        }
        let Some((lx, ly)) = self.drag else { return };
        for id in self.scene.selected.clone() {
            self.scene.move_by(id, x - lx, y - ly);
        }
        self.drag = Some((x, y));
        self.redraw(w);
    }

    pub fn pointer_up(&mut self) {
        if let Some(frame) = self.crop.as_mut() {
            frame.release();
        }
        self.drag = None;
    }

    pub fn wheel(&mut self, w: &AppWindow, x: f32, y: f32, dy: f32) -> bool {
        if self.crop.is_some() || dy == 0.0 {
            return false;
        }
        let Some(id) = self.scene.item_at(x, y) else { return false };
        let factor = if dy > 0.0 { WHEEL_STEP } else { 1.0 / WHEEL_STEP };
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.resize(eng, id, factor);
        if Some(id) == self.scene.current {
            if let Some((_, pct)) = self.scene.text_of(id) {
                w.global::<EditorMemeState>().set_text_size(pct);
            }
        }
        self.redraw(w);
        true
    }

    pub fn double_click(&mut self, w: &AppWindow, x: f32, y: f32) -> bool {
        if self.crop.is_some() {
            return false;
        }
        let Some(id) = self.scene.item_at(x, y).filter(|id| self.scene.is_text(*id)) else { return false };
        self.edit_target = Some(id);
        let text = self.scene.text_of(id).map(|t| t.0).unwrap_or_default();
        w.global::<EditorMemeState>().set_edit_text(text.into());
        true
    }

    pub fn edit_done(&mut self, w: &AppWindow, text: &str) {
        let text = text.trim();
        let Some(id) = self.edit_target.take() else { return };
        if text.is_empty() {
            return;
        }
        let eng = self.eng.get_or_insert_with(TextEngine::new);
        self.scene.set_text(eng, id, text);
        if Some(id) == self.scene.current {
            w.global::<EditorMemeState>().set_text_input(text.into());
        }
        self.redraw(w);
    }

    pub fn delete_key(&mut self, w: &AppWindow) {
        if self.crop.is_none() {
            self.remove_selected(w);
        }
    }

    pub fn cursor_at(&self, x: f32, y: f32) -> i32 {
        match &self.crop {
            Some(frame) => frame.hit(x, y).map(|p| p.cursor()).unwrap_or(0),
            None => i32::from(self.scene.item_at(x, y).is_some()),
        }
    }

    pub fn save_job(&mut self, w: &AppWindow) -> Option<SaveJob> {
        let src = self.src.as_ref().filter(|s| s.path.is_file())?;
        let overlay = render::overlay_image(&self.scene)?;
        self.counter += 1;
        let file = self.tmp.join(format!("meme_overlay_{}.png", self.counter));
        overlay.save(&file).ok()?;
        let st = w.global::<EditorMemeState>();
        let shrink = (st.get_shrink() && src.is_gif()).then(|| self.shrink_mb());
        let crop = src.cut.any().then(|| {
            let (x, y, w, h) = src.crop_box();
            editor::Crop { x, y, w, h }
        });
        let plain = self.scene.items.is_empty() && self.scene.top_h == 0 && self.scene.bottom_h == 0;
        st.set_ready(false);
        st.set_status(tr(w, "edit_busy").into());
        Some(SaveJob {
            src: src.path.clone(),
            overlay: file,
            size: self.scene.size,
            top: self.scene.top_h,
            total: self.scene.total_h(),
            shrink,
            crop,
            suffix: src.suffix(plain),
            rot: src.rot,
        })
    }

    pub fn saved(&mut self, w: &AppWindow, result: Result<convert::Converted, EditError>) {
        let st = w.global::<EditorMemeState>();
        let text = match result {
            Ok(done) => {
                let name = done.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let mb = format!("{:.1}", done.size as f64 / 1e6);
                texts::t_args("conv_done", &lang(w), &[("name", &name), ("mb", &mb)])
            }
            Err(EditError::NoFfmpeg) => tr(w, "conv_no_ffmpeg"),
            Err(e) => format!("{}: {e}", tr(w, "edit_failed")),
        };
        st.set_status(text.into());
        self.sync(w);
    }

    pub fn show_picks(&mut self, filter: &str) {
        let keep = |p: &PathBuf| {
            let gif = editor::is_gif(p);
            match filter {
                "pics" => !gif,
                "gifs" => gif,
                _ => true,
            }
        };
        self.pick_index = (0..self.picks.len()).filter(|i| keep(&self.picks[*i].0)).collect();
        let rows: Vec<crate::ui::MemePick> = self.pick_index.iter().map(|i| self.pick_row(*i)).collect();
        self.pick_rows.set_vec(rows);
    }

    fn pick_row(&self, i: usize) -> crate::ui::MemePick {
        let (path, thumb) = &self.picks[i];
        crate::ui::MemePick {
            path: path.to_string_lossy().to_string().into(),
            name: path.file_stem().map(|n| n.to_string_lossy().trim_start_matches("ViewShot_").to_string()).unwrap_or_default().into(),
            thumb: thumb.clone().map(slint::Image::from_rgba8).unwrap_or_default(),
        }
    }

    pub fn set_thumb(&mut self, i: usize, thumb: slint::SharedPixelBuffer<slint::Rgba8Pixel>) {
        use slint::Model;
        let Some(entry) = self.picks.get_mut(i) else { return };
        entry.1 = Some(thumb);
        if let Some(row) = self.pick_index.iter().position(|x| *x == i) {
            if row < self.pick_rows.row_count() {
                self.pick_rows.set_row_data(row, self.pick_row(i));
            }
        }
    }
}

pub struct SaveJob {
    pub src: PathBuf,
    pub overlay: PathBuf,
    pub size: (u32, u32),
    pub top: u32,
    pub total: u32,
    pub shrink: Option<u32>,
    pub crop: Option<editor::Crop>,
    pub suffix: &'static str,
    pub rot: i32,
}

impl SaveJob {
    pub fn run(self, folder: Option<&Path>) -> Result<convert::Converted, EditError> {
        let result = editor::meme(
            &self.src,
            &self.overlay,
            self.size,
            self.top,
            self.total,
            self.shrink,
            self.crop.as_ref(),
            self.suffix,
            self.rot,
            folder,
        );
        std::fs::remove_file(&self.overlay).ok();
        result
    }
}
