use crate::input::{Hand, Input};
use crate::mirror::{self, Mirror};
use crate::overlays::{Overlays, RED, WHITE};
use crate::vr::Vr;
use linuxvr_viewshot_layer::backend::{self, Choice};
use linuxvr_viewshot_layer::frame::{self, EdgeQuad, Rect};
use linuxvr_viewshot_layer::gesture::{self, Event, Gesture, State};
use linuxvr_viewshot_layer::icons::{self, PhotoType};
use linuxvr_viewshot_layer::{config, log, panel, save};
use openxr_sys as xr;
use std::time::{Duration, Instant};

const MIRROR_RETRY: Duration = Duration::from_secs(30);
const FLASH: Duration = Duration::from_millis(150);

pub struct View {
    pub eye: xr::Posef,
    pub fov: xr::Fovf,
    pub img: Rect,
}

pub fn inputs(hands: &[Hand; 2], head: Option<&xr::Posef>) -> gesture::Inputs {
    let (l, r) = (hands[0].pose, hands[1].pose);
    let diff = l.zip(r).map(|(l, r)| xr::Vector3f {
        x: l.position.x - r.position.x,
        y: l.position.y - r.position.y,
        z: l.position.z - r.position.z,
    });
    let distance = diff.map(|d| (d.x * d.x + d.y * d.y + d.z * d.z).sqrt());
    let in_line = diff.zip(head).and_then(|(d, h)| {
        let local = panel::rotate(panel::inverse(h).orientation, d);
        let dist = (local.x * local.x + local.y * local.y + local.z * local.z).sqrt();
        (dist > 0.01).then(|| local.z.abs() / dist)
    });
    gesture::Inputs {
        grip: [hands[0].grip, hands[1].grip],
        trigger: [hands[0].trigger, hands[1].trigger],
        buttons: hands[0].buttons || hands[1].buttons,
        hand_distance: distance,
        in_line,
    }
}

pub fn frame_open(state: State) -> bool {
    matches!(state, State::Active | State::Pressing(..) | State::Holding(..) | State::Recording(_) | State::Cooldown)
}

pub fn crop(view: &View, hands: &[Hand; 2], cfg: &config::LayerConfig) -> Option<(Rect, f32)> {
    let project = |h: &Hand| h.pose.and_then(|p| frame::project(&view.eye, &view.fov, p.position));
    let (a, b) = (project(&hands[0])?, project(&hands[1])?);
    let rect = frame::crop_rect(view.img, &view.fov, Some(a), Some(b), cfg.inset_m(), cfg.aspect.ratio());
    Some((rect, (a.depth + b.depth) * 0.5))
}

fn frame_size_m(fov: &xr::Fovf, img: Rect, rect: Rect, depth: f32) -> (f32, f32) {
    let w = (fov.angle_right.tan() - fov.angle_left.tan()) * depth * rect.w as f32 / img.w.max(1) as f32;
    let h = (fov.angle_up.tan() - fov.angle_down.tan()) * depth * rect.h as f32 / img.h.max(1) as f32;
    (w, h)
}

fn scale_rect(rect: Rect, from: Rect, to_w: u32, to_h: u32) -> Rect {
    let sx = to_w as f32 / from.w.max(1) as f32;
    let sy = to_h as f32 / from.h.max(1) as f32;
    let x = ((rect.x - from.x) as f32 * sx).floor().max(0.0) as i32;
    let y = ((rect.y - from.y) as f32 * sy).floor().max(0.0) as i32;
    let w = ((rect.w as f32 * sx).ceil() as i32).min(to_w as i32 - x);
    let h = ((rect.h as f32 * sy).ceil() as i32).min(to_h as i32 - y);
    Rect { x, y, w, h }
}

struct Loop {
    vr: Vr,
    input: Input,
    overlays: Overlays,
    gesture: Gesture,
    mirror: Option<Mirror>,
    mirror_failed: Option<Instant>,
    flash_until: Option<Instant>,
    paused: bool,
}

pub fn run() -> Result<(), String> {
    let vr = Vr::init()?;
    log::set_app("SteamVR");
    log!("SteamVR verbunden – viewshot-steamvr läuft");
    if let Err(e) = crate::autostart::register(&vr, true) {
        log!("SteamVR: Autostart nicht eingerichtet: {e}");
    }
    let input = Input::new(&vr)?;
    let overlays = Overlays::new(&vr)?;
    let mut l = Loop {
        vr,
        input,
        overlays,
        gesture: Gesture::new(),
        mirror: None,
        mirror_failed: None,
        flash_until: None,
        paused: false,
    };
    while !l.vr.quit_requested() {
        l.vr.wait_frame();
        l.step();
    }
    log!("SteamVR beendet – viewshot-steamvr hört auf");
    linuxvr_viewshot_layer::daemon_hello(true);
    l.overlays.destroy(&l.vr);
    if let Some(m) = l.mirror.as_mut() {
        m.release(&l.vr);
    }
    l.vr.shutdown();
    Ok(())
}

impl Loop {
    fn view(&self, right: bool, head: &xr::Posef) -> Option<View> {
        let (offset, fov) = self.vr.eye(right)?;
        let (w, h) = self.vr.render_size();
        Some(View { eye: panel::mul(head, &offset), fov, img: Rect { x: 0, y: 0, w: w as i32, h: h as i32 } })
    }

    fn step(&mut self) {
        let cfg = config::get();
        let choice = Choice::parse(&cfg.vr_backend);
        if !backend::overlay_should_run(choice) {
            if !self.paused {
                log!("VR-System: OpenXR gewählt – viewshot-steamvr pausiert");
                self.overlays.hide(&self.vr);
                self.paused = true;
            }
            return;
        }
        if self.paused {
            log!("VR-System: {} – viewshot-steamvr wieder aktiv", choice.as_str());
            self.paused = false;
        }
        linuxvr_viewshot_layer::daemon_hello(false);
        let hands = self.input.update(&self.vr);
        let head = self.vr.hmd_pose(0.0);
        let right_eye = cfg.eye_t() > 0.5;
        let view = head.as_ref().and_then(|h| self.view(right_eye, h));
        let inputs = inputs(&hands, head.as_ref());
        self.gesture.cfg.mode = if cfg.stream_rec { gesture::Mode::Off } else { cfg.gesture_mode() };
        let was_blocked = matches!(self.gesture.state, State::Blocked(_));
        let mut event = self.gesture.update(&inputs, Instant::now(), &cfg.buttons());
        if let (State::Blocked(why), false) = (self.gesture.state, was_blocked) {
            log!("🔫 Waffe erkannt ({why:?}) – Rahmen erst nach Loslassen wieder");
        }
        if event == Event::GifStart {
            log!("GIF/Video gibt es unter SteamVR noch nicht – stattdessen ein Foto");
            event = Event::TakePhoto;
        }
        match event {
            Event::FrameActivated => {
                self.input.vibrate(&self.vr, None, 40, 0.3);
                log!("Rahmen aktiv");
            }
            Event::TakePhoto => {
                self.input.vibrate(&self.vr, None, 80, 0.8);
                self.flash_until = Some(Instant::now() + FLASH);
                match view.as_ref() {
                    Some(v) => self.take_photo(v, &hands, &cfg, right_eye),
                    None => log!("Foto: Kopf nicht getrackt"),
                }
            }
            Event::CycleType => {
                self.input.vibrate(&self.vr, None, 25, 0.4);
                log!("Typ gewechselt: {}", icons::cycle(cfg.manual()).as_str());
            }
            Event::FrameClosed => log!("Rahmen geschlossen"),
            _ => {}
        }
        self.draw(view.as_ref(), &hands, &cfg);
    }

    fn draw(&mut self, view: Option<&View>, hands: &[Hand; 2], cfg: &config::LayerConfig) {
        let shown = frame_open(self.gesture.state)
            .then_some(view)
            .flatten()
            .and_then(|v| crop(v, hands, cfg).map(|(rect, depth)| (v, rect, depth)));
        let Some((v, rect, depth)) = shown else {
            self.overlays.hide(&self.vr);
            return;
        };
        let thickness = depth * 0.008;
        let edges: [EdgeQuad; 4] = frame::edge_quads(&v.eye, &v.fov, v.img, rect, depth, thickness);
        let flash = self.flash_until.is_some_and(|t| Instant::now() < t);
        let icon = cfg.buttons().mode.is_some().then(|| {
            let (w, h) = frame_size_m(&v.fov, v.img, rect, depth);
            let size = (depth * 0.09).min(w.min(h) * 0.25);
            let e = frame::corner_quad(&v.eye, &v.fov, v.img, rect, depth, size, thickness * 1.5, cfg.icon_position);
            (e, icons::current(cfg.manual()))
        });
        self.overlays.show(&self.vr, &edges, if flash { WHITE } else { RED }, icon);
    }

    fn ensure_mirror(&mut self) -> bool {
        if self.mirror.is_none() && !self.mirror_failed.is_some_and(|t| t.elapsed() < MIRROR_RETRY) {
            match Mirror::new() {
                Ok(m) => {
                    log!("SteamVR: OpenGL für das Spiegelbild bereit");
                    self.mirror = Some(m);
                }
                Err(e) => {
                    log!("SteamVR: kein OpenGL für das Spiegelbild: {e}");
                    self.mirror_failed = Some(Instant::now());
                }
            }
        }
        self.mirror.is_some()
    }

    fn take_photo(&mut self, view: &View, hands: &[Hand; 2], cfg: &config::LayerConfig, right_eye: bool) {
        let Some((rect, _)) = crop(view, hands, cfg) else {
            log!("Foto: Hände nicht getrackt");
            return;
        };
        if !self.ensure_mirror() {
            return;
        }
        let Some(mirror) = self.mirror.as_mut() else { return };
        let picture = match mirror.read(&self.vr, right_eye) {
            Ok(p) => p,
            Err(e) => {
                log!("Foto: Spiegelbild von SteamVR nicht lesbar: {e}");
                return;
            }
        };
        let kind = icons::current(cfg.manual());
        if matches!(kind, PhotoType::Lens | PhotoType::Pin) {
            log!("🔁 Lens / 📌 Pin gibt es unter SteamVR noch nicht – stattdessen ein Foto");
        }
        let target = scale_rect(rect, view.img, picture.width, picture.height);
        let tag = kind.tag();
        std::thread::spawn(move || save_photo(picture, target, tag));
    }
}

fn save_photo(mut p: mirror::Picture, rect: Rect, tag: Option<&'static str>) {
    if std::env::var_os("VIEWSHOT_STEAMVR_NOFLIP").is_none() {
        mirror::flip_rows(&mut p.rgba, p.width, p.height);
    }
    if rect.w < 1 || rect.h < 1 {
        log!("Foto: Ausschnitt leer");
        return;
    }
    let rgb = mirror::crop_rgb(&p.rgba, p.width, rect.x, rect.y, rect.w, rect.h);
    let dir = save::picture_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        log!("Ordner {} kann nicht angelegt werden: {e}", dir.display());
        return;
    }
    let path = dir.join(save::photo_name());
    let text: Vec<(&str, &str)> = tag.map(|t| ("ViewShot-Type", t)).into_iter().collect();
    match save::write_png(&path, &rgb, rect.w as u32, rect.h as u32, &text) {
        Ok(()) => log!("Foto gespeichert (SteamVR): {} ({}x{} aus {}x{})", path.display(), rect.w, rect.h, p.width, p.height),
        Err(e) => log!("Foto speichern fehlgeschlagen: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(x: f32, z: f32) -> xr::Posef {
        xr::Posef {
            orientation: xr::Quaternionf { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            position: xr::Vector3f { x, y: 0.0, z },
        }
    }

    #[test]
    fn inputs_side_by_side() {
        let mut hands = [Hand::default(); 2];
        hands[0].pose = Some(pose(-0.2, -0.5));
        hands[1].pose = Some(pose(0.2, -0.5));
        hands[1].buttons = true;
        let i = inputs(&hands, Some(&pose(0.0, 0.0)));
        assert!((i.hand_distance.unwrap() - 0.4).abs() < 1e-5);
        assert!(i.in_line.unwrap() < 0.01);
        assert!(i.buttons);
    }

    #[test]
    fn inputs_like_a_rifle() {
        let mut hands = [Hand::default(); 2];
        hands[0].pose = Some(pose(0.0, -0.6));
        hands[1].pose = Some(pose(0.0, -0.2));
        assert!(inputs(&hands, Some(&pose(0.0, 0.0))).in_line.unwrap() > 0.99);
    }

    #[test]
    fn crop_between_hands() {
        let q = std::f32::consts::FRAC_PI_4;
        let view = View {
            eye: pose(0.0, 0.0),
            fov: xr::Fovf { angle_left: -q, angle_right: q, angle_up: q, angle_down: -q },
            img: Rect { x: 0, y: 0, w: 1000, h: 1000 },
        };
        let mut hands = [Hand::default(); 2];
        let mut a = pose(-0.3, -1.0);
        a.position.y = 0.3;
        let mut b = pose(0.3, -1.0);
        b.position.y = -0.3;
        hands[0].pose = Some(a);
        hands[1].pose = Some(b);
        let (rect, depth) = crop(&view, &hands, &config::LayerConfig::default()).unwrap();
        assert!((depth - 1.0).abs() < 1e-4);
        assert!(rect.x > 300 && rect.x < 400 && rect.w > 200 && rect.w < 400);
    }

    #[test]
    fn rect_scales_to_picture() {
        let r = scale_rect(Rect { x: 100, y: 200, w: 300, h: 400 }, Rect { x: 0, y: 0, w: 1000, h: 1000 }, 500, 500);
        assert_eq!(r, Rect { x: 50, y: 100, w: 150, h: 200 });
        let edge = scale_rect(Rect { x: 900, y: 900, w: 100, h: 100 }, Rect { x: 0, y: 0, w: 1000, h: 1000 }, 999, 999);
        assert!(edge.x + edge.w <= 999 && edge.y + edge.h <= 999);
    }

    #[test]
    fn frame_visible_states() {
        assert!(frame_open(State::Active) && frame_open(State::Cooldown));
        assert!(!frame_open(State::Idle));
    }
}
