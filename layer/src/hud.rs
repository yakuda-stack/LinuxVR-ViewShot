//! ⏺ Aufnahme-Anzeige in VR: kleine Zeile fest im Blickfeld, z. B. „● 0:12 / 0:15“
//! oder beim ♾ Endlos-Modus „● 0:12  ▶▶ 3“ vor dem nächsten Stück.
//!
//! Gilt für das 🎞 Rahmen-GIF/-Video (weiß der Layer selbst) und das 🎥 Desktop-GIF –
//! das schreibt seinen Stand nach ~/.config/linuxvr-viewshot/stream_status.json
//! (App oder der Helfer, den der Hintergrund-Dienst startet). So klappt die Anzeige
//! auch ohne offene App.
//!
//! Die Schrift malt der Layer selbst (kleine 5×7-Pixelschrift, nur was gebraucht wird) –
//! kein PNG von außen nötig. Einstellungen aus layer.json: hud (an/aus), hud_pos
//! (oben rechts / unten rechts / unten links / oben Mitte), hud_dx / hud_dy (Feinjustieren in cm auf
//! 1 m Entfernung), hud_edit (Vorschau, solange man in den Einstellungen verschiebt).

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// Abstand der Anzeige vor den Augen (Meter) und Höhe der Zeile dort
pub const DEPTH: f32 = 1.0;
pub const HEIGHT: f32 = 0.045;
/// ♾ So viele Sekunden vor dem nächsten Stück erscheint „▶▶ 3-2-1“
pub const NEXT_S: u32 = 3;
/// 🎥 Stand älter als das → Helfer/App weg, Anzeige aus
const STALE: Duration = Duration::from_secs(3);

pub const WHITE: [u8; 3] = [235, 240, 248];
pub const RED: [u8; 3] = [235, 60, 60];
pub const YELLOW: [u8; 3] = [255, 205, 40];

/// Textstücke mit Farbe
pub type Segments = Vec<(String, [u8; 3])>;

/// Was gerade läuft
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// 🎥 Countdown vor dem Start (3, 2, 1)
    Starting(u32),
    /// Aufnahme läuft: so lange schon · Gesamtlänge (Timer) · ♾ nächstes Stück in n s
    Recording { elapsed: u32, total: Option<u32>, next: Option<u32> },
}

impl Status {
    /// Vorschau im Bearbeiten-Modus
    pub const PREVIEW: Status = Status::Recording { elapsed: 12, total: None, next: Some(3) };

    /// Textstücke mit Farbe: „*“ = roter Punkt, „>“ = ▶
    pub fn segments(self) -> Segments {
        match self {
            Status::Starting(n) => vec![("*".into(), RED), (format!(" {n}"), YELLOW)],
            Status::Recording { elapsed, total, next } => {
                let mut out = vec![("*".into(), RED), (format!(" {}", mmss(elapsed)), WHITE)];
                if let Some(t) = total {
                    out.push((format!(" / {}", mmss(t)), WHITE));
                }
                if let Some(n) = next {
                    out.push((format!("  >> {n}"), YELLOW));
                }
                out
            }
        }
    }
}

pub fn mmss(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// ♾ „▶▶ n“, wenn das nächste Stück in höchstens NEXT_S Sekunden kommt (und noch passt)
pub fn next_in(elapsed: u32, seg: u32, max: u32) -> Option<u32> {
    if seg == 0 {
        return None;
    }
    let left = seg - elapsed % seg;
    (left <= NEXT_S && elapsed + left < max).then_some(left)
}

// ─────────────────────── 🎥 Stand des Desktop-GIFs ───────────────────────

pub fn status_file() -> Option<PathBuf> {
    crate::config::path().map(|p| p.with_file_name("stream_status.json"))
}

#[derive(serde::Deserialize, Default)]
struct StreamFile {
    state: String,
    seconds: u32,
    /// Timer in s · 0 = ✋ (bis 15 s) · -1 = ♾
    limit: i64,
    /// ♾ Länge eines Stücks
    seg: u32,
    /// ♾ Höchstlänge
    max: u32,
}

/// Stand aus dem JSON (rein, ohne Datei – für Tests)
fn parse(text: &str) -> Option<Status> {
    let f: StreamFile = serde_json::from_str(text).ok()?;
    match f.state.as_str() {
        "countdown" => Some(Status::Starting(f.seconds)),
        "rec" => {
            let total = match f.limit {
                l if l > 0 => Some(l as u32),
                0 => Some(15),
                _ => None,
            };
            Some(Status::Recording { elapsed: f.seconds, total, next: next_in(f.seconds, f.seg, f.max) })
        }
        _ => None,
    }
}

struct Watch {
    checked: Option<Instant>,
    modified: Option<SystemTime>,
    status: Option<Status>,
}

static WATCH: Mutex<Watch> = Mutex::new(Watch { checked: None, modified: None, status: None });

/// 🎥 Läuft gerade ein Desktop-GIF? (höchstens alle 200 ms nachsehen)
pub fn stream_status() -> Option<Status> {
    let mut w = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    if w.checked.is_none_or(|t| t.elapsed() >= Duration::from_millis(200)) {
        w.checked = Some(Instant::now());
        let path = status_file()?;
        let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if modified != w.modified {
            w.modified = modified;
            w.status = std::fs::read_to_string(&path).ok().and_then(|t| parse(&t));
        }
    }
    // alter Stand (App/Helfer abgestürzt) → nichts anzeigen
    let fresh = w.modified.and_then(|m| m.elapsed().ok()).is_some_and(|age| age < STALE);
    if fresh {
        w.status
    } else {
        None
    }
}

// ─────────────────────── Bild ───────────────────────

/// 5×7-Pixelschrift: je Zeile 5 Bit (links = höchstes Bit)
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        ':' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '>' => [0b10000, 0b11000, 0b11100, 0b11110, 0b11100, 0b11000, 0b10000],
        '*' => [0b00000, 0b01110, 0b11111, 0b11111, 0b11111, 0b01110, 0b00000],
        _ => [0; 7],
    }
}

/// Pixel je Schrift-Punkt, Rand, Abstand zwischen Zeichen
const SCALE: u32 = 6;
const PAD: u32 = 3 * SCALE;
const GAP: u32 = SCALE;
const BG: [u8; 4] = [15, 20, 29, 210];

/// Zeile malen → (Breite, Höhe, RGBA bzw. BGRA bei `bgr`). Hintergrund dunkel, Ecken rund.
pub fn render(segments: &[(String, [u8; 3])], bgr: bool) -> (u32, u32, Vec<u8>) {
    let chars: Vec<(char, [u8; 3])> =
        segments.iter().flat_map(|(t, c)| t.chars().map(move |ch| (ch, *c))).collect();
    let n = chars.len().max(1) as u32;
    let w = 2 * PAD + n * 5 * SCALE + (n - 1) * GAP;
    let h = 2 * PAD + 7 * SCALE;
    let mut px = vec![0u8; (w * h * 4) as usize];
    let radius = (h / 3) as i64;
    for y in 0..h {
        for x in 0..w {
            // runde Ecken: außerhalb des Viertelkreises durchsichtig lassen
            let cx = (x as i64).clamp(radius, w as i64 - 1 - radius);
            let cy = (y as i64).clamp(radius, h as i64 - 1 - radius);
            let (dx, dy) = (x as i64 - cx, y as i64 - cy);
            if dx * dx + dy * dy <= radius * radius {
                let i = ((y * w + x) * 4) as usize;
                px[i..i + 4].copy_from_slice(&BG);
            }
        }
    }
    for (k, (ch, color)) in chars.iter().enumerate() {
        let x0 = PAD + k as u32 * (5 * SCALE + GAP);
        for (row, bits) in glyph(*ch).iter().enumerate() {
            for col in 0..5u32 {
                if bits & (0b10000 >> col) == 0 {
                    continue;
                }
                for sy in 0..SCALE {
                    for sx in 0..SCALE {
                        let (x, y) = (x0 + col * SCALE + sx, PAD + row as u32 * SCALE + sy);
                        let i = ((y * w + x) * 4) as usize;
                        px[i..i + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
                    }
                }
            }
        }
    }
    if bgr {
        // for p in px.chunks_exact_mut(4) {
        for p in px.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
    }
    (w, h, px)
}

/// Mitte der Anzeige vor den Augen (Meter, Kopf-Koordinaten: x rechts, y oben, -z vorne)
pub fn offset(pos: &str, dx_cm: f32, dy_cm: f32) -> (f32, f32) {
    let (x, y) = match pos {
        "bottom_right" => (0.30, -0.24),
        "bottom_left" => (-0.30, -0.24),
        "top_center" => (0.0, 0.27),
        // "top_right" (Standard): oben rechts, aber nicht zu weit außen – bleibt auch bei kleinerem Sichtfeld drin
        _ => (0.26, 0.35),
    };
    (x + dx_cm / 100.0, y + dy_cm / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts() {
        let t = |s: Status| s.segments().iter().map(|(t, _)| t.as_str()).collect::<String>();
        assert_eq!(t(Status::Starting(3)), "* 3");
        assert_eq!(t(Status::Recording { elapsed: 4, total: Some(10), next: None }), "* 0:04 / 0:10");
        assert_eq!(t(Status::Recording { elapsed: 72, total: None, next: Some(2) }), "* 1:12  >> 2");
        assert_eq!(mmss(300), "5:00");
    }

    #[test]
    fn next_piece_countdown() {
        assert_eq!(next_in(11, 15, 300), None);
        assert_eq!(next_in(12, 15, 300), Some(3));
        assert_eq!(next_in(14, 15, 300), Some(1));
        assert_eq!(next_in(298, 15, 300), None, "danach ist Schluss – kein nächstes Stück");
        assert_eq!(next_in(5, 0, 300), None);
    }

    #[test]
    fn stream_file() {
        assert_eq!(parse(r#"{"state": "countdown", "seconds": 2, "limit": 10, "seg": 0, "max": 300}"#),
                   Some(Status::Starting(2)));
        assert_eq!(parse(r#"{"state": "rec", "seconds": 4, "limit": 10, "seg": 0, "max": 300}"#),
                   Some(Status::Recording { elapsed: 4, total: Some(10), next: None }));
        assert_eq!(parse(r#"{"state": "rec", "seconds": 4, "limit": 0, "seg": 0, "max": 300}"#),
                   Some(Status::Recording { elapsed: 4, total: Some(15), next: None }));
        assert_eq!(parse(r#"{"state": "rec", "seconds": 13, "limit": -1, "seg": 15, "max": 300}"#),
                   Some(Status::Recording { elapsed: 13, total: None, next: Some(2) }));
        assert_eq!(parse(r#"{"state": "idle", "seconds": 0, "limit": 10, "seg": 0, "max": 300}"#), None);
        assert_eq!(parse("kaputt"), None);
    }

    #[test]
    fn picture_size_and_colors() {
        let (w, h, px) = render(&Status::PREVIEW.segments(), false);
        assert_eq!(px.len(), (w * h * 4) as usize);
        assert_eq!(h, 2 * PAD + 7 * SCALE);
        assert_eq!(&px[0..4], &[0, 0, 0, 0], "Ecke rund = durchsichtig");
        // roter Punkt: Mitte des ersten Zeichens
        let (x, y) = (PAD + 2 * SCALE + 1, PAD + 3 * SCALE + 1);
        let i = ((y * w + x) * 4) as usize;
        assert_eq!(&px[i..i + 4], &[RED[0], RED[1], RED[2], 255]);
        let (_, _, bgr) = render(&Status::PREVIEW.segments(), true);
        assert_eq!(&bgr[i..i + 4], &[RED[2], RED[1], RED[0], 255]);
    }

    #[test]
    fn positions() {
        assert_eq!(offset("bottom_right", 0.0, 0.0), (0.30, -0.24));
        assert_eq!(offset("top_right", 0.0, 0.0), (0.26, 0.35));
        // Standard = oben Mitte + 26 cm rechts + 8 cm hoch (so in VR ausprobiert)
        let (x, y) = offset("top_center", 26.0, 8.0);
        assert!((x - 0.26).abs() < 1e-6 && (y - 0.35).abs() < 1e-6);
        assert_eq!(offset("unbekannt", 0.0, 0.0), offset("top_right", 0.0, 0.0));
        assert!(offset("bottom_left", 0.0, 0.0).0 < 0.0);
        let (x, y) = offset("top_center", 4.0, -2.0);
        assert!((x - 0.04).abs() < 1e-6 && (y - 0.25).abs() < 1e-6);
    }
}
