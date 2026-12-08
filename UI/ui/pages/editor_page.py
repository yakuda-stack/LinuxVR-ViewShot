"""
ui/pages/editor_page.py – ✂ Editor (eigene Seite neben dem Converter).

✂ Kürzen: GIF oder Video wählen (📁 Datei, 🖼 aus der Galerie oder dort „✂ Bearbeiten“), Anfang und Ende
   einstellen – Vorschaubild für beide Stellen – „Kürzen“ speichert <Name>_cut.
🔗 Zusammenfügen: mehrere GIFs/Videos in eine Liste, Reihenfolge mit ▲ ▼, als
   🎞 GIF (höchstens 60 s) oder 🎬 Video (höchstens 5 min) speichern.

Die Arbeit macht core/editor.py (ffmpeg) im Hintergrund-Thread – Ergebnisse per Signal.
"""

import tempfile
import threading
from pathlib import Path

from PyQt6.QtCore import QObject, Qt, QTimer, pyqtSignal
from PyQt6.QtGui import QPixmap
from PyQt6.QtWidgets import (QCheckBox, QComboBox, QDoubleSpinBox, QFileDialog, QGridLayout, QHBoxLayout, QLabel,
                             QListWidget, QListWidgetItem, QPushButton, QVBoxLayout, QWidget)

from core import config, convert, editor, paths
from core.i18n import tr
from ui.photo_picker import pick_media
from ui.widgets import WARN_COLOR, make_card, open_path, page_title

PREVIEW_W = 240
PREVIEW_DELAY_MS = 300  # erst nach kurzem Stillstand der Zahlen ein neues Vorschaubild


class Signals(QObject):
    """Brücke vom Hintergrund-Thread zur UI (Widgets NUR im Haupt-Thread anfassen)."""
    preview = pyqtSignal(str, str, int)  # (welche: "start"/"end", PNG-Pfad, Nummer der Anfrage)
    done = pyqtSignal(str, dict)         # ("trim"/"merge", Ergebnis)
    failed = pyqtSignal(str, str)        # ("trim"/"merge", Fehlertext)


class EditorPage(QWidget):
    edited = pyqtSignal(str)  # fertige Datei → Galerie neu laden

    def __init__(self, cfg: dict):
        super().__init__()
        self.cfg = cfg
        self.src: Path | None = None
        self.length = 0.0
        self.durations: dict[str, float] = {}  # 🔗 Pfad → Sekunden (nur einmal fragen)
        self.preview_ticket = 0
        self.tmp = Path(tempfile.mkdtemp(prefix="viewshot-editor-"))
        self.signals = Signals()
        self.signals.preview.connect(self.on_preview)
        self.signals.done.connect(self.on_done)
        self.signals.failed.connect(self.on_failed)
        self.preview_timer = QTimer(self, singleShot=True, interval=PREVIEW_DELAY_MS, timeout=self.load_previews)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(24, 24, 24, 24)
        layout.setSpacing(16)
        layout.addWidget(page_title(tr("edit_title")))
        layout.addWidget(self.build_trim_card())
        layout.addWidget(self.build_merge_card())

        foot = QHBoxLayout()
        hint = QLabel(tr("edit_hint"))
        hint.setObjectName("dim")
        hint.setWordWrap(True)
        foot.addWidget(hint, 1)
        folder_btn = QPushButton("📁  " + tr("open_folder"))
        folder_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        folder_btn.clicked.connect(lambda: open_path(paths.convert_dir()))
        foot.addWidget(folder_btn)
        layout.addLayout(foot)
        layout.addStretch()
        self.sync_trim()
        self.sync_merge()

    # ------------------------------------------------------------------ ✂ Kürzen
    def build_trim_card(self) -> QWidget:
        card, box = make_card(tr("edit_trim_card"))
        row = QHBoxLayout()
        pick = QPushButton(tr("edit_pick"))
        pick.setCursor(Qt.CursorShape.PointingHandCursor)
        pick.clicked.connect(self.pick_file)
        row.addWidget(pick)
        gallery = QPushButton(tr("edit_from_gallery"))
        gallery.setCursor(Qt.CursorShape.PointingHandCursor)
        gallery.clicked.connect(self.pick_from_gallery)
        row.addWidget(gallery)
        self.file_label = QLabel(tr("edit_none"))
        self.file_label.setObjectName("dim")
        self.file_label.setWordWrap(True)
        row.addWidget(self.file_label, 1)
        box.addLayout(row)

        grid = QGridLayout()
        grid.setHorizontalSpacing(16)
        self.start_spin = self.time_spin()
        self.end_spin = self.time_spin()
        self.start_pic = self.preview_label()
        self.end_pic = self.preview_label()
        grid.addWidget(QLabel(tr("edit_start")), 0, 0)
        grid.addWidget(self.start_spin, 0, 1)
        grid.addWidget(QLabel(tr("edit_end")), 0, 2)
        grid.addWidget(self.end_spin, 0, 3)
        grid.addWidget(self.start_pic, 1, 0, 1, 2)
        grid.addWidget(self.end_pic, 1, 2, 1, 2)
        grid.setColumnStretch(4, 1)
        box.addLayout(grid)
        self.start_spin.valueChanged.connect(lambda _: self.times_changed("start"))
        self.end_spin.valueChanged.connect(lambda _: self.times_changed("end"))

        row = QHBoxLayout()
        self.trim_shrink = QCheckBox(tr("edit_shrink", mb=self.cfg.get("conv_target_mb", 10)))
        self.trim_shrink.setChecked(bool(self.cfg.get("conv_shrink", True)))
        row.addWidget(self.trim_shrink)
        row.addStretch()
        box.addLayout(row)

        row = QHBoxLayout()
        self.trim_btn = QPushButton(tr("edit_trim_start"))
        self.trim_btn.setObjectName("sendbtn")
        self.trim_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.trim_btn.setMinimumHeight(36)
        self.trim_btn.clicked.connect(self.start_trim)
        row.addWidget(self.trim_btn)
        self.trim_status = QLabel()
        self.trim_status.setWordWrap(True)
        self.trim_status.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        row.addWidget(self.trim_status, 1)
        box.addLayout(row)
        return card

    @staticmethod
    def time_spin() -> QDoubleSpinBox:
        spin = QDoubleSpinBox()
        spin.setDecimals(1)
        spin.setSingleStep(0.1)
        spin.setSuffix(" s")
        spin.setRange(0, 0)
        spin.setMinimumWidth(110)
        return spin

    @staticmethod
    def preview_label() -> QLabel:
        pic = QLabel()
        pic.setFixedSize(PREVIEW_W, PREVIEW_W * 9 // 16)
        pic.setAlignment(Qt.AlignmentFlag.AlignCenter)
        pic.setStyleSheet("background: #0f141d; border: 1px solid #24324a; border-radius: 6px;")
        return pic

    def file_filter(self) -> str:
        return f"{tr('edit_files')} (" + " ".join("*" + e for e in editor.EXTS) + ")"

    def pick_file(self):
        file, _ = QFileDialog.getOpenFileName(self, tr("edit_pick"), str(paths.gif_vid_dir()), self.file_filter())
        if file:
            self.open_file(Path(file))

    def pick_from_gallery(self):
        files = pick_media(self, self.cfg)
        if files:
            self.open_file(files[0])

    def open_file(self, path: Path):
        """Datei zum Kürzen laden (auch aus der Galerie: ✂ Bearbeiten)."""
        self.trim_status.clear()
        try:
            length = editor.duration(path)
        except Exception as e:  # noqa: BLE001 – kaputte Datei / ffprobe fehlt
            self.src, self.length = None, 0.0
            self.file_label.setText(tr("conv_no_ffmpeg") if str(e) == "ffmpeg" else f"{tr('edit_failed')}: {e}")
            self.sync_trim()
            return
        self.src, self.length = path, length
        self.file_label.setText(f"{path.name}  ·  {length:.1f} s")
        for spin in (self.start_spin, self.end_spin):
            spin.blockSignals(True)
            spin.setRange(0, round(length, 1))
        self.start_spin.setValue(0)
        self.end_spin.setValue(round(length, 1))
        for spin in (self.start_spin, self.end_spin):
            spin.blockSignals(False)
        self.sync_trim()
        self.load_previews()

    def times_changed(self, which: str):
        """Anfang nie hinter dem Ende (und umgekehrt) – das andere Feld weicht aus."""
        start, end = self.start_spin.value(), self.end_spin.value()
        if end - start < editor.MIN_LEN_S:
            if which == "start":
                self.end_spin.setValue(min(self.length, start + editor.MIN_LEN_S))
            else:
                self.start_spin.setValue(max(0.0, end - editor.MIN_LEN_S))
        self.sync_trim()
        self.preview_timer.start()

    def sync_trim(self):
        ready = self.src is not None and convert.ffmpeg() is not None
        for w in (self.start_spin, self.end_spin, self.trim_btn):
            w.setEnabled(ready)
        self.trim_shrink.setVisible(self.src is not None and editor.is_gif(self.src))
        if self.src is not None:
            keep = self.end_spin.value() - self.start_spin.value()
            self.trim_btn.setText(tr("edit_trim_start") + f"  ({self.length:.1f} → {keep:.1f} s)")
        else:
            self.trim_btn.setText(tr("edit_trim_start"))
        if convert.ffmpeg() is None:
            self.trim_status.setText(tr("conv_no_ffmpeg"))

    def load_previews(self):
        if self.src is None:
            return
        self.preview_ticket += 1
        ticket, src = self.preview_ticket, self.src
        # Ende: ein Stück vor dem Schluss, sonst gibt es dort kein Bild mehr
        times = {"start": self.start_spin.value(), "end": max(0.0, self.end_spin.value() - 0.05)}

        def work():  # Hintergrund – KEINE Widgets anfassen!
            for which, t in times.items():
                out = self.tmp / f"{which}_{ticket}.png"
                if editor.frame_png(src, t, out):
                    self.signals.preview.emit(which, str(out), ticket)

        threading.Thread(target=work, daemon=True).start()

    def on_preview(self, which: str, png: str, ticket: int):
        if ticket != self.preview_ticket:
            return  # veraltet – die Zahlen haben sich inzwischen geändert
        pic = self.start_pic if which == "start" else self.end_pic
        pix = QPixmap(png)
        if not pix.isNull():
            pic.setPixmap(pix.scaled(pic.size(), Qt.AspectRatioMode.KeepAspectRatio,
                                     Qt.TransformationMode.SmoothTransformation))

    def start_trim(self):
        if self.src is None or not self.src.is_file():
            return
        src, start, end = self.src, self.start_spin.value(), self.end_spin.value()
        shrink = self.shrink_mb() if self.trim_shrink.isChecked() else None
        self.trim_btn.setEnabled(False)
        self.trim_status.setText(tr("edit_busy"))

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                self.signals.done.emit("trim", editor.trim(src, start, end, shrink))
            except Exception as e:  # noqa: BLE001
                self.signals.failed.emit("trim", str(e))

        threading.Thread(target=work, daemon=True).start()

    # ------------------------------------------------------------------ 🔗 Zusammenfügen
    def build_merge_card(self) -> QWidget:
        card, box = make_card(tr("edit_merge_card"))
        box.addWidget(self.dim(tr("edit_merge_hint", gif=editor.GIF_MAX_S, video=editor.VIDEO_MAX_S // 60)))
        row = QHBoxLayout()
        self.merge_list = QListWidget()
        self.merge_list.setMinimumHeight(160)
        self.merge_list.currentRowChanged.connect(lambda _: self.sync_merge())
        row.addWidget(self.merge_list, 1)
        col = QVBoxLayout()
        for text, slot in (("🖼  " + tr("edit_gallery_short"), self.add_from_gallery),
                           ("＋  " + tr("edit_add"), self.add_files), ("▲", lambda: self.move(-1)),
                           ("▼", lambda: self.move(1)), ("✕  " + tr("edit_remove"), self.remove_file)):
            btn = QPushButton(text)
            btn.setCursor(Qt.CursorShape.PointingHandCursor)
            btn.clicked.connect(slot)
            col.addWidget(btn)
        col.addStretch()
        row.addLayout(col)
        box.addLayout(row)

        row = QHBoxLayout()
        row.addWidget(QLabel(tr("edit_output")))
        self.out_combo = QComboBox()
        self.out_combo.addItem("🎞  " + tr("edit_out_gif", s=editor.GIF_MAX_S), True)
        self.out_combo.addItem("🎬  " + tr("edit_out_video", m=editor.VIDEO_MAX_S // 60), False)
        self.out_combo.currentIndexChanged.connect(lambda _: self.sync_merge())
        row.addWidget(self.out_combo)
        self.merge_shrink = QCheckBox(tr("edit_shrink", mb=self.cfg.get("conv_target_mb", 10)))
        self.merge_shrink.setChecked(bool(self.cfg.get("conv_shrink", True)))
        row.addWidget(self.merge_shrink)
        row.addStretch()
        self.total_label = QLabel()
        row.addWidget(self.total_label)
        box.addLayout(row)

        row = QHBoxLayout()
        self.merge_btn = QPushButton(tr("edit_merge_start"))
        self.merge_btn.setObjectName("sendbtn")
        self.merge_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.merge_btn.setMinimumHeight(36)
        self.merge_btn.clicked.connect(self.start_merge)
        row.addWidget(self.merge_btn)
        self.merge_status = QLabel()
        self.merge_status.setWordWrap(True)
        self.merge_status.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        row.addWidget(self.merge_status, 1)
        box.addLayout(row)
        return card

    @staticmethod
    def dim(text: str) -> QLabel:
        label = QLabel(text)
        label.setObjectName("dim")
        label.setWordWrap(True)
        return label

    def merge_files(self) -> list[Path]:
        return [Path(self.merge_list.item(i).data(Qt.ItemDataRole.UserRole)) for i in range(self.merge_list.count())]

    def add_files(self):
        files, _ = QFileDialog.getOpenFileNames(self, tr("edit_add"), str(paths.gif_vid_dir()), self.file_filter())
        self.add_paths([Path(f) for f in files])

    def add_from_gallery(self):
        self.add_paths(pick_media(self, self.cfg, multi=True))

    def add_paths(self, files: list[Path]):
        """🔗 Ans Ende der Liste (Reihenfolge wie gewählt)."""
        self.merge_status.clear()
        for path in files:
            try:
                length = self.durations.setdefault(str(path), editor.duration(path))
            except Exception as e:  # noqa: BLE001
                self.merge_status.setText(f"{tr('edit_failed')}: {path.name}: {e}")
                continue
            item = QListWidgetItem(f"{path.name}  ·  {length:.1f} s")
            item.setData(Qt.ItemDataRole.UserRole, str(path))
            self.merge_list.addItem(item)
        self.sync_merge()

    def move(self, step: int):
        row = self.merge_list.currentRow()
        new = row + step
        if row < 0 or not 0 <= new < self.merge_list.count():
            return
        item = self.merge_list.takeItem(row)
        self.merge_list.insertItem(new, item)
        self.merge_list.setCurrentRow(new)

    def remove_file(self):
        row = self.merge_list.currentRow()
        if row >= 0:
            self.merge_list.takeItem(row)
        self.sync_merge()

    def total_s(self) -> float:
        return sum(self.durations.get(str(p), 0.0) for p in self.merge_files())

    def sync_merge(self):
        as_gif = bool(self.out_combo.currentData())
        total, limit = self.total_s(), editor.limit_s(as_gif)
        too_long = total > limit + 0.05
        self.total_label.setText(tr("edit_total", s=f"{total:.1f}", max=limit))
        self.total_label.setStyleSheet(f"color: {WARN_COLOR}; font-weight: bold;" if too_long else "")
        self.merge_shrink.setVisible(as_gif)
        ok = self.merge_list.count() >= 2 and not too_long and convert.ffmpeg() is not None
        self.merge_btn.setEnabled(ok)
        if too_long:
            self.merge_status.setText(tr("edit_too_long", max=limit))
            self.warned = True
        elif getattr(self, "warned", False):
            self.merge_status.clear()
            self.warned = False

    def start_merge(self):
        files = [p for p in self.merge_files() if p.is_file()]
        if len(files) < 2:
            return
        as_gif = bool(self.out_combo.currentData())
        shrink = self.shrink_mb() if as_gif and self.merge_shrink.isChecked() else None
        fps, side = int(self.cfg.get("conv_fps", 12)), int(self.cfg.get("conv_side", 480))
        self.merge_btn.setEnabled(False)
        self.merge_status.setText(tr("edit_busy"))

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                self.signals.done.emit("merge", editor.merge(files, as_gif, fps, side, shrink))
            except editor.TooLong as e:
                self.signals.failed.emit("merge", tr("edit_too_long", max=e.args[1]))
            except Exception as e:  # noqa: BLE001
                self.signals.failed.emit("merge", str(e))

        threading.Thread(target=work, daemon=True).start()

    # ------------------------------------------------------------------ Ergebnis
    def shrink_mb(self) -> int:
        return int(self.cfg.get("conv_target_mb", 10))

    def on_done(self, kind: str, res: dict):
        text = tr("conv_done", name=Path(res["path"]).name, mb=f"{res['size'] / 1e6:.1f}")
        if kind == "trim":
            self.trim_status.setText(text)
            self.sync_trim()
        else:
            self.merge_status.setText(text)
            self.sync_merge()
        self.edited.emit(res["path"])

    def on_failed(self, kind: str, error: str):
        if error == "ffmpeg":
            text = tr("conv_no_ffmpeg")
        elif error == "viewshot-daemon":
            text = tr("gif_no_tool")
        else:
            text = f"{tr('edit_failed')}: {error}"
        if kind == "trim":
            self.trim_status.setText(text)
            self.sync_trim()
        else:
            self.merge_status.setText(text)
            self.sync_merge()

    def save(self, key: str, value):
        self.cfg[key] = value
        config.save(self.cfg)
