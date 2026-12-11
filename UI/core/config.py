"""
core/config.py – Einstellungen der UI laden und speichern.

Gespeichert wird als JSON in ~/.config/linuxvr-viewshot/ui.json.
Neue Einstellung? Einfach unten in DEFAULTS eintragen.
"""

import json

from core.paths import CONFIG_DIR
from core.convert import DEFAULTS as CONVERT_DEFAULTS
from core.editor import DEFAULTS as EDITOR_DEFAULTS
from core.output import DEFAULTS as OUTPUT_DEFAULTS
from core.translation import DEFAULTS as TRANSLATION_DEFAULTS

CONFIG_FILE = CONFIG_DIR / "ui.json"

DEFAULTS = {
    "language": "de",   # "de", "en" oder "fr"
    "theme": "dark",
    "tour_asked": False,
    "welcome_done": False,  # 👋 Willkommen-Fenster schon gezeigt (ui/welcome.py)
    "folder_sort_asked": False,  # 🗂 „Foto-Ordner sortieren?“ schon gefragt (ui/sort_dialog.py)
    "thumb_size": 180,  # Kachelgröße in der Galerie (Pixel)
    "cleanup_qr": False,    # beim Beenden QR-Code-Fotos in den Papierkorb
    "cleanup_text": False,  # beim Beenden Text-Fotos in den Papierkorb
    "ocr_expanded": False,
    "gallery_main_subfolders": False,  # 🖼 Galerie: Unterordner des Foto-Ordners mit anzeigen
    "gallery_folders": [],  # 🖼 Galerie: weitere Ordner [{"path": …, "subfolders": bool}]
    "desktop_shot": False,  # 🖥 Desktop-Screenshot per Tastenkürzel (core/desktop_shot.py)
    "stream_limit": 10,     # 🎥 Desktop-GIF: 5 / 10 / 15 s Timer, 0 = ✋ bis ⏹ (core/stream_cam.py)
    "side_decide": False,   # 🌐 VR-Seitenpanel: Bereich „Entscheidung“ aufgeklappt
    "side_gesture": True,   #   Bereich „Rahmen-Geste“ aufgeklappt
    "side_stream": False,   #   Bereich „Desktop-GIF“ aufgeklappt
    "history": False,       # Main: Verlauf der Übersetzungen (Standard aus – spart Arbeit)
    "history_keep": 30,     # 🕘 nur die letzten N behalten, ältere löschen (0 = aus → bis 200)
    **TRANSLATION_DEFAULTS,  # tr_… Einstellungen (Optionen → Übersetzung)
    **OUTPUT_DEFAULTS,       # out_… 📡 OSC / 📄 Textdatei (Optionen → Übersetzung → Ausgabe)
    **CONVERT_DEFAULTS,      # conv_… 🔄 Converter (Video → GIF, 🗜 Komprimieren)
    **EDITOR_DEFAULTS,       # meme_… 🖼 Editor → Meme (Schrift, Rand)
}


def load() -> dict:
    cfg = dict(DEFAULTS)
    try:
        cfg.update(json.loads(CONFIG_FILE.read_text(encoding="utf-8")))
    except (OSError, ValueError):
        pass  # Datei fehlt oder ist kaputt → Standardwerte
    return cfg


def save(cfg: dict) -> None:
    CONFIG_DIR.mkdir(parents=True, exist_ok=True)
    CONFIG_FILE.write_text(json.dumps(cfg, indent=2, ensure_ascii=False), encoding="utf-8")
