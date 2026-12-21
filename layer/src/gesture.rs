//! Gesten-Logik – reines Rust, kein OpenXR. Dadurch per `cargo test` testbar.
//!
//! Ablauf:
//!   Idle ──(beide Grips, kein Trigger/Knopf, Hände auseinander)──► Arming
//!   Arming ──(0,4 s gehalten)──► Active   (kurzes Vibrieren = Rahmen ist da)
//!   Active ──(Auslöser-Trigger)──► Foto! ──► Cooldown
//!   (mit 🎞 GIF: Auslöser ──► Holding ──(schnell los)──► Foto!
//!                                     ──(HOLD_TIME gehalten)──► Recording ──(los)──► GIF fertig)
//!   Active ──(Typ-Trigger, nur manuell)──► Typ wechseln ──► Cooldown
//!   Cooldown ──(Trigger losgelassen)──► Active
//!   Grips loslassen ──► Idle   (aus jedem Zustand)
//!
//! 🖐 Modus (`Config::mode`, aus layer.json "gesture_mode"):
//!   On   = wie immer
//!   Off  = Geste komplett aus (offener Rahmen geht zu)
//!   Auto = 🔫 Waffen-Schutz: erkennt Zwei-Hand-Waffen → Blocked, bis ein Grip
//!          losgelassen wird. Waffe heißt (solange der Rahmen noch zu ist):
//!          · Hände hintereinander statt nebeneinander (wie an einem Gewehr)
//!          · ein Schuss (Trigger ganz durch) bei gehaltenen Grips
//!          · zweite Hand greift viel später zu (> GRAB_WINDOW)
//!          Kleinigkeiten (Hände noch nah, Trigger leicht berührt) blockieren NICHT.
//!
//! Welche Trigger was tun, steht in `Buttons` (aus layer.json):
//! links / rechts / beide. Ist irgendwo "beide" eingestellt, wartet ein
//! einzelner Trigger kurz (COMBO_WINDOW), ob der zweite noch dazukommt.

use crate::config::Combo;
use std::time::{Duration, Instant};

/// So lange darf der zweite Trigger "nachkommen", damit es als "beide" zählt
pub const COMBO_WINDOW: Duration = Duration::from_millis(150);

/// 🎞 So lange den Auslöser halten, bis aus dem Foto ein GIF wird
pub const HOLD_TIME: Duration = Duration::from_millis(450);

/// 🔫 So weit auseinander dürfen die beiden Grips gedrückt werden (Auto)
pub const GRAB_WINDOW: Duration = Duration::from_millis(1000);

/// 🖐 Rahmen-Geste: an / aus / automatisch mit Waffen-Schutz
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    On,
    Off,
    Auto,
}

/// 🔫 Warum der Rahmen gerade gesperrt ist (fürs Log)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// Hände hintereinander wie an einer Waffe
    InLine,
    /// Trigger ganz gedrückt, bevor der Rahmen da war
    Shot,
    /// Zweite Hand kam zu spät dazu
    LateGrab,
}

/// Tastenbelegung für den offenen Rahmen
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buttons {
    pub shutter: Combo,
    /// Typ wechseln (Bild → Text → QR) – None = automatischer Modus
    pub mode: Option<Combo>,
    /// 🎞 Auslöser halten = GIF. Dann kommt das Foto erst beim Loslassen.
    pub hold: bool,
}

impl Default for Buttons {
    fn default() -> Self {
        Self { shutter: Combo::Right, mode: None, hold: false }
    }
}

impl Buttons {
    fn uses_both(&self) -> bool {
        self.shutter == Combo::Both || self.mode == Some(Combo::Both)
    }
}

/// Alles, was wir pro Frame von den Controllern lesen.
#[derive(Clone, Copy, Debug, Default)]
pub struct Inputs {
    pub grip: [f32; 2],    // 0 = links, 1 = rechts
    pub trigger: [f32; 2],
    /// A/B/X/Y oder Stick-Klick irgendwo gedrückt
    pub buttons: bool,
    /// Abstand der Hände in Metern (None = unbekannt)
    pub hand_distance: Option<f32>,
    /// 🔫 Anteil des Abstands in Zeigerichtung der rechten Hand (0 = nebeneinander,
    /// 1 = genau hintereinander wie an einem Gewehr). None = unbekannt
    pub in_line: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Arming(Instant),
    Active,
    /// Trigger gedrückt, noch unklar ob einer oder beide (seit, welche Hände)
    Pressing(Instant, [bool; 2]),
    /// 🎞 Auslöser gedrückt (seit, welcher) – Foto oder GIF? Hängt am Loslassen.
    Holding(Instant, Combo),
    /// 🎞 GIF läuft, bis der Auslöser losgelassen wird
    Recording(Combo),
    Cooldown,
    /// 🔫 Grips werden fürs Spiel gehalten (Waffe) – erst nach Loslassen wieder möglich
    Blocked(Block),
}

/// Was der Layer nach einem Update tun soll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    None,
    FrameActivated,
    TakePhoto,
    /// Typ weiterschalten (nur manueller Modus)
    CycleType,
    /// 🎞 Auslöser lange gehalten → GIF-Aufnahme beginnt
    GifStart,
    /// 🎞 Auslöser losgelassen → GIF fertig
    GifStop,
    FrameClosed,
}

pub struct Config {
    pub grip_on: f32,
    pub grip_off: f32,
    pub trigger_idle: f32,
    pub trigger_fire: f32,
    pub min_hand_distance: f32,
    pub hold_time: Duration,
    /// 🖐 an / aus / Auto (🔫 Waffen-Schutz)
    pub mode: Mode,
    /// 🔫 Ab diesem `in_line`-Wert gelten die Hände als „hintereinander“
    pub in_line_max: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            grip_on: 0.8,       // Grip gilt als gedrückt
            grip_off: 0.5,      // darunter: losgelassen (Hysterese gegen Flackern)
            trigger_idle: 0.2,  // Trigger gilt als "nicht gedrückt"
            trigger_fire: 0.8,  // Trigger löst aus
            min_hand_distance: 0.15,
            hold_time: Duration::from_millis(400),
            mode: Mode::On,
            in_line_max: 0.7,
        }
    }
}

pub struct Gesture {
    pub cfg: Config,
    pub state: State,
    /// 🔫 Wann welcher Grip gedrückt wurde (None = losgelassen)
    pressed_at: [Option<Instant>; 2],
}

impl Default for Gesture {
    fn default() -> Self {
        Self::new()
    }
}

impl Gesture {
    pub fn new() -> Self {
        Self { cfg: Config::default(), state: State::Idle, pressed_at: [None, None] }
    }

    /// Welche Aktion gehört zu diesen Triggern? Danach: Cooldown.
    fn resolve(&mut self, hands: [bool; 2], b: &Buttons, now: Instant) -> Event {
        let combo = match hands {
            [true, true] => Combo::Both,
            [true, false] => Combo::Left,
            _ => Combo::Right,
        };
        self.state = State::Cooldown;
        if combo == b.shutter && b.hold {
            // 🎞 erst schauen, wie lange gehalten wird
            self.state = State::Holding(now, combo);
            Event::None
        } else if combo == b.shutter {
            Event::TakePhoto
        } else if Some(combo) == b.mode {
            Event::CycleType
        } else {
            Event::None
        }
    }

    /// Ist der Auslöser (diese Hand / bei „beide“ irgendeine) noch gedrückt?
    fn still_held(&self, i: &Inputs, combo: Combo) -> bool {
        let down = |h: usize| i.trigger[h] >= self.cfg.trigger_idle;
        match combo {
            Combo::Left => down(0),
            Combo::Right => down(1),
            Combo::Both => down(0) || down(1),
        }
    }

    /// 🔫 Sieht das nach einer Waffe aus? (nur im Auto-Modus, nur solange der Rahmen zu ist)
    fn weapon(&self, i: &Inputs, hands_apart: bool) -> Option<Block> {
        let c = &self.cfg;
        if c.mode != Mode::Auto {
            return None;
        }
        if i.trigger[0] >= c.trigger_fire || i.trigger[1] >= c.trigger_fire {
            return Some(Block::Shot);
        }
        if let [Some(l), Some(r)] = self.pressed_at {
            if l.max(r).duration_since(l.min(r)) > GRAB_WINDOW {
                return Some(Block::LateGrab);
            }
        }
        if hands_apart && i.in_line.is_some_and(|f| f >= c.in_line_max) {
            return Some(Block::InLine);
        }
        None
    }

    /// 🔫 Wann ein Grip gedrückt / losgelassen wurde
    fn track_grips(&mut self, i: &Inputs, now: Instant) {
        for h in 0..2 {
            if i.grip[h] < self.cfg.grip_off {
                self.pressed_at[h] = None;
            } else if i.grip[h] >= self.cfg.grip_on && self.pressed_at[h].is_none() {
                self.pressed_at[h] = Some(now);
            }
        }
    }

    pub fn update(&mut self, i: &Inputs, now: Instant, b: &Buttons) -> Event {
        self.track_grips(i, now);
        let c = &self.cfg;
        let grips_held = c.mode != Mode::Off && i.grip[0] >= c.grip_off && i.grip[1] >= c.grip_off;
        let grips_pressed = i.grip[0] >= c.grip_on && i.grip[1] >= c.grip_on;
        let triggers_idle = i.trigger[0] < c.trigger_idle && i.trigger[1] < c.trigger_idle;
        let fired = [i.trigger[0] >= c.trigger_fire, i.trigger[1] >= c.trigger_fire];
        let hands_apart = i.hand_distance.is_none_or(|d| d >= c.min_hand_distance);
        let weapon = if grips_pressed { self.weapon(i, hands_apart) } else { None };
        let c = &self.cfg;

        // Grips losgelassen → immer zurück zu Idle
        if !grips_held {
            let was_open = matches!(
                self.state,
                State::Active | State::Pressing(..) | State::Holding(..) | State::Recording(_) | State::Cooldown
            );
            self.state = State::Idle;
            return if was_open { Event::FrameClosed } else { Event::None };
        }

        match self.state {
            State::Idle | State::Arming(_) if weapon.is_some() => {
                // 🔫 Waffe erkannt → erst loslassen und neu greifen
                self.state = State::Blocked(weapon.unwrap());
                Event::None
            }
            State::Idle => {
                if grips_pressed && triggers_idle && !i.buttons && hands_apart {
                    self.state = State::Arming(now);
                }
                Event::None
            }
            State::Arming(since) => {
                // Während der Haltezeit darf nichts anderes gedrückt werden
                if !triggers_idle || i.buttons || !hands_apart {
                    self.state = State::Idle;
                    Event::None
                } else if now.duration_since(since) >= c.hold_time {
                    self.state = State::Active;
                    Event::FrameActivated
                } else {
                    Event::None
                }
            }
            State::Active => {
                if fired == [false, false] {
                    Event::None
                } else if fired == [true, true] || !b.uses_both() {
                    // eindeutig → sofort, ohne Wartezeit
                    self.resolve(fired, b, now)
                } else {
                    self.state = State::Pressing(now, fired);
                    Event::None
                }
            }
            State::Pressing(since, hands) => {
                let hands = [hands[0] || fired[0], hands[1] || fired[1]];
                if hands == [true, true] || now.duration_since(since) >= COMBO_WINDOW || fired == [false, false] {
                    // beide da / Zeit um / schon wieder losgelassen (kurzes Antippen)
                    self.resolve(hands, b, now)
                } else {
                    self.state = State::Pressing(since, hands);
                    Event::None
                }
            }
            State::Holding(since, combo) => {
                if !self.still_held(i, combo) {
                    // kurz gedrückt → normales Foto
                    self.state = State::Active;
                    Event::TakePhoto
                } else if now.duration_since(since) >= HOLD_TIME {
                    self.state = State::Recording(combo);
                    Event::GifStart
                } else {
                    Event::None
                }
            }
            State::Recording(combo) => {
                if self.still_held(i, combo) {
                    Event::None
                } else {
                    self.state = State::Active;
                    Event::GifStop
                }
            }
            State::Cooldown => {
                if triggers_idle {
                    self.state = State::Active;
                }
                Event::None
            }
            State::Blocked(_) => Event::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inp(grip: f32, trig: [f32; 2], buttons: bool) -> Inputs {
        Inputs { grip: [grip, grip], trigger: trig, buttons, hand_distance: Some(0.3), in_line: None }
    }
    const NO: [f32; 2] = [0.0, 0.0];
    const L: [f32; 2] = [1.0, 0.0];
    const R: [f32; 2] = [0.0, 1.0];
    const BOTH: [f32; 2] = [1.0, 1.0];
    fn ms(t0: Instant, n: u64) -> Instant {
        t0 + Duration::from_millis(n)
    }
    /// Geste bis "Rahmen aktiv" durchspielen
    fn active(b: &Buttons) -> (Gesture, Instant) {
        let mut g = Gesture::new();
        let t0 = Instant::now();
        g.update(&inp(1.0, NO, false), t0, b);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t0, 450), b), Event::FrameActivated);
        (g, ms(t0, 450))
    }

    #[test]
    fn full_flow_right_trigger() {
        let b = Buttons::default(); // Auslöser rechts, automatisch
        let (mut g, t) = active(&b);
        // linker Trigger tut nichts
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 10), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 20), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 30), &b), Event::TakePhoto);
        // Trigger gehalten → kein zweites Foto
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 100), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 200), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 300), &b), Event::TakePhoto);
        assert_eq!(g.update(&inp(0.0, NO, false), ms(t, 400), &b), Event::FrameClosed);
    }

    #[test]
    fn manual_mode_cycles_with_left() {
        let b = Buttons { shutter: Combo::Right, mode: Some(Combo::Left), hold: false };
        let (mut g, t) = active(&b);
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 10), &b), Event::CycleType);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 20), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 30), &b), Event::TakePhoto);
    }

    #[test]
    fn both_waits_for_second_trigger() {
        let b = Buttons { shutter: Combo::Both, mode: Some(Combo::Left), hold: false };
        let (mut g, t) = active(&b);
        // links zuerst, rechts 80 ms später → "beide" = Foto
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 10), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, BOTH, false), ms(t, 90), &b), Event::TakePhoto);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 200), &b), Event::None);
        // nur links, lange gehalten → Typ wechseln (nach dem Zeitfenster)
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 300), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 400), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 460), &b), Event::CycleType);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 500), &b), Event::None);
        // links nur kurz angetippt → auch Typ wechseln
        assert_eq!(g.update(&inp(1.0, L, false), ms(t, 600), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 620), &b), Event::CycleType);
    }

    #[test]
    fn single_trigger_ignored_when_shutter_is_both() {
        let b = Buttons { shutter: Combo::Both, mode: None, hold: false };
        let (mut g, t) = active(&b);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 10), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 200), &b), Event::None);
        assert_eq!(g.state, State::Cooldown);
    }

    #[test]
    fn hold_tap_is_photo_on_release() {
        let b = Buttons { hold: true, ..Buttons::default() };
        let (mut g, t) = active(&b);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 10), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 100), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 150), &b), Event::TakePhoto);
        assert_eq!(g.state, State::Active);
    }

    #[test]
    fn hold_long_records_gif() {
        let b = Buttons { hold: true, ..Buttons::default() };
        let (mut g, t) = active(&b);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 10), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 300), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 500), &b), Event::GifStart);
        assert_eq!(g.update(&inp(1.0, [0.0, 0.5], false), ms(t, 3000), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 3100), &b), Event::GifStop);
        // danach wieder normal fotografierbar
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 3200), &b), Event::None);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 3250), &b), Event::TakePhoto);
    }

    #[test]
    fn grips_released_while_recording_closes_frame() {
        let b = Buttons { hold: true, ..Buttons::default() };
        let (mut g, t) = active(&b);
        g.update(&inp(1.0, R, false), ms(t, 10), &b);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t, 500), &b), Event::GifStart);
        assert_eq!(g.update(&inp(0.0, R, false), ms(t, 900), &b), Event::FrameClosed);
    }

    #[test]
    fn trigger_before_frame_does_nothing() {
        let b = Buttons::default();
        let mut g = Gesture::new();
        let t0 = Instant::now();
        // Grip + Trigger gleichzeitig (z. B. normales Greifen im Spiel) → kein Rahmen
        g.update(&inp(1.0, BOTH, false), t0, &b);
        assert_eq!(g.update(&inp(1.0, BOTH, false), t0 + Duration::from_secs(1), &b), Event::None);
        assert_eq!(g.state, State::Idle);
    }

    #[test]
    fn button_cancels_arming() {
        let b = Buttons::default();
        let mut g = Gesture::new();
        let t0 = Instant::now();
        g.update(&inp(1.0, NO, false), t0, &b);
        g.update(&inp(1.0, NO, true), ms(t0, 100), &b);
        assert_eq!(g.state, State::Idle);
    }

    fn auto() -> Gesture {
        let mut g = Gesture::new();
        g.cfg.mode = Mode::Auto;
        g
    }

    #[test]
    fn off_never_opens_and_closes_open_frame() {
        let b = Buttons::default();
        let (mut g, t) = active(&b);
        g.cfg.mode = Mode::Off;
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 10), &b), Event::FrameClosed);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t, 2000), &b), Event::None);
        assert_eq!(g.state, State::Idle);
    }

    #[test]
    fn auto_normal_frame_still_opens() {
        let b = Buttons::default();
        let mut g = auto();
        let t0 = Instant::now();
        // Grips zu, Hände erst nah, Trigger leicht berührt → kein Block, nur warten
        let mut i = inp(1.0, [0.3, 0.0], false);
        i.hand_distance = Some(0.05);
        i.in_line = Some(0.9);
        g.update(&i, t0, &b);
        assert_eq!(g.state, State::Idle);
        // Hände auseinander, nebeneinander → Rahmen
        let mut i = inp(1.0, NO, false);
        i.in_line = Some(0.2);
        g.update(&i, ms(t0, 300), &b);
        assert_eq!(g.update(&i, ms(t0, 750), &b), Event::FrameActivated);
    }

    #[test]
    fn auto_hands_in_line_is_weapon() {
        let b = Buttons::default();
        let mut g = auto();
        let t0 = Instant::now();
        let mut i = inp(1.0, NO, false);
        i.in_line = Some(0.9);
        g.update(&i, t0, &b);
        assert_eq!(g.update(&i, ms(t0, 2000), &b), Event::None);
        assert_eq!(g.state, State::Blocked(Block::InLine));
        // nebeneinander reicht nicht – erst loslassen
        i.in_line = Some(0.1);
        assert_eq!(g.update(&i, ms(t0, 3000), &b), Event::None);
        g.update(&inp(0.0, NO, false), ms(t0, 3100), &b);
        g.update(&i, ms(t0, 3200), &b);
        assert_eq!(g.update(&i, ms(t0, 3700), &b), Event::FrameActivated);
    }

    #[test]
    fn auto_shot_blocks_until_regrab() {
        let b = Buttons::default();
        let mut g = auto();
        let t0 = Instant::now();
        g.update(&inp(1.0, NO, false), t0, &b);
        g.update(&inp(1.0, R, false), ms(t0, 200), &b);
        assert_eq!(g.state, State::Blocked(Block::Shot));
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t0, 2000), &b), Event::None);
    }

    #[test]
    fn auto_late_second_hand_is_weapon() {
        let b = Buttons::default();
        let mut g = auto();
        let t0 = Instant::now();
        let mut i = inp(1.0, NO, false);
        i.grip = [1.0, 0.0];
        g.update(&i, t0, &b);
        g.update(&inp(1.0, NO, false), ms(t0, 1500), &b);
        assert_eq!(g.state, State::Blocked(Block::LateGrab));
    }

    #[test]
    fn auto_shot_in_open_frame_is_photo() {
        let b = Buttons::default();
        let mut g = auto();
        let t0 = Instant::now();
        g.update(&inp(1.0, NO, false), t0, &b);
        assert_eq!(g.update(&inp(1.0, NO, false), ms(t0, 450), &b), Event::FrameActivated);
        assert_eq!(g.update(&inp(1.0, R, false), ms(t0, 500), &b), Event::TakePhoto);
    }

    #[test]
    fn hands_too_close() {
        let b = Buttons::default();
        let mut g = Gesture::new();
        let t0 = Instant::now();
        let mut i = inp(1.0, NO, false);
        i.hand_distance = Some(0.05);
        g.update(&i, t0, &b);
        assert_eq!(g.update(&i, t0 + Duration::from_secs(1), &b), Event::None);
    }
}
