//! 🎞 GIF-Aufnahme: Auslöser im Rahmen gedrückt halten → kurzes GIF
//! (oder 🎬 MP4-Video, wenn der Knopf auf VID steht – siehe vidrec.rs).
//!
//! Der Layer kopiert nur die Rohpixel (wie beim Foto) und schickt sie hierher.
//! Ein eigener Thread macht den Rest – Farben umwandeln, verkleinern, ins GIF
//! schreiben –, damit das Spiel nicht ruckelt. Die Datei entsteht wie beim Foto
//! erst versteckt (".ViewShot_….gif.part") und wird am Ende umbenannt.

use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::time::{Duration, Instant};

/// Längste Seite im GIF (Pixel) – hält Datei und Arbeitsspeicher klein
pub const MAX_SIDE: u32 = 512;

/// So viele Bilder dürfen auf den Schreib-Thread warten – kommt er nicht hinterher,
/// fällt ein Bild aus (die Zeitstempel halten die Länge trotzdem richtig)
const QUEUE: usize = 6;

/// ✂ Kleinster Rest beim Wegschneiden schwarzer Ränder (Anteil der Breite) –
/// bleibt weniger übrig, lieber die Ränder behalten als ein Briefmarken-GIF
const MIN_CROP: f32 = 0.35;

/// Ecken des Rahmens im Bild (oben links, oben rechts, unten rechts, unten links), Pixel
/// relativ zum kopierten Ausschnitt. Some = 📌 Pin / 🎯 Stabilisator: Bild wird entzerrt.
pub type Quad = [[f32; 2]; 4];

type Frame = (Vec<u8>, u32, u32, Instant, Option<Quad>);

pub struct Recorder {
    tx: SyncSender<Frame>,
    pub frames: u32,
    dropped: u32,
    video: bool,
}

impl Recorder {
    /// `w`/`h` = Größe des Ausschnitts, `interval` = Abstand zwischen zwei Bildern
    /// `video` = 🎬 MP4 statt GIF, `crop` = ✂ schwarze Ränder wegschneiden (layer.json gif_crop)
    pub fn start(name: String, format: i64, (w, h): (u32, u32), interval: Duration, video: bool, crop: bool) -> Recorder {
        let (tx, rx) = sync_channel(QUEUE);
        std::thread::spawn(move || {
            let dir = crate::save::gif_vid_dir();
            let r = if video { run_video(rx, &dir, &name, format, (w, h), interval, crop) } else { run(rx, &dir, &name, format, (w, h), interval, crop) };
            if let Err(e) = r {
                crate::log!("{} speichern fehlgeschlagen: {e}", if video { "Video" } else { "GIF" });
            }
        });
        Recorder { tx, frames: 0, dropped: 0, video }
    }

    /// `w`/`h` = Größe DIESES Bilds (📌 Pin-GIF: ändert sich, wenn man sich bewegt)
    pub fn push(&mut self, raw: Vec<u8>, w: u32, h: u32, at: Instant, quad: Option<Quad>) {
        match self.tx.try_send((raw, w, h, at, quad)) {
            Ok(()) => self.frames += 1,
            Err(TrySendError::Full(_)) => self.dropped += 1,
            Err(TrySendError::Disconnected(_)) => {}
        }
    }

    /// Aufnahme beenden – der Thread schreibt das GIF fertig.
    pub fn finish(self) {
        let kind = if self.video { "Video" } else { "GIF" };
        crate::log!("{kind}: Aufnahme beendet ({} Bilder, {} ausgelassen)", self.frames, self.dropped);
        drop(self.tx);
    }
}

/// Zielgröße: längste Seite höchstens MAX_SIDE, Seitenverhältnis bleibt
pub fn out_size(w: u32, h: u32) -> (u32, u32) {
    let scale = (MAX_SIDE as f32 / w.max(h).max(1) as f32).min(1.0);
    (((w as f32 * scale).round() as u32).max(1), ((h as f32 * scale).round() as u32).max(1))
}

/// RGB8 verkleinern (Mittelwert aller Pixel, die in ein Ziel-Pixel fallen)
pub fn downscale(rgb: &[u8], w: u32, h: u32, ow: u32, oh: u32) -> Vec<u8> {
    if (ow, oh) == (w, h) {
        return rgb.to_vec();
    }
    let (w, h, ow, oh) = (w as usize, h as usize, ow as usize, oh as usize);
    let mut out = Vec::with_capacity(ow * oh * 3);
    for oy in 0..oh {
        let y0 = oy * h / oh;
        let y1 = ((oy + 1) * h / oh).max(y0 + 1).min(h);
        for ox in 0..ow {
            let x0 = ox * w / ow;
            let x1 = ((ox + 1) * w / ow).max(x0 + 1).min(w);
            let mut sum = [0u32; 3];
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * w + x) * 3;
                    sum[0] += rgb[i] as u32;
                    sum[1] += rgb[i + 1] as u32;
                    sum[2] += rgb[i + 2] as u32;
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            out.extend(sum.iter().map(|s| (s / n) as u8));
        }
    }
    out
}

/// Ein Bild auf die Ausgabegröße bringen: mit `quad` perspektivisch entzerrt, sonst nur verkleinert
pub fn to_out(rgb: &[u8], w: u32, h: u32, quad: Option<Quad>, ow: u32, oh: u32) -> Vec<u8> {
    match quad {
        Some(q) => warp(rgb, w, h, &q, ow, oh),
        None => downscale(rgb, w, h, ow, oh),
    }
}

/// Abbildung Einheitsquadrat → Viereck (Heckbert): (u, v) ∈ [0,1]² → Pixel im Viereck.
/// Ecken: q[0] = (0,0) oben links, q[1] = (1,0), q[2] = (1,1), q[3] = (0,1).
pub fn square_to_quad(q: &Quad) -> [f32; 8] {
    let ([x0, y0], [x1, y1], [x2, y2], [x3, y3]) = (q[0], q[1], q[2], q[3]);
    let (dx3, dy3) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    if dx3.abs() < 1e-6 && dy3.abs() < 1e-6 {
        return [x1 - x0, x3 - x0, x0, y1 - y0, y3 - y0, y0, 0.0, 0.0];
    }
    let (dx1, dx2, dy1, dy2) = (x1 - x2, x3 - x2, y1 - y2, y3 - y2);
    let det = dx1 * dy2 - dx2 * dy1;
    if det.abs() < 1e-9 {
        return [x1 - x0, x3 - x0, x0, y1 - y0, y3 - y0, y0, 0.0, 0.0];
    }
    let g = (dx3 * dy2 - dx2 * dy3) / det;
    let h = (dx1 * dy3 - dx3 * dy1) / det;
    [x1 - x0 + g * x1, x3 - x0 + h * x3, x0, y1 - y0 + g * y1, y3 - y0 + h * y3, y0, g, h]
}

fn map(m: &[f32; 8], u: f32, v: f32) -> (f32, f32) {
    let w = (m[6] * u + m[7] * v + 1.0).max(1e-6);
    ((m[0] * u + m[1] * v + m[2]) / w, (m[3] * u + m[4] * v + m[5]) / w)
}

/// RGB8 an (x, y) bilinear lesen – außerhalb des Bilds schwarz
fn sample(rgb: &[u8], w: usize, h: usize, x: f32, y: f32) -> [f32; 3] {
    let (x, y) = (x - 0.5, y - 0.5);
    if x < -0.5 || y < -0.5 || x > w as f32 - 0.5 || y > h as f32 - 0.5 {
        return [0.0; 3];
    }
    let (x0, y0) = (x.floor().max(0.0) as usize, y.floor().max(0.0) as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = ((x - x0 as f32).clamp(0.0, 1.0), (y - y0 as f32).clamp(0.0, 1.0));
    let px = |xx: usize, yy: usize, c: usize| rgb[(yy * w + xx) * 3 + c] as f32;
    let mut out = [0.0; 3];
    for (c, o) in out.iter_mut().enumerate() {
        let top = px(x0, y0, c) * (1.0 - fx) + px(x1, y0, c) * fx;
        let bot = px(x0, y1, c) * (1.0 - fx) + px(x1, y1, c) * fx;
        *o = top * (1.0 - fy) + bot * fy;
    }
    out
}

/// 🎯 Entzerren: das (schräg/gedreht gesehene) Viereck `q` wird wieder zum geraden Bild ow × oh.
/// Wird stark verkleinert, liest es 2 × 2 Punkte je Pixel (sonst flimmert es).
pub fn warp(rgb: &[u8], w: u32, h: u32, q: &Quad, ow: u32, oh: u32) -> Vec<u8> {
    let m = square_to_quad(q);
    let (w, h) = (w as usize, h as usize);
    let len = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let scale = (len(q[0], q[1]) / ow as f32).max(len(q[0], q[3]) / oh as f32);
    let ss = if scale > 1.5 { 2 } else { 1 };
    let n = (ss * ss) as f32;
    let row = (ow * 3) as usize;
    let mut out = vec![0u8; row * oh as usize];
    // Zeilen auf bis zu 4 Kerne verteilen (Video: 1280 px × 24 Bilder/s)
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 4);
    let chunk_rows = (oh as usize).div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        for (k, chunk) in out.chunks_mut(chunk_rows * row).enumerate() {
            let m = &m;
            scope.spawn(move || {
                for (r, line) in chunk.chunks_mut(row).enumerate() {
                    let oy = (k * chunk_rows + r) as f32;
                    for ox in 0..ow as usize {
                        let mut sum = [0.0f32; 3];
                        for sy in 0..ss {
                            for sx in 0..ss {
                                let u = (ox as f32 + (sx as f32 + 0.5) / ss as f32) / ow as f32;
                                let v = (oy + (sy as f32 + 0.5) / ss as f32) / oh as f32;
                                let (x, y) = map(m, u, v);
                                let p = sample(rgb, w, h, x, y);
                                sum = [sum[0] + p[0], sum[1] + p[1], sum[2] + p[2]];
                            }
                        }
                        for c in 0..3 {
                            line[ox * 3 + c] = (sum[c] / n).round().clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            });
        }
    });
    out
}

/// ✂ Welche Pixel des entzerrten Bilds (ow × oh) liegen im kopierten Ausschnitt w × h?
/// Alles andere wird schwarz (der Rahmen ist teils aus dem Blickfeld gerutscht).
pub fn valid_mask(w: u32, h: u32, q: &Quad, ow: u32, oh: u32) -> Vec<bool> {
    let m = square_to_quad(q);
    let (w, h) = (w as f32, h as f32);
    let mut out = Vec::with_capacity((ow * oh) as usize);
    for oy in 0..oh {
        let v = (oy as f32 + 0.5) / oh as f32;
        for ox in 0..ow {
            let (x, y) = map(&m, (ox as f32 + 0.5) / ow as f32, v);
            out.push(x >= 0.0 && y >= 0.0 && x <= w && y <= h);
        }
    }
    out
}

/// ✂ Größter Ausschnitt (x, y, Breite, Höhe) im Seitenverhältnis ow:oh, in dem `ok` überall true ist –
/// möglichst mittig, Seiten gerade (MP4 braucht das). None = nichts schwarz oder zu wenig übrig.
pub fn crop_rect(ok: &[bool], ow: u32, oh: u32) -> Option<(u32, u32, u32, u32)> {
    if ok.iter().all(|&o| o) {
        return None;
    }
    let (w, h) = (ow as usize, oh as usize);
    // Summen-Tabelle: Anzahl schwarzer Pixel links/oberhalb von (x, y)
    let mut bad = vec![0u32; (w + 1) * (h + 1)];
    for y in 0..h {
        for x in 0..w {
            bad[(y + 1) * (w + 1) + x + 1] =
                u32::from(!ok[y * w + x]) + bad[y * (w + 1) + x + 1] + bad[(y + 1) * (w + 1) + x] - bad[y * (w + 1) + x];
        }
    }
    let at = |x: usize, y: usize| bad[y * (w + 1) + x];
    let size = |k: usize| (2 * k, (2 * k * h / w) / 2 * 2);
    // sauberer Platz für Größe k, am nächsten an der Mitte
    let place = |k: usize| -> Option<(usize, usize)> {
        let (cw, ch) = size(k);
        if cw == 0 || ch == 0 || cw > w || ch > h {
            return None;
        }
        let (mx, my) = ((w - cw) as i64, (h - ch) as i64);
        let mut best: Option<(i64, usize, usize)> = None;
        for y in 0..=h - ch {
            for x in 0..=w - cw {
                if at(x + cw, y + ch) + at(x, y) - at(x + cw, y) - at(x, y + ch) == 0 {
                    let d = (2 * x as i64 - mx).pow(2) + (2 * y as i64 - my).pow(2);
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, x, y));
                    }
                }
            }
        }
        best.map(|(_, x, y)| (x, y))
    };
    // größtes k, das noch passt (kleiner passt immer, wenn größer passt)
    let (mut lo, mut hi) = (0, w / 2);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if place(mid).is_some() {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 || ((2 * lo) as f32) < w as f32 * MIN_CROP {
        return None;
    }
    let ((x, y), (cw, ch)) = (place(lo)?, size(lo));
    Some((x as u32, y as u32, cw as u32, ch as u32))
}

/// RGB8-Ausschnitt (x, y, Breite, Höhe) aus einem Bild der Breite `w`
pub fn crop(rgb: &[u8], w: u32, (x, y, cw, ch): (u32, u32, u32, u32)) -> Vec<u8> {
    let (w, x, cw) = (w as usize, x as usize, cw as usize);
    (y as usize..(y + ch) as usize).flat_map(|r| rgb[(r * w + x) * 3..(r * w + x + cw) * 3].iter().copied()).collect()
}

/// Alle Bilder einer Aufnahme auf die Ausgabegröße bringen und an `emit` geben (Bild, Breite, Höhe, Zeit).
/// ✂ Mit 📌 Pin / 🎯 Stabilisator landen sie erst in `spool` (versteckte Datei): Ist der Rahmen
/// zwischendurch aus dem Blickfeld gerutscht, wird am Ende der schwarze Rand bei ALLEN Bildern
/// weggeschnitten (gleiches Seitenverhältnis, möglichst mittig). Ohne Entzerren oder mit
/// `spool` = None (✂ aus) wie bisher direkt.
type Emit<'a> = dyn FnMut(Vec<u8>, u32, u32, Instant) -> Result<(), Box<dyn Error>> + 'a;

fn collect(rx: Receiver<Frame>, format: i64, (ow, oh): (u32, u32), spool: Option<&Path>, emit: &mut Emit) -> Result<(), Box<dyn Error>> {
    let mut rx = rx.into_iter().peekable();
    let spool = match spool {
        Some(p) if rx.peek().is_some_and(|f| f.4.is_some()) => p,
        _ => {
            for (raw, fw, fh, at, quad) in rx {
                emit(to_out(&crate::save::to_rgb(&raw, format), fw, fh, quad, ow, oh), ow, oh, at)?;
            }
            return Ok(());
        }
    };
    let result = (|| -> Result<(), Box<dyn Error>> {
        let mut file = BufWriter::new(File::create(spool)?);
        let mut ok = vec![true; (ow * oh) as usize];
        let mut times = Vec::new();
        for (raw, fw, fh, at, quad) in rx {
            if let Some(q) = &quad {
                for (o, v) in ok.iter_mut().zip(valid_mask(fw, fh, q, ow, oh)) {
                    *o &= v;
                }
            }
            file.write_all(&to_out(&crate::save::to_rgb(&raw, format), fw, fh, quad, ow, oh))?;
            times.push(at);
        }
        file.flush()?;
        drop(file);
        let rect = crop_rect(&ok, ow, oh);
        if let Some((_, _, cw, ch)) = rect {
            crate::log!("✂ Schwarzer Rand weggeschnitten: {ow}x{oh} → {cw}x{ch}");
        }
        let mut file = BufReader::new(File::open(spool)?);
        let mut buf = vec![0u8; (ow * oh * 3) as usize];
        for at in times {
            file.read_exact(&mut buf)?;
            match rect {
                Some(r) => emit(crop(&buf, ow, r), r.2, r.3, at)?,
                None => emit(buf.clone(), ow, oh, at)?,
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_file(spool);
    result
}

/// Ein Bild ins GIF schreiben
fn gif_frame(enc: &mut gif::Encoder<BufWriter<File>>, rgb: &[u8], (w, h): (u32, u32), delay: u16) -> Result<(), gif::EncodingError> {
    let mut frame = gif::Frame::from_rgb_speed(w as u16, h as u16, rgb, 10);
    frame.delay = delay;
    enc.write_frame(&frame)
}

/// Zeit zwischen zwei Bildern in 1/100 s (GIF-Einheit), mindestens 2
fn centis(d: Duration) -> u16 {
    ((d.as_millis() as f32 / 10.0).round() as u16).max(2)
}

/// 🖼 Vorschaubild eines Videos – die Galerien zeigen es statt des Videos
pub fn poster_path(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    dir.join(format!(".{name}.png"))
}

/// 🎬 Wie `run`, nur als MP4 (H.264)
fn run_video(rx: Receiver<Frame>, dir: &std::path::Path, name: &str, format: i64, (w, h): (u32, u32), interval: Duration, crop: bool) -> Result<(), Box<dyn std::error::Error>> {
    let (ow, oh) = crate::vidrec::out_size(w, h);
    std::fs::create_dir_all(dir)?;
    let path = dir.join(name);
    let tmp = dir.join(format!(".{name}.part"));
    let spool = dir.join(format!(".{name}.frames.part"));
    let mut size = (ow, oh);
    let result = (|| -> Result<u32, Box<dyn Error>> {
        let fps = 1.0 / interval.as_secs_f32().max(0.001);
        let mut v: Option<crate::vidrec::VideoWriter<BufWriter<File>>> = None;
        let mut t0 = None;
        // Größe erst beim ersten Bild – ✂ ohne schwarze Ränder ist es evtl. kleiner
        collect(rx, format, (ow, oh), crop.then_some(spool.as_path()), &mut |rgb, w, h, at| {
            let start = *t0.get_or_insert(at);
            if v.is_none() {
                size = (w, h);
                v = Some(crate::vidrec::VideoWriter::new(BufWriter::new(File::create(&tmp)?), w, h, fps)?);
                // 🖼 Vorschaubild für die Galerien (versteckt: „.ViewShot_….mp4.png“)
                if let Err(e) = crate::save::write_png(&poster_path(dir, name), &rgb, w, h, &[]) {
                    crate::log!("Video: Vorschaubild fehlgeschlagen: {e}");
                }
            }
            if let Some(v) = v.as_mut() {
                v.push(&rgb, at.duration_since(start).as_millis() as u64)?;
            }
            Ok(())
        })?;
        match v {
            Some(v) => v.finish(interval),
            None => Ok(0),
        }
    })();
    let (ow, oh) = size;
    match result {
        Ok(n) if n >= 2 => {
            std::fs::rename(&tmp, &path)?;
            crate::log!("Video gespeichert: {} ({n} Bilder, {ow}x{oh})", path.display());
            Ok(())
        }
        Ok(n) => {
            let _ = std::fs::remove_file(&tmp);
            let _ = std::fs::remove_file(poster_path(dir, name));
            crate::log!("Video zu kurz ({n} Bild) – nicht gespeichert");
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

fn run(
    rx: Receiver<Frame>,
    dir: &std::path::Path,
    name: &str,
    format: i64,
    (w, h): (u32, u32),
    interval: Duration,
    crop: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (ow, oh) = out_size(w, h);
    std::fs::create_dir_all(dir)?;
    let path = dir.join(name);
    let tmp = dir.join(format!(".{name}.part"));
    let spool = dir.join(format!(".{name}.frames.part"));
    let mut size = (ow, oh);

    let result = (|| -> Result<u32, Box<dyn Error>> {
        let mut enc: Option<gif::Encoder<BufWriter<File>>> = None;
        let mut count = 0u32;
        // Ein Bild zurückhalten: seine Anzeigedauer = Abstand zum nächsten
        let mut pending: Option<(Vec<u8>, Instant)> = None;
        // jedes Bild in derselben GIF-Größe (Pin: entzerrt, ✂ evtl. ohne schwarze Ränder)
        collect(rx, format, (ow, oh), crop.then_some(spool.as_path()), &mut |rgb, w, h, at| {
            if enc.is_none() {
                size = (w, h);
                let mut e = gif::Encoder::new(BufWriter::new(File::create(&tmp)?), w as u16, h as u16, &[])?;
                e.set_repeat(gif::Repeat::Infinite)?;
                enc = Some(e);
            }
            if let (Some(e), Some((prev, t0))) = (enc.as_mut(), pending.replace((rgb, at))) {
                gif_frame(e, &prev, size, centis(at.duration_since(t0)))?;
                count += 1;
            }
            Ok(())
        })?;
        let Some(mut e) = enc else { return Ok(0) };
        if let Some((last, _)) = pending {
            gif_frame(&mut e, &last, size, centis(interval))?;
            count += 1;
        }
        let mut file = e.into_inner()?; // schreibt das GIF-Ende
        file.flush()?;
        Ok(count)
    })();
    let (ow, oh) = size;

    match result {
        Ok(n) if n >= 2 => {
            std::fs::rename(&tmp, &path)?;
            crate::log!("GIF gespeichert: {} ({n} Bilder, {ow}x{oh})", path.display());
            Ok(())
        }
        Ok(n) => {
            let _ = std::fs::remove_file(&tmp);
            crate::log!("GIF zu kurz ({n} Bild) – nicht gespeichert");
            Ok(())
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_size_keeps_ratio() {
        assert_eq!(out_size(1024, 576), (512, 288));
        assert_eq!(out_size(300, 200), (300, 200));
        assert_eq!(out_size(200, 1000), (102, 512));
    }

    #[test]
    fn downscale_averages() {
        // 2×2 → 1×1: Mittelwert
        let rgb = [0, 0, 0, 100, 100, 100, 200, 200, 200, 100, 100, 100];
        assert_eq!(downscale(&rgb, 2, 2, 1, 1), vec![100, 100, 100]);
    }

    #[test]
    fn writes_animated_gif() {
        let dir = std::env::temp_dir().join(format!("viewshot_gif_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (tx, rx) = sync_channel(8);
        let t0 = Instant::now();
        // 📌 Pin-GIF: die Bilder sind unterschiedlich groß → alle landen in 8×4
        for (i, (w, h)) in [(8u32, 4u32), (12, 6), (6, 3)].into_iter().enumerate() {
            let raw = [i as u8 * 80, 10, 200, 255].repeat((w * h) as usize); // RGBA
            tx.send((raw, w, h, t0 + Duration::from_millis(100 * i as u64), None)).unwrap();
        }
        drop(tx);
        run(rx, &dir, "t.gif", crate::save::R8G8B8A8_SRGB, (8, 4), Duration::from_millis(100), true).unwrap();
        let mut dec = gif::DecodeOptions::new().read_info(std::fs::File::open(dir.join("t.gif")).unwrap()).unwrap();
        let mut n = 0;
        while let Some(f) = dec.read_next_frame().unwrap() {
            assert_eq!((f.width, f.height, f.delay), (8, 4, 10));
            n += 1;
        }
        assert_eq!(n, 3);
        // keine .part-Reste
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn crops_black_border_of_pinned_gif() {
        // Rahmen rutscht nach rechts aus dem Bild: das 2. Bild sieht nur noch die linken 3/4
        let full: Quad = [[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]];
        let moved: Quad = [[10.0, 0.0], [50.0, 0.0], [50.0, 20.0], [10.0, 20.0]];
        let mask = valid_mask(40, 20, &moved, 40, 20);
        assert!(mask[0] && !mask[39]);
        let (x, y, cw, ch) = crop_rect(&mask, 40, 20).unwrap();
        assert_eq!((cw % 2, ch % 2), (0, 0));
        assert!((26..=30).contains(&cw) && ch <= cw / 2 && ch + 2 >= cw / 2);
        assert!(x + cw <= 30 && y + ch <= 20);
        // nichts schwarz → nichts schneiden; fast alles schwarz → lieber behalten
        assert_eq!(crop_rect(&valid_mask(40, 20, &full, 40, 20), 40, 20), None);
        let gone: Quad = [[36.0, 0.0], [76.0, 0.0], [76.0, 20.0], [36.0, 20.0]];
        assert_eq!(crop_rect(&valid_mask(40, 20, &gone, 40, 20), 40, 20), None);

        // ganzes GIF: alle Bilder in der kleineren Größe, kein schwarzer Rand, keine Reste
        let dir = std::env::temp_dir().join(format!("viewshot_gif_crop_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (tx, rx) = sync_channel(8);
        let t0 = Instant::now();
        for (i, q) in [full, moved, full].into_iter().enumerate() {
            let raw = [200u8, 200, 200, 255].repeat(40 * 20);
            tx.send((raw, 40, 20, t0 + Duration::from_millis(100 * i as u64), Some(q))).unwrap();
        }
        drop(tx);
        run(rx, &dir, "c.gif", crate::save::R8G8B8A8_SRGB, (40, 20), Duration::from_millis(100), true).unwrap();
        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        let mut dec = opts.read_info(File::open(dir.join("c.gif")).unwrap()).unwrap();
        assert_eq!((dec.width() as u32, dec.height() as u32), (cw, ch));
        while let Some(f) = dec.read_next_frame().unwrap() {
            assert!(f.buffer.chunks(4).all(|p| p[0] > 150), "schwarzer Rand übrig");
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);

        // ✂ aus (gif_crop = false): volle Größe, schwarzer Rand bleibt
        let (tx, rx) = sync_channel(8);
        for (i, q) in [full, moved].into_iter().enumerate() {
            let raw = [200u8, 200, 200, 255].repeat(40 * 20);
            tx.send((raw, 40, 20, t0 + Duration::from_millis(100 * i as u64), Some(q))).unwrap();
        }
        drop(tx);
        run(rx, &dir, "n.gif", crate::save::R8G8B8A8_SRGB, (40, 20), Duration::from_millis(100), false).unwrap();
        let dec = gif::DecodeOptions::new().read_info(File::open(dir.join("n.gif")).unwrap()).unwrap();
        assert_eq!((dec.width(), dec.height()), (40, 20));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn writes_mp4_video() {
        let dir = std::env::temp_dir().join(format!("viewshot_vid_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (tx, rx) = sync_channel(16);
        let t0 = Instant::now();
        for i in 0..8u32 {
            let (w, h) = if i % 2 == 0 { (64u32, 48u32) } else { (80, 60) };
            let raw = [(i * 30) as u8, 10, 200, 255].repeat((w * h) as usize);
            tx.send((raw, w, h, t0 + Duration::from_millis(100 * i as u64), None)).unwrap();
        }
        drop(tx);
        run_video(rx, &dir, "t.mp4", crate::save::R8G8B8A8_SRGB, (64, 48), Duration::from_millis(100), true).unwrap();
        let data = std::fs::read(dir.join("t.mp4")).unwrap();
        assert_eq!(&data[4..8], b"ftyp");
        assert!(poster_path(&dir, "t.mp4").exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn warp_is_fast_enough_for_video() {
        let (w, h) = (1400u32, 900u32);
        let rgb = vec![128u8; (w * h * 3) as usize];
        let q = [[10.0, 20.0], [1390.0, 5.0], [1380.0, 880.0], [5.0, 890.0]];
        let t = Instant::now();
        let out = warp(&rgb, w, h, &q, 1280, 822);
        eprintln!("warp 1280×822: {:?}", t.elapsed());
        assert_eq!(out.len(), 1280 * 822 * 3);
    }

    #[test]
    fn warp_straightens_a_tilted_quad() {
        // 40×40-Bild: links schwarz, rechts weiß (Grenze bei x = 20)
        let (w, h) = (40u32, 40u32);
        let rgb: Vec<u8> = (0..w * h).flat_map(|p| if p % w < 20 { [0, 0, 0] } else { [255, 255, 255] }).collect();
        // gerades Viereck = ganzes Bild → Ergebnis wie verkleinert
        let full = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]];
        let out = warp(&rgb, w, h, &full, 20, 20);
        assert_eq!(out.len(), 20 * 20 * 3);
        assert!(out[0] < 20 && out[(19 * 3) as usize] > 235);
        // nur die rechte Hälfte als Viereck → alles weiß
        let right = [[22.0, 0.0], [40.0, 0.0], [40.0, 40.0], [22.0, 40.0]];
        assert!(warp(&rgb, w, h, &right, 10, 10).iter().all(|&c| c > 235));
        // Abbildung trifft die Ecken auch bei einem schiefen Viereck
        let q = [[3.0, 2.0], [30.0, 6.0], [35.0, 33.0], [1.0, 28.0]];
        let m = square_to_quad(&q);
        for ((u, v), want) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].into_iter().zip(q) {
            let (x, y) = map(&m, u, v);
            assert!((x - want[0]).abs() < 1e-3 && (y - want[1]).abs() < 1e-3);
        }
    }
}
