"""
core/layer_config.py – Einstellungen für den Rust-Layer.

Datei: ~/.config/linuxvr-viewshot/layer.json
Der Layer liest sie alle 0,5 s neu (layer/src/config.rs) – Änderungen
wirken also sofort in VR, ohne Neustart.

Die Namen und Standardwerte müssen zu config.rs passen!
"""

import json

from core.paths import CONFIG_DIR

LAYER_FILE = CONFIG_DIR / "layer.json"
# 🔘 „Beim Übersetzen öffnen“: Layer klappt das Panel erst auf, wenn diese Datei kommt
PANEL_OPEN_REQUEST = CONFIG_DIR / "panel_open_request"

DEFAULTS = {
    "frame_inset_cm": 7,          # Rand zwischen Händen und Rahmen
    "eye_mix": 50,                # 0 = linkes Auge … 100 = rechtes Auge
    "excluded_apps": ["wayvr"],   # hier ist ViewShot aus
    "detect_mode": "auto",        # "auto" = App erkennt Text/QR/Bild, "manual" = in VR wählen
    "shutter": "right",           # Auslöser: "left" / "right" / "both"
    "mode_button": "left",        # Typ wechseln (auto: 🪄↔🔁, manual: 🖼📝🔳🔁): "left" / "right" / "both"
    "gesture_mode": "auto",       # 🖐 Rahmen-Geste, siehe GESTURE_MODES ("auto" = 🔫 Waffen-Schutz, Standard)
    "stream_rec": False,          # 🎥 Desktop-GIF läuft gerade → Rahmen-Geste pausiert (core/stream_cam.py)
    "icon_position": "bottom_left",  # Ecke des Typ-Symbols, siehe ICON_POSITIONS
    "aspect": "free",             # 📐 Seitenverhältnis des Fotos, siehe ASPECTS
    "gif_hold": True,             # 🎞 Auslöser gedrückt halten = GIF aufnehmen (Foto dann beim Loslassen)
    "gif_max_s": 15,              # 🎞 längste GIF-Aufnahme in Sekunden (1–15)
    "gif_endless": False,         # ♾ Endlos: danach nahtlos das nächste GIF (3-2-1 vorher), höchstens ENDLESS_MAX_S
    "video_split": True,          # ♾ + 🎬 Video: auch in Stücke teilen (aus = ein langes Video)
    "gif_fps": 10,                # 🎞 Bilder pro Sekunde im GIF (5–15)
    "rec_video": False,           # 🎬 Aufnahme als Video (MP4) statt GIF – Knopf GIF/VID
    "video_fps": 24,              # 🎬 Bilder pro Sekunde im Video (10–30)
    "gif_stabilize": "off",       # 🎯 GIF/Video ruhig halten, siehe STABILIZE
    "pin_lock": True,             # 🎯 📌 Pin-Aufnahme entzerren: bleibt fest wie beim Start
    "gif_crop": True,             # ✂ 🎯 / 📌: schwarze Ränder (Rahmen aus dem Blickfeld) wegschneiden
    "live_interval_s": 3,         # 🔁 Lens: alle so viele Sekunden neu fotografieren + übersetzen
    "photo_only": False,          # 📷 Nur Foto/GIF: nichts übersetzen, auch nicht bei 🔁 Lens / 📌 Pin
    "overlay": False,             # 🥽 Übersetzung in VR über dem Original (overlay/overlay.png)
    "panel": True,                # 🪟 Übersetzungs-Panel in VR (panel/panel.png, ui/vr_panel.py)
    "panel_anchor": "left",       # hängt an: "left" / "right" (Hand), "head", "world"
    "panel_edit": False,          # Bearbeiten: Grip = verschieben, Ecke + Trigger = Größe
    "panel_port": 47931,          # Klicks aus VR kommen per UDP an diesen Port
    "panel_opacity": 100,         # Deckkraft des Panels in % (30–100, malt ui/vr_panel.py)
    "panel_button": True,         # 🔘 Knopf (Handgelenk) klappt das Panel auf/zu – wie bei WayVR
    "panel_button_color": "#5b8dc9",  # Farbe des Knopfs (passend zum Hand-Overlay)
    "panel_open_on_shot": True,   # zugeklapptes Panel geht nach einem Foto von selbst auf
    "hud": True,                  # ⏺ Aufnahme-Anzeige im Blickfeld (Zeit, ♾ ▶▶ 3-2-1) – layer/src/hud.rs
    "hud_pos": "top_right",       # wo, siehe HUD_POSITIONS
    "hud_dx": 0,                  # Feinjustieren in cm (auf 1 m Entfernung) – ◀ ▶
    "hud_dy": 0,                  #   ▲ ▼
    "hud_edit": False,            # Vorschau an, solange man sie in den Einstellungen verschiebt
    # ⚙ Hintergrund-Dienst (viewshot-daemon): übersetzt + malt das Panel, wenn die App zu ist.
    # Der Layer weckt ihn: "off" / "all" (jedes VR-Spiel) / "selected" (nur daemon_apps)
    "daemon": "all",
    "daemon_apps": [],
}

DAEMON_MODES = ("off", "all", "selected")

COMBOS = ("left", "right", "both")
GESTURE_MODES = ("on", "auto", "off")  # an / 🔫 Waffen-Schutz / aus
ICON_POSITIONS = ("bottom_left", "bottom_right", "top_left", "top_right")
ASPECTS = ("free", "1:1", "16:9")
STABILIZE = ("off", "smooth", "lock")
HUD_POSITIONS = ("top_right", "bottom_right", "bottom_left", "top_center")
HUD_STEP_CM = 2      # ⏺ so weit schiebt ein Pfeil
HUD_MAX_CM = 40      # ⏺ höchstens so weit weg von der gewählten Ecke
ENDLESS_MAX_S = 300  # ♾ alle Stücke zusammen höchstens 5 min (wie ENDLESS_MAX_S in config.rs)  # aus / Kopf weich folgen / an der Startposition fest


def photo_only() -> bool:
    """📷 Nur Foto/GIF gewählt? Bleibt an, bis man selbst eine andere Aufgabe wählt."""
    return bool(load().get("photo_only"))


def rec_video() -> bool:
    """🎬 Aufnahme-Knopf steht auf VID (sonst GIF)?"""
    return bool(load().get("rec_video"))


def toggle_rec_video() -> bool:
    """GIF ↔ VID umschalten, gibt den neuen Stand zurück."""
    on = not rec_video()
    update("rec_video", on)
    return on


def rec_label(video: bool) -> str:
    return "🎬 VID" if video else "🎞 GIF"


def update(key: str, value) -> dict:
    """Einen Wert ändern: frisch laden, setzen, speichern. So überschreiben
    sich Main-Seite und Optionen nicht gegenseitig."""
    cfg = load()
    cfg[key] = value
    # Auslöser und Typ-Taste nie gleich → die andere ausweichen lassen
    if key in ("shutter", "mode_button") and cfg["shutter"] == cfg["mode_button"]:
        other = "mode_button" if key == "shutter" else "shutter"
        cfg[other] = next(c for c in COMBOS if c != value)
    save(cfg)
    return cfg


def load() -> dict:
    cfg = json.loads(json.dumps(DEFAULTS))  # tiefe Kopie (Liste nicht teilen!)
    try:
        cfg.update(json.loads(LAYER_FILE.read_text(encoding="utf-8")))
    except (OSError, ValueError):
        pass
    return cfg


def save(cfg: dict) -> None:
    CONFIG_DIR.mkdir(parents=True, exist_ok=True)
    # erst in eine Hilfsdatei, dann umbenennen → der Layer liest nie eine halbe Datei
    tmp = LAYER_FILE.with_suffix(".tmp")
    tmp.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    tmp.replace(LAYER_FILE)


def request_panel_open() -> None:
    """Neues Foto übersetzt → Layer klappt das zugeklappte Panel auf (falls eingestellt).
    Nur ein Foto ohne Übersetzung → keine Datei → Panel bleibt zu."""
    try:
        PANEL_OPEN_REQUEST.write_text("1\n", encoding="utf-8")
    except OSError:
        pass
