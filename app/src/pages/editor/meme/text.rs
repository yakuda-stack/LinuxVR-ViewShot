use cosmic_text::{
    fontdb, Attrs, Buffer, CacheKey, Command, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent, Weight,
    Wrap,
};
use tiny_skia::{Path, PathBuilder, Pixmap};

pub const LINE: f32 = 1.2;
const ITALIC_SKEW: f32 = 0.249;
const WEIGHTS: [(u16, &str); 9] = [
    (100, "Thin"),
    (200, "ExtraLight"),
    (300, "Light"),
    (400, "Regular"),
    (500, "Medium"),
    (600, "SemiBold"),
    (700, "Bold"),
    (800, "ExtraBold"),
    (900, "Black"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub family: String,
    pub weight: u16,
    pub italic: bool,
}

impl Font {
    pub fn new(family: &str, style: &str) -> Font {
        let lower = style.to_lowercase().replace([' ', '-'], "");
        let weight = WEIGHTS
            .iter()
            .rev()
            .find(|(_, name)| lower.starts_with(&name.to_lowercase()))
            .map(|(w, _)| *w)
            .or_else(|| (lower.starts_with("heavy")).then_some(900))
            .unwrap_or(400);
        Font { family: family.to_string(), weight, italic: lower.contains("italic") || lower.contains("oblique") }
    }
}

pub fn style_name(weight: u16, italic: bool) -> String {
    let name = WEIGHTS.iter().min_by_key(|(w, _)| w.abs_diff(weight)).map(|(_, n)| *n).unwrap_or("Regular");
    match (italic, name) {
        (true, "Regular") => "Italic".to_string(),
        (true, _) => format!("{name} Italic"),
        _ => name.to_string(),
    }
}

pub struct Emoji {
    pub pix: Pixmap,
    pub x: f32,
    pub y: f32,
}

#[derive(Default)]
pub struct Shape {
    pub w: f32,
    pub h: f32,
    pub path: Option<Path>,
    pub emojis: Vec<Emoji>,
}

pub struct TextEngine {
    pub system: FontSystem,
    cache: SwashCache,
}

impl TextEngine {
    pub fn new() -> TextEngine {
        TextEngine { system: FontSystem::new(), cache: SwashCache::new() }
    }

    pub fn from_system(system: FontSystem) -> TextEngine {
        TextEngine { system, cache: SwashCache::new() }
    }

    pub fn families(&self) -> Vec<String> {
        let mut list: Vec<String> =
            self.system.db().faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).collect();
        list.sort_by_key(|n| n.to_lowercase());
        list.dedup();
        list
    }

    pub fn styles(&self, family: &str) -> Vec<String> {
        let mut found: Vec<(bool, u16)> = self
            .system
            .db()
            .faces()
            .filter(|f| f.families.first().is_some_and(|(n, _)| n == family))
            .map(|f| (f.style != fontdb::Style::Normal, f.weight.0))
            .collect();
        found.sort();
        let mut names: Vec<String> = found.into_iter().map(|(italic, w)| style_name(w, italic)).collect();
        names.dedup();
        names
    }

    pub fn sans(&self) -> String {
        self.system.db().family_name(&fontdb::Family::SansSerif).to_string()
    }

    pub fn load_files(&mut self, files: &[std::path::PathBuf]) {
        for file in files {
            self.system.db_mut().load_font_file(file).ok();
        }
    }

    pub fn shape(&mut self, text: &str, font: &Font, px: f32, wrap: Option<f32>) -> Shape {
        let line_h = px * LINE;
        let mut buf = Buffer::new(&mut self.system, Metrics::new(px, line_h));
        buf.set_wrap(&mut self.system, if wrap.is_some() { Wrap::WordOrGlyph } else { Wrap::None });
        buf.set_size(&mut self.system, wrap, None);
        let style = if font.italic { cosmic_text::Style::Italic } else { cosmic_text::Style::Normal };
        let attrs = Attrs::new().family(Family::Name(&font.family)).weight(Weight(font.weight)).style(style);
        buf.set_text(&mut self.system, text, &attrs, Shaping::Advanced);
        buf.shape_until_scroll(&mut self.system, false);
        let runs: Vec<_> = buf.layout_runs().collect();
        let widest = runs.iter().map(|r| r.line_w).fold(0.0, f32::max);
        let full = wrap.unwrap_or(widest);
        let mut pb = PathBuilder::new();
        let mut emojis = Vec::new();
        for run in &runs {
            let dx = (full - run.line_w) / 2.0;
            for g in run.glyphs {
                let ox = dx + g.x + g.font_size * g.x_offset;
                let oy = run.line_y + g.y - g.font_size * g.y_offset;
                let (key, _, _) = CacheKey::new(g.font_id, g.glyph_id, g.font_size, (0.0, 0.0), g.cache_key_flags);
                let skew = if g.cache_key_flags.is_empty() { 0.0 } else { ITALIC_SKEW };
                let drawn = match self.cache.get_outline_commands(&mut self.system, key) {
                    Some(cmds) if !cmds.is_empty() => {
                        add_outline(&mut pb, cmds, ox, oy, skew);
                        true
                    }
                    _ => false,
                };
                if !drawn {
                    if let Some(emoji) = self.bitmap(key, ox, oy) {
                        emojis.push(emoji);
                    }
                }
            }
        }
        let lines = runs.len().max(1) as f32;
        Shape { w: full.max(1.0), h: line_h * lines, path: pb.finish(), emojis }
    }

    fn bitmap(&mut self, key: CacheKey, x: f32, y: f32) -> Option<Emoji> {
        let image = self.cache.get_image(&mut self.system, key).as_ref()?;
        if image.content != SwashContent::Color || image.placement.width == 0 || image.placement.height == 0 {
            return None;
        }
        let (w, h) = (image.placement.width, image.placement.height);
        let mut pix = Pixmap::new(w, h)?;
        // for (dst, src) in pix.pixels_mut().iter_mut().zip(image.data.chunks_exact(4)) {
        for (dst, src) in pix.pixels_mut().iter_mut().zip(image.data.as_chunks::<4>().0) {
            *dst = tiny_skia::ColorU8::from_rgba(src[0], src[1], src[2], src[3]).premultiply();
        }
        Some(Emoji { pix, x: x + image.placement.left as f32, y: y - image.placement.top as f32 })
    }
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn add_outline(pb: &mut PathBuilder, cmds: &[Command], ox: f32, oy: f32, skew: f32) {
    let at = |x: f32, y: f32| (ox + x + y * skew, oy - y);
    for cmd in cmds {
        match *cmd {
            Command::MoveTo(p) => {
                let (x, y) = at(p.x, p.y);
                pb.move_to(x, y);
            }
            Command::LineTo(p) => {
                let (x, y) = at(p.x, p.y);
                pb.line_to(x, y);
            }
            Command::QuadTo(c, p) => {
                let ((cx, cy), (x, y)) = (at(c.x, c.y), at(p.x, p.y));
                pb.quad_to(cx, cy, x, y);
            }
            Command::CurveTo(c1, c2, p) => {
                let ((ax, ay), (bx, by), (x, y)) = (at(c1.x, c1.y), at(c2.x, c2.y), at(p.x, p.y));
                pb.cubic_to(ax, ay, bx, by, x, y);
            }
            Command::Close => pb.close(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_names_parse_both_ways() {
        assert_eq!(Font::new("X", "Bold Italic"), Font { family: "X".into(), weight: 700, italic: true });
        assert_eq!(Font::new("X", "ExtraBold").weight, 800);
        assert_eq!(Font::new("X", "Regular").weight, 400);
        assert_eq!(Font::new("X", "Heavy").weight, 900);
        assert_eq!(style_name(400, true), "Italic");
        assert_eq!(style_name(700, false), "Bold");
    }

    #[test]
    fn shapes_wrap_and_center() {
        let mut eng = TextEngine::new();
        let font = Font::new(&eng.sans(), "Regular");
        let one = eng.shape("HELLO WORLD", &font, 40.0, None);
        assert!(one.w > 100.0 && one.path.is_some());
        assert_eq!(one.h, 48.0);
        let wrapped = eng.shape("HELLO WORLD", &font, 40.0, Some(one.w * 0.7));
        assert_eq!(wrapped.w, one.w * 0.7);
        assert_eq!(wrapped.h, 96.0);
        let empty = eng.shape("", &font, 40.0, None);
        assert!(empty.path.is_none() && empty.h > 0.0);
        let bounds = one.path.unwrap().bounds();
        assert!(bounds.top() >= 0.0 && bounds.bottom() <= one.h + 1.0);
    }
}
