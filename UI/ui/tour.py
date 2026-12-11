"""
ui/tour.py – 🧭 Geführte Tour durch die App (übernommen von yakuda-connect).

Zeigt Schritt für Schritt, was wo ist: wechselt Seite/Tab, scrollt den Bereich ins Bild, rahmt ihn golden
ein und setzt ein goldenes, pulsierendes ⓘ daneben. Eine Karte erklärt den Bereich (Zurück / Weiter / Beenden).
Alles liegt IM Hauptfenster (keine eigenen Fenster) – so klappt es auch in WayVR. Esc beendet die Tour.

Die Schritte stehen in core/tour_steps.py.
start(window)       Tour starten (Optionen → General → 🧭 Tour starten)
maybe_offer(window) einmal fragen, ob die Tour kommen soll (ui.json "tour_asked")
"""

import math
import os

from PyQt6.QtCore import QEvent, QObject, QPoint, QRect, QSize, Qt, QTimer, QVariantAnimation, pyqtSignal
from PyQt6.QtGui import QColor, QFont, QKeySequence, QPainter, QPen, QPixmap, QShortcut
from PyQt6.QtWidgets import (QAbstractScrollArea, QDialog, QFrame, QHBoxLayout, QLabel, QMessageBox, QPushButton,
                             QScrollArea, QVBoxLayout, QWidget)

from core import config, paths
from core.i18n import tr
from ui.widgets import LANGUAGES, flag_icon

GOLD = QColor("#ebcb8b")
ASSETS = paths.APP_ICON.parent


def step_image(step: dict) -> str:
    for ext in ("png", "jpg", "jpeg"):
        p = ASSETS / "tour" / f"{step['id']}.{ext}"
        if p.is_file():
            return str(p)
    img = step.get("image")
    if img == "app_icon":
        return str(paths.APP_ICON) if paths.APP_ICON.is_file() else ""
    if img and (ASSETS / img).is_file():
        return str(ASSETS / img)
    return ""


class PulseMarker(QWidget):
    SIZE = 56

    def __init__(self, parent):
        super().__init__(parent)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.setFixedSize(self.SIZE, self.SIZE)
        self.phase = 0.0
        self.anim = QVariantAnimation(self, startValue=0.0, endValue=1.0, duration=1400)
        self.anim.setLoopCount(-1)
        self.anim.valueChanged.connect(self.tick)
        self.anim.start()

    def tick(self, value):
        self.phase = float(value)
        self.update()

    def paintEvent(self, _event):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        c = self.rect().toRectF().center()
        base = 13
        ring = base + 13 * self.phase
        glow = QColor(GOLD)
        glow.setAlphaF(max(0.0, 0.75 * (1.0 - self.phase)))
        p.setPen(QPen(glow, 3))
        p.setBrush(Qt.BrushStyle.NoBrush)
        p.drawEllipse(c, ring, ring)
        r = base * (1.0 + 0.08 * math.sin(self.phase * 2 * math.pi))
        p.setPen(QPen(QColor("#2e3440"), 2))
        p.setBrush(GOLD)
        p.drawEllipse(c, r, r)
        font = QFont(self.font())
        font.setBold(True)
        font.setPixelSize(17)
        p.setFont(font)
        p.setPen(QColor("#2e3440"))
        p.drawText(QRect(int(c.x() - r), int(c.y() - r), int(2 * r), int(2 * r)), Qt.AlignmentFlag.AlignCenter, "i")
        p.end()


class HighlightFrame(QFrame):
    def __init__(self, parent):
        super().__init__(parent)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.setObjectName("tourHighlight")
        self.setStyleSheet("QFrame#tourHighlight { border: 2px solid #ebcb8b; border-radius: 10px;"
                           " background: rgba(235, 203, 139, 18); }")


CARD_CSS = """
QFrame#tourCard { background: #242933; border: 2px solid #ebcb8b; border-radius: 12px; }
QLabel { background: transparent; }
QLabel#tourStep { color: #ebcb8b; font-size: 12px; font-weight: bold; }
QLabel#tourTitle { color: #eceff4; font-size: 17px; font-weight: bold; }
QLabel#tourText { color: #d8dee9; font-size: 14px; }
QPushButton { background: #3b4252; color: #eceff4; border: 1px solid #4c566a; border-radius: 6px;
              padding: 7px 14px; font-size: 13px; }
QPushButton:hover { background: #434c5e; }
QPushButton#tourNext { background: #ebcb8b; color: #2e3440; border: none; font-weight: bold; }
QPushButton#tourNext:hover { background: #f0d9a8; }
QPushButton#tourSkip { background: transparent; border: none; color: #7b88a1; }
QPushButton#tourSkip:hover { color: #bf616a; }
QPushButton#tourLang { padding: 8px 10px; font-weight: bold; }
QPushButton#tourLang:checked { border: 2px solid #ebcb8b; }
QLabel#tourImage { border: 1px solid #3b4252; border-radius: 6px; }
"""


class TourCard(QFrame):
    WIDTH = 400
    lang_picked = pyqtSignal(str)

    def __init__(self, parent):
        super().__init__(parent)
        self.setObjectName("tourCard")
        self.setStyleSheet(CARD_CSS)
        self.setFixedWidth(self.WIDTH)
        self.image_path = ""
        v = QVBoxLayout(self)
        v.setContentsMargins(18, 14, 18, 14)
        v.setSpacing(8)
        self.step_label = QLabel()
        self.step_label.setObjectName("tourStep")
        v.addWidget(self.step_label)
        self.title_label = QLabel()
        self.title_label.setObjectName("tourTitle")
        self.title_label.setWordWrap(True)
        v.addWidget(self.title_label)
        self.image_label = QLabel()
        self.image_label.setObjectName("tourImage")
        self.image_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.image_label.setCursor(Qt.CursorShape.PointingHandCursor)
        self.image_label.mousePressEvent = lambda _e: self.enlarge()
        v.addWidget(self.image_label)
        self.lang_row = QWidget()
        lr = QHBoxLayout(self.lang_row)
        lr.setContentsMargins(0, 0, 0, 0)
        lr.setSpacing(8)
        self.lang_buttons = {}
        for code, name in LANGUAGES:
            b = QPushButton(name)
            b.setObjectName("tourLang")
            b.setCheckable(True)
            b.setIcon(flag_icon(code))
            b.setIconSize(QSize(30, 20))
            b.setCursor(Qt.CursorShape.PointingHandCursor)
            b.clicked.connect(lambda _=False, c=code: self.lang_picked.emit(c))
            lr.addWidget(b, 1)
            self.lang_buttons[code] = b
        v.addWidget(self.lang_row)
        self.text_label = QLabel()
        self.text_label.setObjectName("tourText")
        self.text_label.setWordWrap(True)
        self.text_label.setTextFormat(Qt.TextFormat.RichText)
        v.addWidget(self.text_label)
        row = QHBoxLayout()
        self.skip_btn = QPushButton()
        self.skip_btn.setObjectName("tourSkip")
        self.skip_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        row.addWidget(self.skip_btn)
        row.addStretch()
        self.back_btn = QPushButton()
        self.back_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        row.addWidget(self.back_btn)
        self.next_btn = QPushButton()
        self.next_btn.setObjectName("tourNext")
        self.next_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        row.addWidget(self.next_btn)
        v.addLayout(row)

    def enlarge(self):
        if not self.image_path:
            return
        dlg = QDialog(self.window())
        dlg.setWindowTitle(self.title_label.text())
        lay = QVBoxLayout(dlg)
        label = QLabel()
        pix = QPixmap(self.image_path)
        label.setPixmap(pix.scaledToWidth(min(pix.width(), 1100), Qt.TransformationMode.SmoothTransformation))
        lay.addWidget(label)
        dlg.exec()

    def show_step(self, index: int, total: int, step: dict, language: str):
        sid = step["id"]
        self.skip_btn.setText(tr("tour_skip"))
        self.back_btn.setText("←  " + tr("tour_back"))
        self.lang_row.setVisible(step.get("action") == "language")
        for code, b in self.lang_buttons.items():
            b.setChecked(code == language)
        self.step_label.setText(tr("tour_step_of", n=index + 1, total=total))
        self.title_label.setText(tr(f"tour_{sid}_title"))
        self.text_label.setText(tr(f"tour_{sid}_text").replace("\n", "<br>"))
        path = step_image(step)
        pix = QPixmap(path) if path else QPixmap()
        self.image_path = path if not pix.isNull() else ""
        if not pix.isNull():
            self.image_label.setPixmap(pix.scaled(self.WIDTH - 38, 110, Qt.AspectRatioMode.KeepAspectRatio,
                                                  Qt.TransformationMode.SmoothTransformation))
            self.image_label.setToolTip(tr("tour_image_zoom"))
        self.image_label.setVisible(not pix.isNull())
        self.back_btn.setVisible(index > 0)
        last = index == total - 1
        self.next_btn.setText(tr("tour_finish") if last else tr("tour_next") + "  →")
        self.skip_btn.setVisible(not last)
        self.adjustSize()


class AppTour(QObject):
    finished = pyqtSignal()

    def __init__(self, win, steps: list[dict]):
        super().__init__(win)
        self.win = win
        self.steps = steps
        self.index = 0
        self.target: list[QWidget] | None = None
        self.frame = HighlightFrame(win)
        self.marker = PulseMarker(win)
        self.card = TourCard(win)
        self.card.next_btn.clicked.connect(self.next)
        self.card.back_btn.clicked.connect(self.back)
        self.card.skip_btn.clicked.connect(self.stop)
        self.card.lang_picked.connect(self.pick_language)
        self.esc = QShortcut(QKeySequence("Esc"), win)
        self.esc.activated.connect(self.stop)
        self.follow = QTimer(self, interval=250, timeout=self.place)
        win.installEventFilter(self)

    def start(self, index: int = 0):
        self.index = max(0, min(index, len(self.steps) - 1))
        self.show()
        self.follow.start()

    def next(self):
        if self.index >= len(self.steps) - 1:
            self.stop()
            return
        self.index += 1
        self.show()

    def back(self):
        if self.index > 0:
            self.index -= 1
            self.show()

    def pick_language(self, code: str):
        if code != self.win.cfg.get("language"):
            self.win.options_page.pick_language(code)
        self.show()

    def stop(self):
        self.follow.stop()
        self.win.removeEventFilter(self)
        self.esc.setEnabled(False)
        for w in (self.frame, self.marker, self.card):
            w.hide()
            w.deleteLater()
        self.finished.emit()
        self.deleteLater()

    def eventFilter(self, obj, event):
        if obj is self.win and event.type() == QEvent.Type.Resize:
            QTimer.singleShot(0, self.place)
        return False

    def show(self):
        step = self.steps[self.index]
        page = step.get("page")
        if page is not None:
            self.win.switch_page(self.win.page_order.index(getattr(self.win, page)))
        if step.get("tab") is not None:
            self.win.options_page.show_tab(step["tab"])
        self.card.show_step(self.index, len(self.steps), step, self.win.cfg.get("language", "de"))
        self.card.show()
        self.card.raise_()
        QTimer.singleShot(120, self.focus_target)

    def resolve(self) -> list[QWidget] | None:
        fn = self.steps[self.index].get("target")
        if fn is None:
            return None
        try:
            found = fn(self.win)
        except (AttributeError, RuntimeError):
            return None
        if isinstance(found, (list, tuple)):
            return [x for x in found if isinstance(x, QWidget)] or None
        return [found] if isinstance(found, QWidget) else None

    def focus_target(self):
        self.target = self.resolve()
        first = self.target[0] if self.target else None
        if first is not None:
            p = first.parentWidget()
            while p is not None:
                if isinstance(p, QScrollArea):
                    p.ensureWidgetVisible(first, 40, 80)
                    break
                p = p.parentWidget()
        self.place()

    def target_rect(self) -> QRect | None:
        rects = [r for r in (self.widget_rect(t) for t in (self.target or [])) if r]
        if not rects:
            return None
        out = rects[0]
        for r in rects[1:]:
            out = out.united(r)
        return out

    def widget_rect(self, t: QWidget) -> QRect | None:
        try:
            if not t.isVisible():
                return None
            rect = QRect(t.mapTo(self.win, QPoint(0, 0)), t.size())
        except RuntimeError:
            return None
        p = t.parentWidget()
        while p is not None and p is not self.win:
            if isinstance(p, QAbstractScrollArea):
                vp = p.viewport()
                rect = rect.intersected(QRect(vp.mapTo(self.win, QPoint(0, 0)), vp.size()))
                break
            p = p.parentWidget()
        return rect if rect.isValid() and not rect.isEmpty() else None

    def place(self):
        if not self.card.isVisible():
            return
        W, H = self.win.width(), self.win.height()
        self.card.adjustSize()
        cw, ch = self.card.width(), self.card.height()
        rect = self.target_rect()
        if rect is None:
            self.frame.hide()
            self.marker.hide()
            self.card.move(max(8, (W - cw) // 2), max(8, (H - ch) // 2))
            self.card.raise_()
            return
        self.frame.setGeometry(rect.adjusted(-4, -4, 4, 4))
        self.frame.show()
        s = PulseMarker.SIZE
        self.marker.move(min(max(0, rect.right() - s // 2), W - s), min(max(0, rect.top() - s // 2), H - s))
        self.marker.show()
        gap = 18
        if rect.height() < 80 and rect.bottom() + gap + ch <= H - 8:
            x, y = rect.left(), rect.bottom() + gap
        elif rect.right() + gap + cw <= W - 8:
            x, y = rect.right() + gap, rect.top()
        elif rect.left() - gap - cw >= 8:
            x, y = rect.left() - gap - cw, rect.top()
        elif rect.bottom() + gap + ch <= H - 8:
            x, y = rect.left(), rect.bottom() + gap
        elif rect.top() - gap - ch >= 8:
            x, y = rect.left(), rect.top() - gap - ch
        else:
            x, y = W - cw - 16, H - ch - 16
        self.card.move(min(max(8, x), W - cw - 8), min(max(8, y), H - ch - 8))
        self.frame.raise_()
        self.marker.raise_()
        self.card.raise_()


def start(window, index: int = 0) -> None:
    from core.tour_steps import STEPS
    old = getattr(window, "tour", None)
    if old is not None:
        try:
            old.stop()
        except RuntimeError:
            pass
    window.cfg["tour_asked"] = True
    config.save(window.cfg)
    window.tour = AppTour(window, STEPS)
    window.tour.finished.connect(lambda: setattr(window, "tour", None))
    window.tour.start(index)


def ask(window) -> bool:
    window.cfg["tour_asked"] = True
    config.save(window.cfg)
    box = QMessageBox(window)
    box.setWindowTitle(tr("tour_offer_title"))
    box.setText(tr("tour_offer_text"))
    box.setIcon(QMessageBox.Icon.Question)
    box.setStyleSheet("QLabel { min-width: 460px; }")
    yes = box.addButton(tr("tour_offer_yes"), QMessageBox.ButtonRole.AcceptRole)
    box.addButton(tr("tour_offer_no"), QMessageBox.ButtonRole.RejectRole)
    box.setDefaultButton(yes)
    box.exec()
    return box.clickedButton() is yes


def maybe_offer(window) -> None:
    if window.cfg.get("tour_asked") or os.environ.get("QT_QPA_PLATFORM") == "offscreen":
        return
    QTimer.singleShot(600, lambda: ask(window) and start(window))
