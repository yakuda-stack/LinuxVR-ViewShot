"""
core/tour_steps.py – Die Schritte der App-Tour (ui/tour.py).

Jeder Schritt:
  id      Texte: tour_<id>_title / tour_<id>_text (core/i18n.py)
  page    Seite im Hauptfenster ("main_page", "gallery_page", …) oder None = bleiben
  tab     optional: Tab der Optionen (0 General · 1 Shot · 2 VR · 3 Übersetzung)
  target  Funktion (Fenster → Widget oder Liste von Widgets), die golden eingerahmt wird.
          None = Karte mittig, ohne Rahmen
  image   optional: "app_icon" oder Bild aus UI/assets/ (UI/assets/tour/<id>.png gewinnt)
  action  optional: "language" = Flaggen-Knöpfe auf der Karte

Kein Qt-Import oben – die Liste lässt sich ohne Oberfläche prüfen.
"""

from core.i18n import tr

MAIN, GALLERY, CONVERTER, EDITOR, OPTIONS = "main_page", "gallery_page", "converter_page", "editor_page", "options_page"
GENERAL, SHOT, VR, TRANSLATION = 0, 1, 2, 3


def card_of(widget):
    while widget is not None and widget.objectName() != "card":
        widget = widget.parentWidget()
    return widget


def card_titled(key: str):
    def find(window):
        from PyQt6.QtWidgets import QLabel
        text = tr(key)
        for label in window.findChildren(QLabel, "cardtitle"):
            if label.text().endswith(text) and label.isVisibleTo(window):
                return card_of(label)
        return None
    return find


STEPS = [
    {"id": "intro", "page": None, "target": None, "image": "app_icon", "action": "language"},
    {"id": "status", "page": MAIN, "target": lambda w: card_of(w.main_page.install_btn)},
    {"id": "howto", "page": MAIN, "target": card_titled("howto")},
    {"id": "photo", "page": MAIN, "target": card_titled("last_photo")},
    {"id": "gallery", "page": GALLERY, "target": lambda w: w.gallery_page.grid},
    {"id": "converter", "page": CONVERTER, "target": card_titled("conv_video_card")},
    {"id": "editor", "page": EDITOR, "target": lambda w: card_of(w.editor_page.clip_strip)},
    {"id": "meme", "page": EDITOR, "target": lambda w: w.editor_page.meme.card},
    {"id": "general", "page": OPTIONS, "tab": GENERAL,
     "target": lambda w: [card_of(w.options_page.tour_btn), card_titled("language")(w), card_titled("theme")(w)]},
    {"id": "shot", "page": OPTIONS, "tab": SHOT, "target": card_titled("gif_card")},
    {"id": "vr", "page": OPTIONS, "tab": VR, "target": card_titled("panel_card")},
    {"id": "vr_panel", "page": None, "target": None},
    {"id": "translation", "page": OPTIONS, "tab": TRANSLATION, "target": card_titled("tr_service")},
]
