use super::draw;
use super::scene::{Content, Scene};
use super::source::{CropFrame, Source};
use super::style::Rgba;
use tiny_skia::{Pixmap, Transform};

pub const PREVIEW_BOX: (f32, f32) = (1280.0, 480.0);
const BACKGROUND: Rgba = Rgba::rgb(0x0f, 0x14, 0x1d);
const SHADE: Rgba = Rgba { r: 0, g: 0, b: 0, a: 150 };
const THIRDS: Rgba = Rgba { r: 255, g: 255, b: 255, a: 90 };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x0: f32,
    pub y0: f32,
    pub w: f32,
    pub h: f32,
    pub scale: f32,
}

impl View {
    pub fn of(scene: &Scene, crop: Option<&CropFrame>) -> View {
        let (x0, y0, w, h) = match crop {
            Some(f) => {
                let m = f.pin_size();
                (-m, -m, f.w + 2.0 * m, f.h + 2.0 * m)
            }
            None => (0.0, 0.0, scene.size.0 as f32, scene.total_h() as f32),
        };
        let scale = (PREVIEW_BOX.0 / w.max(1.0)).min(PREVIEW_BOX.1 / h.max(1.0));
        View { x0, y0, w, h, scale }
    }

    pub fn pixels(&self) -> (u32, u32) {
        ((self.w * self.scale).ceil().max(1.0) as u32, (self.h * self.scale).ceil().max(1.0) as u32)
    }

    pub fn transform(&self) -> Transform {
        Transform::from_scale(self.scale, self.scale).pre_translate(-self.x0, -self.y0)
    }

    pub fn picture_area(&self, scene: &Scene, crop: Option<&CropFrame>) -> (f32, f32, u32, u32) {
        let (x, y, w, h) = match crop {
            Some(f) => (0.0, 0.0, f.w, f.h),
            None => (0.0, scene.top_h as f32, scene.size.0 as f32, scene.size.1 as f32),
        };
        let px = |v: f32| (v * self.scale).round().max(1.0) as u32;
        ((x - self.x0) * self.scale, (y - self.y0) * self.scale, px(w), px(h))
    }
}

pub fn overlay(pix: &mut Pixmap, scene: &Scene, ts: Transform) {
    let w = scene.size.0 as f32;
    for (at, bar) in scene.bars.iter().enumerate() {
        if bar.h == 0 {
            continue;
        }
        let y = if at == 0 { 0.0 } else { (scene.top_h + scene.size.1) as f32 };
        draw::rect(pix, 0.0, y, w, bar.h as f32, scene.bar_fill(), ts);
        if let Some(look) = &bar.look {
            draw::text(pix, &bar.shape, look, bar.px, ts.pre_translate(bar.x, bar.y));
        }
    }
    for item in &scene.items {
        let at = ts.pre_translate(item.x, item.y);
        match &item.content {
            Content::Text(t) => draw::text(pix, &t.shape, &t.look, t.px as f32, at),
            Content::Image(i) => draw::image(pix, &i.pix, at.pre_scale(i.scale, i.scale)),
        }
    }
}

pub fn overlay_image(scene: &Scene) -> Option<image::RgbaImage> {
    let mut pix = Pixmap::new(scene.size.0.max(1), scene.total_h().max(1))?;
    overlay(&mut pix, scene, Transform::identity());
    Some(draw::to_rgba(&pix))
}

pub fn preview(scene: &Scene, crop: Option<&CropFrame>, bg: Option<&Pixmap>) -> Option<Pixmap> {
    let view = View::of(scene, crop);
    let (pw, ph) = view.pixels();
    let mut pix = Pixmap::new(pw, ph)?;
    pix.fill(BACKGROUND.skia());
    if let Some(bg) = bg {
        let (x, y, _, _) = view.picture_area(scene, crop);
        draw::image(&mut pix, bg, Transform::from_translate(x.round(), y.round()));
    }
    let ts = view.transform();
    match crop {
        Some(frame) => crop_frame(&mut pix, frame, ts),
        None => {
            overlay(&mut pix, scene, ts);
            for item in scene.items.iter().filter(|i| scene.selected.contains(&i.id)) {
                let b = item.bounds();
                draw::dashed(&mut pix, b.x, b.y, b.w, b.h, view.scale, ts);
            }
        }
    }
    Some(pix)
}

fn crop_frame(pix: &mut Pixmap, f: &CropFrame, ts: Transform) {
    let r = f.rect;
    draw::rect(pix, 0.0, 0.0, f.w, r.top, SHADE, ts);
    draw::rect(pix, 0.0, r.bottom, f.w, f.h - r.bottom, SHADE, ts);
    draw::rect(pix, 0.0, r.top, r.left, r.bottom - r.top, SHADE, ts);
    draw::rect(pix, r.right, r.top, f.w - r.right, r.bottom - r.top, SHADE, ts);
    let pin = f.pin_size();
    let (rw, rh) = (r.right - r.left, r.bottom - r.top);
    draw::frame(pix, (r.left, r.top, rw, rh), Rgba::WHITE, (pin / 5.0).max(1.5), ts);
    for i in [1.0, 2.0] {
        let x = r.left + rw * i / 3.0;
        let y = r.top + rh * i / 3.0;
        draw::line(pix, (x, r.top), (x, r.bottom), THIRDS, (pin / 10.0).max(1.0), ts);
        draw::line(pix, (r.left, y), (r.right, y), THIRDS, (pin / 10.0).max(1.0), ts);
    }
    for (_, (x, y)) in f.pins() {
        draw::rect(pix, x - pin / 2.0, y - pin / 2.0, pin, pin, Rgba::WHITE, ts);
        draw::frame(pix, (x - pin / 2.0, y - pin / 2.0, pin, pin), draw::SELECT, (pin / 5.0).max(1.5), ts);
    }
}

pub fn picture(frame: &image::RgbaImage, src: &Source, whole: bool, size: (u32, u32)) -> Option<Pixmap> {
    use image::imageops;
    let turned = match src.rot {
        90 => imageops::rotate90(frame),
        180 => imageops::rotate180(frame),
        270 => imageops::rotate270(frame),
        _ => frame.clone(),
    };
    let part = if whole {
        turned
    } else {
        let (sw, sh) = src.src_size;
        let (fx, fy) = (turned.width() as f32 / sw as f32, turned.height() as f32 / sh as f32);
        let (x, y, w, h) = src.crop_box();
        let px = |v: u32, f: f32| (v as f32 * f).round() as u32;
        let (cx, cy) = (px(x, fx).min(turned.width().saturating_sub(1)), px(y, fy).min(turned.height().saturating_sub(1)));
        let cw = px(w, fx).clamp(1, turned.width() - cx);
        let ch = px(h, fy).clamp(1, turned.height() - cy);
        imageops::crop_imm(&turned, cx, cy, cw, ch).to_image()
    };
    let scaled = imageops::resize(&part, size.0.max(1), size.1.max(1), imageops::FilterType::Triangle);
    draw::from_rgba(&scaled)
}
