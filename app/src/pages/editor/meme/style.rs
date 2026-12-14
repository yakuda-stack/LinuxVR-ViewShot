use serde_json::{json, Value};

pub const EDGE_WIDTH: (i32, i32, i32) = (0, 30, 10);
pub const EDGE_SOFT: (i32, i32, i32) = (0, 60, 0);
pub const SOFT_STEPS: u32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const WHITE: Rgba = Rgba::rgb(255, 255, 255);
    pub const BLACK: Rgba = Rgba::rgb(0, 0, 0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
        Rgba { r, g, b, a: 255 }
    }

    pub fn parse(text: &str) -> Option<Rgba> {
        let hex = text.trim().strip_prefix('#')?;
        let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
        match hex.len() {
            6 => Some(Rgba { r: byte(0)?, g: byte(2)?, b: byte(4)?, a: 255 }),
            8 => Some(Rgba { a: byte(0)?, r: byte(2)?, g: byte(4)?, b: byte(6)? }),
            _ => None,
        }
    }

    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", self.a, self.r, self.g, self.b)
    }

    pub fn lightness(&self) -> u8 {
        let max = self.r.max(self.g).max(self.b) as u16;
        let min = self.r.min(self.g).min(self.b) as u16;
        ((max + min) / 2) as u8
    }

    pub fn auto_edge(&self) -> Rgba {
        if self.lightness() > 110 {
            Rgba::BLACK
        } else {
            Rgba::WHITE
        }
    }

    pub fn with_alpha(self, a: u8) -> Rgba {
        Rgba { a, ..self }
    }

    pub fn skia(&self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }

    pub fn slint(&self) -> slint::Color {
        slint::Color::from_argb_u8(self.a, self.r, self.g, self.b)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    pub outline: bool,
    pub fill: Option<Rgba>,
    pub edge: Option<Rgba>,
    pub width: i32,
    pub soft: i32,
}

impl TextStyle {
    pub fn bar() -> TextStyle {
        TextStyle { outline: false, fill: None, edge: None, width: EDGE_WIDTH.2, soft: EDGE_SOFT.2 }
    }

    pub fn text() -> TextStyle {
        TextStyle { outline: true, ..TextStyle::bar() }
    }

    pub fn from_json(value: Option<&Value>, base: TextStyle) -> TextStyle {
        let Some(map) = value.and_then(Value::as_object) else { return base };
        let color = |key: &str, old: Option<Rgba>| match map.get(key) {
            Some(Value::String(text)) => Rgba::parse(text),
            Some(Value::Null) => None,
            _ => old,
        };
        let int = |key: &str, old: i32, (lo, hi, _): (i32, i32, i32)| {
            map.get(key).and_then(Value::as_f64).map(|v| (v as i32).clamp(lo, hi)).unwrap_or(old)
        };
        TextStyle {
            outline: map.get("outline").map(|v| viewshot_core::settings::truthy(Some(v))).unwrap_or(base.outline),
            fill: color("fill", base.fill),
            edge: color("edge", base.edge),
            width: int("width", base.width, EDGE_WIDTH),
            soft: int("soft", base.soft, EDGE_SOFT),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "outline": self.outline,
            "fill": self.fill.map(|c| c.hex()),
            "edge": self.edge.map(|c| c.hex()),
            "width": self.width,
            "soft": self.soft,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub fill: Rgba,
    pub outline: bool,
    pub edge: Option<Rgba>,
    pub width: i32,
    pub soft: i32,
}

impl Look {
    pub fn new(style: &TextStyle, auto_fill: Rgba) -> Look {
        Look {
            fill: style.fill.unwrap_or(auto_fill),
            outline: style.outline,
            edge: style.edge,
            width: style.width,
            soft: style.soft,
        }
    }

    pub fn style(&self, auto_fill: Rgba) -> TextStyle {
        TextStyle {
            outline: self.outline,
            fill: (self.fill != auto_fill).then_some(self.fill),
            edge: self.edge,
            width: self.width,
            soft: self.soft,
        }
    }

    pub fn stroke(&self, px: f32) -> f32 {
        if self.width <= 0 {
            0.0
        } else {
            (px * self.width as f32 / 100.0).max(1.0)
        }
    }

    pub fn soft(&self, px: f32) -> f32 {
        px * self.soft as f32 / 100.0
    }

    pub fn margin(&self, px: f32) -> f32 {
        (self.stroke(px) + self.soft(px)).max(2.0)
    }

    pub fn edge_color(&self) -> Rgba {
        self.edge.unwrap_or_else(|| self.fill.auto_edge())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_round_trip_qt_hex() {
        let c = Rgba::parse("#80ff0000").unwrap();
        assert_eq!(c, Rgba { r: 255, g: 0, b: 0, a: 128 });
        assert_eq!(c.hex(), "#80ff0000");
        assert_eq!(Rgba::parse("#00ff00").unwrap().a, 255);
        assert_eq!(Rgba::WHITE.auto_edge(), Rgba::BLACK);
        assert_eq!(Rgba::rgb(20, 20, 200).auto_edge(), Rgba::WHITE);
    }

    #[test]
    fn style_json_and_look() {
        let style = TextStyle::from_json(Some(&json!({"outline": true, "fill": "#ffff0000", "width": 99})), TextStyle::bar());
        assert!(style.outline);
        assert_eq!(style.width, 30);
        assert_eq!(style.fill, Some(Rgba::rgb(255, 0, 0)));
        let look = Look::new(&style, Rgba::WHITE);
        assert_eq!(look.style(Rgba::WHITE), style);
        assert_eq!(Look::new(&TextStyle::text(), Rgba::WHITE).style(Rgba::WHITE).fill, None);
        assert_eq!(look.stroke(100.0), 30.0);
        assert_eq!(TextStyle::from_json(Some(&style.to_json()), TextStyle::text()), style);
    }
}
