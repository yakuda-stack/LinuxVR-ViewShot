//! LinuxVR-ViewShot – OpenXR API-Layer
//!
//! Was dieser Layer macht (Phase 1 – nur Fotos):
//!  1. Er hängt ein eigenes, unsichtbares "Action-Set" an das Spiel an und
//!     liest darüber Grip, Trigger, Knöpfe und Handpositionen.
//!  2. Die Gesten-Logik (gesture.rs) erkennt den Hand-Rahmen.
//!  3. Beim Trigger-Druck kopiert er in xrEndFrame den Bereich zwischen den
//!     Händen aus dem Bild des linken Auges und speichert ihn als PNG.
//!
//! Hinweis zu `unsafe`: Überall, wo wir Zeiger vom Spiel/der Runtime
//! bekommen (C-Schnittstelle), kann Rust nicht prüfen, ob sie gültig sind.
//! Wir verlassen uns dort auf die OpenXR-Spezifikation – das ist der Grund
//! für die vielen `unsafe`-Blöcke. Unsere eigene Logik ist normales Rust.

#![allow(clippy::missing_safety_doc)]

mod bindings;
mod capture;
mod config;
mod dispatch;
mod frame;
mod gesture;
mod gifrec;
mod vidrec;
mod hud;
mod icons;
#[macro_use]
mod log;
mod mirror;
mod overlay;
mod panel;
mod save;

use dispatch::Next;
use openxr_sys as xr;
use openxr_sys::{pfn, Handle};
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_char, CStr};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

// ───────────────────────────── Zustand ─────────────────────────────

/// Unsere Actions – werden für JEDE Session neu erstellt (siehe attach_action_sets).
struct Actions {
    set: xr::ActionSet,
    grip: xr::Action,
    trigger: xr::Action,
    buttons: xr::Action,
    pose: xr::Action,
    /// Zeige-Pose (Laser fürs 🪟 Panel)
    aim: xr::Action,
    haptic: xr::Action,
    hands: [xr::Path; 2],
}

impl Actions {
    fn action_for(&self, slot: bindings::Slot) -> xr::Action {
        match slot {
            bindings::Slot::Grip => self.grip,
            bindings::Slot::Trigger => self.trigger,
            bindings::Slot::Buttons => self.buttons,
            bindings::Slot::Pose => self.pose,
            bindings::Slot::Aim => self.aim,
            bindings::Slot::Haptic => self.haptic,
        }
    }
}

struct SwapchainInfo {
    format: i64,
    sample_count: u32,
    transfer_ok: bool,
    images: Vec<u64>,
    acquired: VecDeque<u32>,
    last_released: Option<u32>,
}

/// Vulkan-Handles aus xrCreateSession (als Zahlen gespeichert)
#[derive(Clone, Copy)]
struct VkBinding {
    instance: usize,
    physical_device: usize,
    device: usize,
    queue_family: u32,
    queue_index: u32,
}

struct SessionData {
    /// Unsere Actions für diese Session (None = nicht angehängt)
    actions: Option<Actions>,
    spaces: [xr::Space; 2],
    /// Zeige-Posen (Laser) – -Z = Richtung
    aim_spaces: [xr::Space; 2],
    vk_binding: Option<VkBinding>,
    mirror: mirror::Mirror,
    vk: Option<capture::VkCtx>,
    vk_failed: bool,
    swapchains: HashMap<u64, SwapchainInfo>,
    last_time: xr::Time,
    /// 🔫 Letzte Kopf-Pose (im Raum des Spiels) – für „Hände hintereinander?“
    head: Option<(xr::Space, xr::Posef)>,
    gesture: gesture::Gesture,
    capture_pending: bool,
    /// Frames seit dem Auslösen ohne erfolgreiche Aufnahme (Diagnose)
    pending_frames: u32,
    /// Anzahl xrEndFrame-Aufrufe (Diagnose)
    frames: u64,
    /// Overlay-App (z. B. WayVR) → ViewShot bleibt dort aus
    overlay: bool,
    /// Letztes Ergebnis von xrSyncActions (Diagnose: fokussiert oder nicht)
    last_sync: xr::Result,
    /// Eigene Swapchain für den sichtbaren Rahmen (Ebene 0 = rot, 1 = weiß)
    frame_sc: Option<xr::Swapchain>,
    /// Rahmen-Anzeige hat einmal nicht geklappt → nicht nochmal versuchen
    frame_failed: bool,
    frame_retry: Option<Instant>,
    frame_rejects: u32,
    frame_reset_seen: Option<u32>,
    /// Swapchain mit den Typ-Symbolen (Ebene = PhotoType::index), manueller Modus
    icon_sc: Option<xr::Swapchain>,
    icon_failed: bool,
    /// runder Laser-Punkt (durchsichtiger Rand)
    dot_sc: Option<xr::Swapchain>,
    dot_failed: bool,
    /// Weißes Aufblitzen nach dem Foto bis zu diesem Zeitpunkt
    flash_until: Option<Instant>,
    /// Live-Modus läuft: derselbe Bildausschnitt wird immer wieder fotografiert
    live: Option<Live>,
    /// Swapchain mit dem aktuellen Overlay-Bild (+ Änderungszeit der Datei)
    overlay_sc: Option<(xr::Swapchain, SystemTime)>,
    /// Alte Overlay-Swapchains – erst im nächsten Frame löschen (Compositor evtl. noch dran)
    overlay_trash: Vec<xr::Swapchain>,
    overlay_failed: bool,
    /// Runtime hat eine Overlay-/Panel-Ebene abgelehnt → bis dahin Pause, dann neu versuchen
    /// (früher: für den Rest der Session aus – dann kam nie wieder ein grauer Kasten)
    overlay_retry: Option<Instant>,
    /// so oft hintereinander abgelehnt – ab OVERLAY_MAX_REJECTS endgültig aus
    overlay_rejects: u32,
    /// 🔁 Lens / 📌 Pin: für diesen Start schon „Übersetzung angezeigt“ geloggt
    overlay_logged: Option<SystemTime>,
    /// 🔁 Lens / 📌 Pin: zuletzt geloggte unbekannte Bild-Nummer (nur einmal loggen)
    overlay_unknown_seq: u64,
    /// 🪟 Swapchain mit dem Panel-Bild der UI (+ Änderungszeit)
    panel_sc: Option<(xr::Swapchain, SystemTime)>,
    /// Laser / Klicks / Greifen / Größe
    panel_input: panel::Interaction,
    /// 🔘 Knopf-Bild (Ebene 0 = zu, 1 = auf) + Farbe, mit der es gemalt wurde
    button_sc: Option<(xr::Swapchain, [u8; 3])>,
    button_failed: bool,
    /// ⏺ Aufnahme-Anzeige: Bild für genau diesen Text (+ Breite/Höhe in Pixeln)
    hud_sc: Option<(xr::Swapchain, hud::Segments, u32, u32)>,
    hud_failed: bool,
    /// 🔘 Knopf: Klick / Greifen / Größe
    button_input: panel::Interaction,
    /// 🎞 GIF soll starten – der nächste Frame legt den Ausschnitt fest
    gif_start: bool,
    /// 🎞 das startende GIF ist ein 📌 Pin-GIF (Rahmen fest in der Welt)
    gif_pin: bool,
    /// 🎞 laufende GIF-Aufnahme
    gif: Option<GifRec>,
}

/// 🎞 GIF-Aufnahme: fester Ausschnitt (wie 🔁 Lens am Kopf fest) + Bild-Takt
struct GifRec {
    img: frame::Rect,
    rect: frame::Rect,
    depth: f32,
    /// 📌 Pin-GIF: Rahmen steht fest in der Welt (Hände frei, Kopf darf sich bewegen).
    /// None = normales GIF, Ausschnitt am Kopf fest
    world: Option<WorldFrame>,
    started: Instant,
    next: Instant,
    /// Takt beim Start festgelegt (GIF oder 🎬 Video)
    interval: Duration,
    /// 🎯 Stabilisator (nur ohne 📌 Pin): gedachter Rahmen in der Welt + weich folgen?
    stab: Option<(WorldFrame, bool)>,
    rec: gifrec::Recorder,
    /// ♾ Endlos-Modus beim Start an? Dann folgt nach `seg` nahtlos das nächste Stück
    endless: bool,
    /// Länge eines Stücks (gif_max – bei ♾ + langem Video endless_max)
    seg: Duration,
    /// ♾ Start der ganzen Aufnahme (alle Stücke zusammen höchstens endless_max)
    since: Instant,
    /// ♾ Countdown 3-2-1: zuletzt vibrierte Zahl (0 = noch keine)
    tick: u32,
    /// Fürs nächste Stück: Swapchain-Format, 🎬 Video?, ✂ Ränder weg?
    format: i64,
    video: bool,
    crop: bool,
}

/// ♾ So viele Sekunden vor dem nächsten Stück: 3-2-1 (Rahmen gelb, kurzes Vibrieren)
const ENDLESS_COUNTDOWN: Duration = Duration::from_secs(3);

impl GifRec {
    /// ♾ Noch 3 / 2 / 1 Sekunden bis zum nächsten Stück? None = kein Wechsel in Sicht
    /// (kein ♾, noch Zeit, oder danach ist die Höchstlänge erreicht).
    fn countdown(&self, now: Instant, max: Duration) -> Option<u32> {
        if !self.endless {
            return None;
        }
        let left = self.seg.checked_sub(now.saturating_duration_since(self.started))?;
        let next_fits = now.saturating_duration_since(self.since) + left < max;
        (next_fits && left <= ENDLESS_COUNTDOWN).then(|| left.as_secs_f32().ceil().max(1.0) as u32)
    }

    /// ⏺ Was die Aufnahme-Anzeige zeigt: ♾ Gesamtzeit + „▶▶ 3-2-1“, sonst Zeit / Länge
    fn hud_status(&self, now: Instant, max: Duration) -> hud::Status {
        let secs = |d: Duration| d.as_secs() as u32;
        if self.endless {
            let next = self.countdown(now, max);
            hud::Status::Recording { elapsed: secs(now.saturating_duration_since(self.since)), total: None, next }
        } else {
            let total = Some(self.seg.as_secs_f32().round() as u32);
            hud::Status::Recording { elapsed: secs(now.saturating_duration_since(self.started)), total, next: None }
        }
    }

    /// ♾ Nahtlos weiter: altes Stück abschließen (speichert im Hintergrund), neues mit
    /// demselben Ausschnitt starten – 📌 Pin / 🎯 Stabilisator bleiben, wie sie sind.
    fn next_segment(&mut self, now: Instant) {
        let name = if self.video { save::video_name() } else { save::gif_name() };
        let size = (self.rect.w as u32, self.rect.h as u32);
        let fresh = gifrec::Recorder::start(name, self.format, size, self.interval, self.video, self.crop);
        std::mem::replace(&mut self.rec, fresh).finish();
        self.started = now;
        self.tick = 0;
    }
}

/// 🎞 Aufnahme beenden (falls eine läuft). `true` = es lief eine.
fn stop_gif(gif: &mut Option<GifRec>, start: &mut bool) -> bool {
    *start = false;
    match gif.take() {
        Some(g) => {
            g.rec.finish();
            true
        }
        None => false,
    }
}

/// Live-Modus: Ausschnitt (am Kopf fest, wie ein Untertitel-Fenster) + nächstes Foto
#[derive(Clone, Copy, Debug)]
struct Live {
    img: frame::Rect,
    rect: frame::Rect,
    /// Entfernung, in der der blaue Rahmen gezeichnet wird (Meter)
    depth: f32,
    next: Option<Instant>,
    /// Start – ältere Overlay-Bilder gehören zu einem früheren Lens
    since: SystemTime,
    /// Die letzten Live-Bilder: von wo (Auge, Blickfeld, Raum, Ausschnitt) sie gemacht wurden.
    /// Die Übersetzung kommt ein paar Sekunden später – mit DIESER Position liegt sie
    /// dann fest in der Welt genau über dem Originaltext (nicht mehr am Kopf).
    shots: [Option<Shot>; 16],
    /// nächster Platz in `shots` (reihum – die ältesten fliegen raus)
    slot: usize,
    /// 📌 Pin: Rahmen fest in der Welt (None = 🔁 Lens, Rahmen am Kopf)
    world: Option<WorldFrame>,
}

/// Ein Live-Bild: Nummer ("ViewShot-Seq" im PNG) + Blick und Ausschnitt beim Aufnehmen
#[derive(Clone, Copy, Debug)]
struct Shot {
    seq: u64,
    eye: xr::Posef,
    fov: xr::Fovf,
    space: xr::Space,
    rect: frame::Rect,
}

/// 📌 Pin: der Rahmen, so wie er beim Auslösen gesehen wurde – bleibt so in der Welt stehen
#[derive(Clone, Copy, Debug)]
struct WorldFrame {
    eye: xr::Posef,
    fov: xr::Fovf,
    img: frame::Rect,
    rect: frame::Rect,
    depth: f32,
    space: xr::Space,
}

impl Live {
    fn new(img: frame::Rect, rect: frame::Rect, depth: f32, world: Option<WorldFrame>) -> Live {
        Live { img, rect, depth, next: Some(Instant::now()), since: SystemTime::now(), shots: [None; 16], slot: 0, world }
    }

    fn remember(&mut self, shot: Shot) {
        self.shots[self.slot] = Some(shot);
        self.slot = (self.slot + 1) % self.shots.len();
    }

    fn shot(&self, seq: u64) -> Option<Shot> {
        self.shots.iter().flatten().find(|s| s.seq == seq).copied()
    }
}

/// 🥽 Lens-Übersetzung: in dieser Entfernung (m) in die Welt legen. Wie weit der Text
/// wirklich weg ist, wissen wir nicht – weiter weg = weniger Verrutschen beim Bewegen
/// des Kopfes (die Größe wird mitskaliert, sieht also gleich groß aus).
const LENS_OVERLAY_DEPTH: f32 = 2.0;

/// Overlay/Panel von der Runtime abgelehnt → so lange Pause, dann nochmal
const OVERLAY_RETRY: Duration = Duration::from_secs(3);
/// so oft hintereinander abgelehnt → für diese Session endgültig aus
const OVERLAY_MAX_REJECTS: u32 = 5;
const FRAME_RETRY: Duration = Duration::from_secs(3);
const FRAME_MAX_REJECTS: u32 = 5;

/// Zustand pro OpenXR-Instanz. Ein Programm kann MEHRERE Instanzen
/// gleichzeitig haben (z. B. wineopenxr erstellt Test-Instanzen parallel).
struct Layer {
    hands: [xr::Path; 2],
    /// Profil-Pfad → (Slot, Eingangs-Pfad) aus bindings.rs, schon als XrPath
    profiles: HashMap<xr::Path, Vec<(bindings::Slot, xr::Path)>>,
    /// Die zuletzt vom Spiel vorgeschlagenen Bindings pro Profil
    app_bindings: HashMap<xr::Path, Vec<xr::ActionSuggestedBinding>>,
    /// Zähler für eindeutige Action-Set-Namen
    set_counter: u32,
    sessions: HashMap<u64, SessionData>,
}

#[derive(Default)]
struct Globals {
    /// Instanz-Handle → Zustand
    instances: HashMap<u64, Layer>,
    /// Funktionen der nächsten Schicht (sind für alle Instanzen gleich).
    /// Bleibt erhalten, auch wenn alle Instanzen beendet sind – so können
    /// wir IMMER an die Runtime weiterreichen.
    next: Option<Next>,
}

impl Globals {
    /// Findet die Instanz, zu der eine Session gehört.
    fn layer_of_session(&mut self, session: xr::Session) -> Option<&mut Layer> {
        self.instances.values_mut().find(|l| l.sessions.contains_key(&session.into_raw()))
    }

    fn session_mut(&mut self, session: xr::Session) -> Option<&mut SessionData> {
        self.layer_of_session(session)?.sessions.get_mut(&session.into_raw())
    }

    fn swapchain_mut(&mut self, sc: xr::Swapchain) -> Option<&mut SwapchainInfo> {
        self.instances
            .values_mut()
            .flat_map(|l| l.sessions.values_mut())
            .find_map(|s| s.swapchains.get_mut(&sc.into_raw()))
    }
}

// Ein globaler Zustand, geschützt durch ein Mutex (mehrere Threads möglich).
static STATE: LazyLock<Mutex<Globals>> = LazyLock::new(|| Mutex::new(Globals::default()));

fn state() -> MutexGuard<'static, Globals> {
    // Falls ein Thread mal abgestürzt ist, trotzdem weitermachen
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn next() -> Option<Next> {
    state().next
}

/// Führt unsere Zusatz-Logik aus. Stürzt sie ab (panic), wird das nur
/// geloggt – das Spiel läuft weiter.
fn guard<R>(what: &str, f: impl FnOnce() -> R) -> Option<R> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => Some(r),
        Err(_) => {
            log!("Interner Fehler in {what} – ignoriert");
            None
        }
    }
}

fn ok(r: xr::Result) -> bool {
    r.into_raw() >= 0 // positive Werte sind auch Erfolg (z. B. SESSION_NOT_FOCUSED)
}

/// Kopiert einen Rust-String in ein festes C-Char-Array (z. B. Action-Namen)
fn fill<const N: usize>(dst: &mut [c_char; N], s: &str) {
    for (d, b) in dst.iter_mut().zip(s.bytes().take(N - 1)) {
        *d = b as c_char;
    }
}

// ─────────────────────── Einstieg: Loader-Verhandlung ───────────────────────

/// Diese Funktion ruft der OpenXR-Loader als Erstes auf (Name steht im
/// Manifest). Wir sagen ihm, welche Funktionen wir anbieten.
#[no_mangle]
pub unsafe extern "system" fn xrNegotiateLoaderApiLayerInterface(
    loader_info: *const xr::NegotiateLoaderInfo,
    _layer_name: *const c_char,
    request: *mut xr::NegotiateApiLayerRequest,
) -> xr::Result {
    if loader_info.is_null() || request.is_null() {
        return xr::Result::ERROR_INITIALIZATION_FAILED;
    }
    let info = &*loader_info;
    let req = &mut *request;
    if info.struct_type != xr::NegotiateLoaderInfo::TYPE
        || req.struct_type != xr::NegotiateApiLayerRequest::TYPE
        || info.min_interface_version > 1
        || info.max_interface_version < 1
    {
        return xr::Result::ERROR_INITIALIZATION_FAILED;
    }
    req.layer_interface_version = 1;
    req.layer_api_version = xr::CURRENT_API_VERSION;
    req.get_instance_proc_addr = Some(get_instance_proc_addr);
    req.create_api_layer_instance = Some(create_api_layer_instance);
    log!("Layer geladen (v{})", env!("CARGO_PKG_VERSION"));
    xr::Result::SUCCESS
}

unsafe extern "system" fn create_api_layer_instance(
    info: *const xr::InstanceCreateInfo,
    layer_info: *const xr::ApiLayerCreateInfo,
    instance: *mut xr::Instance,
) -> xr::Result {
    // Den Loader-Zeiger auf die nächste Schicht "weiterschieben"
    let li = &*layer_info;
    let next_info = &*li.next_info;
    let (Some(next_gipa), Some(next_create)) =
        (next_info.next_get_instance_proc_addr, next_info.next_create_api_layer_instance)
    else {
        return xr::Result::ERROR_INITIALIZATION_FAILED;
    };
    let mut new_li = *li;
    new_li.next_info = next_info.next;
    let res = next_create(info, &new_li, instance);
    if !ok(res) {
        return res;
    }

    let Some(next) = Next::load(next_gipa, *instance) else {
        log!("Konnte Runtime-Funktionen nicht laden – Layer bleibt passiv");
        return res;
    };

    let app = CStr::from_ptr((*info).application_info.application_name.as_ptr()).to_string_lossy();
    log::set_app(&app);
    log!("Instanz erstellt für App: {app}");

    let mut g = state();
    g.next = Some(next);

    // Ausnahme-Liste aus den Optionen (Standard: wayvr)
    let process = config::process_name();
    if let Some(hit) = config::get().is_excluded(&[&app, &process]) {
        log!("„{app}“ ({process}) steht auf der Ausnahme-Liste („{hit}“) – ViewShot bleibt hier aus");
        return res;
    }

    match guard("prepare_paths", || prepare_paths(&next, *instance)).flatten() {
        Some((hands, profiles)) => {
            g.instances.insert(
                (*instance).into_raw(),
                Layer { hands, profiles, app_bindings: HashMap::new(), set_counter: 0, sessions: HashMap::new() },
            );
        }
        None => log!("Pfade konnten nicht erstellt werden – Layer bleibt passiv"),
    }
    log!("Aktive Instanzen: {}", g.instances.len());
    res
}

// ─────────────────────── Funktions-Weiche ───────────────────────

macro_rules! hook_table {
    ($name:expr, $out:expr, { $( $xr:literal => $f:ident : $ty:ident ),* $(,)? }) => {
        match $name {
            $( $xr => {
                *$out = Some(std::mem::transmute::<pfn::$ty, pfn::VoidFunction>($f));
                return xr::Result::SUCCESS;
            } )*
            _ => {}
        }
    };
}

unsafe extern "system" fn get_instance_proc_addr(
    instance: xr::Instance,
    name: *const c_char,
    out: *mut Option<pfn::VoidFunction>,
) -> xr::Result {
    if name.is_null() || out.is_null() {
        return xr::Result::ERROR_VALIDATION_FAILURE;
    }
    let n = CStr::from_ptr(name).to_bytes();
    hook_table!(n, out, {
        b"xrGetInstanceProcAddr" => get_instance_proc_addr: GetInstanceProcAddr,
        b"xrDestroyInstance" => destroy_instance: DestroyInstance,
        b"xrCreateSession" => create_session: CreateSession,
        b"xrDestroySession" => destroy_session: DestroySession,
        b"xrCreateSwapchain" => create_swapchain: CreateSwapchain,
        b"xrDestroySwapchain" => destroy_swapchain: DestroySwapchain,
        b"xrEnumerateSwapchainImages" => enumerate_swapchain_images: EnumerateSwapchainImages,
        b"xrAcquireSwapchainImage" => acquire_swapchain_image: AcquireSwapchainImage,
        b"xrReleaseSwapchainImage" => release_swapchain_image: ReleaseSwapchainImage,
        b"xrWaitFrame" => wait_frame: WaitFrame,
        b"xrEndFrame" => end_frame: EndFrame,
        b"xrSuggestInteractionProfileBindings" => suggest_bindings: SuggestInteractionProfileBindings,
        b"xrAttachSessionActionSets" => attach_action_sets: AttachSessionActionSets,
        b"xrSyncActions" => sync_actions: SyncActions,
    });
    match next() {
        Some(nx) => (nx.get_instance_proc_addr)(instance, name, out),
        None => xr::Result::ERROR_FUNCTION_UNSUPPORTED,
    }
}

// ─────────────────────── Instanz ───────────────────────

unsafe extern "system" fn destroy_instance(instance: xr::Instance) -> xr::Result {
    let nx = {
        let mut g = state();
        g.instances.remove(&instance.into_raw());
        g.next
    };
    log!("Instanz beendet");
    match nx {
        // Immer an die Runtime weitergeben – auch wenn wir die Instanz nicht kennen
        Some(nx) => (nx.destroy_instance)(instance),
        None => xr::Result::ERROR_HANDLE_INVALID,
    }
}

unsafe fn path(next: &Next, instance: xr::Instance, s: &str) -> Option<xr::Path> {
    let c = std::ffi::CString::new(s).ok()?;
    let mut p = xr::Path::NULL;
    ok((next.string_to_path)(instance, c.as_ptr(), &mut p)).then_some(p)
}

type Profiles = HashMap<xr::Path, Vec<(bindings::Slot, xr::Path)>>;

/// Wandelt alle Pfad-Texte aus bindings.rs einmal in XrPaths um.
unsafe fn prepare_paths(next: &Next, instance: xr::Instance) -> Option<([xr::Path; 2], Profiles)> {
    let hands = [
        path(next, instance, "/user/hand/left")?,
        path(next, instance, "/user/hand/right")?,
    ];
    let mut profiles = HashMap::new();
    for (profile, _, _) in bindings::PROFILES {
        let Some(p) = path(next, instance, profile) else { continue };
        let list: Vec<_> = bindings::for_profile(profile)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(slot, _hand, full)| Some((slot, path(next, instance, &full)?)))
            .collect();
        profiles.insert(p, list);
    }
    Some((hands, profiles))
}

/// Erstellt ein frisches Action-Set mit unseren 5 Actions.
unsafe fn create_actions(next: &Next, instance: xr::Instance, hands: [xr::Path; 2], n: u32) -> Option<Actions> {
    let mut set_info = xr::ActionSetCreateInfo {
        ty: xr::ActionSetCreateInfo::TYPE,
        next: std::ptr::null(),
        action_set_name: [0; xr::MAX_ACTION_SET_NAME_SIZE],
        localized_action_set_name: [0; xr::MAX_LOCALIZED_ACTION_SET_NAME_SIZE],
        priority: 0,
    };
    // Namen müssen pro Instanz eindeutig sein
    fill(&mut set_info.action_set_name, &format!("linuxvr_viewshot_{n}"));
    fill(&mut set_info.localized_action_set_name, &format!("LinuxVR-ViewShot {n}"));
    let mut set = xr::ActionSet::NULL;
    let r = (next.create_action_set)(instance, &set_info, &mut set);
    if !ok(r) {
        log!("xrCreateActionSet fehlgeschlagen: {r:?}");
        return None;
    }

    let make = |name: &str, label: &str, ty: xr::ActionType| -> Option<xr::Action> {
        let mut info = xr::ActionCreateInfo {
            ty: xr::ActionCreateInfo::TYPE,
            next: std::ptr::null(),
            action_name: [0; xr::MAX_ACTION_NAME_SIZE],
            action_type: ty,
            count_subaction_paths: 2,
            subaction_paths: hands.as_ptr(),
            localized_action_name: [0; xr::MAX_LOCALIZED_ACTION_NAME_SIZE],
        };
        fill(&mut info.action_name, name);
        fill(&mut info.localized_action_name, label);
        let mut a = xr::Action::NULL;
        let r = (next.create_action)(set, &info, &mut a);
        if !ok(r) {
            log!("xrCreateAction({name}) fehlgeschlagen: {r:?}");
            return None;
        }
        Some(a)
    };
    Some(Actions {
        set,
        grip: make("vs_grip", "ViewShot Grip", xr::ActionType::FLOAT_INPUT)?,
        trigger: make("vs_trigger", "ViewShot Trigger", xr::ActionType::FLOAT_INPUT)?,
        buttons: make("vs_buttons", "ViewShot Buttons", xr::ActionType::BOOLEAN_INPUT)?,
        pose: make("vs_hand_pose", "ViewShot Hand", xr::ActionType::POSE_INPUT)?,
        aim: make("vs_aim_pose", "ViewShot Pointer", xr::ActionType::POSE_INPUT)?,
        haptic: make("vs_haptic", "ViewShot Haptic", xr::ActionType::VIBRATION_OUTPUT)?,
        hands,
    })
}

// ─────────────────────── Eingaben ───────────────────────

/// Das Spiel schlägt Bindings vor. Wir geben sie UNVERÄNDERT weiter und
/// merken sie uns nur. Unsere eigenen Bindings kommen erst beim Anhängen
/// (attach) dazu – denn manche Spiele (z. B. VRChat/Unity) hängen an,
/// beenden die Session und schlagen DANACH neue Bindings vor.
unsafe extern "system" fn suggest_bindings(
    instance: xr::Instance,
    sb: *const xr::InteractionProfileSuggestedBinding,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let r = (nx.suggest_interaction_profile_bindings)(instance, sb);
    if ok(r) && !sb.is_null() {
        let orig = &*sb;
        let list = if orig.suggested_bindings.is_null() {
            Vec::new()
        } else {
            std::slice::from_raw_parts(orig.suggested_bindings, orig.count_suggested_bindings as usize).to_vec()
        };
        if let Some(l) = state().instances.get_mut(&instance.into_raw()) {
            l.app_bindings.insert(orig.interaction_profile, list);
        }
    }
    r
}

unsafe fn suggest(nx: &Next, instance: xr::Instance, profile: xr::Path, list: &[xr::ActionSuggestedBinding]) -> xr::Result {
    let sb = xr::InteractionProfileSuggestedBinding {
        ty: xr::InteractionProfileSuggestedBinding::TYPE,
        next: std::ptr::null(),
        interaction_profile: profile,
        count_suggested_bindings: list.len() as u32,
        suggested_bindings: list.as_ptr(),
    };
    (nx.suggest_interaction_profile_bindings)(instance, &sb)
}

unsafe extern "system" fn attach_action_sets(
    session: xr::Session,
    info: *const xr::SessionActionSetsAttachInfo,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    if info.is_null() {
        return (nx.attach_session_action_sets)(session, info);
    }

    // Alles Nötige unter dem Lock einsammeln
    struct Prep {
        instance: xr::Instance,
        hands: [xr::Path; 2],
        n: u32,
        profiles: Profiles,
        app_bindings: HashMap<xr::Path, Vec<xr::ActionSuggestedBinding>>,
    }
    let prep = {
        let mut g = state();
        let found = g.instances.iter_mut().find(|(_, l)| l.sessions.contains_key(&session.into_raw()));
        match found {
            Some((inst, l)) if !l.sessions[&session.into_raw()].overlay => {
                l.set_counter += 1;
                Some(Prep {
                    instance: xr::Instance::from_raw(*inst),
                    hands: l.hands,
                    n: l.set_counter,
                    profiles: l.profiles.clone(),
                    app_bindings: l.app_bindings.clone(),
                })
            }
            _ => None,
        }
    };
    let Some(prep) = prep else {
        return (nx.attach_session_action_sets)(session, info);
    };

    // 1) Frisches Action-Set für diese Session
    let Some(actions) = guard("create_actions", || create_actions(&nx, prep.instance, prep.hands, prep.n)).flatten()
    else {
        return (nx.attach_session_action_sets)(session, info);
    };

    // 2) Für jedes Profil des Spiels: Bindings des Spiels + unsere neu vorschlagen
    let mut used = Vec::new();
    for (profile, app_list) in &prep.app_bindings {
        let Some(ours) = prep.profiles.get(profile) else { continue };
        let mut merged = app_list.clone();
        merged.extend(ours.iter().map(|(slot, p)| xr::ActionSuggestedBinding {
            action: actions.action_for(*slot),
            binding: *p,
        }));
        let r = suggest(&nx, prep.instance, *profile, &merged);
        if ok(r) {
            used.push(*profile);
        } else {
            log!("Bindings für ein Profil abgelehnt ({r:?})");
            suggest(&nx, prep.instance, *profile, app_list);
        }
    }
    if used.is_empty() {
        log!("Kein passendes Controller-Profil vom Spiel – Geste nicht verfügbar");
    }

    // 3) Anhängen: Sets des Spiels + unser Set
    let orig = &*info;
    let mut sets = std::slice::from_raw_parts(orig.action_sets, orig.count_action_sets as usize).to_vec();
    sets.push(actions.set);
    let mut copy = *orig;
    copy.count_action_sets = sets.len() as u32;
    copy.action_sets = sets.as_ptr();

    let r = (nx.attach_session_action_sets)(session, &copy);
    if !ok(r) {
        log!("Anhängen unseres Action-Sets fehlgeschlagen ({r:?}) – nur das Spiel");
        // Bindings des Spiels wiederherstellen, dann normal anhängen
        for profile in &used {
            suggest(&nx, prep.instance, *profile, &prep.app_bindings[profile]);
        }
        return (nx.attach_session_action_sets)(session, info);
    }

    // 4) Handpositionen als "Spaces" anlegen und alles merken
    guard("attach", || {
        let mut g = state();
        let Some(s) = g.session_mut(session) else { return };
        for (i, hand) in actions.hands.iter().enumerate() {
            let ci = xr::ActionSpaceCreateInfo {
                ty: xr::ActionSpaceCreateInfo::TYPE,
                next: std::ptr::null(),
                action: actions.pose,
                subaction_path: *hand,
                pose_in_action_space: xr::Posef {
                    orientation: xr::Quaternionf { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
                    position: xr::Vector3f { x: 0.0, y: 0.0, z: 0.0 },
                },
            };
            let r = (nx.create_action_space)(session, &ci, &mut s.spaces[i]);
            if !ok(r) {
                log!("xrCreateActionSpace fehlgeschlagen: {r:?}");
            }
            let aim = xr::ActionSpaceCreateInfo { action: actions.aim, ..ci };
            let r = (nx.create_action_space)(session, &aim, &mut s.aim_spaces[i]);
            if !ok(r) {
                log!("xrCreateActionSpace (Zeiger) fehlgeschlagen: {r:?}");
            }
        }
        s.actions = Some(actions);
        log!("Action-Set angehängt ({} Profil(e)) – Geste ist bereit", used.len());
    });
    r
}

unsafe fn get_float(nx: &Next, session: xr::Session, action: xr::Action, sub: xr::Path) -> f32 {
    let info = xr::ActionStateGetInfo {
        ty: xr::ActionStateGetInfo::TYPE,
        next: std::ptr::null(),
        action,
        subaction_path: sub,
    };
    let mut st: xr::ActionStateFloat = std::mem::zeroed();
    st.ty = xr::ActionStateFloat::TYPE;
    if ok((nx.get_action_state_float)(session, &info, &mut st)) && st.is_active.into() {
        st.current_state
    } else {
        0.0
    }
}

unsafe fn get_bool(nx: &Next, session: xr::Session, action: xr::Action) -> bool {
    let info = xr::ActionStateGetInfo {
        ty: xr::ActionStateGetInfo::TYPE,
        next: std::ptr::null(),
        action,
        subaction_path: xr::Path::NULL, // NULL = beide Hände zusammen
    };
    let mut st: xr::ActionStateBoolean = std::mem::zeroed();
    st.ty = xr::ActionStateBoolean::TYPE;
    ok((nx.get_action_state_boolean)(session, &info, &mut st))
        && bool::from(st.is_active)
        && bool::from(st.current_state)
}

unsafe fn locate(nx: &Next, space: xr::Space, base: xr::Space, time: xr::Time) -> Option<xr::Vector3f> {
    if space == xr::Space::NULL || base == xr::Space::NULL || time.as_nanos() == 0 {
        return None;
    }
    let mut loc: xr::SpaceLocation = std::mem::zeroed();
    loc.ty = xr::SpaceLocation::TYPE;
    if !ok((nx.locate_space)(space, base, time, &mut loc)) {
        return None;
    }
    loc.location_flags
        .contains(xr::SpaceLocationFlags::POSITION_VALID)
        .then_some(loc.pose.position)
}

/// Ganze Pose (Position + Drehung) – None, wenn nicht getrackt.
unsafe fn locate_pose(nx: &Next, space: xr::Space, base: xr::Space, time: xr::Time) -> Option<xr::Posef> {
    if space == xr::Space::NULL || base == xr::Space::NULL || time.as_nanos() == 0 {
        return None;
    }
    let mut loc: xr::SpaceLocation = std::mem::zeroed();
    loc.ty = xr::SpaceLocation::TYPE;
    if !ok((nx.locate_space)(space, base, time, &mut loc)) {
        return None;
    }
    let need = xr::SpaceLocationFlags::POSITION_VALID | xr::SpaceLocationFlags::ORIENTATION_VALID;
    loc.location_flags.contains(need).then_some(loc.pose)
}

unsafe fn vibrate(nx: &Next, session: xr::Session, a: &Actions, ms: i64, amplitude: f32) {
    let vib = xr::HapticVibration {
        ty: xr::HapticVibration::TYPE,
        next: std::ptr::null(),
        duration: xr::Duration::from_nanos(ms * 1_000_000),
        frequency: xr::FREQUENCY_UNSPECIFIED,
        amplitude,
    };
    for hand in a.hands {
        let info = xr::HapticActionInfo {
            ty: xr::HapticActionInfo::TYPE,
            next: std::ptr::null(),
            action: a.haptic,
            subaction_path: hand,
        };
        (nx.apply_haptic_feedback)(session, &info, &vib as *const _ as *const xr::HapticBaseHeader);
    }
}

unsafe extern "system" fn sync_actions(session: xr::Session, info: *const xr::ActionsSyncInfo) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let our_set = state().session_mut(session).and_then(|s| s.actions.as_ref().map(|a| a.set));
    let (Some(our_set), false) = (our_set, info.is_null()) else {
        return (nx.sync_actions)(session, info);
    };

    // Unser Set zu den aktiven Sets des Spiels hinzufügen
    let orig = &*info;
    let mut active = if orig.active_action_sets.is_null() {
        Vec::new()
    } else {
        std::slice::from_raw_parts(orig.active_action_sets, orig.count_active_action_sets as usize).to_vec()
    };
    active.push(xr::ActiveActionSet { action_set: our_set, subaction_path: xr::Path::NULL });
    let mut copy = *orig;
    copy.count_active_action_sets = active.len() as u32;
    copy.active_action_sets = active.as_ptr();

    let r = (nx.sync_actions)(session, &copy);
    if !ok(r) {
        return (nx.sync_actions)(session, info);
    }
    if let Some(s) = state().session_mut(session) {
        if s.last_sync != r {
            log!("xrSyncActions: {r:?} (SUCCESS = Spiel hat Fokus)");
            s.last_sync = r;
        }
    }
    if r == xr::Result::SUCCESS {
        guard("sync", || update_gesture(&nx, session));
    }
    r
}

/// 🔫 Wie sehr liegen die Hände hintereinander (in Blickrichtung)?
/// 0 = nebeneinander (Rahmen vor dem Gesicht), 1 = genau hintereinander (Gewehr).
/// None = Hände/Kopf nicht getrackt.
unsafe fn hands_in_line(nx: &Next, s: &SessionData) -> Option<f32> {
    let (space, head) = s.head?;
    let l = locate(nx, s.spaces[0], space, s.last_time)?;
    let r = locate(nx, s.spaces[1], space, s.last_time)?;
    let diff = xr::Vector3f { x: l.x - r.x, y: l.y - r.y, z: l.z - r.z };
    let d = panel::rotate(panel::inverse(&head).orientation, diff);
    let dist = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
    (dist > 0.01).then(|| d.z.abs() / dist)
}

unsafe fn update_gesture(nx: &Next, session: xr::Session) {
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return };
    let Some(a) = s.actions.as_ref() else { return };

    let left = locate(nx, s.spaces[0], s.spaces[1], s.last_time);
    let inputs = gesture::Inputs {
        grip: [get_float(nx, session, a.grip, a.hands[0]), get_float(nx, session, a.grip, a.hands[1])],
        trigger: [
            get_float(nx, session, a.trigger, a.hands[0]),
            get_float(nx, session, a.trigger, a.hands[1]),
        ],
        buttons: get_bool(nx, session, a.buttons),
        // Position der linken Hand relativ zur rechten = Abstand
        hand_distance: left.map(|p| (p.x * p.x + p.y * p.y + p.z * p.z).sqrt()),
        in_line: hands_in_line(nx, s),
    };

    let cfg = config::get();
    let buttons = cfg.buttons();
    // 🔁 Lens gewählt? Dann startet Halten kein GIF, sondern Lens (wie ein Foto).
    // 📌 Pin gewählt: kurz drücken = Pin (übersetzen), halten = GIF mit festem Rahmen in der Welt
    let kind = icons::current(cfg.manual());
    // 📷 Nur Foto/GIF: kurz drücken = Foto, halten = GIF – auch bei 🔁 und 📌
    let lens = buttons.mode.is_some() && kind == icons::PhotoType::Lens && !cfg.photo_only;
    let pin = buttons.mode.is_some() && kind == icons::PhotoType::Pin;
    s.gesture.cfg.mode = cfg.gesture_mode();
    if cfg.mirror_only {
        stop_gif(&mut s.gif, &mut s.gif_start);
    }
    let was_blocked = matches!(s.gesture.state, gesture::State::Blocked(_));
    let mut event = s.gesture.update(&inputs, Instant::now(), &buttons);
    if let (gesture::State::Blocked(why), false) = (s.gesture.state, was_blocked) {
        log!("🔫 Waffe erkannt ({why:?}, in_line {:?}) – Rahmen erst nach Loslassen wieder", inputs.in_line);
    }
    if event == gesture::Event::GifStart && lens {
        event = gesture::Event::TakePhoto;
    }
    // 📌 Pin-GIF läuft weiter, auch wenn Auslöser/Grips losgelassen werden (Hände frei) –
    // Ende: Höchstlänge oder neuer Rahmen
    let pinned_gif = s.gif.as_ref().is_some_and(|r| r.world.is_some());
    if pinned_gif && matches!(event, gesture::Event::GifStop | gesture::Event::FrameClosed) {
        if event == gesture::Event::GifStop {
            log!("GIF (Pin): Auslöser los – Aufnahme läuft weiter, Ende mit neuem Rahmen oder nach {:?}", cfg.gif_max());
        }
        event = gesture::Event::None;
    }
    // 📌 Pin-GIF läuft und man drückt nochmal den Auslöser → Aufnahme beenden (kein Foto/Pin)
    if pinned_gif && matches!(event, gesture::Event::TakePhoto | gesture::Event::GifStart) {
        stop_gif(&mut s.gif, &mut s.gif_start);
        vibrate(nx, session, a, 80, 0.8);
        s.flash_until = Some(Instant::now() + std::time::Duration::from_millis(150));
        event = gesture::Event::None;
    }
    match event {
        gesture::Event::FrameActivated => {
            vibrate(nx, session, a, 40, 0.3);
            // 📌 Pin-GIF: neuer Rahmen beendet die Aufnahme
            if stop_gif(&mut s.gif, &mut s.gif_start) {
                s.flash_until = Some(Instant::now() + std::time::Duration::from_millis(150));
            }
            if s.live.take().is_some() {
                save::remove_live_png();
                log!("Lens beendet (neuer Rahmen)");
            }
            log!("Rahmen aktiv");
        }
        gesture::Event::TakePhoto => {
            vibrate(nx, session, a, 80, 0.8);
            s.capture_pending = true;
            s.pending_frames = 0;
            s.flash_until = Some(Instant::now() + std::time::Duration::from_millis(150));
            log!("Auslöser gedrückt (Session {}, bisher {} Frames)", session.into_raw(), s.frames);
        }
        gesture::Event::CycleType => {
            vibrate(nx, session, a, 25, 0.4);
            log!("Typ gewechselt: {}", icons::cycle(config::get().manual()).as_str());
        }
        gesture::Event::GifStart => {
            vibrate(nx, session, a, 60, 0.6);
            s.gif_start = true;
            s.gif_pin = pin;
            log!("GIF{}: Auslöser gehalten – Aufnahme startet", if pin { " (Pin, Rahmen fest in der Welt)" } else { "" });
        }
        gesture::Event::GifStop => {
            if stop_gif(&mut s.gif, &mut s.gif_start) {
                vibrate(nx, session, a, 80, 0.8);
                s.flash_until = Some(Instant::now() + std::time::Duration::from_millis(150));
            }
        }
        gesture::Event::FrameClosed => {
            if stop_gif(&mut s.gif, &mut s.gif_start) {
                vibrate(nx, session, a, 80, 0.8);
            }
            log!("Rahmen geschlossen");
        }
        gesture::Event::None => {}
    }
    // 🎞 Höchstlänge erreicht → von selbst beenden (Auslöser darf weiter gedrückt sein).
    // ♾ Endlos: stattdessen nahtlos das nächste Stück, vorher 3-2-1 (kurz vibrieren, Rahmen gelb) –
    // alle Stücke zusammen höchstens endless_max.
    let now = Instant::now();
    let mut stop = None; // Some(true) = ♾ Höchstlänge, Some(false) = normale Höchstlänge
    if let Some(g) = s.gif.as_mut() {
        if g.endless && now.saturating_duration_since(g.since) >= cfg.endless_max() {
            stop = Some(true);
        } else if now.saturating_duration_since(g.started) >= g.seg {
            if g.endless {
                g.next_segment(now);
                vibrate(nx, session, a, 80, 0.8);
                log!("♾ {}: nächstes Stück startet nahtlos", if g.video { "Video" } else { "GIF" });
            } else {
                stop = Some(false);
            }
        } else if let Some(n) = g.countdown(now, cfg.endless_max()) {
            if g.tick != n {
                g.tick = n;
                vibrate(nx, session, a, 30, 0.4);
            }
        }
    }
    if let Some(endless) = stop {
        stop_gif(&mut s.gif, &mut s.gif_start);
        vibrate(nx, session, a, 80, 0.8);
        s.flash_until = Some(now + std::time::Duration::from_millis(150));
        if endless {
            log!("♾ GIF: Höchstlänge {:?} erreicht", cfg.endless_max());
        } else {
            log!("GIF: Höchstlänge {:?} erreicht", cfg.gif_max());
        }
    }
}

// ─────────────────────── Session ───────────────────────

unsafe extern "system" fn create_session(
    instance: xr::Instance,
    info: *const xr::SessionCreateInfo,
    session: *mut xr::Session,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let r = (nx.create_session)(instance, info, session);
    if !ok(r) {
        return r;
    }

    // In der "next"-Kette nach der Vulkan-Grafikbindung suchen
    let mut vk_binding = None;
    let mut overlay = false;
    let mut p = (*info).next as *const xr::BaseInStructure;
    while !p.is_null() {
        if (*p).ty == xr::StructureType::SESSION_CREATE_INFO_OVERLAY_EXTX {
            overlay = true;
        }
        if (*p).ty == xr::GraphicsBindingVulkanKHR::TYPE {
            let b = &*(p as *const xr::GraphicsBindingVulkanKHR);
            vk_binding = Some(VkBinding {
                instance: b.instance as usize,
                physical_device: b.physical_device as usize,
                device: b.device as usize,
                queue_family: b.queue_family_index,
                queue_index: b.queue_index,
            });
        }
        p = (*p).next;
    }
    if overlay {
        log!("Overlay-Session (z. B. WayVR) – ViewShot bleibt hier aus");
    } else if vk_binding.is_none() {
        log!("Keine Vulkan-Session – Fotos gehen (noch) nicht mit diesem Spiel");
    }

    if let Some(l) = state().instances.get_mut(&instance.into_raw()) {
        l.sessions.insert((*session).into_raw(), SessionData {
            actions: None,
            spaces: [xr::Space::NULL; 2],
            aim_spaces: [xr::Space::NULL; 2],
            panel_sc: None,
            panel_input: panel::Interaction::panel(),
            button_sc: None,
            button_failed: false,
            hud_sc: None,
            hud_failed: false,
            button_input: panel::Interaction::button(),
            gif_start: false,
            gif_pin: false,
            gif: None,
            vk_binding,
            mirror: mirror::Mirror::default(),
            vk: None,
            vk_failed: false,
            swapchains: HashMap::new(),
            last_time: xr::Time::from_nanos(0),
            head: None,
            gesture: gesture::Gesture::new(),
            capture_pending: false,
            pending_frames: 0,
            frames: 0,
            overlay,
            last_sync: xr::Result::SUCCESS,
            frame_sc: None,
            frame_failed: false,
            frame_retry: None,
            frame_rejects: 0,
            frame_reset_seen: None,
            icon_sc: None,
            icon_failed: false,
            dot_sc: None,
            dot_failed: false,
            live: None,
            overlay_sc: None,
            overlay_trash: Vec::new(),
            overlay_failed: false,
            overlay_retry: None,
            overlay_rejects: 0,
            overlay_logged: None,
            overlay_unknown_seq: 0,
            flash_until: None,
        });
    }
    log!("Session gestartet: {}", (*session).into_raw());
    r
}

unsafe extern "system" fn destroy_session(session: xr::Session) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    log!("Session beendet: {}", session.into_raw());
    daemon_hello(true);
    let own: Vec<xr::Swapchain> = state()
        .session_mut(session)
        .map(|s| {
            s.mirror.stop();
            if s.live.take().is_some() {
                save::remove_live_png();
            }
            let overlay = s.overlay_sc.take().map(|(sc, _)| sc);
            let panel = s.panel_sc.take().map(|(sc, _)| sc);
            let button = s.button_sc.take().map(|(sc, _)| sc);
            let hud = s.hud_sc.take().map(|(sc, ..)| sc);
            [s.frame_sc.take(), s.icon_sc.take(), s.dot_sc.take(), overlay, panel, button, hud]
                .into_iter()
                .flatten()
                .chain(s.overlay_trash.drain(..))
                .collect()
        })
        .unwrap_or_default();
    for sc in own {
        (nx.destroy_swapchain)(sc);
    }
    frame_status(false);
    // Entfernen räumt auch den Vulkan-Kontext auf
    let removed = state().layer_of_session(session).and_then(|l| l.sessions.remove(&session.into_raw()));
    drop(removed);
    (nx.destroy_session)(session)
}

unsafe extern "system" fn wait_frame(
    session: xr::Session,
    info: *const xr::FrameWaitInfo,
    frame_state: *mut xr::FrameState,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let r = (nx.wait_frame)(session, info, frame_state);
    if ok(r) && !frame_state.is_null() {
        if let Some(s) = state().session_mut(session) {
            s.last_time = (*frame_state).predicted_display_time;
        }
    }
    r
}

// ─────────────────────── Swapchains ───────────────────────

unsafe extern "system" fn create_swapchain(
    session: xr::Session,
    info: *const xr::SwapchainCreateInfo,
    swapchain: *mut xr::Swapchain,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    if info.is_null() {
        return (nx.create_swapchain)(session, info, swapchain);
    }
    let orig = &*info;

    // Farbbilder brauchen das TRANSFER_SRC-Flag, damit wir daraus kopieren dürfen
    let is_color = orig.usage_flags.contains(xr::SwapchainUsageFlags::COLOR_ATTACHMENT);
    let mut transfer_ok = orig.usage_flags.contains(xr::SwapchainUsageFlags::TRANSFER_SRC);
    let mut r = xr::Result::ERROR_RUNTIME_FAILURE;
    if is_color && !transfer_ok {
        let mut copy = *orig;
        copy.usage_flags |= xr::SwapchainUsageFlags::TRANSFER_SRC;
        r = (nx.create_swapchain)(session, &copy, swapchain);
        transfer_ok = ok(r);
    }
    if !transfer_ok || !is_color {
        r = (nx.create_swapchain)(session, info, swapchain);
    }
    if !ok(r) {
        return r;
    }

    if is_color {
        if let Some(s) = state().session_mut(session) {
            s.swapchains.insert(
                (*swapchain).into_raw(),
                SwapchainInfo {
                    format: orig.format,
                    sample_count: orig.sample_count,
                    transfer_ok,
                    images: Vec::new(),
                    acquired: VecDeque::new(),
                    last_released: None,
                },
            );
        }
    }
    r
}

unsafe extern "system" fn destroy_swapchain(swapchain: xr::Swapchain) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    for s in state().instances.values_mut().flat_map(|l| l.sessions.values_mut()) {
        s.swapchains.remove(&swapchain.into_raw());
    }
    (nx.destroy_swapchain)(swapchain)
}

unsafe extern "system" fn enumerate_swapchain_images(
    swapchain: xr::Swapchain,
    capacity: u32,
    count: *mut u32,
    images: *mut xr::SwapchainImageBaseHeader,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let r = (nx.enumerate_swapchain_images)(swapchain, capacity, count, images);
    if ok(r) && !images.is_null() && capacity > 0 && (*images).ty == xr::SwapchainImageVulkanKHR::TYPE {
        let list = std::slice::from_raw_parts(images as *const xr::SwapchainImageVulkanKHR, *count as usize);
        if let Some(sc) = state().swapchain_mut(swapchain)
        {
            sc.images = list.iter().map(|i| i.image).collect();
        }
    }
    r
}

unsafe extern "system" fn acquire_swapchain_image(
    swapchain: xr::Swapchain,
    info: *const xr::SwapchainImageAcquireInfo,
    index: *mut u32,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let r = (nx.acquire_swapchain_image)(swapchain, info, index);
    if ok(r) {
        if let Some(sc) = state().swapchain_mut(swapchain)
        {
            sc.acquired.push_back(*index);
        }
    }
    r
}

unsafe extern "system" fn release_swapchain_image(
    swapchain: xr::Swapchain,
    info: *const xr::SwapchainImageReleaseInfo,
) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    let r = (nx.release_swapchain_image)(swapchain, info);
    if ok(r) {
        if let Some(sc) = state().swapchain_mut(swapchain)
        {
            // Freigegeben wird immer das älteste geholte Bild
            sc.last_released = sc.acquired.pop_front();
        }
    }
    r
}

// ─────────────────────── Foto aufnehmen ───────────────────────

unsafe extern "system" fn end_frame(session: xr::Session, info: *const xr::FrameEndInfo) -> xr::Result {
    let Some(nx) = next() else { return xr::Result::ERROR_HANDLE_INVALID };
    if info.is_null() {
        return (nx.end_frame)(session, info);
    }
    // 0) Hintergrund-Dienst wachhalten (übersetzt + malt das Panel, wenn die App zu ist)
    daemon_hello(false);
    // 1) Foto – nur aus den Ebenen des Spiels, der Rahmen ist also nie im Bild
    guard("capture", || try_capture(&nx, session, &*info));
    guard("gif", || try_gif(&nx, session, &*info));
    guard("mirror", || try_mirror(session, &*info));

    // 2) 🥽 Übersetzung über dem Original, darüber der sichtbare Rahmen
    let mut quads = guard("overlay", || build_overlay_quads(&nx, session, &*info)).unwrap_or_default();
    let n_overlay = quads.len();
    quads.extend(guard("panel", || build_panel_quads(&nx, session, &*info)).unwrap_or_default());
    quads.extend(guard("hud", || build_hud_quads(&nx, session, &*info)).unwrap_or_default());
    let n_panel = quads.len() - n_overlay;
    // Kaputte Posen (Hand kurz verloren → Drehung 0/NaN) nie an die Runtime geben –
    // sonst lehnt sie den ganzen Frame ab (ERROR_POSE_INVALID)
    quads.retain_mut(sane_quad);
    let with_overlay = !quads.is_empty();
    let mut frame_quads = guard("frame", || build_frame_quads(&nx, session, &*info)).unwrap_or_default();
    frame_quads.retain_mut(sane_quad);
    let n_frame = frame_quads.len();
    quads.extend(frame_quads);
    if quads.is_empty() {
        return (nx.end_frame)(session, info);
    }
    let orig = &*info;
    let mut layers: Vec<*const xr::CompositionLayerBaseHeader> = if orig.layers.is_null() {
        Vec::new()
    } else {
        std::slice::from_raw_parts(orig.layers, orig.layer_count as usize).to_vec()
    };
    layers.extend(quads.iter().map(|q| q as *const _ as *const xr::CompositionLayerBaseHeader));
    let mut copy = *orig;
    copy.layer_count = layers.len() as u32;
    copy.layers = layers.as_ptr();

    let r = (nx.end_frame)(session, &copy);
    if ok(r) {
        if with_overlay || n_frame > 0 {
            if let Some(s) = state().session_mut(session) {
                if with_overlay {
                    s.overlay_rejects = 0; // klappt wieder
                }
                if n_frame > 0 {
                    s.frame_rejects = 0;
                }
            }
        }
        return r;
    }
    // Runtime mag unsere Ebenen nicht → abschalten, Frame normal beenden.
    // War ein Overlay dabei, zuerst nur das Overlay abschalten (Rahmen bleibt).
    if let Some(s) = state().session_mut(session) {
        if with_overlay {
            // Nicht mehr für die ganze Session aus: kurz Pause, dann nochmal (Lens/Pin/Panel
            // kamen sonst bis zum Neustart des Spiels nie wieder)
            s.overlay_rejects += 1;
            if s.overlay_rejects >= OVERLAY_MAX_REJECTS {
                log!("Overlay-Ebene abgelehnt ({r:?}, {n_overlay} Overlay + {n_panel} Panel) – {OVERLAY_MAX_REJECTS}× hintereinander, Overlay aus");
                s.overlay_failed = true;
            } else {
                log!("Overlay-Ebene abgelehnt ({r:?}, {n_overlay} Overlay + {n_panel} Panel) – Pause, gleich nochmal");
                s.overlay_retry = Some(Instant::now() + OVERLAY_RETRY);
            }
        } else {
            frame_rejected(s, &format!("Rahmen-Ebenen abgelehnt ({r:?})"));
        }
    }
    (nx.end_frame)(session, info)
}

/// Vulkan-Kontext beim ersten Bedarf anlegen. `false` = geht nicht.
unsafe fn ensure_vk(s: &mut SessionData) -> bool {
    if s.vk.is_none() && !s.vk_failed {
        let Some(b) = s.vk_binding else {
            log!("Keine Vulkan-Session – Foto/Rahmen nicht möglich");
            s.vk_failed = true;
            return false;
        };
        match capture::VkCtx::new(b.instance, b.physical_device, b.device, b.queue_family, b.queue_index) {
            Ok(ctx) => s.vk = Some(ctx),
            Err(e) => {
                log!("Vulkan-Start fehlgeschlagen: {e}");
                s.vk_failed = true;
            }
        }
    }
    s.vk.is_some()
}

/// Erste Projektions-Ebene eines Frames (= das normale 3D-Bild des Spiels)
unsafe fn find_projection(info: &xr::FrameEndInfo) -> Option<&xr::CompositionLayerProjection> {
    if info.layers.is_null() {
        return None;
    }
    std::slice::from_raw_parts(info.layers, info.layer_count as usize)
        .iter()
        .filter(|p| !p.is_null())
        .find(|p| (***p).ty == xr::CompositionLayerProjection::TYPE)
        .map(|p| &*(*p as *const xr::CompositionLayerProjection))
        .filter(|p| p.view_count > 0 && !p.views.is_null())
}

/// Ausschnitt für diesen Frame: (Bild, Ausschnitt, Mittelauge, FOV, Tiefe der Hände)
/// Welches Auge liefert das Foto, und von wo aus wird gemessen?
/// eye_mix (Optionen → ViewShot): 0 % = links, 100 % = rechts.
/// Die Pixel kommen immer aus EINEM Auge (zwei Bilder mischen gäbe
/// Doppelbilder) – bis 50 % links, darüber rechts. Der Blickpunkt für den
/// Ausschnitt wandert stufenlos zwischen den Augen.
unsafe fn choose_view(proj: &xr::CompositionLayerProjection, t: f32) -> (&xr::CompositionLayerProjectionView, xr::Posef) {
    let left = &*proj.views;
    if proj.view_count < 2 {
        return (left, left.pose);
    }
    let right = &*proj.views.add(1);
    let view = if t > 0.5 { right } else { left };
    (view, frame::blend_eye(&left.pose, &right.pose, t, view.pose.orientation))
}

fn image_rect(view: &xr::CompositionLayerProjectionView) -> frame::Rect {
    let r = view.sub_image.image_rect;
    frame::Rect { x: r.offset.x, y: r.offset.y, w: r.extent.width, h: r.extent.height }
}

unsafe fn frame_geometry(
    nx: &Next,
    s: &SessionData,
    proj: &xr::CompositionLayerProjection,
    time: xr::Time,
) -> Option<(frame::Rect, frame::Rect, xr::Posef, xr::Fovf, f32)> {
    let cfg = config::get();
    let (view, eye) = choose_view(proj, cfg.eye_t());
    let img = image_rect(view);
    let hand = |i: usize| locate(nx, s.spaces[i], proj.space, time).and_then(|p| frame::project(&eye, &view.fov, p));
    let (h0, h1) = (hand(0)?, hand(1)?);
    let rect = frame::crop_rect(img, &view.fov, Some(h0), Some(h1), cfg.inset_m(), cfg.aspect.ratio());
    Some((img, rect, eye, view.fov, (h0.depth + h1.depth) * 0.5))
}

/// Legt eine STATISCHE Swapchain an (einmal füllen, immer benutzen).
/// `fill` bekommt Vulkan, das Bild und das gewählte Format.
unsafe fn make_static_swapchain(
    nx: &Next,
    session: xr::Session,
    vk: &capture::VkCtx,
    (width, height, layers): (u32, u32, u32),
    fill: &dyn Fn(&capture::VkCtx, ash::vk::Image, i64) -> Result<(), String>,
) -> Result<xr::Swapchain, String> {
    // Ein Farbformat wählen, das die Runtime kann
    let mut n = 0u32;
    (nx.enumerate_swapchain_formats)(session, 0, &mut n, std::ptr::null_mut());
    let mut formats = vec![0i64; n as usize];
    (nx.enumerate_swapchain_formats)(session, n, &mut n, formats.as_mut_ptr());
    let format = [save::R8G8B8A8_SRGB, save::B8G8R8A8_SRGB, save::R8G8B8A8_UNORM, save::B8G8R8A8_UNORM]
        .into_iter()
        .find(|f| formats.contains(f))
        .ok_or("kein passendes Format")?;

    let ci = xr::SwapchainCreateInfo {
        ty: xr::SwapchainCreateInfo::TYPE,
        next: std::ptr::null(),
        create_flags: xr::SwapchainCreateFlags::STATIC_IMAGE,
        usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT | xr::SwapchainUsageFlags::TRANSFER_DST,
        format,
        sample_count: 1,
        width,
        height,
        face_count: 1,
        array_size: layers,
        mip_count: 1,
    };
    let mut sc = xr::Swapchain::NULL;
    let r = (nx.create_swapchain)(session, &ci, &mut sc);
    if !ok(r) {
        return Err(format!("xrCreateSwapchain: {r:?}"));
    }

    let fail = |msg: String| {
        (nx.destroy_swapchain)(sc);
        Err(msg)
    };
    let mut img: xr::SwapchainImageVulkanKHR = std::mem::zeroed();
    img.ty = xr::SwapchainImageVulkanKHR::TYPE;
    let mut count = 0u32;
    let r = (nx.enumerate_swapchain_images)(sc, 1, &mut count, &mut img as *mut _ as *mut xr::SwapchainImageBaseHeader);
    if !ok(r) || count == 0 {
        return fail(format!("Bilder: {r:?}"));
    }
    let mut idx = 0u32;
    let r = (nx.acquire_swapchain_image)(sc, std::ptr::null(), &mut idx);
    if !ok(r) {
        return fail(format!("acquire: {r:?}"));
    }
    let wait = xr::SwapchainImageWaitInfo {
        ty: xr::SwapchainImageWaitInfo::TYPE,
        next: std::ptr::null(),
        timeout: xr::Duration::INFINITE,
    };
    (nx.wait_swapchain_image)(sc, &wait);

    use ash::vk::Handle as _;
    let filled = fill(vk, ash::vk::Image::from_raw(img.image), format);
    (nx.release_swapchain_image)(sc, std::ptr::null());
    match filled {
        Ok(()) => Ok(sc),
        Err(e) => fail(e),
    }
}

/// Legt die kleine Swapchain für den Rahmen an und färbt sie ein (einmalig).
/// Ebene 0 = rot, 1 = weiß (Blitz, Laser), 2 = blau (🔁 Lens, Laser-Punkt), 3 = gelb (🪟 Bearbeiten)
unsafe fn ensure_frame_swapchain(nx: &Next, session: xr::Session, s: &mut SessionData) -> Option<xr::Swapchain> {
    if let Some(sc) = s.frame_sc {
        return Some(sc);
    }
    if frame_paused(s) || !ensure_vk(s) {
        return None;
    }
    let vk = s.vk.as_ref()?;
    let red = [1.0, 0.05, 0.05, 1.0];
    let white = [1.0, 1.0, 1.0, 1.0];
    let blue = [0.2, 0.55, 1.0, 1.0];
    let yellow = [1.0, 0.8, 0.1, 1.0];
    match make_static_swapchain(nx, session, vk, (4, 4, 4), &|vk, image, _| {
        vk.fill_layers(image, &[red, white, blue, yellow])
    }) {
        Ok(sc) => {
            log!("Rahmen-Anzeige bereit");
            s.frame_sc = Some(sc);
            Some(sc)
        }
        Err(e) => {
            frame_rejected(s, &format!("Rahmen-Anzeige nicht möglich: {e}"));
            None
        }
    }
}

const DOT_SIZE: u32 = 32;

/// Runder Punkt (blau, weicher Rand, außen durchsichtig) für das Laser-Ende
fn dot_pixels(bgr: bool) -> Vec<u8> {
    let (r, g, b) = (51u8, 140u8, 255u8);
    let (r, b) = if bgr { (b, r) } else { (r, b) };
    let c = DOT_SIZE as f32 / 2.0;
    let mut out = Vec::with_capacity((DOT_SIZE * DOT_SIZE * 4) as usize);
    for y in 0..DOT_SIZE {
        for x in 0..DOT_SIZE {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            // innen voll, außen 1,5 px weich auslaufen; weißer Rand für Kontrast
            let a = ((c - 0.5 - d) / 1.5).clamp(0.0, 1.0);
            let ring = d > c - 5.0;
            let (pr, pg, pb) = if ring { (255, 255, 255) } else { (r, g, b) };
            out.extend_from_slice(&[pr, pg, pb, (a * 255.0) as u8]);
        }
    }
    out
}

unsafe fn ensure_dot_swapchain(nx: &Next, session: xr::Session, s: &mut SessionData) -> Option<xr::Swapchain> {
    if let Some(sc) = s.dot_sc {
        return Some(sc);
    }
    if s.dot_failed || !ensure_vk(s) {
        return None;
    }
    let vk = s.vk.as_ref()?;
    let fill = |vk: &capture::VkCtx, image, format| {
        let bgr = matches!(format, save::B8G8R8A8_SRGB | save::B8G8R8A8_UNORM);
        vk.upload_layers(image, &[dot_pixels(bgr)], DOT_SIZE, DOT_SIZE)
    };
    match make_static_swapchain(nx, session, vk, (DOT_SIZE, DOT_SIZE, 1), &fill) {
        Ok(sc) => {
            s.dot_sc = Some(sc);
            Some(sc)
        }
        Err(e) => {
            log!("Laser-Punkt nicht möglich: {e}");
            s.dot_failed = true;
            None
        }
    }
}

/// 🔘 Knopf: Pixel-Größe des Bilds
const BUTTON_PX: u32 = 128;

/// 🔘 Swapchain mit dem Knopf (Ebene 0 = zu, 1 = auf) – neu, wenn sich die Farbe ändert.
unsafe fn ensure_button_swapchain(nx: &Next, session: xr::Session, s: &mut SessionData, color: [u8; 3]) -> Option<xr::Swapchain> {
    if let Some((sc, c)) = s.button_sc {
        if c == color {
            return Some(sc);
        }
    }
    if s.button_failed || !ensure_vk(s) {
        return None;
    }
    let vk = s.vk.as_ref()?;
    let fill = |vk: &capture::VkCtx, image, format| {
        let bgr = matches!(format, save::B8G8R8A8_SRGB | save::B8G8R8A8_UNORM);
        let layers = [panel::button_pixels(BUTTON_PX, color, false, bgr), panel::button_pixels(BUTTON_PX, color, true, bgr)];
        vk.upload_layers(image, &layers, BUTTON_PX, BUTTON_PX)
    };
    match make_static_swapchain(nx, session, vk, (BUTTON_PX, BUTTON_PX, 2), &fill) {
        Ok(sc) => {
            if let Some((old, _)) = s.button_sc.replace((sc, color)) {
                s.overlay_trash.push(old); // Compositor evtl. noch dran → im nächsten Frame weg
            }
            Some(sc)
        }
        Err(e) => {
            log!("Knopf-Anzeige nicht möglich: {e}");
            s.button_failed = true;
            None
        }
    }
}

/// ⏺ Swapchain mit der Aufnahme-Anzeige – neu, sobald sich der Text ändert (≈ 1× pro Sekunde).
unsafe fn ensure_hud_swapchain(
    nx: &Next,
    session: xr::Session,
    s: &mut SessionData,
    segments: hud::Segments,
) -> Option<(xr::Swapchain, u32, u32)> {
    if let Some((sc, segs, w, h)) = s.hud_sc.as_ref() {
        if *segs == segments {
            return Some((*sc, *w, *h));
        }
    }
    if s.hud_failed || !ensure_vk(s) {
        return None;
    }
    let vk = s.vk.as_ref()?;
    let (w, h, _) = hud::render(&segments, false);
    let fill = |vk: &capture::VkCtx, image, format| {
        let bgr = matches!(format, save::B8G8R8A8_SRGB | save::B8G8R8A8_UNORM);
        vk.upload_layers(image, &[hud::render(&segments, bgr).2], w, h)
    };
    match make_static_swapchain(nx, session, vk, (w, h, 1), &fill) {
        Ok(sc) => {
            if let Some((old, ..)) = s.hud_sc.replace((sc, segments, w, h)) {
                s.overlay_trash.push(old); // Compositor evtl. noch dran → im nächsten Frame weg
            }
            Some((sc, w, h))
        }
        Err(e) => {
            log!("Aufnahme-Anzeige nicht möglich: {e}");
            s.hud_failed = true;
            None
        }
    }
}

/// ⏺ Aufnahme-Anzeige fest im Blickfeld: 🎞 Rahmen-GIF (Layer) oder 🎥 Desktop-GIF
/// (stream_status.json), im Bearbeiten-Modus der Einstellungen eine Vorschau.
unsafe fn build_hud_quads(nx: &Next, session: xr::Session, info: &xr::FrameEndInfo) -> Vec<xr::CompositionLayerQuad> {
    let cfg = config::get();
    if !cfg.hud {
        return Vec::new();
    }
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return Vec::new() };
    if overlay_paused(s) {
        return Vec::new();
    }
    let now = Instant::now();
    let status = s
        .gif
        .as_ref()
        .map(|r| r.hud_status(now, cfg.endless_max()))
        .or_else(hud::stream_status)
        .or(cfg.hud_edit.then_some(hud::Status::PREVIEW));
    let Some(status) = status else { return Vec::new() };
    let Some(proj) = find_projection(info) else { return Vec::new() };
    let left_eye = (*proj.views).pose;
    let head = if proj.view_count > 1 {
        frame::blend_eye(&left_eye, &(*proj.views.add(1)).pose, 0.5, left_eye.orientation)
    } else {
        left_eye
    };
    let Some((sc, w, h)) = ensure_hud_swapchain(nx, session, s, status.segments()) else { return Vec::new() };
    let (x, y) = hud::offset(&cfg.hud_pos, cfg.hud_dx, cfg.hud_dy);
    let pose = panel::mul(&head, &xr::Posef { position: panel::v(x, y, -hud::DEPTH), ..panel::IDENTITY });
    vec![xr::CompositionLayerQuad {
        ty: xr::CompositionLayerQuad::TYPE,
        next: std::ptr::null(),
        layer_flags: xr::CompositionLayerFlags::BLEND_TEXTURE_SOURCE_ALPHA
            | xr::CompositionLayerFlags::UNPREMULTIPLIED_ALPHA,
        space: proj.space,
        eye_visibility: xr::EyeVisibility::BOTH,
        sub_image: xr::SwapchainSubImage {
            swapchain: sc,
            image_rect: xr::Rect2Di {
                offset: xr::Offset2Di { x: 0, y: 0 },
                extent: xr::Extent2Di { width: w as i32, height: h as i32 },
            },
            image_array_index: 0,
        },
        pose,
        size: xr::Extent2Df { width: hud::HEIGHT * w as f32 / h as f32, height: hud::HEIGHT },
    }]
}

/// Swapchain mit den drei Typ-Symbolen (Bild / Text / QR) – einmalig.
unsafe fn ensure_icon_swapchain(nx: &Next, session: xr::Session, s: &mut SessionData) -> Option<xr::Swapchain> {
    if let Some(sc) = s.icon_sc {
        return Some(sc);
    }
    if s.icon_failed || !ensure_vk(s) {
        return None;
    }
    let vk = s.vk.as_ref()?;
    let size = icons::ICON_SIZE;
    let fill = |vk: &capture::VkCtx, image, format| {
        let bgr = matches!(format, save::B8G8R8A8_SRGB | save::B8G8R8A8_UNORM);
        vk.upload_layers(image, &icons::pixels(bgr)?, size, size)
    };
    match make_static_swapchain(nx, session, vk, (size, size, icons::PhotoType::ALL.len() as u32), &fill) {
        Ok(sc) => {
            log!("Typ-Symbole bereit");
            s.icon_sc = Some(sc);
            Some(sc)
        }
        Err(e) => {
            log!("Typ-Symbole nicht möglich: {e}");
            s.icon_failed = true;
            None
        }
    }
}

/// Baut die 4 roten Linien des Rahmens für diesen Frame (leer = nichts zeigen).
unsafe fn build_frame_quads(nx: &Next, session: xr::Session, info: &xr::FrameEndInfo) -> Vec<xr::CompositionLayerQuad> {
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return Vec::new() };
    let now = Instant::now();
    let flash = s.flash_until.is_some_and(|t| now < t);
    let active = matches!(
        s.gesture.state,
        gesture::State::Active
            | gesture::State::Pressing(..)
            | gesture::State::Holding(..)
            | gesture::State::Recording(_)
            | gesture::State::Cooldown
    );
    if s.actions.is_none() {
        return Vec::new();
    }
    let Some(proj) = find_projection(info) else { return Vec::new() };
    // 🔫 Kopf merken (Waffen-Schutz: Hände hintereinander in Blickrichtung?)
    let left_eye = (*proj.views).pose;
    let head = if proj.view_count > 1 {
        frame::blend_eye(&left_eye, &(*proj.views.add(1)).pose, 0.5, left_eye.orientation)
    } else {
        left_eye
    };
    s.head = Some((proj.space, head));
    if frame_paused(s) {
        return Vec::new();
    }
    // 🎞 GIF läuft: fester Ausschnitt, blinkt rot/weiß (wie „REC“).
    // ♾ letzte 3 s vor dem nächsten Stück: gelb/weiß im Sekundentakt (3-2-1)
    if let Some(r) = s.gif.as_ref() {
        let now = Instant::now();
        let phase = now.saturating_duration_since(r.started).as_millis();
        let layer = match r.countdown(now, config::get().endless_max()) {
            Some(_) if phase % 1000 < 500 => 3,
            Some(_) => 1,
            None if (phase / 500).is_multiple_of(2) => 0,
            None => 1,
        };
        let (img, rect, depth, world) = (r.img, r.rect, r.depth, r.world);
        return fixed_frame_quads(nx, session, s, proj, (img, rect, depth), layer, 0.008, world.as_ref());
    }
    if !(active || flash) {
        // Live-Modus: blauer Rahmen um den Bereich, der immer wieder fotografiert wird
        let Some(live) = s.live else { return Vec::new() };
        return live_frame_quads(nx, session, s, proj, live);
    }
    let Some((img, rect, eye, fov, depth)) = frame_geometry(nx, s, proj, info.display_time) else {
        return Vec::new();
    };
    if rect == img {
        return Vec::new(); // Hände zu nah beieinander / außerhalb
    }
    let Some(sc) = ensure_frame_swapchain(nx, session, s) else { return Vec::new() };

    let quad = |e: &frame::EdgeQuad, swapchain: xr::Swapchain, px: i32, layer: u32| xr::CompositionLayerQuad {
        ty: xr::CompositionLayerQuad::TYPE,
        next: std::ptr::null(),
        layer_flags: xr::CompositionLayerFlags::EMPTY,
        space: proj.space,
        eye_visibility: xr::EyeVisibility::BOTH,
        sub_image: xr::SwapchainSubImage {
            swapchain,
            image_rect: xr::Rect2Di {
                offset: xr::Offset2Di { x: 0, y: 0 },
                extent: xr::Extent2Di { width: px, height: px },
            },
            image_array_index: layer,
        },
        pose: e.pose,
        size: xr::Extent2Df { width: e.width, height: e.height },
    };

    // Linienstärke wächst mit der Entfernung → wirkt immer gleich dick
    let thickness = depth * 0.008;
    let mut quads: Vec<_> = frame::edge_quads(&eye, &fov, img, rect, depth, thickness)
        .iter()
        .map(|e| quad(e, sc, 4, if flash { 1 } else { 0 }))
        .collect();

    // Typ-Symbol (🪄/🖼/📝/🔳/🔁) innen in der gewählten Ecke (Optionen → Shot)
    let cfg = config::get();
    if cfg.buttons().mode.is_some() {
        if let Some(icon_sc) = ensure_icon_swapchain(nx, session, s) {
            // ~5° groß, aber höchstens ein Viertel des Rahmens
            let (w, h) = frame_size_m(&fov, img, rect, depth);
            let size = (depth * 0.09).min(w.min(h) * 0.25);
            let e = frame::corner_quad(&eye, &fov, img, rect, depth, size, thickness * 1.5, cfg.icon_position);
            quads.push(quad(&e, icon_sc, icons::ICON_SIZE as i32, icons::current(cfg.manual()).index()));
        }
    }
    quads
}

fn frame_rejected(s: &mut SessionData, why: &str) {
    s.frame_rejects += 1;
    if s.frame_rejects >= FRAME_MAX_REJECTS {
        log!("{why} – {FRAME_MAX_REJECTS}× hintereinander, Rahmen-Anzeige aus (Neustart: Optionen → Shot)");
        s.frame_failed = true;
        frame_status(true);
    } else {
        log!("{why} – Pause, gleich nochmal");
        s.frame_retry = Some(Instant::now() + FRAME_RETRY);
    }
}

fn frame_check_reset(s: &mut SessionData) {
    let wanted = config::get().frame_reset;
    match s.frame_reset_seen {
        Some(seen) if seen == wanted => {}
        Some(_) => {
            log!("Rahmen neu gestartet");
            s.frame_reset_seen = Some(wanted);
            s.frame_failed = false;
            s.frame_retry = None;
            s.frame_rejects = 0;
            if let Some(sc) = s.frame_sc.take() {
                s.overlay_trash.push(sc);
            }
            frame_status(false);
        }
        None => s.frame_reset_seen = Some(wanted),
    }
}

fn frame_paused(s: &mut SessionData) -> bool {
    frame_check_reset(s);
    if s.frame_failed {
        return true;
    }
    match s.frame_retry {
        Some(t) if Instant::now() < t => true,
        Some(_) => {
            s.frame_retry = None;
            false
        }
        None => false,
    }
}

pub fn frame_status_path() -> Option<std::path::PathBuf> {
    log::log_file_path().map(|p| p.with_file_name("frame_off"))
}

fn frame_status(off: bool) {
    let Some(path) = frame_status_path() else { return };
    if off {
        std::fs::write(&path, b"1").ok();
    } else if path.exists() {
        std::fs::remove_file(&path).ok();
    }
}

/// Overlay/Panel gerade aus? (endgültig kaputt oder Pause nach Ablehnung durch die Runtime)
fn overlay_paused(s: &mut SessionData) -> bool {
    if s.overlay_failed {
        return true;
    }
    match s.overlay_retry {
        Some(t) if Instant::now() < t => true,
        Some(_) => {
            s.overlay_retry = None;
            false
        }
        None => false,
    }
}

/// Quad prüfen, bevor er an die Runtime geht: Drehung auf Länge 1 bringen, kaputte
/// (0 / NaN – z. B. Controller kurz nicht getrackt) und leere Quads weglassen.
/// `false` = weglassen. Sonst lehnt die Runtime den GANZEN Frame ab (ERROR_POSE_INVALID).
fn sane_quad(q: &mut xr::CompositionLayerQuad) -> bool {
    static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let o = &mut q.pose.orientation;
    let len = (o.x * o.x + o.y * o.y + o.z * o.z + o.w * o.w).sqrt();
    let p = q.pose.position;
    let fine = len.is_finite()
        && len > 0.5
        && [p.x, p.y, p.z].iter().all(|v| v.is_finite())
        && q.size.width.is_finite()
        && q.size.height.is_finite()
        && q.size.width > 0.0
        && q.size.height > 0.0;
    if !fine {
        if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log!("Ungültige Ebene weggelassen (Pose {:?}, Größe {:?})", q.pose, q.size);
        }
        return false;
    }
    (o.x, o.y, o.z, o.w) = (o.x / len, o.y / len, o.z / len, o.w / len);
    true
}

/// 🥽 Übersetzung über dem Original: bei 🔁 Lens im blauen Rahmen (am Kopf fest),
/// sonst an der Stelle im Raum, wo das letzte Foto gemacht wurde.
unsafe fn build_overlay_quads(nx: &Next, session: xr::Session, info: &xr::FrameEndInfo) -> Vec<xr::CompositionLayerQuad> {
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return Vec::new() };
    for sc in s.overlay_trash.drain(..) {
        (nx.destroy_swapchain)(sc); // wurde im letzten Frame nicht mehr benutzt
    }
    let cfg = config::get();
    if !cfg.overlay || overlay_paused(s) || s.actions.is_none() {
        return Vec::new();
    }
    let Some(img) = overlay::get() else { return Vec::new() };
    if find_projection(info).is_none() {
        return Vec::new();
    }

    // 🥽 Nur bei 🔁 Lens (Fotos stehen im 🪟 Panel): ein Overlay, das zu DIESEM Lens gehört
    let Some(live) = s.live else { return Vec::new() };
    if img.for_name != overlay::LIVE || img.modified < live.since {
        return Vec::new();
    }
    // Fest in der Welt: dort, wo das Live-Bild zu dieser Übersetzung gemacht wurde.
    // Unbekannte Nummer → NICHT anzeigen (nie im Rahmen am Kopf, nur an der richtigen Stelle)
    let Some(sh) = live.shot(img.seq) else {
        if img.seq != s.overlay_unknown_seq {
            s.overlay_unknown_seq = img.seq;
            log!("Lens/Pin: Übersetzung zu unbekanntem Bild ({}) – nicht angezeigt", img.seq);
        }
        return Vec::new();
    };
    if s.overlay_logged != Some(live.since) {
        s.overlay_logged = Some(live.since);
        log!("{}: Übersetzung über dem Original angezeigt", if live.world.is_some() { "Pin" } else { "Lens" });
    }
    let depth = LENS_OVERLAY_DEPTH.max(live.depth);
    // Kopf war schräg → Dienst hat das Bild geradegedreht, Quad zurückdrehen (Text bleibt waagerecht)
    let quad = frame::rolled_quad(frame::rect_quad(&sh.eye, &sh.fov, live.img, sh.rect, depth), sh.rect, img.roll);
    let space = sh.space;

    let Some(sc) = ensure_overlay_swapchain(nx, session, s, &img) else { return Vec::new() };
    vec![xr::CompositionLayerQuad {
        ty: xr::CompositionLayerQuad::TYPE,
        next: std::ptr::null(),
        // durchsichtige Stellen durchsichtig lassen (PNG ist nicht vormultipliert)
        layer_flags: xr::CompositionLayerFlags::BLEND_TEXTURE_SOURCE_ALPHA
            | xr::CompositionLayerFlags::UNPREMULTIPLIED_ALPHA,
        space,
        eye_visibility: xr::EyeVisibility::BOTH,
        sub_image: xr::SwapchainSubImage {
            swapchain: sc,
            image_rect: xr::Rect2Di {
                offset: xr::Offset2Di { x: 0, y: 0 },
                extent: xr::Extent2Di { width: img.w as i32, height: img.h as i32 },
            },
            image_array_index: 0,
        },
        pose: quad.pose,
        size: xr::Extent2Df { width: quad.width, height: quad.height },
    }]
}

/// 🪟 Übersetzungs-Panel + 🔘 Knopf: hängen am selben Anker (Hand/Kopf/Welt), haben aber
/// jeder ihre eigene Position/Drehung/Größe. Knopf = Panel auf/zu. Laser + Klicks, im
/// Bearbeiten-Modus Grip = verschieben/drehen, Ecke + Trigger = Größe. Klicks gehen per UDP an die UI.
unsafe fn build_panel_quads(nx: &Next, session: xr::Session, info: &xr::FrameEndInfo) -> Vec<xr::CompositionLayerQuad> {
    let cfg = config::get();
    if !cfg.panel {
        return Vec::new();
    }
    // 🔘 zugeklapptes Panel geht auf, sobald ein neues Foto übersetzt ist (nicht schon beim Foto)
    if panel::take_open_request() && cfg.panel_open_on_shot && !panel::is_open() {
        panel::set_open(true);
        log!("Panel: Übersetzung da → aufgeklappt");
    }
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return Vec::new() };
    if overlay_paused(s) || s.actions.is_none() {
        return Vec::new();
    }
    let img = overlay::PANEL.get();
    if img.is_none() && !cfg.panel_button {
        return Vec::new();
    }
    let Some(proj) = find_projection(info) else { return Vec::new() };
    let time = info.display_time;
    // Kopf = Mitte zwischen den Augen
    let left_eye = (*proj.views).pose;
    let head = if proj.view_count > 1 {
        frame::blend_eye(&left_eye, &(*proj.views.add(1)).pose, 0.5, left_eye.orientation)
    } else {
        left_eye
    };
    let anchor = match cfg.panel_anchor {
        panel::Anchor::Left => locate_pose(nx, s.spaces[0], proj.space, time),
        panel::Anchor::Right => locate_pose(nx, s.spaces[1], proj.space, time),
        panel::Anchor::Head => Some(head),
        panel::Anchor::World => Some(panel::IDENTITY),
    };
    let Some(anchor) = anchor else { return Vec::new() }; // Hand gerade nicht getrackt
    let aspect = img.as_ref().map(|i| i.h as f32 / i.w.max(1) as f32).unwrap_or(1.0);

    // 🔘 Knopf: gespeichert (passt der Anker?) oder Standard (Handgelenk innen)
    let button = match panel::button_placement() {
        Some(p) if p.anchor == cfg.panel_anchor => p,
        _ => {
            let off = panel::default_button(cfg.panel_anchor, &anchor, &head);
            let p = panel::Placement::button(cfg.panel_anchor, &off, panel::BUTTON_DEFAULT);
            panel::set_button_placement(p, true);
            log!("Knopf: Standard-Position ({:?})", cfg.panel_anchor);
            p
        }
    };
    // 🪟 Panel: gespeichert oder neu – über dem Knopf (ohne Knopf: 55 cm vor dem Kopf)
    let placement = match panel::placement() {
        Some(p) if p.anchor == cfg.panel_anchor => p,
        _ => {
            let offset = if cfg.panel_button {
                panel::default_above(&button, panel::DEFAULT_WIDTH * aspect)
            } else {
                panel::mul(&panel::inverse(&anchor), &panel::default_world(&head))
            };
            let p = panel::Placement::from_offset(cfg.panel_anchor, &offset, panel::DEFAULT_WIDTH, None);
            panel::set_placement(p, true);
            log!("Panel: neue Position {} ({:?})", if cfg.panel_button { "über dem Knopf" } else { "vor dem Kopf" }, cfg.panel_anchor);
            p
        }
    };
    let mut world = panel::mul(&anchor, &placement.offset());
    let mut width = placement.width;
    let mut fixed = placement.height; // Höhe von Hand gezogen (sonst passend zum Bild)
    let mut bworld = panel::mul(&anchor, &button.offset());
    let mut bsize = button.width;
    let open = !cfg.panel_button || panel::is_open();
    let shown = open && img.is_some();

    // Bedienung: wer gerade verschoben/vergrößert wird oder getroffen ist, bekommt die Hände
    let a = s.actions.as_ref().expect("oben geprüft");
    let held = panel::holding_hand(cfg.panel_anchor);
    let hands: [panel::HandInput; 2] = std::array::from_fn(|i| panel::HandInput {
        aim: if held == Some(i) { None } else { locate_pose(nx, s.aim_spaces[i], proj.space, time) },
        trigger: get_float(nx, session, a.trigger, a.hands[i]),
        grip: get_float(nx, session, a.grip, a.hands[i]),
    });
    let blind = hands.map(|h| panel::HandInput { aim: None, ..h }); // Tasten zählen weiter, kein Treffer
    let on_button = cfg.panel_button
        && hands.iter().any(|h| h.aim.is_some_and(|aim| panel::hit(&bworld, bsize, bsize, &aim).is_some()));
    let button_owns = cfg.panel_button && !s.panel_input.busy() && (s.button_input.busy() || on_button);
    let bout = s.button_input.update(if button_owns { hands } else { blind }, &bworld, (bsize, bsize), None, cfg.panel_edit);
    let height_now = fixed.unwrap_or(width * aspect);
    let pout = s.panel_input.update(
        if shown && !button_owns { hands } else { blind },
        &world,
        (width, height_now),
        fixed,
        cfg.panel_edit,
    );
    if !bout.clicks.is_empty() {
        panel::set_open(!open);
        log!("Panel: {}", if open { "zu" } else { "auf" });
    }
    for (u, v) in &pout.clicks {
        send_panel_click(cfg.panel_port, *u, *v);
    }
    if let Some((new_world, new_width, new_height)) = pout.moved {
        world = new_world;
        width = new_width;
        fixed = new_height;
        let offset = panel::mul(&panel::inverse(&anchor), &world);
        panel::set_placement(panel::Placement::from_offset(cfg.panel_anchor, &offset, width, fixed), false);
    }
    if pout.save {
        if let Some(p) = panel::placement() {
            panel::set_placement(p, true);
            log!("Panel: Position gespeichert (Breite {:.2} m)", p.width);
        }
    }
    if let Some((new_world, new_size, _)) = bout.moved {
        bworld = new_world;
        bsize = new_size;
        let offset = panel::mul(&panel::inverse(&anchor), &bworld);
        panel::set_button_placement(panel::Placement::button(cfg.panel_anchor, &offset, bsize), false);
    }
    if bout.save {
        if let Some(p) = panel::button_placement() {
            panel::set_button_placement(p, true);
            log!("Knopf: Position gespeichert ({:.0} cm)", p.width * 100.0);
        }
    }

    let layer = |pose: xr::Posef, w: f32, h: f32, swapchain: xr::Swapchain, px: (i32, i32), index: u32, blend: bool| {
        xr::CompositionLayerQuad {
            ty: xr::CompositionLayerQuad::TYPE,
            next: std::ptr::null(),
            layer_flags: if blend {
                xr::CompositionLayerFlags::BLEND_TEXTURE_SOURCE_ALPHA | xr::CompositionLayerFlags::UNPREMULTIPLIED_ALPHA
            } else {
                xr::CompositionLayerFlags::EMPTY
            },
            space: proj.space,
            eye_visibility: xr::EyeVisibility::BOTH,
            sub_image: xr::SwapchainSubImage {
                swapchain,
                image_rect: xr::Rect2Di {
                    offset: xr::Offset2Di { x: 0, y: 0 },
                    extent: xr::Extent2Di { width: px.0, height: px.1 },
                },
                image_array_index: index,
            },
            pose,
            size: xr::Extent2Df { width: w, height: h },
        }
    };
    let mut quads = Vec::new();
    let height = fixed.unwrap_or(width * aspect);
    if shown {
        if let Some(img) = img.as_ref() {
            if let Some(sc) = ensure_image_swapchain(nx, session, s, img, true) {
                quads.push(layer(world, width, height, sc, (img.w as i32, img.h as i32), 0, true));
            }
        }
    }
    if cfg.panel_button {
        let color = panel::parse_color(&cfg.panel_button_color);
        if let Some(sc) = ensure_button_swapchain(nx, session, s, color) {
            quads.push(layer(bworld, bsize, bsize, sc, (BUTTON_PX as i32, BUTTON_PX as i32), u32::from(open), true));
        }
    }

    // Farbige Striche/Punkte aus der Rahmen-Swapchain (4×4 Pixel je Farbe)
    let Some(colors) = ensure_frame_swapchain(nx, session, s) else { return quads };
    if cfg.panel_edit {
        // gelber Rand = Bearbeiten-Modus an (Panel und Knopf einzeln)
        let mut edges = |pose: &xr::Posef, w: f32, h: f32, corner: Option<panel::Corner>| {
            let local = |x: f32, y: f32, z: f32| panel::mul(pose, &xr::Posef { position: panel::v(x, y, z), ..panel::IDENTITY });
            let t = (w * 0.012).max(0.003);
            let (w2, h2) = (w / 2.0, h / 2.0);
            for (x, y, ew, eh) in [(0.0, h2, w, t), (0.0, -h2, w, t), (-w2, 0.0, t, h), (w2, 0.0, t, h)] {
                quads.push(layer(local(x, y, 0.001), ew, eh, colors, (4, 4), 3, false));
            }
            if let Some(c) = corner {
                // Ecke leuchtet: Trigger halten und ziehen (unten rechts = Breite, oben links = Höhe)
                let size = (w.min(h) * 0.12).max(0.008);
                let (x, y) = match c {
                    panel::Corner::TopLeft => (-w2 + size / 2.0, h2 - size / 2.0),
                    panel::Corner::BottomRight => (w2 - size / 2.0, -h2 + size / 2.0),
                };
                quads.push(layer(local(x, y, 0.002), size, size, colors, (4, 4), 3, false));
            }
        };
        if shown {
            edges(&world, width, height, pout.corner);
        }
        if cfg.panel_button {
            edges(&bworld, bsize, bsize, bout.corner);
        }
    }
    // Laser: Knopf oder Panel (wer die Hand gerade hat)
    let laser = bout.laser.map(|l| (l, bworld)).or(pout.laser.map(|l| (l, world)));
    if let Some(((_hand, from, to), target)) = laser {
        let (pose, len) = panel::beam(from, to, head.position);
        quads.push(layer(pose, len, 0.002, colors, (4, 4), 1, false));
        // runder Punkt am Ende des Lasers (etwas vor der Fläche, damit er nicht flackert)
        let dot = xr::Posef { position: to, orientation: target.orientation };
        match ensure_dot_swapchain(nx, session, s) {
            Some(sc) => quads.push(layer(dot, 0.014, 0.014, sc, (DOT_SIZE as i32, DOT_SIZE as i32), 0, true)),
            None => quads.push(layer(dot, 0.012, 0.012, colors, (4, 4), 2, false)),
        }
    }
    quads
}

/// Port des Hintergrund-Dienstes (systemd startet ihn beim ersten Paket, siehe daemon/)
const DAEMON_PORT: u16 = 47932;

/// Alle 5 s „hello“ + App + Foto-Ordner an den Dienst (startet ihn per systemd-Socket, hält ihn wach);
/// `bye` = Spiel/Session zu Ende. Nur, wenn er für dieses Spiel an ist (Optionen → Shot).
fn daemon_hello(bye: bool) {
    use std::net::UdpSocket;
    use std::sync::{Mutex, OnceLock};
    static SOCKET: OnceLock<Option<UdpSocket>> = OnceLock::new();
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if !bye && last.is_some_and(|t| t.elapsed() < Duration::from_secs(5)) {
        return;
    }
    *last = Some(Instant::now());
    let app = log::app();
    if !config::get().daemon_wanted(&[&app, &config::process_name()]) {
        return;
    }
    let Some(sock) = SOCKET.get_or_init(|| UdpSocket::bind("127.0.0.1:0").ok()) else { return };
    // Foto-Ordner mitschicken: der Dienst (unter systemd) kennt $VIEWSHOT_OUTPUT_DIR des Spiels nicht
    let msg = if bye { "bye".to_string() } else { format!("hello\n{app}\n{}", save::output_dir().display()) };
    let _ = sock.send_to(msg.as_bytes(), ("127.0.0.1", DAEMON_PORT));
}

/// Klick an die UI: "click <u> <v>" per UDP (127.0.0.1:<panel_port>)
fn send_panel_click(port: u16, u: f32, v: f32) {
    use std::net::UdpSocket;
    use std::sync::OnceLock;
    static SOCKET: OnceLock<Option<UdpSocket>> = OnceLock::new();
    let Some(sock) = SOCKET.get_or_init(|| UdpSocket::bind("127.0.0.1:0").ok()) else { return };
    let _ = sock.send_to(format!("click {u:.4} {v:.4}\n").as_bytes(), ("127.0.0.1", port));
}

/// Swapchain mit dem Overlay-Bild – neu anlegen, wenn sich die Datei geändert hat.
unsafe fn ensure_overlay_swapchain(
    nx: &Next,
    session: xr::Session,
    s: &mut SessionData,
    img: &overlay::Image,
) -> Option<xr::Swapchain> {
    ensure_image_swapchain(nx, session, s, img, false)
}

/// Swapchain mit einem Bild der UI – neu anlegen, wenn sich die Datei geändert hat.
/// `panel` = 🪟 Panel-Bild, sonst 🥽 Overlay.
unsafe fn ensure_image_swapchain(
    nx: &Next,
    session: xr::Session,
    s: &mut SessionData,
    img: &overlay::Image,
    panel: bool,
) -> Option<xr::Swapchain> {
    let current = if panel { s.panel_sc } else { s.overlay_sc };
    if let Some((sc, modified)) = current {
        if modified == img.modified {
            return Some(sc);
        }
    }
    if !ensure_vk(s) {
        return None;
    }
    let vk = s.vk.as_ref()?;
    let fill = |vk: &capture::VkCtx, image, format| {
        let bgr = matches!(format, save::B8G8R8A8_SRGB | save::B8G8R8A8_UNORM);
        let mut px = img.rgba.clone();
        if bgr {
            for p in px.as_chunks_mut::<4>().0 {
                p.swap(0, 2);
            }
        }
        vk.upload_layers(image, &[px], img.w, img.h)
    };
    match make_static_swapchain(nx, session, vk, (img.w, img.h, 1), &fill) {
        Ok(sc) => {
            let slot = if panel { &mut s.panel_sc } else { &mut s.overlay_sc };
            if let Some((old, _)) = slot.replace((sc, img.modified)) {
                s.overlay_trash.push(old);
            }
            Some(sc)
        }
        Err(e) => {
            log!("{}-Anzeige nicht möglich: {e}", if panel { "Panel" } else { "Overlay" });
            s.overlay_failed = true;
            None
        }
    }
}

/// Dünner blauer Rahmen für den Live-Modus (am Kopf fest, keine Hände nötig).
unsafe fn live_frame_quads(
    nx: &Next,
    session: xr::Session,
    s: &mut SessionData,
    proj: &xr::CompositionLayerProjection,
    live: Live,
) -> Vec<xr::CompositionLayerQuad> {
    match live.world {
        // 📌 Pin: Rahmen steht fest in der Welt
        Some(w) => fixed_frame_quads(nx, session, s, proj, (w.img, w.rect, w.depth), 2, 0.005, Some(&w)),
        None => fixed_frame_quads(nx, session, s, proj, (live.img, live.rect, live.depth), 2, 0.005, None),
    }
}

/// Rahmen um einen festen Ausschnitt (am Kopf fest): 🔁 Lens (blau) und 🎞 GIF (rot/weiß).
/// Mit `world` (📌 Pin) steht er fest in der Welt, so wie er beim Auslösen gesehen wurde.
/// `layer` = Farbe aus ensure_frame_swapchain, `thick` = Linienstärke pro Meter Tiefe.
#[allow(clippy::too_many_arguments)]
unsafe fn fixed_frame_quads(
    nx: &Next,
    session: xr::Session,
    s: &mut SessionData,
    proj: &xr::CompositionLayerProjection,
    (img, rect, depth): (frame::Rect, frame::Rect, f32),
    layer: u32,
    thick: f32,
    world: Option<&WorldFrame>,
) -> Vec<xr::CompositionLayerQuad> {
    let (eye, fov, space) = match world {
        Some(w) => (w.eye, w.fov, w.space),
        None => {
            let cfg = config::get();
            let (view, eye) = choose_view(proj, cfg.eye_t());
            if image_rect(view) != img {
                return Vec::new();
            }
            (eye, view.fov, proj.space)
        }
    };
    let Some(sc) = ensure_frame_swapchain(nx, session, s) else { return Vec::new() };
    let thickness = depth * thick;
    frame::edge_quads(&eye, &fov, img, rect, depth, thickness)
        .iter()
        .map(|e| xr::CompositionLayerQuad {
            ty: xr::CompositionLayerQuad::TYPE,
            next: std::ptr::null(),
            layer_flags: xr::CompositionLayerFlags::EMPTY,
            space,
            eye_visibility: xr::EyeVisibility::BOTH,
            sub_image: xr::SwapchainSubImage {
                swapchain: sc,
                image_rect: xr::Rect2Di {
                    offset: xr::Offset2Di { x: 0, y: 0 },
                    extent: xr::Extent2Di { width: 4, height: 4 },
                },
                image_array_index: layer,
            },
            pose: e.pose,
            size: xr::Extent2Df { width: e.width, height: e.height },
        })
        .collect()
}

/// Breite/Höhe des Rahmens in Metern (in Tiefe `depth`)
fn frame_size_m(fov: &xr::Fovf, img: frame::Rect, rect: frame::Rect, depth: f32) -> (f32, f32) {
    let w = rect.w as f32 / img.w as f32 * (fov.angle_right.tan() - fov.angle_left.tan()) * depth;
    let h = rect.h as f32 / img.h as f32 * (fov.angle_up.tan() - fov.angle_down.tan()) * depth;
    (w, h)
}

unsafe fn try_capture(nx: &Next, session: xr::Session, info: &xr::FrameEndInfo) {
    let mut g = state();
    let Some(s) = g.session_mut(session) else {
        // Diagnose: Wartet eine ANDERE Session auf ein Foto?
        let waiting: Vec<u64> = g
            .instances
            .values()
            .flat_map(|l| l.sessions.iter())
            .filter(|(_, s)| s.capture_pending)
            .map(|(k, _)| *k)
            .collect();
        if !waiting.is_empty() {
            log!("xrEndFrame auf unbekannter Session {} – Foto wartet auf {:?}", session.into_raw(), waiting);
        }
        return;
    };
    s.frames += 1;
    if s.frames == 1 {
        log!("Erster Frame auf Session {}", session.into_raw());
    }
    let cfg = config::get();
    if cfg.photo_only && s.live.take().is_some() {
        save::remove_live_png();
        log!("Lens/Pin beendet (📷 Nur Foto/GIF)");
    }
    // Live-Modus: ist das nächste Foto vom selben Ausschnitt fällig?
    let live_due = !s.capture_pending && s.live.is_some_and(|l| l.next.is_some_and(|n| Instant::now() >= n));
    if !s.capture_pending && !live_due {
        return;
    }
    if live_due {
        if info.layers.is_null() || info.layer_count == 0 {
            return; // nächsten Frame nochmal versuchen
        }
    } else {
        s.pending_frames += 1;
        // Nach ~2 s ohne passendes Bild aufgeben (sonst hängt es ewig)
        if s.pending_frames > 180 {
            log!("Aufgegeben: 180 Frames ohne 3D-Bild");
            s.capture_pending = false;
            return;
        }
    }
    if info.layers.is_null() || info.layer_count == 0 {
        if s.pending_frames == 1 {
            log!("Frame ohne Ebenen – warte auf nächsten");
        }
        return;
    }

    // Erste Projektions-Ebene suchen (= das normale 3D-Bild des Spiels)
    let layers = std::slice::from_raw_parts(info.layers, info.layer_count as usize);
    let Some(proj) = layers
        .iter()
        .filter(|p| !p.is_null())
        .find(|p| (***p).ty == xr::CompositionLayerProjection::TYPE)
        .map(|p| &*(*p as *const xr::CompositionLayerProjection))
    else {
        if s.pending_frames == 1 && !live_due {
            let types: Vec<String> = layers
                .iter()
                .filter(|p| !p.is_null())
                .map(|p| format!("{:?}", (**p).ty))
                .collect();
            log!("Keine Projektions-Ebene, nur: {types:?}");
        }
        return; // beim nächsten Frame nochmal versuchen
    };
    if proj.view_count == 0 || proj.views.is_null() {
        if !live_due {
            s.capture_pending = false;
            log!("Projektions-Ebene ohne Views – kein Foto");
        }
        return;
    }
    // Auge wählen (Optionen → ViewShot)
    let (view, eye) = choose_view(proj, cfg.eye_t());
    let sub = view.sub_image;
    let img = image_rect(view);
    let now = Instant::now();
    let (rect, photo_name, live_seq) = if let Some(live) = s.live.as_mut().filter(|_| live_due) {
        // Live: derselbe Ausschnitt wie beim Start (am Kopf fest)
        if live.img != img {
            s.live = None;
            save::remove_live_png();
            log!("Lens beendet (Bildgröße hat sich geändert)");
            return;
        }
        // 📌 Pin: Ausschnitt = wo der Rahmen in der Welt GERADE im Bild ist.
        // Schaut man nicht hinein → kein Bild, gleich nochmal nachsehen.
        let rect = match live.world {
            Some(w) => {
                let r = (w.space == proj.space)
                    .then(|| frame::world_rect(&w.eye, &w.fov, w.img, w.rect, w.depth, &eye, &view.fov, img))
                    .flatten();
                let Some(r) = r else {
                    live.next = Some(now + Duration::from_millis(250));
                    return;
                };
                r
            }
            None => live.rect,
        };
        let every = cfg.live_interval(live.world.is_some());
        live.next = every.map(|d| now + d);
        // Nummer = ms seit 1970 (eindeutig, auch über mehrere Lens hinweg)
        let seq = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        live.remember(Shot { seq, eye, fov: view.fov, space: proj.space, rect });
        (rect, None, (seq, frame::roll(eye.orientation).to_degrees(), every.map_or(0.0, |d| d.as_secs_f32())))
    } else {
        s.capture_pending = false;
        log!("Projektions-Ebene gefunden nach {} Frame(s), {} Views", s.pending_frames, proj.view_count);
        // Hände ins Bild projizieren → Ausschnitt
        let hand = |i: usize| {
            locate(nx, s.spaces[i], proj.space, info.display_time).and_then(|p| frame::project(&eye, &view.fov, p))
        };
        let (h0, h1) = (hand(0), hand(1));
        let inset = cfg.inset_m();
        let rect = frame::crop_rect(img, &view.fov, h0, h1, inset, cfg.aspect.ratio());
        log!(
            "Bild {img:?}, Hände {h0:?} {h1:?}, Rand {:.0} cm, Auge {:.0} % rechts → Ausschnitt {rect:?}",
            inset * 100.0,
            cfg.eye_mix
        );
        // Entfernung der Hände = Entfernung, in der Rahmen/Overlay gezeichnet werden
        let depth = match (h0, h1) {
            (Some(a), Some(b)) => (a.depth + b.depth) * 0.5,
            _ => 0.6,
        };
        let kind = icons::current(cfg.manual());
        if cfg.buttons().mode.is_some() && kind.is_live() && !cfg.photo_only {
            // 🔁 Lens: KEIN Foto für die Galerie – ab jetzt denselben Ausschnitt
            // immer wieder fotografieren (das erste Mal gleich im nächsten Frame)
            if rect == img {
                log!("Lens: Hände zu nah / außerhalb – nicht gestartet");
                return;
            }
            // 📌 Pin: Rahmen bleibt so in der Welt stehen (man kann drumherum laufen)
            let world = (kind == icons::PhotoType::Pin)
                .then_some(WorldFrame { eye, fov: view.fov, img, rect, depth, space: proj.space });
            s.live = Some(Live::new(img, rect, depth, world));
            log!("{} gestartet: alle {:?}", if world.is_some() { "Pin" } else { "Lens" }, cfg.live_interval(world.is_some()));
            return;
        }
        (rect, Some(save::photo_name()), (0, 0.0, 0.0))
    };

    let Some(sc) = s.swapchains.get(&sub.swapchain.into_raw()) else {
        log!("Swapchain unbekannt – kein Foto");
        return;
    };
    if !save::is_supported(sc.format) {
        log!("Bildformat {} wird noch nicht unterstützt", sc.format);
        return;
    }
    if !sc.transfer_ok || sc.sample_count > 1 {
        log!("Swapchain erlaubt kein Kopieren (transfer={}, samples={})", sc.transfer_ok, sc.sample_count);
        return;
    }
    let Some(image) = sc.last_released.and_then(|i| sc.images.get(i as usize)).copied() else {
        log!("Kein freigegebenes Bild gefunden");
        return;
    };
    let format = sc.format;

    if !ensure_vk(s) {
        return;
    }
    let Some(vk) = s.vk.as_ref() else { return };

    use ash::vk::Handle as _;
    let started = Instant::now();
    match vk.copy_region(
        ash::vk::Image::from_raw(image),
        sub.image_array_index,
        (rect.x, rect.y, rect.w as u32, rect.h as u32),
    ) {
        Ok(raw) if live_due => save::save_live_png_async(raw, format, rect.w as u32, rect.h as u32, live_seq.0, live_seq.1, live_seq.2),
        Ok(raw) => {
            log!("Bild kopiert in {:?} ({}x{})", started.elapsed(), rect.w, rect.h);
            // manueller Modus → gewählten Typ ins PNG schreiben
            let photo_type = cfg.manual().then(|| icons::current(true).tag()).flatten();
            let name = photo_name.unwrap_or_else(save::photo_name);
            save::save_png_async(name, raw, format, rect.w as u32, rect.h as u32, photo_type);
            // 🔘 Panel geht NICHT mehr hier auf, sondern erst wenn die Übersetzung da ist
            // (panel_open_request von App/Dienst) – nur ein Foto ohne Übersetzung → bleibt zu
        }
        Err(e) => log!("Kopieren fehlgeschlagen: {e}"),
    }
}

/// Pixel eines Ausschnitts aus dem zuletzt freigegebenen Bild dieses Auges kopieren.
unsafe fn grab(s: &mut SessionData, view: &xr::CompositionLayerProjectionView, rect: frame::Rect) -> Result<Vec<u8>, String> {
    let sub = view.sub_image;
    let sc = s.swapchains.get(&sub.swapchain.into_raw()).ok_or("Swapchain unbekannt")?;
    if !save::is_supported(sc.format) {
        return Err(format!("Bildformat {} wird nicht unterstützt", sc.format));
    }
    if !sc.transfer_ok || sc.sample_count > 1 {
        return Err("Swapchain erlaubt kein Kopieren".into());
    }
    let image = sc.last_released.and_then(|i| sc.images.get(i as usize)).copied().ok_or("kein freigegebenes Bild")?;
    if !ensure_vk(s) {
        return Err("kein Vulkan".into());
    }
    let vk = s.vk.as_ref().ok_or("kein Vulkan")?;
    use ash::vk::Handle as _;
    vk.copy_region(ash::vk::Image::from_raw(image), sub.image_array_index, (rect.x, rect.y, rect.w as u32, rect.h as u32))
}

fn mirror_source(s: &SessionData, view: &xr::CompositionLayerProjectionView, eye: usize) -> Option<mirror::gpu::Source> {
    let sub = view.sub_image;
    let sc = s.swapchains.get(&sub.swapchain.into_raw())?;
    if !sc.transfer_ok || sc.sample_count > 1 {
        return None;
    }
    let image = sc.last_released.and_then(|i| sc.images.get(i as usize)).copied()?;
    let r = image_rect(view);
    (r.w > 0 && r.h > 0).then_some(mirror::gpu::Source {
        image,
        format: sc.format,
        layer: sub.image_array_index,
        rect: (r.x, r.y, r.w as u32, r.h as u32),
        eye,
        crop: [0.0; 2],
    })
}

unsafe fn try_mirror(session: xr::Session, info: &xr::FrameEndInfo) {
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return };
    let (cfg, now) = (config::get(), Instant::now());
    if s.overlay || !s.mirror.wanted(&cfg, now) {
        return;
    }
    let Some(b) = s.vk_binding else { return s.mirror.status(mirror::shm::STATUS_NO_VULKAN) };
    let Some(proj) = find_projection(info) else { return };
    let left = &*proj.views;
    let right = if proj.view_count > 1 { &*proj.views.add(1) } else { left };
    let eye = |v: &xr::CompositionLayerProjectionView| mirror::view::Eye::new(v.pose, v.fov);
    let (Some(l), Some(r)) = (eye(left), eye(right)) else { return };
    let (Some(sl), Some(sr)) = (mirror_source(s, left, 0), mirror_source(s, right, 1)) else {
        return s.mirror.status(mirror::shm::STATUS_UNSUPPORTED);
    };
    let input = mirror::Input {
        handles: Some(mirror::gpu::Handles {
            instance: b.instance,
            physical_device: b.physical_device,
            device: b.device,
            queue_family: b.queue_family,
            queue_index: b.queue_index,
        }),
        space: proj.space.into_raw(),
        eyes: [l, r],
        sources: [sl, sr],
        right_exists: proj.view_count > 1,
    };
    s.mirror.frame(&cfg, input, now);
}

/// 🎯 Stabilisator „Glätten“: so schnell (Zeitkonstante in s) folgt der gedachte Rahmen dem Kopf
const SMOOTH_S: f32 = 0.4;

/// 🎞 GIF: beim Start den Ausschnitt festlegen, danach im Takt (gif_fps) Bilder kopieren.
unsafe fn try_gif(nx: &Next, session: xr::Session, info: &xr::FrameEndInfo) {
    let mut g = state();
    let Some(s) = g.session_mut(session) else { return };
    if !s.gif_start && s.gif.is_none() {
        return;
    }
    let now = Instant::now();
    if s.gif.as_ref().is_some_and(|r| now < r.next) {
        return;
    }
    let Some(proj) = find_projection(info) else { return };
    let cfg = config::get();
    let (view, eye) = choose_view(proj, cfg.eye_t());
    let img = image_rect(view);
    if s.gif_start {
        s.gif_start = false;
        let hand = |i: usize| {
            locate(nx, s.spaces[i], proj.space, info.display_time).and_then(|p| frame::project(&eye, &view.fov, p))
        };
        let (h0, h1) = (hand(0), hand(1));
        let rect = frame::crop_rect(img, &view.fov, h0, h1, cfg.inset_m(), cfg.aspect.ratio());
        if rect == img {
            log!("GIF: Hände zu nah / außerhalb – nicht gestartet");
            return;
        }
        let depth = match (h0, h1) {
            (Some(a), Some(b)) => (a.depth + b.depth) * 0.5,
            _ => 0.6,
        };
        let Some(format) = s.swapchains.get(&view.sub_image.swapchain.into_raw()).map(|sc| sc.format) else {
            log!("GIF: Swapchain unbekannt");
            return;
        };
        let video = cfg.rec_video;
        let interval = cfg.rec_interval();
        let name = if video { save::video_name() } else { save::gif_name() };
        let rec = gifrec::Recorder::start(name, format, (rect.w as u32, rect.h as u32), interval, video, cfg.gif_crop);
        // 📌 Pin: Rahmen bleibt so in der Welt stehen, wie er beim Start gesehen wurde
        let here = WorldFrame { eye, fov: view.fov, img, rect, depth, space: proj.space };
        let world = s.gif_pin.then_some(here);
        // 🎯 Stabilisator: wie Pin, nur ohne Pin-Verhalten (Ende beim Loslassen)
        let stab = match cfg.gif_stabilize {
            _ if world.is_some() => None,
            config::Stabilize::Off => None,
            config::Stabilize::Smooth => Some((here, true)),
            config::Stabilize::Lock => Some((here, false)),
        };
        let (endless, seg) = (cfg.gif_endless, cfg.segment(video));
        s.gif = Some(GifRec {
            img,
            rect,
            depth,
            world,
            started: now,
            next: now,
            interval,
            stab,
            rec,
            endless,
            seg,
            since: now,
            tick: 0,
            format,
            video,
            crop: cfg.gif_crop,
        });
        log!("{}{}: Aufnahme gestartet, Ausschnitt {rect:?}, {} {seg:?}", if video { "Video" } else { "GIF" }, if world.is_some() { " (Pin)" } else { "" }, if endless { "♾ Stücke à" } else { "höchstens" });
    }
    let Some((rect0, world, interval)) = s.gif.as_ref().map(|r| (r.rect, r.world, r.interval)) else { return };
    if s.gif.as_ref().is_some_and(|r| r.img != img) {
        log!("GIF: Bildgröße hat sich geändert – Aufnahme beendet");
        stop_gif(&mut s.gif, &mut s.gif_start);
        return;
    }
    // 📌 Pin / 🎯 Stabilisator: Ausschnitt = wo der Rahmen in der Welt GERADE im Bild ist,
    // plus seine 4 Ecken → der Thread entzerrt das Bild (kein Schwanken beim Kopfdrehen).
    // 🎯 Glätten: der gedachte Rahmen folgt dem Kopf weich (≈ 0,4 s Verzögerung).
    if let Some((w, true)) = s.gif.as_mut().and_then(|g| g.stab.as_mut()) {
        let t = 1.0 - (-interval.as_secs_f32() / SMOOTH_S).exp();
        w.eye = frame::smooth_pose(&w.eye, &eye, t);
    }
    let anchor = world.or_else(|| s.gif.as_ref().and_then(|g| g.stab.map(|(w, _)| w)));
    let (rect, quad) = match anchor {
        Some(w) => {
            let found = (w.space == proj.space)
                .then(|| {
                    let r = frame::world_rect(&w.eye, &w.fov, w.img, w.rect, w.depth, &eye, &view.fov, img)?;
                    let q = frame::world_quad(&w.eye, &w.fov, w.img, w.rect, w.depth, &eye, &view.fov, img)?;
                    Some((r, q.map(|[x, y]| [x - r.x as f32, y - r.y as f32])))
                })
                .flatten();
            match found {
                // 📌 Pin ohne Entzerren (Optionen → GIF-Aufnahme): nur der Ausschnitt wandert mit
                Some((r, _)) if world.is_some() && !cfg.pin_lock => (r, None),
                Some((r, q)) => (r, Some(q)),
                // Schaut man nicht hinein → dieses Bild auslassen, gleich nochmal nachsehen
                None => {
                    if let Some(g) = s.gif.as_mut() {
                        g.next = now + Duration::from_millis(100);
                    }
                    return;
                }
            }
        }
        None => (rect0, None),
    };
    match grab(s, view, rect) {
        Ok(raw) => {
            if let Some(r) = s.gif.as_mut() {
                // Größe kann sich beim Pin ändern – der GIF-Thread bringt jedes Bild auf die Startgröße
                r.rec.push(raw, rect.w as u32, rect.h as u32, now, quad);
                r.next = now + r.interval;
            }
        }
        Err(e) => {
            log!("GIF: {e} – Aufnahme beendet");
            stop_gif(&mut s.gif, &mut s.gif_start);
        }
    }
}

#[cfg(test)]
mod tests_mock;
