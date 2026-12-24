//! Einstellungen aus ~/.config/linuxvr-viewshot/layer.json
//!
//! Die Datei schreibt die Python-UI (Optionen → Shot / ViewShot).
//! Der Layer liest sie höchstens alle 0,5 s neu, wenn sie sich geändert
//! hat – Slider in der UI wirken also sofort, ohne das Spiel neu zu starten.
//!
//! {
//!   "frame_inset_cm": 7,          Rand nach innen (Größe des Rahmens)
//!   "eye_mix": 50,                0 = linkes Auge … 100 = rechtes Auge
//!   "excluded_apps": ["wayvr"],   Programme, in denen ViewShot aus ist
//!   "detect_mode": "auto",        "auto" = UI erkennt Text/QR/Bild,
//!                                 "manual" = Typ in VR wählen (Symbol am Rahmen)
//!   "shutter": "right",           Auslöser: "left" / "right" / "both"
//!   "mode_button": "left",        Typ wechseln (nur manual): "left" / "right" / "both"
//!   "gesture_mode": "auto",       🖐 Rahmen-Geste: "on" / "off" (nie) / "auto" (🔫 Waffen-Schutz, Standard)
//!   "stream_rec": false,          🎥 Desktop-GIF läuft gerade (setzt die UI) → Rahmen-Geste pausiert
//!   "aspect": "free",             📐 Seitenverhältnis des Fotos: "free" / "1:1" / "16:9"
//!   "gif_hold": true,             🎞 Auslöser gedrückt halten = GIF aufnehmen (max. gif_max_s)
//!   "gif_max_s": 15,              längste GIF-Aufnahme in Sekunden (1–15)
//!   "gif_endless": false,         ♾ Endlos: nach gif_max_s nahtlos das nächste GIF (3-2-1 vorher), max. 5 min
//!   "video_split": true,          ♾ + 🎬 Video: auch in Stücke teilen (aus = ein langes Video, max. 5 min)
//!   "gif_fps": 10,                Bilder pro Sekunde im GIF (5–15)
//!   "rec_video": false,           🎬 Aufnahme als Video (MP4) statt GIF – Knopf GIF/VID
//!   "video_fps": 24,              Bilder pro Sekunde im Video (10–30)
//!   "pin_lock": true,             🎯 📌 Pin-GIF/-Video entzerren (fest wie beim Start) – aus = alter Ausschnitt
//!   "gif_stabilize": "off",       🎯 GIF/Video ruhig halten: "off" / "smooth" (Kopf weich folgen) / "lock" (Startposition)
//!   "gif_crop": true,             ✂ 🎯 / 📌: schwarze Ränder (Rahmen aus dem Blickfeld) wegschneiden
//!   "icon_position": "bottom_left" Symbol-Position (manual): "bottom_left" / "bottom_right" / "top_left" / "top_right"
//!   "live_interval_s": 3,         🔁 Lens: alle so viele Sekunden neu fotografieren (→ live/live.png)
//!   "photo_only": false,          📷 Nur Foto/GIF: 🔁 Lens / 📌 Pin übersetzen nicht, Auslöser macht Foto/GIF
//!   "overlay": false,             🥽 🔁 Lens: Übersetzung über dem Original (overlay/overlay.png, malt die UI)
//!   "panel": true,                🪟 Übersetzungs-Panel (panel/panel.png, malt die UI)
//!   "panel_anchor": "left",       hängt an: "left" / "right" (Hand), "head", "world"
//!   "panel_edit": false,          Bearbeiten: Grip = verschieben, Ecke + Trigger = Größe
//!   "panel_port": 47931,          Klicks gehen per UDP an 127.0.0.1:<Port> (die UI)
//!   "panel_opacity": 100,         Deckkraft in % (malt die UI ins Panel-Bild)
//!   "panel_button": true,         🔘 Knopf (Handgelenk) klappt das Panel auf/zu
//!   "panel_button_color": "#5b8dc9"  Farbe des Knopfs (passend zum Hand-Overlay, z. B. WayVR)
//!   "panel_open_on_shot": true,   zugeklapptes Panel geht nach einem Foto von selbst auf
//!   "hud": true,                  ⏺ Aufnahme-Anzeige im Blickfeld (Zeit, ♾ ▶▶ 3-2-1) – GIF/Video + 🎥 Desktop-GIF
//!   "hud_pos": "top_right",       wo: "top_right" / "bottom_right" / "bottom_left" / "top_center"
//!   "hud_dx": 0, "hud_dy": 0,     Feinjustieren in cm (auf 1 m Entfernung, ◀ ▲ ▼ ▶ in den Einstellungen)
//!   "hud_edit": false,            Vorschau an, solange man sie in den Einstellungen verschiebt
//!   "daemon": "all",              Dienst ohne App starten: "off" / "all" (jedes VR-Spiel) / "selected"
//!   "daemon_apps": []             bei "selected": nur diese Spiele (Teilwort, ohne Groß/Klein)
//! }

use serde::Deserialize;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// ♾ Endlos-Modus: alle Stücke zusammen höchstens so viele Sekunden (5 min)
pub const ENDLESS_MAX_S: f32 = 300.0;

/// Welche Trigger eine Aktion auslösen
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Combo {
    Left,
    Right,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectMode {
    Auto,
    Manual,
}

/// Wann soll der Hintergrund-Dienst (viewshot-daemon) laufen?
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DaemonMode {
    Off,
    All,
    Selected,
}

/// 🎯 Stabilisator für GIF/Video (📌 Pin ist immer fest in der Welt)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Stabilize {
    /// Ausschnitt am Kopf fest (wie bisher)
    #[default]
    Off,
    /// Ausschnitt folgt dem Kopf weich – kein Zittern, Schwenks bleiben
    Smooth,
    /// Ausschnitt bleibt dort, wo die Aufnahme begann (Kopfbewegung wird herausgerechnet)
    Lock,
}

/// 📐 Seitenverhältnis des Fotos – wie bei einer echten Kamera
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Aspect {
    #[serde(rename = "free")]
    Free,
    #[serde(rename = "1:1")]
    Square,
    #[serde(rename = "16:9")]
    Wide,
}

impl Aspect {
    /// Breite / Höhe (None = frei, wie die Hände es aufspannen)
    pub fn ratio(self) -> Option<f32> {
        match self {
            Self::Free => None,
            Self::Square => Some(1.0),
            Self::Wide => Some(16.0 / 9.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconPosition {
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

impl IconPosition {
    pub fn is_left(self) -> bool {
        matches!(self, Self::BottomLeft | Self::TopLeft)
    }
    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct LayerConfig {
    pub frame_inset_cm: f32,
    pub eye_mix: f32,
    pub excluded_apps: Vec<String>,
    pub detect_mode: DetectMode,
    pub shutter: Combo,
    pub mode_button: Combo,
    /// 🖐 Rahmen-Geste: "on" / "off" / "auto" (🔫 Waffen-Schutz)
    pub gesture_mode: String,
    /// 🎥 Desktop-GIF läuft gerade (UI, core/stream_cam.py): Rahmen-Geste pausiert
    pub stream_rec: bool,
    pub icon_position: IconPosition,
    /// 📐 Seitenverhältnis (frei / 1:1 / 16:9)
    pub aspect: Aspect,
    /// 🎞 Auslöser halten = GIF (aus = Foto sofort beim Drücken, wie bisher)
    pub gif_hold: bool,
    pub gif_max_s: f32,
    /// ♾ Endlos: nach gif_max nahtlos das nächste GIF (alle zusammen höchstens ENDLESS_MAX_S)
    pub gif_endless: bool,
    /// ♾ + 🎬 Video: auch in Stücke teilen (aus = ein langes Video)
    pub video_split: bool,
    pub gif_fps: f32,
    /// 🎬 Aufnahme als MP4-Video statt GIF
    pub rec_video: bool,
    pub video_fps: f32,
    /// 🎯 Stabilisator (GIF und Video)
    pub gif_stabilize: Stabilize,
    /// 🎯 📌 Pin: jedes Bild auf die Startansicht entzerren (Standard an)
    pub pin_lock: bool,
    /// ✂ 🎯 / 📌: schwarze Ränder wegschneiden, wenn der Rahmen aus dem Blickfeld rutscht (Standard an)
    pub gif_crop: bool,
    pub live_interval_s: f32,
    pub pin_interval_s: f32,
    /// 📷 Nur Foto/GIF: kein Live-Bild für die Übersetzung, Auslöser macht immer Foto/GIF
    pub photo_only: bool,
    pub overlay: bool,
    pub panel: bool,
    pub panel_anchor: crate::panel::Anchor,
    pub panel_edit: bool,
    pub panel_port: u16,
    /// Deckkraft des Panels in % – die UI malt sie ins Bild, hier nur der Vollständigkeit halber
    pub panel_opacity: f32,
    /// 🔘 Knopf am Handgelenk: Panel auf-/zuklappen
    pub panel_button: bool,
    /// Farbe des Knopfs „#rrggbb“
    pub panel_button_color: String,
    /// Nach einem Foto geht das zugeklappte Panel von selbst auf
    pub panel_open_on_shot: bool,
    /// ⏺ Aufnahme-Anzeige im Blickfeld (hud.rs)
    pub hud: bool,
    pub hud_pos: String,
    pub hud_dx: f32,
    pub hud_dy: f32,
    /// ⏺ Vorschau, solange man sie in den Einstellungen verschiebt
    pub hud_edit: bool,
    pub daemon: DaemonMode,
    pub daemon_apps: Vec<String>,
    pub frame_reset: u32,
    pub mirror_only: bool,
    pub mirror_view: String,
    pub mirror_height: u32,
    pub mirror_fps: f32,
    pub mirror_zoom: f32,
    pub mirror_shift: f32,
    pub mirror_smooth: f32,
}

impl Default for LayerConfig {
    fn default() -> Self {
        Self {
            frame_inset_cm: 7.0,
            eye_mix: 50.0,
            excluded_apps: vec!["wayvr".into()],
            detect_mode: DetectMode::Auto,
            shutter: Combo::Right,
            mode_button: Combo::Left,
            gesture_mode: "auto".into(),
            stream_rec: false,
            icon_position: IconPosition::BottomLeft,
            aspect: Aspect::Free,
            gif_hold: true,
            gif_max_s: 15.0,
            gif_endless: false,
            video_split: true,
            gif_fps: 10.0,
            rec_video: false,
            video_fps: 24.0,
            gif_stabilize: Stabilize::Off,
            pin_lock: true,
            gif_crop: true,
            live_interval_s: 3.0,
            pin_interval_s: 3.0,
            photo_only: false,
            overlay: false,
            panel: true,
            panel_anchor: crate::panel::Anchor::Left,
            panel_edit: false,
            panel_port: 47931,
            panel_opacity: 100.0,
            panel_button: true,
            panel_button_color: "#5b8dc9".into(),
            panel_open_on_shot: true,
            hud: true,
            hud_pos: "top_right".into(),
            hud_dx: 0.0,
            hud_dy: 0.0,
            hud_edit: false,
            daemon: DaemonMode::All,
            daemon_apps: vec![],
            frame_reset: 0,
            mirror_only: false,
            mirror_view: "both_left".into(),
            mirror_height: 1080,
            mirror_fps: 60.0,
            mirror_zoom: 110.0,
            mirror_shift: 0.0,
            mirror_smooth: 0.0,
        }
    }
}

impl LayerConfig {
    /// Rand in Metern. $VIEWSHOT_INSET_CM hat Vorrang (zum Testen).
    pub fn inset_m(&self) -> f32 {
        let cm = std::env::var("VIEWSHOT_INSET_CM")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(self.frame_inset_cm);
        cm.clamp(0.0, 30.0) / 100.0
    }

    /// Tasten für die Geste. Typ-Wechsel (auto: 🪄 ↔ 🔁 Lens, manuell: 🖼 📝 🔳 🔁) –
    /// nie auf derselben Taste wie der Auslöser (dann gewinnt der Auslöser).
    pub fn buttons(&self) -> crate::gesture::Buttons {
        let mode = (self.mode_button != self.shutter).then_some(self.mode_button);
        crate::gesture::Buttons { shutter: self.shutter, mode, hold: self.gif_hold }
    }

    /// 🖐 Modus für die Geste (Unbekanntes = an). 🎥 Desktop-GIF läuft → aus.
    pub fn gesture_mode(&self) -> crate::gesture::Mode {
        if self.stream_rec {
            return crate::gesture::Mode::Off;
        }
        match self.gesture_mode.as_str() {
            "off" => crate::gesture::Mode::Off,
            "auto" => crate::gesture::Mode::Auto,
            _ => crate::gesture::Mode::On,
        }
    }

    pub fn manual(&self) -> bool {
        self.detect_mode == DetectMode::Manual
    }

    /// Längste GIF-Aufnahme (1–15 s)
    pub fn gif_max(&self) -> Duration {
        Duration::from_secs_f32(self.gif_max_s.clamp(1.0, 15.0))
    }

    /// ♾ Endlos: so lange dürfen alle Stücke zusammen höchstens laufen
    pub fn endless_max(&self) -> Duration {
        Duration::from_secs_f32(ENDLESS_MAX_S)
    }

    /// Länge eines Stücks: gif_max – bei ♾ + 🎬 ohne Teilen ein langes Video bis endless_max
    pub fn segment(&self, video: bool) -> Duration {
        if self.gif_endless && video && !self.video_split {
            self.endless_max()
        } else {
            self.gif_max()
        }
    }

    /// Abstand zwischen zwei GIF-Bildern (5–15 Bilder pro Sekunde)
    pub fn gif_interval(&self) -> Duration {
        Duration::from_secs_f32(1.0 / self.gif_fps.clamp(5.0, 15.0))
    }

    /// Abstand zwischen zwei Video-Bildern (10–30 Bilder pro Sekunde)
    pub fn video_interval(&self) -> Duration {
        Duration::from_secs_f32(1.0 / self.video_fps.clamp(10.0, 30.0))
    }

    /// Takt der laufenden Aufnahme: Video oder GIF
    pub fn rec_interval(&self) -> Duration {
        if self.rec_video { self.video_interval() } else { self.gif_interval() }
    }

    /// Abstand zwischen zwei Live-Fotos (1–30 s)
    pub fn live_interval(&self, pin: bool) -> Option<Duration> {
        let s = if pin { self.pin_interval_s } else { self.live_interval_s };
        (s >= 0.5).then(|| Duration::from_secs_f32(s.clamp(1.0, 30.0)))
    }

    /// 0.0 = linkes Auge, 1.0 = rechtes Auge
    pub fn eye_t(&self) -> f32 {
        (self.eye_mix / 100.0).clamp(0.0, 1.0)
    }

    pub fn applied(mut self) -> LayerConfig {
        if self.mirror_only {
            self.gesture_mode = "off".into();
            self.photo_only = true;
            self.overlay = false;
            self.panel = false;
            self.panel_button = false;
            self.hud = false;
            self.hud_edit = false;
            self.daemon = DaemonMode::Off;
        }
        self
    }

    pub fn mirror_size(&self) -> (u32, u32) {
        match self.mirror_height {
            0..=720 => (1280, 720),
            721..=1080 => (1920, 1080),
            1081..=1440 => (2560, 1440),
            _ => (3840, 2160),
        }
    }

    pub fn mirror_interval(&self) -> Duration {
        Duration::from_secs_f32(1.0 / self.mirror_fps.clamp(15.0, 144.0))
    }

    pub fn mirror_eyes(&self) -> (bool, bool) {
        match self.mirror_view.as_str() {
            "left" => (false, false),
            "right" => (true, false),
            "both_right" => (true, true),
            _ => (false, true),
        }
    }

    /// Soll der Hintergrund-Dienst für dieses Spiel laufen? (Namen wie bei is_excluded)
    pub fn daemon_wanted(&self, names: &[&str]) -> bool {
        match self.daemon {
            DaemonMode::Off => false,
            DaemonMode::All => true,
            DaemonMode::Selected => self.daemon_apps.iter().any(|a| {
                let a = a.trim().to_lowercase();
                !a.is_empty() && names.iter().any(|n| n.to_lowercase().contains(&a))
            }),
        }
    }

    /// Ist diese App ausgeschlossen? Vergleich ohne Groß/Klein, Teilwort reicht
    /// ("wayvr" passt auch auf "WayVR-Dashboard").
    pub fn is_excluded(&self, names: &[&str]) -> Option<String> {
        self.excluded_apps.iter().find_map(|ex| {
            let ex = ex.trim().to_lowercase();
            if ex.is_empty() {
                return None;
            }
            names.iter().any(|n| n.to_lowercase().contains(&ex)).then(|| ex.clone())
        })
    }
}

pub fn path() -> Option<PathBuf> {
    let dir = dirs::config_dir().or_else(|| dirs::home_dir().map(|h| h.join(".config")))?;
    Some(dir.join("linuxvr-viewshot").join("layer.json"))
}

struct Cache {
    config: LayerConfig,
    modified: Option<SystemTime>,
    checked: Option<Instant>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// Aktuelle Einstellungen (liest die Datei neu, wenn sie sich geändert hat).
pub fn get() -> LayerConfig {
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = guard.get_or_insert_with(|| Cache { config: LayerConfig::default(), modified: None, checked: None });

    let due = cache.checked.is_none_or(|t| t.elapsed() >= Duration::from_millis(500));
    if due {
        cache.checked = Some(Instant::now());
        if let Some(p) = path() {
            let modified = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
            if modified != cache.modified {
                cache.modified = modified;
                cache.config = match std::fs::read_to_string(&p) {
                    Ok(text) => match serde_json::from_str::<LayerConfig>(&text).map(LayerConfig::applied) {
                        Ok(c) => {
                            crate::log!("Einstellungen geladen: {c:?}");
                            c
                        }
                        Err(e) => {
                            crate::log!("layer.json fehlerhaft ({e}) – Standardwerte");
                            LayerConfig::default()
                        }
                    },
                    Err(_) => LayerConfig::default(), // Datei gibt es (noch) nicht
                };
            }
        }
    }
    cache.config.clone()
}

/// Name des eigenen Prozesses (z. B. "VRChat.exe", "wayvr")
pub fn process_name() -> String {
    std::fs::read_to_string("/proc/self/comm").map(|s| s.trim().to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daemon_for_selected_games_only() {
        let c: LayerConfig = serde_json::from_str(r#"{"daemon": "selected", "daemon_apps": ["vrchat"]}"#).unwrap();
        assert!(c.daemon_wanted(&["VRChat", "VRChat.exe"]));
        assert!(!c.daemon_wanted(&["Beat Saber"]));
        assert!(LayerConfig::default().daemon_wanted(&["x"]));
        let off: LayerConfig = serde_json::from_str(r#"{"daemon": "off"}"#).unwrap();
        assert!(!off.daemon_wanted(&["VRChat"]));
    }

    #[test]
    fn exclusion_matches_case_insensitive_substring() {
        let c = LayerConfig { excluded_apps: vec!["WayVR".into(), "  ".into()], ..Default::default() };
        assert_eq!(c.is_excluded(&["wayvr-dashboard"]), Some("wayvr".into()));
        assert_eq!(c.is_excluded(&["VRChat", "VRChat.exe"]), None);
    }

    #[test]
    fn partial_json_uses_defaults() {
        let c: LayerConfig = serde_json::from_str(r#"{"eye_mix": 100}"#).unwrap();
        assert_eq!(c.eye_t(), 1.0);
        assert_eq!(c.frame_inset_cm, 7.0);
        assert_eq!(c.excluded_apps, vec!["wayvr".to_string()]);
        assert_eq!(c.detect_mode, DetectMode::Auto);
        assert_eq!(c.icon_position, IconPosition::BottomLeft);
    }

    #[test]
    fn photo_only_is_off_by_default() {
        assert!(!LayerConfig::default().photo_only);
        let c: LayerConfig = serde_json::from_str(r#"{"photo_only": true}"#).unwrap();
        assert!(c.photo_only);
    }

    #[test]
    fn live_interval_is_clamped() {
        let c: LayerConfig = serde_json::from_str(r#"{"live_interval_s": 0.7}"#).unwrap();
        assert_eq!(c.live_interval(false), Some(Duration::from_secs(1)));
        assert_eq!(LayerConfig::default().live_interval(false), Some(Duration::from_secs(3)));
        assert_eq!(LayerConfig::default().live_interval(true), Some(Duration::from_secs(3)));
    }

    #[test]
    fn live_interval_zero_means_once() {
        let c: LayerConfig = serde_json::from_str(r#"{"pin_interval_s": 0, "live_interval_s": 5}"#).unwrap();
        assert_eq!(c.live_interval(true), None);
        assert_eq!(c.live_interval(false), Some(Duration::from_secs(5)));
    }

    #[test]
    fn aspect_from_json() {
        let c: LayerConfig = serde_json::from_str(r#"{"aspect": "16:9"}"#).unwrap();
        assert_eq!(c.aspect, Aspect::Wide);
        assert_eq!(LayerConfig::default().aspect.ratio(), None);
        let c: LayerConfig = serde_json::from_str(r#"{"aspect": "1:1"}"#).unwrap();
        assert_eq!(c.aspect.ratio(), Some(1.0));
    }

    #[test]
    fn gif_limits_are_clamped() {
        let c: LayerConfig = serde_json::from_str(r#"{"gif_max_s": 99, "gif_fps": 100}"#).unwrap();
        assert_eq!(c.gif_max(), Duration::from_secs(15));
        assert!(c.gif_interval() >= Duration::from_millis(66));
        assert!(LayerConfig::default().gif_hold);
        let v: LayerConfig = serde_json::from_str(r#"{"rec_video": true, "video_fps": 99}"#).unwrap();
        assert!(v.rec_video && v.rec_interval() >= Duration::from_millis(33));
        assert!(!LayerConfig::default().rec_video);
        let s: LayerConfig = serde_json::from_str(r#"{"gif_stabilize": "lock"}"#).unwrap();
        assert_eq!(s.gif_stabilize, Stabilize::Lock);
        assert_eq!(LayerConfig::default().gif_stabilize, Stabilize::Off);
        assert!(LayerConfig::default().pin_lock);
        assert!(LayerConfig::default().gif_crop);
        let c: LayerConfig = serde_json::from_str(r#"{"gif_crop": false}"#).unwrap();
        assert!(!c.gif_crop);
    }

    #[test]
    fn endless_segments() {
        let d = LayerConfig::default();
        assert!(!d.gif_endless && d.video_split);
        assert_eq!(d.segment(true), d.gif_max());
        let c: LayerConfig = serde_json::from_str(r#"{"gif_endless": true, "gif_max_s": 10}"#).unwrap();
        assert_eq!(c.segment(false), Duration::from_secs(10), "♾ GIF: Stücke wie gif_max");
        assert_eq!(c.segment(true), Duration::from_secs(10), "♾ Video geteilt");
        let c: LayerConfig = serde_json::from_str(r#"{"gif_endless": true, "video_split": false}"#).unwrap();
        assert_eq!(c.segment(true), c.endless_max(), "♾ Video am Stück bis 5 min");
        assert_eq!(c.segment(false), c.gif_max(), "GIF bleibt immer geteilt");
    }

    #[test]
    fn gesture_mode_from_json() {
        use crate::gesture::Mode;
        assert_eq!(LayerConfig::default().gesture_mode(), Mode::Auto, "neue Nutzer: 🔫 Auto");
        let c: LayerConfig = serde_json::from_str(r#"{"gesture_mode": "on"}"#).unwrap();
        assert_eq!(c.gesture_mode(), Mode::On);
        let c: LayerConfig = serde_json::from_str(r#"{"gesture_mode": "off"}"#).unwrap();
        assert_eq!(c.gesture_mode(), Mode::Off);
        let c: LayerConfig = serde_json::from_str(r#"{"gesture_mode": "on", "stream_rec": true}"#).unwrap();
        assert_eq!(c.gesture_mode(), Mode::Off, "🎥 Desktop-GIF pausiert den Rahmen");
    }

    #[test]
    fn mirror_defaults_and_choices() {
        let d = LayerConfig::default();
        assert_eq!((d.mirror_size(), d.mirror_fps, d.mirror_eyes()), ((1920, 1080), 60.0, (false, true)));
        let c: LayerConfig = serde_json::from_str(r#"{"mirror_view": "right", "mirror_height": 2160, "mirror_fps": 999}"#).unwrap();
        assert_eq!((c.mirror_size(), c.mirror_eyes()), ((3840, 2160), (true, false)));
        assert!(c.mirror_interval() >= Duration::from_micros(6900));
    }

    #[test]
    fn mirror_only_switches_everything_else_off() {
        let c: LayerConfig = serde_json::from_str(r#"{"mirror_only": true, "overlay": true, "gesture_mode": "on"}"#).unwrap();
        let c = c.applied();
        assert_eq!(c.gesture_mode(), crate::gesture::Mode::Off);
        assert!(!c.panel && !c.panel_button && !c.overlay && !c.hud && !c.daemon_wanted(&["VRChat"]));
        let d = LayerConfig::default().applied();
        assert!(d.panel && d.panel_button && d.hud && d.daemon_wanted(&["VRChat"]));
    }

    #[test]
    fn icon_position_from_json() {
        let c: LayerConfig = serde_json::from_str(r#"{"icon_position": "top_right"}"#).unwrap();
        assert_eq!(c.icon_position, IconPosition::TopRight);
        assert!(c.icon_position.is_top() && !c.icon_position.is_left());
    }

    #[test]
    fn buttons_from_json() {
        let c: LayerConfig =
            serde_json::from_str(r#"{"detect_mode": "manual", "shutter": "both", "mode_button": "left"}"#).unwrap();
        let b = c.buttons();
        assert_eq!((b.shutter, b.mode), (Combo::Both, Some(Combo::Left)));
        // gleiche Taste → kein Typ-Wechsel
        let c: LayerConfig =
            serde_json::from_str(r#"{"detect_mode": "manual", "shutter": "left", "mode_button": "left"}"#).unwrap();
        assert_eq!(c.buttons().mode, None);
        // auto → Typ-Wechsel auch (🪄 Auto ↔ 🔁 Lens)
        assert_eq!(LayerConfig::default().buttons().mode, Some(Combo::Left));
    }
}
