"""
ui/pages/editor_timeline.py – 🎞 Timeline fürs ✂ Kürzen im Editor.

Timeline: Filmstreifen (kleine Bilder über die ganze Länge) mit zwei Griffen für Anfang und Ende –
    was wegfällt, ist abgedunkelt. Woanders hinklicken = Bild an dieser Stelle zeigen. Ein Strich zeigt beim
    ▶ Abspielen, wo man gerade ist.
load_frames(): GIF lesen (für ▶) – im Hintergrund-Thread aufrufen (QImage ist thread-sicher, QPixmap nicht).
safe_emit(): Signal aus dem Hintergrund senden, ohne Fehler, wenn die Seite schon geschlossen ist.
"""

from PyQt6.QtCore import QRectF, Qt, pyqtSignal
from PyQt6.QtGui import QColor, QImage, QImageReader, QPainter, QPainterPath, QPen, QPixmap
from PyQt6.QtWidgets import QWidget

HANDLE_W = 14           # Breite eines Griffs (Pixel)
GRAB = 10               # so nah muss man an einen Griff klicken
MIN_DELAY_MS = 20       # GIFs mit 0 / sehr kurzer Pause: wie im Browser 100 ms
PLAY_MAX_W = 360        # ▶ Bilder höchstens so breit (Speicher)
PLAY_MAX_FRAMES = 300   # ▶ höchstens so viele Bilder (sonst jedes n-te)


def safe_emit(signals, name: str, *args) -> None:
    """Aus dem Hintergrund-Thread melden – ist die Seite schon weg (App beendet), einfach nichts tun."""
    try:
        getattr(signals, name).emit(*args)
    except RuntimeError:
        pass


def load_frames(path: str, max_w: int = PLAY_MAX_W, max_frames: int = PLAY_MAX_FRAMES) -> list[tuple[QImage, float]]:
    """Alle Bilder eines GIFs als (QImage, Startzeit in s). Zu viele → jedes n-te (Zeiten stimmen weiter)."""
    reader = QImageReader(path)
    count = reader.imageCount()
    step = max(1, -(-count // max_frames)) if count > 0 else 1
    frames, t, i = [], 0.0, 0
    while reader.canRead():
        img = reader.read()
        if img.isNull():
            break
        delay = reader.nextImageDelay()
        if delay < MIN_DELAY_MS:
            delay = 100
        if i % step == 0:
            if img.width() > max_w:
                img = img.scaledToWidth(max_w, Qt.TransformationMode.SmoothTransformation)
            frames.append((img, t))
        t += delay / 1000
        i += 1
    return frames


class Timeline(QWidget):
    """Filmstreifen + Griffe Anfang/Ende. changed("start"/"end", Sekunden) beim Ziehen, scrubbed(Sekunden) beim
    Klicken daneben. Die Seite prüft die Werte und ruft set_range() zurück."""

    changed = pyqtSignal(str, float)
    scrubbed = pyqtSignal(float)

    def __init__(self):
        super().__init__()
        self.setMinimumHeight(74)
        self.setMouseTracking(True)
        self.length = 0.0
        self.start = 0.0
        self.end = 0.0
        self.playhead: float | None = None
        self.strip = QPixmap()
        self.strip_count = 1    # so viele Bildchen liegen im Filmstreifen nebeneinander
        self.drag: str | None = None
        self.grab_offset = 0.0  # Griff nicht springen lassen: Abstand Maus ↔ Strich beim Anfassen

    # ------------------------------------------------------------------ Werte
    def set_length(self, length: float):
        self.length = max(0.0, length)
        self.start, self.end, self.playhead = 0.0, self.length, None
        self.strip = QPixmap()
        self.update()

    def set_range(self, start: float, end: float):
        self.start, self.end = start, end
        self.update()

    def set_playhead(self, t: float | None):
        self.playhead = t
        self.update()

    def set_strip(self, pix: QPixmap, count: int = 1):
        self.strip = pix
        self.strip_count = max(1, count)
        self.update()

    # ------------------------------------------------------------------ Umrechnen
    def area(self) -> QRectF:
        """Platz des Filmstreifens (links/rechts Luft für die Griffe)."""
        return QRectF(HANDLE_W, 6, max(1, self.width() - 2 * HANDLE_W), max(1, self.height() - 12))

    def x_of(self, t: float) -> float:
        a = self.area()
        return a.left() + a.width() * (t / self.length if self.length else 0)

    def t_of(self, x: float) -> float:
        a = self.area()
        return max(0.0, min(self.length, (x - a.left()) / a.width() * self.length)) if self.length else 0.0

    def handle_at(self, x: float) -> str | None:
        """Welcher Griff liegt unter x? (Anfang sitzt links vom Strich, Ende rechts davon)"""
        if self.length <= 0:
            return None
        xs, xe = self.x_of(self.start), self.x_of(self.end)
        near_s = xs - HANDLE_W - GRAB <= x <= xs + GRAB
        near_e = xe - GRAB <= x <= xe + HANDLE_W + GRAB
        if near_s and near_e:
            return "start" if abs(x - (xs - HANDLE_W / 2)) < abs(x - (xe + HANDLE_W / 2)) else "end"
        return "start" if near_s else "end" if near_e else None

    # ------------------------------------------------------------------ Malen
    def paintEvent(self, _event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        a = self.area()
        bg = QPainterPath()
        bg.addRoundedRect(QRectF(self.rect()).adjusted(0.5, 0.5, -0.5, -0.5), 8, 8)
        p.fillPath(bg, QColor("#0f141d"))
        if not self.strip.isNull():
            # p.drawPixmap(a.toRect(), self.strip)
            n = self.strip_count
            tile_w, slot_w = self.strip.width() / n, a.width() / n
            want = slot_w / a.height() * self.strip.height()  # so breit muss der Ausschnitt sein (nicht quetschen)
            for i in range(n):
                cut = min(tile_w, want)
                source = QRectF(i * tile_w + (tile_w - cut) / 2, 0, cut, self.strip.height())
                p.drawPixmap(QRectF(a.left() + i * slot_w, a.top(), slot_w, a.height()), self.strip, source)
        else:
            p.fillRect(a, QColor("#1a2333"))
        if self.length <= 0:
            p.end()
            return
        xs, xe = self.x_of(self.start), self.x_of(self.end)
        dim = QColor(0, 0, 0, 170)
        p.fillRect(QRectF(a.left(), a.top(), xs - a.left(), a.height()), dim)
        p.fillRect(QRectF(xe, a.top(), a.right() - xe, a.height()), dim)
        blue = QColor("#3d7fd9")
        p.setPen(QPen(blue, 3))
        p.drawLine(int(xs), int(a.top()), int(xe), int(a.top()))
        p.drawLine(int(xs), int(a.bottom()), int(xe), int(a.bottom()))
        for x0 in (xs - HANDLE_W, xe):  # Griffe: blau mit zwei hellen Strichen
            box = QRectF(x0, a.top() - 3, HANDLE_W, a.height() + 6)
            path = QPainterPath()
            path.addRoundedRect(box, 4, 4)
            p.fillPath(path, blue)
            p.setPen(QPen(QColor("white"), 1.5))
            cx, cy = box.center().x(), box.center().y()
            for dx in (-2.5, 2.5):
                p.drawLine(int(cx + dx), int(cy - 8), int(cx + dx), int(cy + 8))
        if self.playhead is not None:
            x = self.x_of(self.playhead)
            p.setPen(QPen(QColor("white"), 2))
            p.drawLine(int(x), int(a.top() - 4), int(x), int(a.bottom() + 4))
        p.end()

    # ------------------------------------------------------------------ Maus
    def mousePressEvent(self, event):
        if event.button() != Qt.MouseButton.LeftButton or self.length <= 0:
            return
        x = event.position().x()
        self.drag = self.handle_at(x) or "scrub"
        if self.drag == "scrub":
            self.scrubbed.emit(self.t_of(x))
        else:
            self.grab_offset = self.x_of(self.start if self.drag == "start" else self.end) - x

    def mouseMoveEvent(self, event):
        x = event.position().x()
        if self.drag in ("start", "end"):
            self.changed.emit(self.drag, self.t_of(x + self.grab_offset))
        elif self.drag == "scrub":
            self.scrubbed.emit(self.t_of(x))
        else:
            near = self.handle_at(x)
            self.setCursor(Qt.CursorShape.SizeHorCursor if near else Qt.CursorShape.PointingHandCursor)

    def mouseReleaseEvent(self, _event):
        self.drag = None
