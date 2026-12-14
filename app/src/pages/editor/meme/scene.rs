use super::style::{Look, Rgba, TextStyle};
use super::text::{Font, Shape, TextEngine};
use tiny_skia::Pixmap;

pub const BAR_MIN: f32 = 0.12;
pub const BAR_PAD: f32 = 0.35;
pub const IMAGE_SIZE: f32 = 0.25;
pub const WHEEL_STEP: f32 = 1.1;
pub const PLACE_MARGIN: f32 = 0.04;
pub const SIZE_RANGE: (i32, i32) = (3, 40);
const MIN_PX: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bar {
    None,
    Top,
    Bottom,
    Both,
}

impl Bar {
    pub const ALL: [Bar; 4] = [Bar::None, Bar::Top, Bar::Bottom, Bar::Both];

    pub fn key(self) -> &'static str {
        match self {
            Bar::None => "none",
            Bar::Top => "top",
            Bar::Bottom => "bottom",
            Bar::Both => "both",
        }
    }

    pub fn from_key(key: &str) -> Bar {
        Bar::ALL.into_iter().find(|b| b.key() == key).unwrap_or(Bar::Top)
    }

    pub fn shows(self, at: usize) -> bool {
        self == Bar::Both || (at == 0 && self == Bar::Top) || (at == 1 && self == Bar::Bottom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Bounds {
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x <= self.x + self.w && y <= self.y + self.h
    }
}

#[derive(Default)]
pub struct BarText {
    pub text: String,
    pub pct: i32,
    pub style: Option<TextStyle>,
    pub look: Option<Look>,
    pub shape: Shape,
    pub px: f32,
    pub x: f32,
    pub y: f32,
    pub h: u32,
}

pub struct TextItem {
    pub text: String,
    pub px: i32,
    pub look: Look,
    pub shape: Shape,
}

pub struct ImageItem {
    pub pix: Pixmap,
    pub scale: f32,
}

pub enum Content {
    Text(TextItem),
    Image(ImageItem),
}

pub struct Item {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub content: Content,
}

impl Item {
    pub fn bounds(&self) -> Bounds {
        match &self.content {
            Content::Text(t) => {
                let m = t.look.margin(t.px as f32);
                Bounds { x: self.x - m, y: self.y - m, w: t.shape.w + 2.0 * m, h: t.shape.h + 2.0 * m }
            }
            Content::Image(i) => Bounds {
                x: self.x,
                y: self.y,
                w: i.pix.width() as f32 * i.scale,
                h: i.pix.height() as f32 * i.scale,
            },
        }
    }

    pub fn text(&self) -> Option<&TextItem> {
        match &self.content {
            Content::Text(t) => Some(t),
            Content::Image(_) => None,
        }
    }
}

pub struct Scene {
    pub size: (u32, u32),
    pub top_h: u32,
    pub bottom_h: u32,
    pub bar: Bar,
    pub black: bool,
    pub bars: [BarText; 2],
    pub items: Vec<Item>,
    pub selected: Vec<u64>,
    pub current: Option<u64>,
    pub font: Font,
    next_id: u64,
}

impl Scene {
    pub fn new(font: Font) -> Scene {
        Scene {
            size: (480, 270),
            top_h: 0,
            bottom_h: 0,
            bar: Bar::Top,
            black: false,
            bars: Default::default(),
            items: Vec::new(),
            selected: Vec::new(),
            current: None,
            font,
            next_id: 1,
        }
    }

    pub fn total_h(&self) -> u32 {
        self.top_h + self.size.1 + self.bottom_h
    }

    pub fn bar_fill(&self) -> Rgba {
        if self.black {
            Rgba::BLACK
        } else {
            Rgba::WHITE
        }
    }

    pub fn bar_auto_text(&self) -> Rgba {
        if self.black {
            Rgba::WHITE
        } else {
            Rgba::BLACK
        }
    }

    pub fn px_of(&self, pct: i32) -> i32 {
        (self.size.0 as f32 * pct as f32 / 100.0).round() as i32
    }

    pub fn pct_of(&self, px: i32) -> i32 {
        (px as f32 * 100.0 / self.size.0.max(1) as f32).round() as i32
    }

    pub fn relayout(&mut self, eng: &mut TextEngine) {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let auto = self.bar_auto_text();
        let mut heights = [0u32; 2];
        for (at, height) in heights.iter_mut().enumerate() {
            let font = self.font.clone();
            let bar = &mut self.bars[at];
            let style = bar.style.clone().unwrap_or_else(TextStyle::bar);
            let px = (w * bar.pct as f32 / 100.0).round();
            let edge = if style.outline { px * (style.width + style.soft) as f32 / 100.0 } else { 0.0 };
            let pad = (px * BAR_PAD + edge).round();
            let size = px.max(MIN_PX as f32);
            bar.shape = eng.shape(&bar.text, &font, size, Some((w - 2.0 * pad).max(10.0)));
            bar.look = Some(Look::new(&style, auto));
            bar.px = size;
            bar.x = pad;
            if self.bar.shows(at) {
                let need = (bar.shape.h.round() + 2.0 * pad) as u32;
                let bar_h = need.max((h * BAR_MIN).round() as u32);
                *height = bar_h + bar_h % 2;
            }
        }
        let delta = heights[0] as f32 - self.top_h as f32;
        if delta != 0.0 {
            for item in &mut self.items {
                item.y += delta;
            }
        }
        self.top_h = heights[0];
        self.bottom_h = heights[1];
        let starts = [0.0, (self.top_h + self.size.1) as f32];
        for (at, bar) in self.bars.iter_mut().enumerate() {
            bar.h = heights[at];
            bar.y = starts[at] + (heights[at] as f32 - bar.shape.h) / 2.0;
        }
    }

    fn item(&self, id: u64) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    fn item_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn has(&self, id: Option<u64>) -> bool {
        id.is_some_and(|id| self.item(id).is_some())
    }

    fn keep_center(&mut self, id: u64, change: impl FnOnce(&mut Item)) {
        let Some(item) = self.item_mut(id) else { return };
        let before = item.bounds().center();
        change(item);
        let now = item.bounds().center();
        item.x += before.0 - now.0;
        item.y += before.1 - now.1;
    }

    fn reshape(item: &mut Item, eng: &mut TextEngine, font: &Font) {
        if let Content::Text(t) = &mut item.content {
            t.shape = eng.shape(&t.text, font, t.px as f32, None);
        }
    }

    pub fn set_text(&mut self, eng: &mut TextEngine, id: u64, text: &str) {
        let font = self.font.clone();
        self.keep_center(id, |item| {
            if let Content::Text(t) = &mut item.content {
                t.text = text.to_string();
            }
            Scene::reshape(item, eng, &font);
        });
    }

    pub fn set_look(&mut self, eng: &mut TextEngine, id: u64, look: Look) {
        let font = self.font.clone();
        self.keep_center(id, |item| {
            if let Content::Text(t) = &mut item.content {
                t.look = look;
            }
            Scene::reshape(item, eng, &font);
        });
    }

    pub fn refont(&mut self, eng: &mut TextEngine) {
        let font = self.font.clone();
        for item in &mut self.items {
            Scene::reshape(item, eng, &font);
        }
    }

    pub fn resize(&mut self, eng: &mut TextEngine, id: u64, factor: f32) {
        let font = self.font.clone();
        self.keep_center(id, |item| match &mut item.content {
            Content::Text(t) => {
                t.px = ((t.px as f32 * factor).round() as i32).max(MIN_PX);
                Scene::reshape(item, eng, &font);
            }
            Content::Image(i) => i.scale = (i.scale * factor).max(0.01),
        });
    }

    pub fn set_px(&mut self, eng: &mut TextEngine, id: u64, px: i32) {
        let Some(old) = self.item(id).and_then(Item::text).map(|t| t.px) else { return };
        if old != px {
            self.resize(eng, id, px as f32 / old.max(1) as f32);
        }
    }

    pub fn add_text(&mut self, eng: &mut TextEngine, text: &str, pct: i32, style: &TextStyle) -> u64 {
        let px = self.px_of(pct).max(MIN_PX);
        let look = Look::new(style, Rgba::WHITE);
        let shape = eng.shape(text, &self.font, px as f32, None);
        let id = self.add_item(Content::Text(TextItem { text: text.to_string(), px, look, shape }));
        self.current = Some(id);
        self.place(2, 1, &[id]);
        id
    }

    pub fn add_image(&mut self, pix: Pixmap) -> u64 {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let scale = w * IMAGE_SIZE / pix.width().max(1) as f32;
        let (iw, ih) = (pix.width() as f32 * scale, pix.height() as f32 * scale);
        let top = self.top_h as f32;
        let id = self.add_item(Content::Image(ImageItem { pix, scale }));
        self.move_by(id, (w - iw) / 2.0, top + (h - ih) / 2.0);
        id
    }

    fn add_item(&mut self, content: Content) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Item { id, x: 0.0, y: 0.0, content });
        self.selected = vec![id];
        id
    }

    pub fn targets(&self) -> Vec<u64> {
        if !self.selected.is_empty() {
            return self.selected.clone();
        }
        self.current.filter(|id| self.item(*id).is_some()).into_iter().collect()
    }

    pub fn target_texts(&self) -> Vec<u64> {
        let texts: Vec<u64> =
            self.selected.iter().copied().filter(|id| self.item(*id).is_some_and(|i| i.text().is_some())).collect();
        if texts.is_empty() {
            return self.current.filter(|id| self.item(*id).is_some()).into_iter().collect();
        }
        texts
    }

    pub fn place(&mut self, row: usize, col: usize, ids: &[u64]) {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let margin = w * PLACE_MARGIN;
        let top = self.top_h as f32;
        for id in ids {
            let Some(item) = self.item_mut(*id) else { continue };
            let b = item.bounds();
            let x = [margin, (w - b.w) / 2.0, w - margin - b.w][col.min(2)];
            let y = top + [margin, (h - b.h) / 2.0, h - margin - b.h][row.min(2)];
            item.x += x - b.x;
            item.y += y - b.y;
        }
    }

    pub fn move_by(&mut self, id: u64, dx: f32, dy: f32) {
        if let Some(item) = self.item_mut(id) {
            item.x += dx;
            item.y += dy;
        }
    }

    pub fn item_at(&self, x: f32, y: f32) -> Option<u64> {
        self.items.iter().rev().find(|i| i.bounds().contains(x, y)).map(|i| i.id)
    }

    pub fn is_text(&self, id: u64) -> bool {
        self.item(id).is_some_and(|i| i.text().is_some())
    }

    pub fn text_of(&self, id: u64) -> Option<(String, i32)> {
        self.item(id).and_then(Item::text).map(|t| (t.text.clone(), self.pct_of(t.px)))
    }

    pub fn look_of(&self, id: u64) -> Option<Look> {
        self.item(id).and_then(Item::text).map(|t| t.look.clone())
    }

    pub fn remove(&mut self, ids: &[u64]) -> bool {
        let had_current = self.current.is_some_and(|c| ids.contains(&c));
        self.items.retain(|i| !ids.contains(&i.id));
        self.selected.retain(|id| !ids.contains(id));
        had_current
    }

    pub fn scale_positions(&mut self, eng: &mut TextEngine, factor: f32) {
        let ids: Vec<u64> = self.items.iter().map(|i| i.id).collect();
        for item in &mut self.items {
            item.x *= factor;
            item.y *= factor;
        }
        for id in ids {
            self.resize(eng, id, factor);
        }
    }

    pub fn move_items(&mut self, eng: &mut TextEngine, old: (u32, u32)) {
        let fx = self.size.0 as f32 / old.0.max(1) as f32;
        let fy = self.size.1 as f32 / old.1.max(1) as f32;
        if (fx - 1.0).abs() < 1e-6 && (fy - 1.0).abs() < 1e-6 {
            return;
        }
        let top = self.top_h as f32;
        let ids: Vec<u64> = self.items.iter().map(|i| i.id).collect();
        for id in ids {
            let Some(c) = self.item(id).map(|i| i.bounds().center()) else { continue };
            self.resize(eng, id, fx);
            let Some(now) = self.item(id).map(|i| i.bounds().center()) else { continue };
            self.move_by(id, c.0 * fx - now.0, top + (c.1 - top) * fy - now.1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(eng: &TextEngine) -> Scene {
        let mut s = Scene::new(Font::new(&eng.sans(), "Bold"));
        s.size = (640, 360);
        s.bars[0].pct = 9;
        s.bars[1].pct = 9;
        s
    }

    #[test]
    fn bars_grow_with_text_and_items_follow() {
        let mut eng = TextEngine::new();
        let mut s = scene(&eng);
        s.bar = Bar::Top;
        s.relayout(&mut eng);
        assert_eq!(s.top_h, 110);
        assert_eq!(s.bottom_h, 0);
        let id = s.add_text(&mut eng, "HI", 10, &TextStyle::text());
        let y0 = s.items[0].y;
        s.bars[0].text = "a very long top text that wraps over several lines for sure yes".into();
        s.relayout(&mut eng);
        assert!(s.top_h > 200 && s.top_h.is_multiple_of(2));
        assert!(s.items[0].y > y0);
        s.bar = Bar::Both;
        s.relayout(&mut eng);
        assert!(s.bottom_h > 0);
        assert_eq!(s.total_h(), s.top_h + 360 + s.bottom_h);
        assert_eq!(s.current, Some(id));
    }

    #[test]
    fn place_resize_and_remove() {
        let mut eng = TextEngine::new();
        let mut s = scene(&eng);
        s.bar = Bar::None;
        s.relayout(&mut eng);
        let id = s.add_text(&mut eng, "MEME", 10, &TextStyle::text());
        let b = s.items[0].bounds();
        assert!(((b.x + b.w / 2.0) - 320.0).abs() < 0.5);
        assert!((b.y + b.h - (360.0 - 640.0 * PLACE_MARGIN)).abs() < 0.5);
        s.place(0, 0, &[id]);
        let b = s.items[0].bounds();
        assert!((b.x - 25.6).abs() < 0.01 && (b.y - 25.6).abs() < 0.01);
        let c = b.center();
        s.resize(&mut eng, id, WHEEL_STEP);
        assert_eq!(s.items[0].text().unwrap().px, 70);
        let c2 = s.items[0].bounds().center();
        assert!((c.0 - c2.0).abs() < 0.01 && (c.1 - c2.1).abs() < 0.01);
        assert_eq!(s.item_at(c.0, c.1), Some(id));
        assert_eq!(s.item_at(600.0, 350.0), None);
        let img = s.add_image(Pixmap::new(100, 50).unwrap());
        assert_eq!(s.items[1].bounds().w, 160.0);
        assert_eq!(s.item_at(320.0, 180.0), Some(img));
        assert!(!s.remove(&[img]));
        assert!(s.remove(&[id]));
        assert!(s.items.is_empty());
    }

    #[test]
    fn move_items_keeps_relative_spot() {
        let mut eng = TextEngine::new();
        let mut s = scene(&eng);
        s.bar = Bar::None;
        s.relayout(&mut eng);
        let id = s.add_image(Pixmap::new(64, 64).unwrap());
        s.place(0, 2, &[id]);
        let before = s.items[0].bounds().center();
        s.size = (320, 180);
        s.move_items(&mut eng, (640, 360));
        let after = s.items[0].bounds().center();
        assert!((after.0 - before.0 / 2.0).abs() < 0.01 && (after.1 - before.1 / 2.0).abs() < 0.01);
    }
}
