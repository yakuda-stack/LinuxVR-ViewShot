"""
ui/photo_picker.py – Kleine Galerie als Fenster: ein Foto anklicken = auswählen.

Benutzt auf der Main-Seite (🖼-Knopf neben "Letztes Foto"), um ein anderes
Foto für die Übersetzung zu wählen – und im ✂ Editor („🖼 Aus der Galerie“) für GIFs/Videos.

    photo = pick_photo(parent)               # Path oder None (abgebrochen)
    files = pick_media(parent, cfg, multi)   # GIFs/Videos der Galerie: [Path] (leer = abgebrochen)

Bei GIFs + anderem gemischt stehen oben Filter-Knöpfe: Alle · 🖼 Bilder (alles außer GIFs) · 🎞 GIFs.
"""

from pathlib import Path

from PyQt6.QtCore import QSize, Qt
from PyQt6.QtGui import QIcon
from PyQt6.QtWidgets import QDialog, QHBoxLayout, QLabel, QListWidget, QListWidgetItem, QPushButton, QVBoxLayout

from core import editor, paths
from core.i18n import tr

THUMB = 160  # Kachelgröße im Fenster (Pixel)
MEDIA_MAX = 300  # ✂ Editor: so viele GIFs/Videos (neueste zuerst) stehen höchstens zur Wahl


FILTERS = ("all", "pics", "gifs")  # Filter-Knöpfe oben: Alle · 🖼 Bilder (alles außer GIFs) · 🎞 GIFs


class PhotoPicker(QDialog):
    """photos = was zur Wahl steht (Standard: VR-Fotos) · multi = mehrere anklicken, dann „Übernehmen“
    (Reihenfolge = Klick-Reihenfolge, die Nummer steht an der Kachel)."""

    last_filter = "all"  # gemerkt, solange die App läuft

    def __init__(self, parent=None, photos=None, multi: bool = False,
                 title: str = "pick_photo_title", hint: str = "pick_photo_hint"):
        super().__init__(parent)
        self.setWindowTitle(tr(title))
        self.resize(900, 620)
        self.chosen = None
        self.multi = multi
        self.order: list[QListWidgetItem] = []  # multi: angeklickte Kacheln in Klick-Reihenfolge

        layout = QVBoxLayout(self)
        layout.setContentsMargins(18, 18, 18, 18)
        layout.setSpacing(12)
        hint = QLabel(tr(hint))
        hint.setObjectName("dim")
        layout.addWidget(hint)
        items = list(paths.list_photos() if photos is None else photos)
        self.filter_btns = {}
        is_gif = [p.suffix.lower() == ".gif" for p in items]
        if any(is_gif) and not all(is_gif):  # nur, wenn es was zu filtern gibt
            row = QHBoxLayout()
            for key in FILTERS:
                btn = QPushButton(tr(f"pick_filter_{key}"))
                btn.setCheckable(True)
                btn.setCursor(Qt.CursorShape.PointingHandCursor)
                btn.setMinimumHeight(34)
                btn.clicked.connect(lambda _=False, k=key: self.set_filter(k))
                row.addWidget(btn)
                self.filter_btns[key] = btn
            row.addStretch()
            layout.addLayout(row)

        # gleiche Kacheln wie in der Galerie, nur kleiner
        from ui.pages.gallery_page import load_thumbnail
        self.grid = QListWidget()
        self.grid.setViewMode(QListWidget.ViewMode.IconMode)
        self.grid.setIconSize(QSize(THUMB, THUMB))
        self.grid.setGridSize(QSize(THUMB + 24, THUMB + 40))
        self.grid.setUniformItemSizes(True)
        self.grid.setResizeMode(QListWidget.ResizeMode.Adjust)
        self.grid.setMovement(QListWidget.Movement.Static)
        self.grid.setCursor(Qt.CursorShape.PointingHandCursor)
        # for photo in paths.list_photos() if photos is None else photos:
        for photo in items:
            item = QListWidgetItem(QIcon(load_thumbnail(photo, THUMB)),
                                   photo.stem.removeprefix("ViewShot_"))
            item.setData(Qt.ItemDataRole.UserRole + 1, item.text())  # Name ohne Nummer
            item.setData(Qt.ItemDataRole.UserRole, str(photo))
            item.setToolTip(str(photo))
            self.grid.addItem(item)
        if multi:
            self.grid.setSelectionMode(QListWidget.SelectionMode.MultiSelection)
            self.grid.itemClicked.connect(self.toggle)
        else:
            # ein Klick reicht (leichter in VR als Doppelklick)
            self.grid.itemClicked.connect(self.choose)
        layout.addWidget(self.grid, 1)

        if self.filter_btns:
            self.set_filter(PhotoPicker.last_filter)

        if self.grid.count() == 0:
            empty = QLabel(tr("no_photo"))
            empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
            layout.addWidget(empty)

        row = QHBoxLayout()
        row.addStretch()
        cancel = QPushButton(tr("cancel"))
        cancel.setObjectName("linkbtn")
        cancel.setMinimumHeight(40)
        cancel.clicked.connect(self.reject)
        row.addWidget(cancel)
        if multi:
            self.take_btn = QPushButton()
            self.take_btn.setObjectName("sendbtn")
            self.take_btn.setMinimumHeight(40)
            self.take_btn.clicked.connect(self.accept)
            row.addWidget(self.take_btn)
            self.sync_take()
        layout.addLayout(row)

    def set_filter(self, key: str):
        """Alle · 🖼 Bilder (alles außer GIFs) · 🎞 GIFs – Kacheln aus-/einblenden."""
        PhotoPicker.last_filter = key
        for name, btn in self.filter_btns.items():
            btn.setChecked(name == key)
        for i in range(self.grid.count()):
            item = self.grid.item(i)
            gif = item.data(Qt.ItemDataRole.UserRole).lower().endswith(".gif")
            item.setHidden({"all": False, "pics": gif, "gifs": not gif}[key])

    def choose(self, item: QListWidgetItem):
        self.chosen = Path(item.data(Qt.ItemDataRole.UserRole))
        self.accept()

    def toggle(self, item: QListWidgetItem):
        """multi: anklicken = dazu (bekommt die nächste Nummer), nochmal = wieder raus."""
        if item in self.order:
            self.order.remove(item)
        if item.isSelected():
            self.order.append(item)
        for i in range(self.grid.count()):
            it = self.grid.item(i)
            name = it.data(Qt.ItemDataRole.UserRole + 1)
            it.setText(f"{self.order.index(it) + 1}.  {name}" if it in self.order else name)
        self.sync_take()

    def sync_take(self):
        self.take_btn.setText(tr("pick_take", n=len(self.order)))
        self.take_btn.setEnabled(bool(self.order))

    def picked(self) -> list[Path]:
        if self.multi:
            return [Path(it.data(Qt.ItemDataRole.UserRole)) for it in self.order]
        return [self.chosen] if self.chosen else []


def gallery_media(cfg: dict, exts: tuple = editor.EXTS) -> list[Path]:
    """GIFs und Videos (oder exts) aus allen Galerie-Ordnern, neueste zuerst (höchstens MEDIA_MAX)."""
    # return [p for p in paths.gallery_photos(cfg) if p.suffix.lower() in editor.EXTS][:MEDIA_MAX]
    return [p for p in paths.gallery_photos(cfg) if p.suffix.lower() in exts][:MEDIA_MAX]


def pick_media(parent, cfg: dict, multi: bool = False, exts: tuple = editor.EXTS) -> list[Path]:
    """✂ Editor / 🔄 Converter: GIF/Video aus der Galerie wählen (multi = mehrere, in Klick-Reihenfolge).
    exts = nur diese Endungen (z. B. nur Videos fürs Umwandeln, nur GIFs fürs Komprimieren)."""
    # media = [p for p in gallery_media(cfg) if p.suffix.lower() in exts]
    media = gallery_media(cfg, exts)
    dialog = PhotoPicker(parent, media, multi, "pick_media_title",
                         "pick_media_hint_multi" if multi else "pick_media_hint")
    if dialog.exec() == QDialog.DialogCode.Accepted:
        return dialog.picked()
    return []


def pick_photo(parent=None):
    """Zeigt das Fenster. Gibt den Pfad des gewählten Fotos zurück, sonst None."""
    dialog = PhotoPicker(parent)
    if dialog.exec() == QDialog.DialogCode.Accepted:
        return dialog.chosen
    return None
