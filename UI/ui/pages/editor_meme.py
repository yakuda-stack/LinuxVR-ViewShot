"""
ui/pages/editor_meme.py – 🖼 Meme-Karte im ✂ Editor.

Bild, GIF oder Video wählen → das erste Bild kommt groß in die Vorschau (▶ spielt GIF/Video ab). Darauf:
- Rand oben / unten / beide (weiß oder schwarz) mit Text – der Rand wächst mit dem Text,
  das GIF wird dafür höher (nichts wird abgeschnitten)
- Text direkt aufs Bild (Meme-Stil: weiß mit schwarzer Umrandung, Farbe wählbar) – erscheint schon beim Tippen,
  ➕ Neuer Text fängt einen weiteren an; Platz per Raster (↖ ↑ ↗ ← · → ↙ ↓ ↘) oder frei mit der Maus
- Bilder (PNG / WebP / JPG, gern mit Transparenz) – im Rand oder auf dem Bild
⟲ ⟳ 90° drehen (z. B. fürs Handy-Hochformat) – passiert vor dem Zuschneiden.
✂ Zuschneiden: Modus mit Rahmen über dem ganzen Original – 4 Ecken + 4 Kanten-Pins ziehen (oder den Rahmen
verschieben), ✔ Zuschneiden schneidet weg (z. B. ein Nametag), ✕ Abbrechen, ↺ Zurücksetzen = wieder alles.
Alles bleibt über die ganze Länge sichtbar. Mit der Maus verschieben, Mausrad über Text/Bild = größer/kleiner,
Doppelklick auf Text = ändern, Entf = löschen.

Die Szene rechnet in Ausgabe-Pixeln: was du siehst, kommt so raus. Zum Speichern wird alles außer dem
Vorschaubild als durchsichtiges PNG gemalt, core/editor.meme() legt es mit ffmpeg über jedes Bild.
"""

import itertools
import threading
from pathlib import Path

from PyQt6.QtCore import QObject, QPoint, QPointF, QRect, QRectF, Qt, pyqtSignal
from PyQt6.QtGui import (QBrush, QColor, QFont, QFontDatabase, QFontMetricsF, QIcon, QImage, QMovie, QPainter,
                         QPainterPath, QPen, QPixmap, QTransform)
from PyQt6.QtWidgets import (QCheckBox, QColorDialog, QComboBox, QFileDialog, QFontComboBox, QFrame, QGraphicsItem,
                             QGraphicsObject, QGraphicsPixmapItem, QGraphicsRectItem, QGraphicsScene, QGraphicsView,
                             QGridLayout, QHBoxLayout, QInputDialog, QLabel, QLineEdit, QPushButton, QSpinBox,
                             QToolButton, QWidget)

from core import convert, editor, fonts, paths
from core.i18n import tr
from ui.pages.editor_timeline import safe_emit
from ui.photo_picker import pick_media
# from ui.widgets import make_card
from ui.widgets import make_card, open_path

VIEW_H = 380            # Höhe der Vorschau in der Karte
BARS = ("none", "top", "bottom", "both")
BAR_MIN = 0.12          # Rand mindestens so hoch (Anteil der Bildhöhe), auch ohne Text
BAR_PAD = 0.35          # Abstand Text ↔ Randkante (Anteil der Schriftgröße)
TEXT_SIZE = 0.10        # neuer Text aufs Bild: Schriftgröße (Anteil der Bildbreite) – jetzt Feld neben dem Text
SIZE_RANGE = (3, 40)    # Größen-Felder neben den Texten: % der Bildbreite
EDGE_WIDTH = (0, 30, 10)
EDGE_SOFT = (0, 60, 0)
SOFT_STEPS = 12
BAR_STYLE = {"outline": False, "fill": None, "edge": None, "width": EDGE_WIDTH[2], "soft": EDGE_SOFT[2]}
TEXT_STYLE = {**BAR_STYLE, "outline": True}
IMAGE_SIZE = 0.25       # neues Bild: so breit (Anteil der Bildbreite)
WHEEL_STEP = 1.1        # Mausrad: so viel größer/kleiner je Raste
IMAGE_EXTS = "*.png *.webp *.jpg *.jpeg *.bmp *.gif"
CROP_MIN = 16           # ✂ so viel bleibt mindestens übrig (Pixel im Original)
PLACE_MARGIN = 0.04     # Positions-Raster: Abstand zum Bildrand (Anteil der Bildbreite)
PLACES = (("↖", "↑", "↗"), ("←", "·", "→"), ("↙", "↓", "↘"))  # Zeile = oben/mitte/unten, Spalte = links/mitte/rechts


def default_font() -> str:
    """Impact, wenn installiert – sonst Anton (⬇ Meme-Schriften, sieht fast aus wie Impact) – sonst die Schrift der App."""
    families = QFontDatabase.families()
    # return "Impact" if "Impact" in families else QFont().family()
    for family in ("Impact", "Anton"):
        if family in families:
            return family
    return QFont().family()


def default_style(family: str) -> str:
    """Stil, wenn keiner gewählt ist: Bold, wenn es ihn gibt – sonst der erste (z. B. Regular bei Impact)."""
    styles = QFontDatabase.styles(family)
    for want in ("Bold", "Black", "Heavy"):
        if want in styles:
            return want
    return styles[0] if styles else ""


def wrap_lines(text: str, fm: QFontMetricsF, width: float | None) -> list[str]:
    """Zeilen umbrechen (an Leerzeichen), damit nichts breiter als width wird. Eigene Zeilenumbrüche bleiben."""
    lines = []
    for raw in text.split("\n"):
        if width is None:
            lines.append(raw)
            continue
        line = ""
        for word in raw.split(" "):
            test = f"{line} {word}" if line else word
            if line and fm.horizontalAdvance(test) > width:
                lines.append(line)
                line = word
            else:
                line = test
        lines.append(line)
    return lines or [""]


class MemeText(QGraphicsObject):
    """Text mit Umrandung. wrap = Breite für den Zeilenumbruch (Rand-Text), None = so breit wie nötig."""

    def __init__(self, text: str, font: QFont, fill: QColor, outline: bool, wrap: float | None = None):
        super().__init__()
        self.text = text
        self.font = QFont(font)
        self.fill = QColor(fill)
        self.outline = outline
        self.edge: QColor | None = None
        self.edge_width = EDGE_WIDTH[2]
        self.edge_soft = EDGE_SOFT[2]
        self.wrap = wrap
        self.lines: list[tuple[float, float, str]] = []
        self.path = QPainterPath()
        self.box = QRectF()
        self.rebuild()

    def set(self, **kw):
        for key, value in kw.items():
            setattr(self, key, value)
        self.rebuild()

    def rebuild(self):
        self.prepareGeometryChange()
        fm = QFontMetricsF(self.font)
        lines = wrap_lines(self.text, fm, self.wrap)
        widths = [fm.horizontalAdvance(line) for line in lines]
        full = self.wrap if self.wrap is not None else max(widths, default=0.0)
        self.path = QPainterPath()
        self.lines = []
        y = fm.ascent()
        for line, lw in zip(lines, widths):
            x = (full - lw) / 2
            self.path.addText(x, y, self.font, line)
            self.lines.append((x, y, line))
            y += fm.lineSpacing()
        self.box = QRectF(0, 0, max(full, 1.0), fm.lineSpacing() * (len(lines) - 1) + fm.height())
        self.update()

    def stroke(self) -> float:
        # return max(2.0, self.font.pixelSize() / 10)
        if self.edge_width <= 0:
            return 0.0
        return max(1.0, self.font.pixelSize() * self.edge_width / 100)

    def soft(self) -> float:
        return self.font.pixelSize() * self.edge_soft / 100

    def edge_color(self) -> QColor:
        if self.edge is not None:
            return QColor(self.edge)
        return QColor("black") if self.fill.lightness() > 110 else QColor("white")

    def style(self, auto_fill: QColor) -> dict:
        fill = None if self.fill == auto_fill else self.fill.name(QColor.NameFormat.HexArgb)
        edge = None if self.edge is None else self.edge.name(QColor.NameFormat.HexArgb)
        return {"outline": self.outline, "fill": fill, "edge": edge, "width": self.edge_width,
                "soft": self.edge_soft}

    def style_kw(self, style: dict, auto_fill: QColor) -> dict:
        return {"outline": bool(style["outline"]), "fill": QColor(style["fill"] or auto_fill),
                "edge": QColor(style["edge"]) if style["edge"] else None,
                "edge_width": int(style["width"]), "edge_soft": int(style["soft"])}

    def apply_style(self, style: dict, auto_fill: QColor):
        self.set(**self.style_kw(style, auto_fill))

    def boundingRect(self) -> QRectF:
        # m = self.stroke()
        m = max(2.0, self.stroke() + self.soft())
        return self.box.adjusted(-m, -m, m, m)

    def paint(self, painter: QPainter, _option, _widget=None):
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setRenderHint(QPainter.RenderHint.TextAntialiasing)
        # if self.outline:
        #     edge = QColor("black") if self.fill.lightness() > 110 else QColor("white")
        #     pen = QPen(edge, self.stroke() * 2)
        #     pen.setJoinStyle(Qt.PenJoinStyle.RoundJoin)
        #     painter.strokePath(self.path, pen)
        if self.outline:
            edge = self.edge_color()
            stroke, soft = self.stroke(), self.soft()
            if soft > 0:
                glow = QColor(edge)
                glow.setAlpha(max(1, round(edge.alpha() * 2.2 / SOFT_STEPS)))
                for i in range(SOFT_STEPS, 0, -1):
                    pen = QPen(glow, stroke * 2 + soft * 2 * i / SOFT_STEPS)
                    pen.setJoinStyle(Qt.PenJoinStyle.RoundJoin)
                    pen.setCapStyle(Qt.PenCapStyle.RoundCap)
                    painter.strokePath(self.path, pen)
            if stroke > 0:
                pen = QPen(edge, stroke * 2)
                pen.setJoinStyle(Qt.PenJoinStyle.RoundJoin)
                painter.strokePath(self.path, pen)
        # Füllung mit drawText statt Pfad: so kommen auch bunte Emojis mit
        painter.setFont(self.font)
        painter.setPen(self.fill)
        for x, y, line in self.lines:
            painter.drawText(QPointF(x, y), line)
        if self.isSelected():
            painter.setPen(QPen(QColor("#3d7fd9"), 2, Qt.PenStyle.DashLine))
            painter.setBrush(Qt.BrushStyle.NoBrush)
            painter.drawRect(self.boundingRect())


class StylePopup(QFrame):
    """⚙ Pop-up neben einem Text: Umrandung an/aus, Text- und Randfarbe, Dicke, Weich, Entfernen."""

    def __init__(self, parent, on_change, on_remove):
        super().__init__(parent, Qt.WindowType.Popup)
        self.setFrameShape(QFrame.Shape.StyledPanel)
        self.setObjectName("card")
        self.on_change, self.on_remove = on_change, on_remove
        self.values = dict(BAR_STYLE)
        self.auto_fill = QColor("white")
        self.anchor: QWidget | None = None
        grid = QGridLayout(self)
        self.outline = QCheckBox(tr("edit_meme_outline"))
        self.outline.toggled.connect(lambda on: self.changed("outline", on))
        grid.addWidget(self.outline, 0, 0, 1, 2)
        self.fill_btn = MemeCard.button(tr("edit_meme_color"), lambda: self.pick("fill"))
        grid.addWidget(self.fill_btn, 1, 0)
        grid.addWidget(MemeCard.button(tr("edit_meme_auto"), lambda: self.changed("fill", None)), 1, 1)
        self.edge_btn = MemeCard.button(tr("edit_meme_edge_color"), lambda: self.pick("edge"))
        self.edge_btn.setToolTip(tr("edit_meme_edge_color_tip"))
        grid.addWidget(self.edge_btn, 2, 0)
        self.edge_auto = MemeCard.button(tr("edit_meme_auto"), lambda: self.changed("edge", None))
        grid.addWidget(self.edge_auto, 2, 1)
        self.width_label = QLabel(tr("edit_meme_edge_width"))
        grid.addWidget(self.width_label, 3, 0)
        self.width_spin = self.spin(EDGE_WIDTH, "edit_meme_edge_width_tip", "width")
        grid.addWidget(self.width_spin, 3, 1)
        self.soft_label = QLabel(tr("edit_meme_edge_soft"))
        grid.addWidget(self.soft_label, 4, 0)
        self.soft_spin = self.spin(EDGE_SOFT, "edit_meme_edge_soft_tip", "soft")
        grid.addWidget(self.soft_spin, 4, 1)
        self.remove_btn = MemeCard.button("🗑  " + tr("edit_remove"), self.remove)
        grid.addWidget(self.remove_btn, 5, 0, 1, 2)

    def spin(self, limits, tip: str, key: str) -> QSpinBox:
        spin = QSpinBox()
        spin.setRange(limits[0], limits[1])
        spin.setSuffix(" %")
        spin.setToolTip(tr(tip))
        spin.valueChanged.connect(lambda v: self.changed(key, v))
        return spin

    @staticmethod
    def swatch(color: QColor) -> QIcon:
        pix = QPixmap(14, 14)
        pix.fill(color)
        return QIcon(pix)

    def open_for(self, anchor: QWidget, style: dict, auto_fill: QColor, can_remove: bool):
        self.anchor = anchor
        self.values, self.auto_fill = dict(style), QColor(auto_fill)
        self.remove_btn.setEnabled(can_remove)
        self.load()
        self.show_at_anchor()

    def show_at_anchor(self):
        if self.anchor is None:
            return
        self.adjustSize()
        self.move(self.anchor.mapToGlobal(QPoint(self.anchor.width() - self.width(), self.anchor.height())))
        self.show()

    def load(self):
        for widget, value in ((self.outline, self.values["outline"]), (self.width_spin, self.values["width"]),
                              (self.soft_spin, self.values["soft"])):
            widget.blockSignals(True)
            if isinstance(widget, QCheckBox):
                widget.setChecked(bool(value))
            else:
                widget.setValue(int(value))
            widget.blockSignals(False)
        fill = QColor(self.values["fill"] or self.auto_fill)
        self.fill_btn.setIcon(self.swatch(fill))
        edge = QColor(self.values["edge"]) if self.values["edge"] else (
            QColor("black") if fill.lightness() > 110 else QColor("white"))
        self.edge_btn.setIcon(self.swatch(edge))
        on = bool(self.values["outline"])
        for widget in (self.edge_btn, self.edge_auto, self.width_label, self.width_spin, self.soft_label,
                       self.soft_spin):
            widget.setEnabled(on)

    def changed(self, key: str, value):
        self.values[key] = value
        self.load()
        self.on_change(dict(self.values))

    def pick(self, key: str):
        start = QColor(self.values[key] or (self.auto_fill if key == "fill" else "black"))
        title = tr("edit_meme_color") if key == "fill" else tr("edit_meme_edge_color")
        color = QColorDialog.getColor(start, self.parentWidget(), title,
                                      QColorDialog.ColorDialogOption.ShowAlphaChannel)
        if color.isValid():
            self.changed(key, color.name(QColor.NameFormat.HexArgb))
        self.show_at_anchor()

    def remove(self):
        self.hide()
        self.on_remove()


def movable(item: QGraphicsItem) -> QGraphicsItem:
    item.setFlag(QGraphicsItem.GraphicsItemFlag.ItemIsMovable)
    item.setFlag(QGraphicsItem.GraphicsItemFlag.ItemIsSelectable)
    item.setCursor(Qt.CursorShape.SizeAllCursor)
    return item


class CropFrame(QGraphicsObject):
    """✂ Rahmen über dem ganzen Original: außen abgedunkelt, 4 Ecken + 4 Kanten-Pins zum Ziehen,
    drinnen anfassen = ganzen Rahmen verschieben. rect in Szenen-Pixeln (Original auf Ausgabegröße)."""

    PINS = ("tl", "t", "tr", "r", "br", "b", "bl", "l")  # Buchstaben = welche Kanten der Pin bewegt
    CURSORS = {"tl": Qt.CursorShape.SizeFDiagCursor, "br": Qt.CursorShape.SizeFDiagCursor,
               "tr": Qt.CursorShape.SizeBDiagCursor, "bl": Qt.CursorShape.SizeBDiagCursor,
               "t": Qt.CursorShape.SizeVerCursor, "b": Qt.CursorShape.SizeVerCursor,
               "l": Qt.CursorShape.SizeHorCursor, "r": Qt.CursorShape.SizeHorCursor,
               "move": Qt.CursorShape.SizeAllCursor}

    def __init__(self, w: float, h: float, rect: QRectF, min_size: float, on_change):
        super().__init__()
        self.w, self.h = w, h
        self.rect = QRectF(rect)
        self.min_size = min_size
        self.on_change = on_change
        self.drag = None
        self.setZValue(100)
        self.setAcceptHoverEvents(True)

    def boundingRect(self) -> QRectF:
        m = self.pin_size()
        return QRectF(-m, -m, self.w + 2 * m, self.h + 2 * m)  # Pins ragen über den Bildrand

    def pin_size(self) -> float:
        return max(8.0, min(self.w, self.h) * 0.04)

    def pins(self) -> dict:
        r = self.rect
        cx, cy = r.center().x(), r.center().y()
        return {"tl": QPointF(r.left(), r.top()), "t": QPointF(cx, r.top()), "tr": QPointF(r.right(), r.top()),
                "r": QPointF(r.right(), cy), "br": QPointF(r.right(), r.bottom()), "b": QPointF(cx, r.bottom()),
                "bl": QPointF(r.left(), r.bottom()), "l": QPointF(r.left(), cy)}

    def hit(self, pos: QPointF) -> str | None:
        grab = self.pin_size()
        for name, pt in self.pins().items():
            if abs(pos.x() - pt.x()) <= grab and abs(pos.y() - pt.y()) <= grab:
                return name
        return "move" if self.rect.contains(pos) else None

    def paint(self, painter: QPainter, _option, _widget=None):
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        outside = QPainterPath()
        outside.addRect(QRectF(0, 0, self.w, self.h))
        inner = QPainterPath()
        inner.addRect(self.rect)
        painter.fillPath(outside.subtracted(inner), QColor(0, 0, 0, 150))
        pin = self.pin_size()
        painter.setPen(QPen(QColor("white"), max(1.5, pin / 5)))
        painter.setBrush(Qt.BrushStyle.NoBrush)
        painter.drawRect(self.rect)
        painter.setPen(QPen(QColor(255, 255, 255, 90), max(1.0, pin / 10)))
        for i in (1, 2):  # Drittel-Linien
            x = self.rect.left() + self.rect.width() * i / 3
            y = self.rect.top() + self.rect.height() * i / 3
            painter.drawLine(QPointF(x, self.rect.top()), QPointF(x, self.rect.bottom()))
            painter.drawLine(QPointF(self.rect.left(), y), QPointF(self.rect.right(), y))
        painter.setPen(QPen(QColor("#3d7fd9"), max(1.5, pin / 5)))
        painter.setBrush(QColor("white"))
        for pt in self.pins().values():
            painter.drawRect(QRectF(pt.x() - pin / 2, pt.y() - pin / 2, pin, pin))

    def hoverMoveEvent(self, event):
        name = self.hit(event.pos())
        self.setCursor(self.CURSORS.get(name, Qt.CursorShape.ArrowCursor))

    def mousePressEvent(self, event):
        name = self.hit(event.pos())
        if name is None:
            event.ignore()
            return
        self.drag = (name, event.pos(), QRectF(self.rect))
        event.accept()

    def mouseMoveEvent(self, event):
        if self.drag is None:
            return
        name, start, old = self.drag
        self.move_pin(name, old, event.pos().x() - start.x(), event.pos().y() - start.y())

    def mouseReleaseEvent(self, event):
        self.drag = None
        event.accept()

    def move_pin(self, name: str, old: QRectF, dx: float, dy: float):
        """Pin um dx/dy ziehen (oder name == "move": ganzer Rahmen) – bleibt im Bild und mindestens min_size groß."""
        left, top, right, bottom = old.left(), old.top(), old.right(), old.bottom()
        m = self.min_size
        if name == "move":
            dx = max(-left, min(self.w - right, dx))
            dy = max(-top, min(self.h - bottom, dy))
            left, right, top, bottom = left + dx, right + dx, top + dy, bottom + dy
        else:
            if "l" in name:
                left = max(0.0, min(right - m, left + dx))
            if "r" in name:
                right = min(self.w, max(left + m, right + dx))
            if "t" in name:
                top = max(0.0, min(bottom - m, top + dy))
            if "b" in name:
                bottom = min(self.h, max(top + m, bottom + dy))
        self.rect = QRectF(QPointF(left, top), QPointF(right, bottom))
        self.update()
        self.on_change()


class MemeView(QGraphicsView):
    """Vorschau: passt die ganze Szene ein. Mausrad über Text/Bild = Größe, sonst scrollt die Seite weiter."""

    def __init__(self, card: "MemeCard"):
        super().__init__(card.scene)
        self.card = card
        self.setFixedHeight(VIEW_H)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.SmoothPixmapTransform
                            | QPainter.RenderHint.TextAntialiasing)
        self.setBackgroundBrush(QBrush(QColor("#0f141d")))
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)

    def fit(self):
        self.fitInView(self.sceneRect(), Qt.AspectRatioMode.KeepAspectRatio)

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self.fit()

    def free_item_at(self, pos) -> QGraphicsItem | None:
        for item in self.items(pos):
            if item in self.card.free and item.isVisible():  # ✂ Modus: Text/Bilder sind ausgeblendet
                return item
        return None

    def wheelEvent(self, event):
        item = self.free_item_at(event.position().toPoint())
        if item is None:
            event.ignore()  # Seite scrollen
            return
        self.card.resize_item(item, WHEEL_STEP if event.angleDelta().y() > 0 else 1 / WHEEL_STEP)
        event.accept()

    def mouseDoubleClickEvent(self, event):
        item = self.free_item_at(event.position().toPoint())
        if isinstance(item, MemeText):
            self.card.edit_text(item)
            return
        super().mouseDoubleClickEvent(event)

    def keyPressEvent(self, event):
        if event.key() in (Qt.Key.Key_Delete, Qt.Key.Key_Backspace):
            if self.card.crop_frame is None:  # ✂ Modus: nichts Verstecktes löschen
                self.card.remove_selected()
            return
        super().keyPressEvent(event)


class MemeSignals(QObject):
    """Brücke vom Hintergrund-Thread zur UI (Widgets NUR im Haupt-Thread anfassen)."""
    frame = pyqtSignal(str, int)   # (PNG-Pfad, Nummer der Anfrage)
    movie = pyqtSignal(str, int)   # ▶ (Vorschau-GIF eines Videos, Nummer der Anfrage)
    fonts = pyqtSignal(list, str)  # ⬇ (installierte Schrift-Dateien, Fehlertext)
    done = pyqtSignal(dict)
    failed = pyqtSignal(str)


class MemeCard:
    """🖼 Meme-Karte – baut die Karte (self.card) und hält Vorschau, Rand, Text und Bilder."""

    def __init__(self, page):
        self.page = page
        self.cfg = page.cfg
        self.src: Path | None = None
        self.size = (480, 270)       # Bild in Ausgabe-Pixeln (ohne Rand)
        self.raw_size = (480, 270)   # Original in Pixeln, wie ffmpeg es liefert
        self.rot = 0                 # ⟳ gedreht (0 / 90 / 180 / 270 Grad im Uhrzeigersinn)
        self.src_size = (480, 270)   # Original in Pixeln nach dem Drehen (für ✂)
        self.crop_px = {"top": 0, "bottom": 0, "left": 0, "right": 0}  # ✂ so viel weg (Pixel im Original)
        self.crop_frame: CropFrame | None = None  # ✂ Modus läuft
        self.crop_before = dict(self.crop_px)    # ✕ Abbrechen → zurück zu diesem Stand
        self.length_text = ""        # „ · 2.0 s“ hinter dem Dateinamen (leer bei Fotos)
        self.top_h = 0
        self.bottom_h = 0
        self.free: list[QGraphicsItem] = []   # Text und Bilder, die man verschieben kann
        self.current: MemeText | None = None   # Text, den das Eingabefeld gerade ändert
        self.bar_style = {where: {**BAR_STYLE, **(self.cfg.get(f"meme_{where}_style") or {})}
                          for where in ("top", "bottom")}
        self.text_style = {**TEXT_STYLE, **(self.cfg.get("meme_text_style") or {})}
        self.style_target = "text"
        self.ticket = 0
        self.counter = itertools.count()
        self.signals = MemeSignals()
        self.signals.frame.connect(self.on_frame)
        self.signals.done.connect(self.on_done)
        self.signals.failed.connect(self.on_failed)
        self.signals.fonts.connect(self.on_fonts)
        self.signals.movie.connect(self.on_movie)
        self.movie: QMovie | None = None      # ▶ läuft gerade
        self.first_frame = QPixmap()          # Standbild (erstes Bild, ungeschnitten) – zurück nach ⏸

        self.scene = QGraphicsScene()
        self.scene.selectionChanged.connect(self.sync_selection)
        self.bg = QGraphicsPixmapItem()
        self.bg.setTransformationMode(Qt.TransformationMode.SmoothTransformation)
        self.bg.setZValue(-10)
        self.scene.addItem(self.bg)
        self.bars, self.bar_texts = {}, {}
        for where in ("top", "bottom"):
            rect = QGraphicsRectItem()
            rect.setPen(QPen(Qt.PenStyle.NoPen))
            rect.setZValue(-5)
            self.scene.addItem(rect)
            text = MemeText("", QFont(), QColor("black"), False, wrap=100)
            text.setZValue(-4)
            self.scene.addItem(text)
            self.bars[where], self.bar_texts[where] = rect, text

        self.card, box = make_card(tr("edit_meme_card"))
        hint = QLabel(tr("edit_meme_hint"))
        hint.setObjectName("dim")
        hint.setWordWrap(True)
        box.addWidget(hint)

        row = QHBoxLayout()
        # row.addWidget(self.button(tr("edit_pick"), self.pick_file))
        row.addWidget(self.button(tr("edit_meme_pick"), self.pick_file))
        row.addWidget(self.button(tr("edit_from_gallery"), self.pick_from_gallery))
        self.file_label = QLabel(tr("edit_meme_none"))
        self.file_label.setObjectName("dim")
        self.file_label.setWordWrap(True)
        row.addWidget(self.file_label, 1)
        box.addLayout(row)

        self.view = MemeView(self)
        box.addWidget(self.view)
        row = QHBoxLayout()
        self.play_btn = self.button(tr("edit_meme_play"), self.toggle_play)
        self.play_btn.setMinimumWidth(130)
        row.addWidget(self.play_btn)
        self.rot_left = self.button("⟲  90°", lambda: self.rotate(-90))
        self.rot_left.setToolTip(tr("edit_rotate_left"))
        row.addWidget(self.rot_left)
        self.rot_right = self.button("⟳  90°", lambda: self.rotate(90))
        self.rot_right.setToolTip(tr("edit_rotate_right"))
        row.addWidget(self.rot_right)
        self.crop_btn = self.button(tr("edit_crop_mode"), self.enter_crop)
        row.addWidget(self.crop_btn)
        self.crop_ok = self.button(tr("edit_crop_apply"), lambda: self.finish_crop(True))
        self.crop_ok.setObjectName("sendbtn")
        row.addWidget(self.crop_ok)
        self.crop_cancel = self.button(tr("edit_crop_cancel"), lambda: self.finish_crop(False))
        row.addWidget(self.crop_cancel)
        self.crop_reset = self.button(tr("edit_crop_reset"), self.reset_crop)
        row.addWidget(self.crop_reset)
        self.crop_hint = QLabel(tr("edit_crop_hint"))
        self.crop_hint.setObjectName("dim")
        self.crop_hint.setWordWrap(True)
        row.addWidget(self.crop_hint, 1)
        row.addStretch()
        box.addLayout(row)

        # ✂ früher: vier Zahlenfelder (Pixel) statt Rahmen mit Pins
        # row = QHBoxLayout()
        # row.addWidget(QLabel(tr("edit_crop")))
        # self.crop_spins = {}
        # for key in ("top", "bottom", "left", "right"):
        #     row.addWidget(QLabel(tr(f"edit_crop_{key}")))
        #     spin = QSpinBox()
        #     spin.setRange(0, 0)
        #     spin.setSuffix(" px")
        #     spin.setMinimumWidth(90)
        #     spin.valueChanged.connect(lambda _: self.apply_crop())
        #     row.addWidget(spin)
        #     self.crop_spins[key] = spin
        # self.crop_reset = self.button(tr("edit_crop_reset"), self.reset_crop)
        # row.addWidget(self.crop_reset)
        # row.addStretch()
        # box.addLayout(row)

        row = QHBoxLayout()
        row.addWidget(QLabel(tr("edit_meme_bar")))
        self.bar_combo = QComboBox()
        for key in BARS:
            self.bar_combo.addItem(tr(f"edit_meme_bar_{key}"), key)
        self.bar_combo.setCurrentIndex(max(0, self.bar_combo.findData(self.cfg.get("meme_bar", "top"))))
        self.bar_combo.currentIndexChanged.connect(lambda _: self.setting_changed("meme_bar", self.bar_combo.currentData()))
        row.addWidget(self.bar_combo)
        self.color_combo = QComboBox()
        self.color_combo.addItem(tr("edit_meme_white"), "white")
        self.color_combo.addItem(tr("edit_meme_black"), "black")
        self.color_combo.setCurrentIndex(max(0, self.color_combo.findData(self.cfg.get("meme_bar_color", "white"))))
        self.color_combo.currentIndexChanged.connect(
            lambda _: self.setting_changed("meme_bar_color", self.color_combo.currentData()))
        row.addWidget(self.color_combo)
        # früher eine Schriftgröße für oben + unten zusammen – jetzt ein Feld neben jedem Text
        # row.addWidget(QLabel(tr("edit_meme_size")))
        # self.size_spin = QSpinBox()
        # self.size_spin.setRange(3, 25)
        # self.size_spin.setSuffix(" %")
        # self.size_spin.setValue(int(self.cfg.get("meme_bar_size", 9)))
        # self.size_spin.valueChanged.connect(lambda v: self.setting_changed("meme_bar_size", v))
        # row.addWidget(self.size_spin)
        row.addStretch()
        box.addLayout(row)

        row = QHBoxLayout()
        self.top_label = QLabel(tr("edit_meme_top_text"))
        self.top_edit = QLineEdit()
        self.top_size = self.size_box(self.cfg.get("meme_top_size", 9),
                                      lambda v: self.setting_changed("meme_top_size", v))
        self.bottom_label = QLabel(tr("edit_meme_bottom_text"))
        self.bottom_edit = QLineEdit()
        self.bottom_size = self.size_box(self.cfg.get("meme_bottom_size", 9),
                                         lambda v: self.setting_changed("meme_bottom_size", v))
        self.top_gear = self.gear("top")
        self.bottom_gear = self.gear("bottom")
        for label, edit, size, gear in ((self.top_label, self.top_edit, self.top_size, self.top_gear),
                                        (self.bottom_label, self.bottom_edit, self.bottom_size, self.bottom_gear)):
            edit.textChanged.connect(lambda _: self.relayout())
            row.addWidget(label)
            row.addWidget(edit, 1)
            row.addWidget(size)
            row.addWidget(gear)
        box.addLayout(row)

        row = QHBoxLayout()
        row.addWidget(QLabel(tr("edit_meme_font")))
        self.font_combo = QFontComboBox()
        self.font_combo.setEditable(False)  # anklicken = Liste der installierten Schriften (nicht eintippen)
        want = self.cfg.get("meme_font") or "Impact"
        self.font_combo.setCurrentFont(QFont(want if want in QFontDatabase.families() else default_font()))
        self.font_combo.currentFontChanged.connect(self.font_changed)
        row.addWidget(self.font_combo, 1)
        row.addWidget(QLabel(tr("edit_meme_style")))
        self.style_combo = QComboBox()
        self.style_combo.setMinimumWidth(140)
        self.style_combo.currentIndexChanged.connect(
            lambda _: self.setting_changed("meme_font_style", self.style_combo.currentData() or ""))
        row.addWidget(self.style_combo)
        self.fonts_btn = self.button(tr("edit_meme_get_fonts"), self.install_fonts)
        self.fonts_btn.setToolTip(tr("edit_meme_get_fonts_tip", names=", ".join(f[0] for f in fonts.FONTS)))
        row.addWidget(self.fonts_btn)
        box.addLayout(row)
        self.font_note = QLabel(tr("edit_meme_no_impact"))
        self.font_note.setObjectName("dim")
        self.font_note.setWordWrap(True)
        self.font_note.setVisible("Impact" not in QFontDatabase.families())
        box.addWidget(self.font_note)
        self.fill_styles()

        row = QHBoxLayout()
        self.text_edit = QLineEdit()
        self.text_edit.setPlaceholderText(tr("edit_meme_text_ph"))
        # self.text_edit.returnPressed.connect(self.add_text)
        self.text_edit.textChanged.connect(self.text_typed)
        self.text_edit.returnPressed.connect(self.new_text)
        row.addWidget(self.text_edit, 1)
        self.text_size = self.size_box(self.cfg.get("meme_text_size", 10), self.text_size_changed)
        row.addWidget(self.text_size)
        self.text_gear = self.gear("text")
        row.addWidget(self.text_gear)
        # self.add_text_btn = self.button(tr("edit_meme_add_text"), self.add_text)
        self.add_text_btn = self.button(tr("edit_meme_new_text"), self.new_text)
        row.addWidget(self.add_text_btn)
        self.add_image_btn = self.button(tr("edit_meme_add_image"), self.add_image)
        row.addWidget(self.add_image_btn)
        box.addLayout(row)

        row = QHBoxLayout()
        row.addWidget(QLabel(tr("edit_meme_place")))
        grid = QGridLayout()
        grid.setSpacing(4)
        self.place_btns = []
        for r, line in enumerate(PLACES):
            for c, mark in enumerate(line):
                btn = self.button(mark, lambda _=False, rr=r, cc=c: self.place(rr, cc))
                btn.setFixedSize(34, 28)
                grid.addWidget(btn, r, c)
                self.place_btns.append(btn)
        row.addLayout(grid)
        place_hint = QLabel(tr("edit_meme_place_hint"))
        place_hint.setObjectName("dim")
        place_hint.setWordWrap(True)
        row.addWidget(place_hint, 1)
        box.addLayout(row)

        row = QHBoxLayout()
        # self.color_btn = self.button(tr("edit_meme_color"), self.pick_color)
        # row.addWidget(self.color_btn)
        # self.outline_check = QCheckBox(tr("edit_meme_outline"))
        # self.outline_check.toggled.connect(self.outline_changed)
        # row.addWidget(self.outline_check)
        self.style_popup = StylePopup(self.card, self.style_changed, self.style_remove)
        self.remove_btn = self.button("🗑  " + tr("edit_remove"), self.remove_selected)
        row.addWidget(self.remove_btn)
        row.addStretch()
        box.addLayout(row)

        row = QHBoxLayout()
        self.shrink = QCheckBox(tr("edit_shrink", mb=self.cfg.get("conv_target_mb", 10)))
        self.shrink.setChecked(bool(self.cfg.get("conv_shrink", True)))
        row.addWidget(self.shrink)
        row.addStretch()
        box.addLayout(row)

        row = QHBoxLayout()
        self.start_btn = QPushButton(tr("edit_meme_start"))
        self.start_btn.setObjectName("sendbtn")
        self.start_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.start_btn.setMinimumHeight(36)
        self.start_btn.clicked.connect(self.start)
        row.addWidget(self.start_btn)
        folder_btn = self.button("📁  " + tr("open_folder"), lambda: open_path(paths.convert_dir()))
        row.addWidget(folder_btn)
        self.status = QLabel()
        self.status.setWordWrap(True)
        self.status.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        row.addWidget(self.status, 1)
        box.addLayout(row)

        self.relayout()
        self.sync()

    def size_box(self, value, slot) -> QSpinBox:
        """Größen-Feld neben einem Text: % der Bildbreite (3 = klein … 40 = riesig)."""
        spin = QSpinBox()
        spin.setRange(*SIZE_RANGE)
        spin.setSuffix(" %")
        spin.setPrefix("Aa ")
        spin.setToolTip(tr("edit_meme_size_tip"))
        spin.setMinimumWidth(96)
        spin.setValue(int(value))
        spin.valueChanged.connect(slot)
        return spin

    def gear(self, target: str) -> QToolButton:
        btn = QToolButton()
        btn.setText("⚙")
        btn.setToolTip(tr("edit_meme_style_tip"))
        btn.setCursor(Qt.CursorShape.PointingHandCursor)
        btn.clicked.connect(lambda _=False: self.open_style(target))
        return btn

    @staticmethod
    def button(text: str, slot) -> QPushButton:
        btn = QPushButton(text)
        btn.setCursor(Qt.CursorShape.PointingHandCursor)
        btn.clicked.connect(slot)
        return btn

    # ------------------------------------------------------------------ Datei
    def pick_file(self):
        # file, _ = QFileDialog.getOpenFileName(self.card, tr("edit_pick"), str(paths.gif_vid_dir()),
        #                                       self.page.file_filter())
        file, _ = QFileDialog.getOpenFileName(self.card, tr("edit_meme_pick"), str(paths.gif_vid_dir()),
                                              f"{tr('edit_meme_files')} (" + " ".join("*" + e for e in editor.MEME_EXTS) + ")")
        if file:
            self.open_file(Path(file))

    def pick_from_gallery(self):
        # files = pick_media(self.card, self.cfg)
        files = pick_media(self.card, self.cfg, exts=editor.MEME_EXTS)
        if files:
            self.open_file(files[0])

    def open_file(self, path: Path):
        self.status.clear()
        if self.crop_frame is not None:  # ✂ Modus / ▶ zuerst beenden – auch wenn die neue Datei nicht geht
            self.finish_crop(False)
        self.stop_movie()
        try:
            info = editor.probe(path)
        except Exception as e:  # noqa: BLE001 – kaputte Datei / ffprobe fehlt
            self.src = None
            self.file_label.setText(tr("conv_no_ffmpeg") if str(e) == "ffmpeg" else f"{tr('edit_failed')}: {e}")
            self.sync()
            return
        # if self.crop_frame is not None:
        #     self.finish_crop(False)
        # self.stop_movie()
        old_w = self.size[0]
        self.src = path
        # self.src_size = (info["w"] or 480, info["h"] or 270)
        self.raw_size = (info["w"] or 480, info["h"] or 270)
        self.rot = 0
        self.src_size = self.raw_size
        self.length_text = "" if editor.is_still(path) else f"  ·  {info['duration']:.1f} s"
        # for key, spin in self.crop_spins.items():  # ✂ neu: nichts abgeschnitten
        #     spin.blockSignals(True)
        #     spin.setRange(0, (self.src_size[1] if key in ("top", "bottom") else self.src_size[0]) - CROP_MIN)
        #     spin.setValue(0)
        #     spin.blockSignals(False)
        self.crop_px = dict.fromkeys(self.crop_px, 0)  # ✂ neu: nichts abgeschnitten
        self.size = editor.meme_size(*self.src_size, editor.is_gif(path))
        # self.file_label.setText(f"{path.name}  ·  {info['duration']:.1f} s  ·  {self.size[0]}×{self.size[1]}")
        # length = "" if editor.is_still(path) else f"  ·  {info['duration']:.1f} s"
        # self.file_label.setText(f"{path.name}{length}  ·  {self.size[0]}×{self.size[1]}")
        self.show_name()
        factor = self.size[0] / max(old_w, 1)
        for item in self.free:  # schon gesetzte Texte/Bilder an die neue Größe anpassen
            item.setPos(item.pos() * factor)
            self.resize_item(item, factor)
        self.bg.setPixmap(QPixmap())
        self.first_frame = QPixmap()
        self.relayout()
        self.sync()
        self.ticket += 1
        ticket, src, out = self.ticket, path, self.page.tmp / f"meme_frame_{self.ticket}.png"
        if editor.is_still(path):  # Foto: direkt laden (scharf)
            self.on_frame(str(path), ticket)
            return

        def work():  # Hintergrund – KEINE Widgets anfassen!
            if editor.frame_png(src, 0.0, out):
                safe_emit(self.signals, "frame", str(out), ticket)

        threading.Thread(target=work, daemon=True).start()

    def on_frame(self, png: str, ticket: int):
        if ticket != self.ticket:
            return
        pix = QPixmap(png)
        if not pix.isNull():
            # w, h = self.size
            # self.first_frame = pix.scaled(w, h, Qt.AspectRatioMode.IgnoreAspectRatio,
            #                               Qt.TransformationMode.SmoothTransformation)
            self.first_frame = pix
            if self.movie is None:
                self.bg.setPixmap(self.cropped(self.first_frame))

    # ------------------------------------------------------------------ ✂ Ränder abschneiden
    def crop_box(self) -> tuple[int, int, int, int]:
        """(x, y, Breite, Höhe) im Original – was nach ✂ übrig bleibt."""
        sw, sh = self.src_size
        # top, bottom = self.crop_spins["top"].value(), self.crop_spins["bottom"].value()
        # left, right = self.crop_spins["left"].value(), self.crop_spins["right"].value()
        top, bottom = self.crop_px["top"], self.crop_px["bottom"]
        left, right = self.crop_px["left"], self.crop_px["right"]
        w, h = max(CROP_MIN, sw - left - right), max(CROP_MIN, sh - top - bottom)
        return min(left, sw - w), min(top, sh - h), w, h

    def is_cropped(self) -> bool:
        # return any(spin.value() for spin in self.crop_spins.values())
        return any(self.crop_px.values())

    def rotated(self, pix: QPixmap) -> QPixmap:
        """⟳ Vorschau-Bild so drehen wie später ffmpeg."""
        if pix.isNull() or not self.rot:
            return pix
        return pix.transformed(QTransform().rotate(self.rot), Qt.TransformationMode.SmoothTransformation)

    def rotate(self, step: int):
        """⟲ / ⟳ 90°: Bild drehen – ✂ Zuschnitt fängt neu an, Texte/Bilder bleiben an derselben Stelle (relativ)."""
        if self.src is None or self.crop_frame is not None:
            return
        self.stop_movie()
        old_w, old_h = self.size
        self.rot = (self.rot + step) % 360
        w, h = self.raw_size
        self.src_size = (h, w) if self.rot in (90, 270) else (w, h)
        self.crop_px = dict.fromkeys(self.crop_px, 0)
        self.size = editor.meme_size(*self.src_size, editor.is_gif(self.src))
        self.move_items(old_w, old_h)
        self.bg.setPixmap(self.cropped(self.first_frame))
        self.show_name()
        self.relayout()
        self.sync()

    def move_items(self, old_w: int, old_h: int):
        """Neue Bildgröße: Mitte jedes Textes/Bildes bleibt an derselben Stelle (relativ), Größe wie die Breite."""
        fx, fy = self.size[0] / max(old_w, 1), self.size[1] / max(old_h, 1)
        if abs(fx - 1) < 1e-6 and abs(fy - 1) < 1e-6:
            return
        for item in self.free:
            c = item.sceneBoundingRect().center()
            self.resize_item(item, fx)
            now = item.sceneBoundingRect().center()
            item.moveBy(c.x() * fx - now.x(), self.top_h + (c.y() - self.top_h) * fy - now.y())

    def cropped(self, pix: QPixmap) -> QPixmap:
        """Vorschau-Bild (beliebige Größe) drehen und zuschneiden wie das Original, auf Ausgabegröße bringen."""
        if pix.isNull():
            return pix
        pix = self.rotated(pix)
        sw, sh = self.src_size
        x, y, w, h = self.crop_box()
        fx, fy = pix.width() / sw, pix.height() / sh
        part = pix.copy(QRect(round(x * fx), round(y * fy), max(1, round(w * fx)), max(1, round(h * fy))))
        return part.scaled(*self.size, Qt.AspectRatioMode.IgnoreAspectRatio, Qt.TransformationMode.SmoothTransformation)

    def apply_crop(self):
        """✂ geändert: Ausgabegröße neu, Texte/Bilder wandern mit, Vorschau zeigt gleich den Rest."""
        if self.src is None:
            return
        old_w, old_h = self.size
        self.size = editor.meme_size(*self.crop_box()[2:], editor.is_gif(self.src))
        self.move_items(old_w, old_h)  # Mitte bleibt an derselben Stelle im Bild (relativ), Größe wie die Breite
        if self.movie is None:
            self.bg.setPixmap(self.cropped(self.first_frame))
        self.show_name()
        self.relayout()

    def reset_crop(self):
        """↺ Zurücksetzen: im ✂ Modus Rahmen wieder aufs ganze Bild – sonst gleich nichts mehr abgeschnitten."""
        # for spin in self.crop_spins.values():
        #     spin.blockSignals(True)
        #     spin.setValue(0)
        #     spin.blockSignals(False)
        if self.crop_frame is not None:
            self.crop_frame.rect = QRectF(0, 0, self.crop_frame.w, self.crop_frame.h)
            self.crop_frame.update()
            self.crop_moved()
            return
        self.crop_px = dict.fromkeys(self.crop_px, 0)
        self.apply_crop()
        self.sync()

    def full_size(self) -> tuple[int, int]:
        """Ganzes Original in Ausgabe-Pixeln (Szene im ✂ Modus)."""
        return editor.meme_size(*self.src_size, editor.is_gif(self.src)) if self.src else self.size

    def enter_crop(self):
        """✂ Modus: ganzes Original zeigen, Text/Bilder/Rand ausblenden, Rahmen mit Pins drüber."""
        if self.src is None or self.crop_frame is not None:
            return
        self.stop_movie()
        self.scene.clearSelection()
        self.crop_before = dict(self.crop_px)
        fw, fh = self.full_size()
        sw, sh = self.src_size
        fx, fy = fw / sw, fh / sh
        x, y, w, h = self.crop_box()
        for item in [*self.free, *self.bars.values(), *self.bar_texts.values()]:
            item.setVisible(False)
        if not self.first_frame.isNull():
            self.bg.setPixmap(self.rotated(self.first_frame).scaled(fw, fh, Qt.AspectRatioMode.IgnoreAspectRatio,
                                                      Qt.TransformationMode.SmoothTransformation))
        self.bg.setPos(0, 0)
        self.crop_frame = CropFrame(fw, fh, QRectF(x * fx, y * fy, w * fx, h * fy), CROP_MIN * fx, self.crop_moved)
        self.scene.addItem(self.crop_frame)
        m = self.crop_frame.pin_size()
        self.scene.setSceneRect(QRectF(-m, -m, fw + 2 * m, fh + 2 * m))  # Luft, damit die Pins ganz zu sehen sind
        self.view.fit()
        self.crop_moved()
        self.sync()

    def frame_to_px(self) -> dict:
        """Rahmen (Szenen-Pixel) → wie viel an jeder Seite weg (Pixel im Original)."""
        fw, fh = self.full_size()
        sw, sh = self.src_size
        r = self.crop_frame.rect
        left, top = round(r.left() * sw / fw), round(r.top() * sh / fh)
        right, bottom = round((fw - r.right()) * sw / fw), round((fh - r.bottom()) * sh / fh)
        return {"top": max(0, top), "bottom": max(0, bottom), "left": max(0, left), "right": max(0, right)}

    def crop_moved(self):
        """Pin gezogen: neben dem Dateinamen gleich die neue Größe zeigen."""
        if self.crop_frame is None or self.src is None:
            return
        px = self.frame_to_px()
        sw, sh = self.src_size
        w, h = editor.meme_size(max(CROP_MIN, sw - px["left"] - px["right"]),
                                max(CROP_MIN, sh - px["top"] - px["bottom"]), editor.is_gif(self.src))
        self.file_label.setText(f"{self.src.name}{self.length_text}  ·  ✂ {w}×{h}")

    def finish_crop(self, apply: bool):
        """✔ Zuschneiden (apply) oder ✕ Abbrechen – Modus zu, Text/Bilder/Rand wieder da."""
        if self.crop_frame is None:
            return
        self.crop_px = self.frame_to_px() if apply else dict(self.crop_before)
        self.scene.removeItem(self.crop_frame)
        self.crop_frame = None
        for item in self.free:
            item.setVisible(True)
        self.apply_crop()  # Größe, Vorschau, Rand + Texte/Bilder an die neue Größe
        if self.movie is None:
            self.bg.setPixmap(self.cropped(self.first_frame))
        self.relayout()
        self.sync()

    def show_name(self):
        if self.src is not None:
            self.file_label.setText(f"{self.src.name}{self.length_text}  ·  {self.size[0]}×{self.size[1]}")

    # ------------------------------------------------------------------ ▶ Abspielen
    def toggle_play(self):
        """▶ GIF/Video in der Vorschau abspielen – ⏸ zurück zum ersten Bild. Videos werden dafür kurz zum GIF."""
        if self.movie is not None:
            self.stop_movie()
            return
        if self.src is None or editor.is_still(self.src) or self.crop_frame is not None:
            return
        if editor.is_gif(self.src):
            self.start_movie(str(self.src))
            return
        self.play_btn.setEnabled(False)
        self.play_btn.setText(tr("edit_busy"))
        # ticket, src, size = self.ticket, self.src, self.size
        ticket, src = self.ticket, self.src
        # size = editor.fit(*self.src_size, editor.MEME_GIF_SIDE)  # ungeschnitten – ✂ macht cropped() je Bild
        size = editor.fit(*self.raw_size, editor.MEME_GIF_SIDE)  # ungedreht + ungeschnitten – cropped() je Bild
        out = self.page.tmp / f"meme_play_{ticket}.gif"

        def work():  # Hintergrund – KEINE Widgets anfassen!
            safe_emit(self.signals, "movie", str(out) if editor.preview_gif(src, out, size) else "", ticket)

        threading.Thread(target=work, daemon=True).start()

    def on_movie(self, gif: str, ticket: int):
        self.play_btn.setEnabled(True)
        self.play_btn.setText(tr("edit_meme_play"))
        if gif and ticket == self.ticket:
            self.start_movie(gif)

    def start_movie(self, gif: str):
        self.movie = QMovie(gif)
        self.movie.frameChanged.connect(self.movie_frame)
        self.movie.start()
        self.play_btn.setText(tr("edit_meme_stop"))

    def movie_frame(self, _n: int):
        if self.movie is None:
            return
        # w, h = self.size
        # self.bg.setPixmap(self.movie.currentPixmap().scaled(w, h, Qt.AspectRatioMode.IgnoreAspectRatio,
        #                                                     Qt.TransformationMode.SmoothTransformation))
        self.bg.setPixmap(self.cropped(self.movie.currentPixmap()))

    def stop_movie(self):
        if self.movie is not None:
            self.movie.stop()
            self.movie.frameChanged.disconnect(self.movie_frame)
            self.movie = None
        self.play_btn.setText(tr("edit_meme_play"))
        if not self.first_frame.isNull():
            # self.bg.setPixmap(self.first_frame)
            self.bg.setPixmap(self.cropped(self.first_frame))

    # ------------------------------------------------------------------ Szene
    def base_font(self, px: int) -> QFont:
        family = self.font_combo.currentFont().family()
        style = self.style_combo.currentData() if hasattr(self, "style_combo") else ""
        # font = QFont(family)
        # font.setBold("impact" not in font.family().lower())
        font = QFontDatabase.font(family, style, 12) if style else QFont(family)
        font.setPixelSize(max(4, int(px)))
        return font

    def font_changed(self, font: QFont):
        self.page.save("meme_font", font.family())
        self.fill_styles()

    def fill_styles(self):
        """Stile der gewählten Schrift (Regular, Bold, Italic, …) – gemerkter Stil, sonst Bold."""
        family = self.font_combo.currentFont().family()
        styles = QFontDatabase.styles(family)
        want = self.cfg.get("meme_font_style") or ""
        if want not in styles:
            want = default_style(family)
        self.style_combo.blockSignals(True)
        self.style_combo.clear()
        for style in styles:
            self.style_combo.addItem(style, style)
        self.style_combo.setCurrentIndex(max(0, self.style_combo.findData(want)))
        self.style_combo.blockSignals(False)
        self.style_combo.setEnabled(bool(styles))
        if (self.style_combo.currentData() or "") != (self.cfg.get("meme_font_style") or ""):
            self.setting_changed("meme_font_style", self.style_combo.currentData() or "")
        else:
            self.relayout()

    def install_fonts(self):
        """⬇ Freie Meme-Schriften laden (Hintergrund) – danach gleich in der Liste."""
        self.fonts_btn.setEnabled(False)
        self.font_note.setVisible(True)
        self.font_note.setText(tr("edit_meme_fonts_busy"))

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                safe_emit(self.signals, "fonts", [str(p) for p in fonts.install()], "")
            except Exception as e:  # noqa: BLE001 – kein Netz
                safe_emit(self.signals, "fonts", [], str(e))

        threading.Thread(target=work, daemon=True).start()

    def on_fonts(self, files: list, error: str):
        self.fonts_btn.setEnabled(True)
        if error:
            self.font_note.setText(f"{tr('edit_failed')}: {error}")
            return
        for file in files:
            QFontDatabase.addApplicationFont(file)
        self.font_note.setText(tr("edit_meme_fonts_done", names=", ".join(f[0] for f in fonts.FONTS)))
        if "Impact" not in QFontDatabase.families() and "Anton" in QFontDatabase.families():
            self.font_combo.setCurrentFont(QFont("Anton"))

    def bar_mode(self) -> str:
        return self.bar_combo.currentData() or "none"

    def setting_changed(self, key: str, value):
        self.page.save(key, value)
        if key in ("meme_font", "meme_font_style"):
            for item in self.free:
                if isinstance(item, MemeText):
                    item.set(font=self.base_font(item.font.pixelSize()))
        self.relayout()

    def relayout(self):
        """Rand, Rand-Text und Vorschaubild neu anordnen (Szene in Ausgabe-Pixeln)."""
        if self.crop_frame is not None:
            return  # ✂ Modus: Szene = ganzes Original, Rand kommt danach
        w, h = self.size
        mode = self.bar_mode()
        # px = round(w * self.size_spin.value() / 100)
        # pad = round(px * BAR_PAD)
        black = self.color_combo.currentData() == "black"
        heights = {}
        pads = {}
        for where, edit, size in (("top", self.top_edit, self.top_size), ("bottom", self.bottom_edit, self.bottom_size)):
            px = round(w * size.value() / 100)
            # pad = pads[where] = round(px * BAR_PAD)
            style = self.bar_style[where]
            edge = px * (int(style["width"]) + int(style["soft"])) / 100 if style["outline"] else 0
            pad = pads[where] = round(px * BAR_PAD + edge)
            on = mode in (where, "both")
            text = self.bar_texts[where]
            # text.set(text=edit.text(), font=self.base_font(px), fill=QColor("white" if black else "black"),
            #          outline=False, wrap=float(max(10, w - 2 * pad)))
            text.set(text=edit.text(), font=self.base_font(px), wrap=float(max(10, w - 2 * pad)),
                     **text.style_kw(style, QColor("white" if black else "black")))
            bar_h = 0
            if on:
                bar_h = max(round(text.box.height()) + 2 * pad, round(h * BAR_MIN))
                bar_h += bar_h % 2  # gerade Höhe (Video / H.264)
            heights[where] = bar_h
        delta = heights["top"] - self.top_h
        if delta:
            for item in self.free:  # Texte/Bilder bleiben an ihrer Stelle im Bild
                item.moveBy(0, delta)
        self.top_h, self.bottom_h = heights["top"], heights["bottom"]
        total = self.top_h + h + self.bottom_h
        self.bg.setPos(0, self.top_h)
        if not self.bg.pixmap().isNull() and (self.bg.pixmap().width(), self.bg.pixmap().height()) != (w, h):
            self.bg.setPixmap(self.bg.pixmap().scaled(w, h, Qt.AspectRatioMode.IgnoreAspectRatio,
                                                      Qt.TransformationMode.SmoothTransformation))
        fill = QColor("black" if black else "white")
        for where, y in (("top", 0), ("bottom", self.top_h + h)):
            rect, text = self.bars[where], self.bar_texts[where]
            rect.setRect(0, y, w, heights[where])
            rect.setBrush(QBrush(fill))
            rect.setVisible(heights[where] > 0)
            text.setVisible(heights[where] > 0)
            # text.setPos(pad, y + (heights[where] - text.box.height()) / 2)
            text.setPos(pads[where], y + (heights[where] - text.box.height()) / 2)
        self.scene.setSceneRect(QRectF(0, 0, w, total))
        self.view.fit()
        self.top_label.setVisible(mode in ("top", "both"))
        self.top_edit.setVisible(mode in ("top", "both"))
        self.top_size.setVisible(mode in ("top", "both"))
        self.top_gear.setVisible(mode in ("top", "both"))
        self.bottom_label.setVisible(mode in ("bottom", "both"))
        self.bottom_edit.setVisible(mode in ("bottom", "both"))
        self.bottom_size.setVisible(mode in ("bottom", "both"))
        self.bottom_gear.setVisible(mode in ("bottom", "both"))

    def add_text(self):
        text = self.text_edit.text().strip()
        if not text:
            self.text_edit.setFocus()
            return
        w, h = self.size
        item = movable(MemeText(text, self.base_font(round(w * TEXT_SIZE)), QColor("white"), True))
        item.apply_style(self.text_style, QColor("white"))
        item.setPos((w - item.box.width()) / 2, self.top_h + h * 0.75 - item.box.height() / 2)
        self.add_item(item)
        self.text_edit.clear()

    def new_text(self):
        """➕ Neuer Text: das Feld leeren – was du jetzt tippst, wird ein weiterer Text."""
        self.current = None
        self.scene.clearSelection()
        self.text_edit.blockSignals(True)
        self.text_edit.clear()
        self.text_edit.blockSignals(False)
        self.text_edit.setFocus()

    def text_typed(self, text: str):
        """Tippen zeigt den Text sofort im Bild – beim ersten Zeichen kommt er unten in die Mitte."""
        if self.current is not None and self.current in self.free:
            center = self.current.sceneBoundingRect().center()
            self.current.set(text=text)
            shift = center - self.current.sceneBoundingRect().center()
            self.current.moveBy(shift.x(), shift.y())
            return
        if not text.strip():
            return
        w, h = self.size
        # item = movable(MemeText(text, self.base_font(round(w * TEXT_SIZE)), QColor("white"), True))
        item = movable(MemeText(text, self.base_font(round(w * self.text_size.value() / 100)), QColor("white"), True))
        item.apply_style(self.text_style, QColor("white"))
        self.current = item
        self.add_item(item)
        self.place(2, 1, [item])
        self.text_edit.setFocus()

    def text_size_changed(self, pct: int):
        """Größen-Feld neben „Text fürs Bild“: gewählte Texte (sonst der aktuelle) so groß – Mitte bleibt."""
        self.page.save("meme_text_size", pct)
        texts = [i for i in self.selected() if isinstance(i, MemeText)]
        if not texts and self.current in self.free:
            texts = [self.current]
        px = max(4, round(self.size[0] * pct / 100))
        for item in texts:
            if item.font.pixelSize() != px:
                self.resize_item(item, px / max(item.font.pixelSize(), 1))

    def place(self, row: int, col: int, items: list[QGraphicsItem] | None = None):
        """Gewählte Texte/Bilder an eine Stelle im Bild (nicht in den Rand): Zeile oben/mitte/unten, Spalte links/mitte/rechts."""
        if items is None:
            items = self.selected() or ([self.current] if self.current in self.free else [])
        w, h = self.size
        margin = w * PLACE_MARGIN
        for item in items:
            box = item.sceneBoundingRect()
            x = (margin, (w - box.width()) / 2, w - margin - box.width())[col]
            y = self.top_h + (margin, (h - box.height()) / 2, h - margin - box.height())[row]
            item.moveBy(x - box.x(), y - box.y())

    def add_image(self):
        file, _ = QFileDialog.getOpenFileName(self.card, tr("edit_meme_add_image"), str(paths.gif_vid_dir()),
                                              f"{tr('edit_meme_images')} ({IMAGE_EXTS})")
        if file:
            self.add_image_file(Path(file))

    def add_image_file(self, path: Path) -> bool:
        pix = QPixmap(str(path))
        if pix.isNull():
            self.status.setText(f"{tr('edit_meme_bad_image')}: {path.name}")
            return False
        w, h = self.size
        item = movable(QGraphicsPixmapItem(pix))
        item.setTransformationMode(Qt.TransformationMode.SmoothTransformation)
        item.setShapeMode(QGraphicsPixmapItem.ShapeMode.BoundingRectShape)
        item.setScale(w * IMAGE_SIZE / max(pix.width(), 1))
        size = item.sceneBoundingRect()
        item.setPos((w - size.width()) / 2, self.top_h + (h - size.height()) / 2)
        self.add_item(item)
        return True

    def add_item(self, item: QGraphicsItem):
        item.setZValue(len(self.free) + 1)
        self.scene.addItem(item)
        self.free.append(item)
        self.scene.clearSelection()
        item.setSelected(True)
        self.view.setFocus()
        self.sync()

    def resize_item(self, item: QGraphicsItem, factor: float):
        """Größer/kleiner um die Mitte des Elements."""
        before = item.sceneBoundingRect().center()
        if isinstance(item, MemeText):
            item.set(font=self.base_font(round(item.font.pixelSize() * factor)))
            if item is self.current:  # Mausrad → Größen-Feld zeigt die neue Größe
                self.text_size.blockSignals(True)
                self.text_size.setValue(round(item.font.pixelSize() * 100 / max(self.size[0], 1)))
                self.text_size.blockSignals(False)
        else:
            item.setScale(max(0.01, item.scale() * factor))
        shift = before - item.sceneBoundingRect().center()
        item.moveBy(shift.x(), shift.y())

    def edit_text(self, item: MemeText):
        text, ok = QInputDialog.getMultiLineText(self.card, tr("edit_meme_edit_text"), tr("edit_meme_edit_text"),
                                                 item.text)
        if ok and text.strip():
            center = item.sceneBoundingRect().center()
            item.set(text=text.strip())
            if item is self.current:
                self.text_edit.blockSignals(True)
                self.text_edit.setText(item.text)
                self.text_edit.blockSignals(False)
            shift = center - item.sceneBoundingRect().center()
            item.moveBy(shift.x(), shift.y())

    def selected(self) -> list[QGraphicsItem]:
        try:
            return [i for i in self.scene.selectedItems() if i in self.free]
        except RuntimeError:
            return []  # Szene wird gerade gelöscht (App beendet)

    def remove_selected(self):
        for item in self.selected():
            self.free.remove(item)
            self.scene.removeItem(item)
            if item is self.current:
                self.new_text()
        self.sync()

    def pick_color(self):
        texts = [i for i in self.selected() if isinstance(i, MemeText)]
        if not texts:
            return
        color = QColorDialog.getColor(texts[0].fill, self.card, tr("edit_meme_color"))
        if color.isValid():
            for item in texts:
                item.set(fill=color)

    def outline_changed(self, on: bool):
        for item in self.selected():
            if isinstance(item, MemeText):
                item.set(outline=on)

    def target_texts(self) -> list[MemeText]:
        texts = [i for i in self.selected() if isinstance(i, MemeText)]
        if not texts and self.current in self.free:
            texts = [self.current]
        return texts

    def bar_fill(self) -> QColor:
        return QColor("white" if self.color_combo.currentData() == "black" else "black")

    def open_style(self, target: str):
        self.style_target = target
        if target == "text":
            texts = self.target_texts()
            style = texts[0].style(QColor("white")) if texts else self.text_style
            self.style_popup.open_for(self.text_gear, style, QColor("white"), bool(texts))
            return
        edit = self.top_edit if target == "top" else self.bottom_edit
        gear = self.top_gear if target == "top" else self.bottom_gear
        self.style_popup.open_for(gear, self.bar_style[target], self.bar_fill(), bool(edit.text()))

    def style_changed(self, style: dict):
        target = self.style_target
        if target == "text":
            self.text_style = style
            self.page.save("meme_text_style", style)
            for item in self.target_texts():
                item.apply_style(style, QColor("white"))
            return
        self.bar_style[target] = style
        self.page.save(f"meme_{target}_style", style)
        self.relayout()

    def style_remove(self):
        target = self.style_target
        if target == "text":
            for item in self.target_texts():
                self.free.remove(item)
                self.scene.removeItem(item)
            self.new_text()
            self.sync()
            return
        (self.top_edit if target == "top" else self.bottom_edit).clear()

    def sync_selection(self):
        try:
            self.remove_btn.isEnabled()
        except RuntimeError:
            return  # Knöpfe schon gelöscht (App beendet)
        texts = [i for i in self.selected() if isinstance(i, MemeText)]
        if texts and texts[0] is not self.current:  # angeklickter Text → Feld ändert ab jetzt ihn
            self.current = texts[0]
            self.text_edit.blockSignals(True)
            self.text_edit.setText(texts[0].text)
            self.text_edit.blockSignals(False)
            self.text_size.blockSignals(True)
            self.text_size.setValue(round(texts[0].font.pixelSize() * 100 / max(self.size[0], 1)))
            self.text_size.blockSignals(False)
        for btn in self.place_btns:
            btn.setEnabled(bool(self.selected()) or self.current in self.free)
        # self.color_btn.setEnabled(bool(texts))
        # self.outline_check.setEnabled(bool(texts))
        # if texts:
        #     self.outline_check.blockSignals(True)
        #     self.outline_check.setChecked(texts[0].outline)
        #     self.outline_check.blockSignals(False)
        self.remove_btn.setEnabled(bool(self.selected()))

    def sync(self):
        ready = self.src is not None and convert.ffmpeg() is not None
        self.start_btn.setEnabled(ready)
        # for spin in self.crop_spins.values():
        #     spin.setEnabled(self.src is not None)
        # self.crop_reset.setEnabled(self.src is not None)
        # self.play_btn.setEnabled(self.src is not None and not editor.is_still(self.src))
        cropping = self.crop_frame is not None
        for btn in (self.rot_left, self.rot_right):
            btn.setVisible(not cropping)
            btn.setEnabled(self.src is not None)
        self.crop_btn.setVisible(not cropping)
        self.crop_btn.setEnabled(self.src is not None)
        self.crop_ok.setVisible(cropping)
        self.crop_cancel.setVisible(cropping)
        self.crop_hint.setVisible(cropping)
        self.crop_reset.setVisible(cropping or self.is_cropped())
        self.start_btn.setEnabled(ready and not cropping)
        self.play_btn.setEnabled(self.src is not None and not editor.is_still(self.src) and not cropping)
        self.shrink.setVisible(self.src is not None and editor.is_gif(self.src))
        if convert.ffmpeg() is None:
            self.status.setText(tr("conv_no_ffmpeg"))
        self.sync_selection()

    # ------------------------------------------------------------------ Speichern
    def render_overlay(self) -> Path:
        """Rand, Text und Bilder (ohne Vorschaubild) als durchsichtiges PNG in Ausgabegröße."""
        w, h = self.size
        total = self.top_h + h + self.bottom_h
        chosen = self.scene.selectedItems()
        self.scene.clearSelection()
        self.bg.setVisible(False)
        img = QImage(w, total, QImage.Format.Format_ARGB32_Premultiplied)
        img.fill(Qt.GlobalColor.transparent)
        painter = QPainter(img)
        painter.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.TextAntialiasing
                               | QPainter.RenderHint.SmoothPixmapTransform)
        area = QRectF(0, 0, w, total)
        self.scene.render(painter, area, area)
        painter.end()
        self.bg.setVisible(True)
        for item in chosen:
            item.setSelected(True)
        out = self.page.tmp / f"meme_overlay_{next(self.counter)}.png"
        img.save(str(out))
        return out

    def start(self):
        if self.src is None or not self.src.is_file():
            return
        overlay = self.render_overlay()
        src, size, top = self.src, self.size, self.top_h
        total = self.top_h + size[1] + self.bottom_h
        shrink = self.page.shrink_mb() if self.shrink.isChecked() and editor.is_gif(src) else None
        crop = self.crop_box() if self.is_cropped() else None
        # only_crop = crop is not None and not self.free and self.top_h == 0 and self.bottom_h == 0
        # suffix = "_crop" if only_crop else "_meme"
        plain = not self.free and self.top_h == 0 and self.bottom_h == 0  # kein Text, kein Rand
        if not plain or (crop is None and not self.rot):
            suffix = "_meme"
        else:
            suffix = "_crop" if not self.rot else "_rot" if crop is None else "_edit"
        rot = self.rot
        self.start_btn.setEnabled(False)
        self.status.setText(tr("edit_busy"))

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                # safe_emit(self.signals, "done", editor.meme(src, overlay, size, top, total, shrink))
                # safe_emit(self.signals, "done", editor.meme(src, overlay, size, top, total, shrink, crop, suffix))
                safe_emit(self.signals, "done", editor.meme(src, overlay, size, top, total, shrink, crop, suffix, rot))
            except Exception as e:  # noqa: BLE001
                safe_emit(self.signals, "failed", str(e))

        threading.Thread(target=work, daemon=True).start()

    def on_done(self, res: dict):
        self.status.setText(tr("conv_done", name=Path(res["path"]).name, mb=f"{res['size'] / 1e6:.1f}"))
        self.sync()
        self.page.edited.emit(res["path"])

    def on_failed(self, error: str):
        self.status.setText(tr("conv_no_ffmpeg") if error == "ffmpeg" else f"{tr('edit_failed')}: {error}")
        self.sync()
