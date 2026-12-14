use super::style::{Look, Rgba, SOFT_STEPS};
use super::text::Shape;
use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, StrokeDash, Transform,
};

pub const SELECT: Rgba = Rgba::rgb(0x3d, 0x7f, 0xd9);

fn paint(color: Rgba) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(color.skia());
    p.anti_alias = true;
    p
}

fn round_stroke(width: f32) -> Stroke {
    Stroke { width, line_join: LineJoin::Round, line_cap: LineCap::Round, ..Stroke::default() }
}

pub fn text(pix: &mut Pixmap, shape: &Shape, look: &Look, px: f32, ts: Transform) {
    if let Some(path) = &shape.path {
        if look.outline {
            let edge = look.edge_color();
            let (stroke, soft) = (look.stroke(px), look.soft(px));
            if soft > 0.0 {
                let alpha = ((edge.a as f32 * 2.2 / SOFT_STEPS as f32).round() as u8).max(1);
                let glow = paint(edge.with_alpha(alpha));
                for i in (1..=SOFT_STEPS).rev() {
                    let width = stroke * 2.0 + soft * 2.0 * i as f32 / SOFT_STEPS as f32;
                    pix.stroke_path(path, &glow, &round_stroke(width), ts, None);
                }
            }
            if stroke > 0.0 {
                let s = Stroke { width: stroke * 2.0, line_join: LineJoin::Round, ..Stroke::default() };
                pix.stroke_path(path, &paint(edge), &s, ts, None);
            }
        }
        pix.fill_path(path, &paint(look.fill), FillRule::Winding, ts, None);
    }
    for emoji in &shape.emojis {
        image(pix, &emoji.pix, ts.pre_translate(emoji.x, emoji.y));
    }
}

pub fn image(pix: &mut Pixmap, img: &Pixmap, ts: Transform) {
    let quality = tiny_skia::FilterQuality::Bicubic;
    pix.draw_pixmap(0, 0, img.as_ref(), &PixmapPaint { quality, ..PixmapPaint::default() }, ts, None);
}

pub fn rect(pix: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, color: Rgba, ts: Transform) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        pix.fill_rect(r, &paint(color), ts, None);
    }
}

pub fn frame(pix: &mut Pixmap, (x, y, w, h): (f32, f32, f32, f32), color: Rgba, width: f32, ts: Transform) {
    let Some(r) = Rect::from_xywh(x, y, w.max(0.5), h.max(0.5)) else { return };
    let path = PathBuilder::from_rect(r);
    pix.stroke_path(&path, &paint(color), &Stroke { width, ..Stroke::default() }, ts, None);
}

pub fn dashed(pix: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, scale: f32, ts: Transform) {
    let Some(r) = Rect::from_xywh(x, y, w.max(0.5), h.max(0.5)) else { return };
    let path = PathBuilder::from_rect(r);
    let unit = 1.0 / scale.max(0.001);
    let stroke = Stroke { width: 2.0 * unit, dash: StrokeDash::new(vec![6.0 * unit, 4.0 * unit], 0.0), ..Stroke::default() };
    pix.stroke_path(&path, &paint(SELECT), &stroke, ts, None);
}

pub fn line(pix: &mut Pixmap, a: (f32, f32), b: (f32, f32), color: Rgba, width: f32, ts: Transform) {
    let mut pb = PathBuilder::new();
    pb.move_to(a.0, a.1);
    pb.line_to(b.0, b.1);
    if let Some(path) = pb.finish() {
        pix.stroke_path(&path, &paint(color), &Stroke { width, ..Stroke::default() }, ts, None);
    }
}

pub fn from_rgba(img: &image::RgbaImage) -> Option<Pixmap> {
    let mut pix = Pixmap::new(img.width().max(1), img.height().max(1))?;
    for (dst, src) in pix.pixels_mut().iter_mut().zip(img.pixels()) {
        *dst = tiny_skia::ColorU8::from_rgba(src[0], src[1], src[2], src[3]).premultiply();
    }
    Some(pix)
}

pub fn to_rgba(pix: &Pixmap) -> image::RgbaImage {
    let raw: Vec<u8> = pix
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    image::RgbaImage::from_raw(pix.width(), pix.height(), raw).unwrap_or_default()
}

pub fn to_slint(pix: &Pixmap) -> slint::Image {
    let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(pix.data(), pix.width(), pix.height());
    slint::Image::from_rgba8_premultiplied(buffer)
}
