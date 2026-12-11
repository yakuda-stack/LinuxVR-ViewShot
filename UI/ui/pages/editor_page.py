"""
ui/pages/editor_page.py – ✂ Editor (eigene Seite neben dem Converter).

Reihenfolge der Karten: ✂ Kürzen · 🖼 Meme & Zuschneiden · 🔗 Zusammenfügen (unten, am seltensten gebraucht).

✂ Kürzen: GIF oder Video wählen (📁 Datei, 🖼 aus der Galerie oder dort „✂ Bearbeiten“), Anfang und Ende
   auf der 🎞 Timeline (Filmstreifen mit zwei Griffen, ui/pages/editor_timeline.py) ziehen oder als Zahl
   eintippen – große Vorschau zeigt die Stelle, ▶ spielt nur den gewählten Teil in Schleife – „Kürzen“
   speichert <Name>_cut.
🔗 Zusammenfügen: mehrere GIFs/Videos in eine Liste, Reihenfolge mit ▲ ▼, als
   🎞 GIF (höchstens 60 s) oder 🎬 Video (höchstens 5 min) speichern.
🖼 Meme & Zuschneiden: Rand mit Text, Text und Bilder, ✂ Ränder abschneiden – eigene Datei ui/pages/editor_meme.py.

Die Arbeit macht core/editor.py (ffmpeg) im Hintergrund-Thread – Ergebnisse per Signal.
"""

import itertools
import tempfile
import threading
from pathlib import Path

from PyQt6.QtCore import QObject, Qt, QTimer, pyqtSignal
from PyQt6.QtGui import QPixmap
from PyQt6.QtWidgets import (QCheckBox, QComboBox, QDoubleSpinBox, QFileDialog, QGridLayout, QHBoxLayout, QLabel,
                             QListWidget, QListWidgetItem, QPushButton, QVBoxLayout, QWidget)

from core import config, convert, editor, paths
from core.i18n import tr
from ui.pages.editor_meme import MemeCard
# from ui.pages.editor_timeline import Timeline, load_frames, safe_emit
from ui.pages.editor_timeline import ClipStrip, Timeline, load_frames, safe_emit
from ui.photo_picker import pick_media
from ui.widgets import WARN_COLOR, make_card, open_path, page_title

PREVIEW_W = 240
# PREVIEW_DELAY_MS = 300  # erst nach kurzem Stillstand der Zahlen ein neues Vorschaubild
PREVIEW_DELAY_MS = 150  # erst nach kurzem Stillstand (Zahl / Griff) ein neues Vorschaubild
BIG_W, BIG_H = 480, 270  # ✂ große Vorschau über der Timeline


def frame_step(fps: float) -> float:
    """✂ Pfeile am Zahlenfeld: genau ein Bild weiter (10 fps → 0,10 s, 30 fps → 0,03 s), mindestens 0,01 s."""
    if fps <= 0 or fps > 1000:
        return 0.1
    return max(0.01, round(1 / fps, editor.TRIM_DECIMALS))


class Signals(QObject):
    """Brücke vom Hintergrund-Thread zur UI (Widgets NUR im Haupt-Thread anfassen)."""
    preview = pyqtSignal(str, str, int)  # (welche: "start"/"end", PNG-Pfad, Nummer der Anfrage)
    strip = pyqtSignal(str, int)         # 🎞 Filmstreifen-PNG für die Timeline, Nummer der Datei
    frames = pyqtSignal(list, int)       # ▶ [(QImage, Sekunde)], Nummer der Datei
    done = pyqtSignal(str, dict)         # ("trim"/"merge", Ergebnis)
    failed = pyqtSignal(str, str)        # ("trim"/"merge", Fehlertext)
    clip_strip = pyqtSignal(int, str)
    seq_frames = pyqtSignal(int, list, int)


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
        self.signals.strip.connect(self.on_strip)
        self.signals.frames.connect(self.on_frames)
        self.signals.clip_strip.connect(self.on_clip_strip)
        self.signals.seq_frames.connect(self.on_seq_frames)
        self.seq: list[dict] | None = None
        self.seq_pos = 0
        self.seq_ticket = 0
        self.clips: list[dict] = []
        self.clip_i = -1
        self.clip_ids = itertools.count()
        self.file_ticket = 0          # zählt hoch je geöffneter Datei (alte Hintergrund-Ergebnisse verwerfen)
        self.last_moved = "start"     # welcher Griff zuletzt bewegt wurde → dessen Bild in der Vorschau
        self.scrub_t: float | None = None  # daneben geklickt → Bild an dieser Stelle
        self.frames: list = []        # ▶ geladene Bilder [(QImage, Sekunde)]
        self.frame_i = 0
        self.playing = False
        self.play_timer = QTimer(self, singleShot=True, timeout=self.next_frame)
        self.signals.done.connect(self.on_done)
        self.signals.failed.connect(self.on_failed)
        self.preview_timer = QTimer(self, singleShot=True, interval=PREVIEW_DELAY_MS, timeout=self.load_previews)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(24, 24, 24, 24)
        layout.setSpacing(16)
        layout.addWidget(page_title(tr("edit_title")))
        layout.addWidget(self.build_trim_card())
        # layout.addWidget(self.build_merge_card())
        self.meme = MemeCard(self)
        layout.addWidget(self.meme.card)
        # layout.addWidget(self.build_merge_card())  # 🔗 unten – wird am seltensten gebraucht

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
        # self.sync_merge()

    # ------------------------------------------------------------------ ✂ Kürzen
    def build_trim_card(self) -> QWidget:
        card, box = make_card(tr("edit_trim_card"))
        row = QHBoxLayout()
        # pick = QPushButton(tr("edit_pick"))
        # pick.setCursor(Qt.CursorShape.PointingHandCursor)
        # pick.clicked.connect(self.pick_file)
        # row.addWidget(pick)
        # gallery = QPushButton(tr("edit_from_gallery"))
        # gallery.setCursor(Qt.CursorShape.PointingHandCursor)
        # gallery.clicked.connect(self.pick_from_gallery)
        # row.addWidget(gallery)
        self.file_label = QLabel(tr("edit_none"))
        self.file_label.setObjectName("dim")
        self.file_label.setWordWrap(True)
        row.addWidget(self.file_label, 1)
        box.addLayout(row)

        self.big_pic = QLabel()
        self.big_pic.setFixedSize(BIG_W, BIG_H)
        self.big_pic.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.big_pic.setStyleSheet("background: #0f141d; border: 1px solid #24324a; border-radius: 6px;")
        row = QHBoxLayout()
        row.addStretch()
        row.addWidget(self.big_pic)
        row.addStretch()
        box.addLayout(row)
        self.timeline = Timeline()
        self.timeline.changed.connect(self.timeline_moved)
        self.timeline.scrubbed.connect(self.timeline_scrubbed)
        box.addWidget(self.timeline)

        grid = QGridLayout()
        grid.setHorizontalSpacing(16)
        self.start_spin = self.time_spin()
        self.end_spin = self.time_spin()
        self.start_pic = self.preview_label()  # früher: zwei kleine Bilder (Anfang / Ende) – jetzt große Vorschau
        self.end_pic = self.preview_label()
        self.trim_play = QPushButton(tr("edit_meme_play"))
        self.trim_play.setCursor(Qt.CursorShape.PointingHandCursor)
        self.trim_play.setMinimumWidth(130)
        self.trim_play.clicked.connect(self.toggle_trim_play)
        grid.addWidget(self.trim_play, 0, 0)
        grid.addWidget(QLabel(tr("edit_start")), 0, 1)
        grid.addWidget(self.start_spin, 0, 2)
        grid.addWidget(QLabel(tr("edit_end")), 0, 3)
        grid.addWidget(self.end_spin, 0, 4)
        # grid.addWidget(self.start_pic, 1, 0, 1, 2)
        # grid.addWidget(self.end_pic, 1, 2, 1, 2)
        grid.setColumnStretch(5, 1)
        box.addLayout(grid)
        self.start_spin.valueChanged.connect(lambda _: self.times_changed("start"))
        self.end_spin.valueChanged.connect(lambda _: self.times_changed("end"))

        box.addWidget(self.dim(tr("edit_clips_hint", gif=editor.GIF_MAX_S, video=editor.VIDEO_MAX_S // 60)))
        self.clip_strip = ClipStrip()
        self.clip_strip.selected.connect(self.select_clip)
        self.clip_strip.reordered.connect(self.on_reordered)
        self.clip_strip.add_requested.connect(self.add_clip_file)
        box.addWidget(self.clip_strip)
        row = QHBoxLayout()
        self.clip_btns = {}
        for key, text, slot in (("add", tr("edit_add_video"), self.add_clip_file),
                                ("gallery", "🖼  " + tr("edit_gallery_short"), self.add_clip_gallery),
                                ("left", "◀", lambda: self.move_clip(-1)), ("right", "▶", lambda: self.move_clip(1)),
                                ("remove", "✕  " + tr("edit_remove"), self.remove_clip)):
            btn = QPushButton(text)
            btn.setCursor(Qt.CursorShape.PointingHandCursor)
            btn.clicked.connect(slot)
            row.addWidget(btn)
            self.clip_btns[key] = btn
        row.addStretch()
        self.join_out_label = QLabel(tr("edit_output"))
        row.addWidget(self.join_out_label)
        self.join_combo = QComboBox()
        self.join_combo.addItem("🎞  " + tr("edit_out_gif", s=editor.GIF_MAX_S), True)
        self.join_combo.addItem("🎬  " + tr("edit_out_video", m=editor.VIDEO_MAX_S // 60), False)
        self.join_combo.currentIndexChanged.connect(lambda _: self.sync_trim())
        row.addWidget(self.join_combo)
        self.join_total = QLabel()
        row.addWidget(self.join_total)
        box.addLayout(row)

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
        trim_folder = QPushButton("📁  " + tr("open_folder"))
        trim_folder.setCursor(Qt.CursorShape.PointingHandCursor)
        trim_folder.clicked.connect(lambda: open_path(paths.convert_dir()))
        row.addWidget(trim_folder)
        self.trim_status = QLabel()
        self.trim_status.setWordWrap(True)
        self.trim_status.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        row.addWidget(self.trim_status, 1)
        box.addLayout(row)
        return card

    @staticmethod
    def time_spin() -> QDoubleSpinBox:
        spin = QDoubleSpinBox()
        # spin.setDecimals(1)
        # spin.setSingleStep(0.1)
        spin.setDecimals(editor.TRIM_DECIMALS)  # 0,01 s genau – Pfeile springen ein Bild weiter (open_file)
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
        self.stop_trim_play()
        self.clips, self.clip_i = [], -1
        self.add_clips([path])

    def add_clip_file(self):
        files, _ = QFileDialog.getOpenFileNames(self, tr("edit_add"), str(paths.gif_vid_dir()), self.file_filter())
        self.add_clips([Path(f) for f in files])

    def add_clip_gallery(self):
        self.add_clips(pick_media(self, self.cfg, multi=True))

    def add_clips(self, files: list[Path]):
        self.trim_status.clear()
        was_empty = not self.clips
        first = None
        for path in files:
            try:
                info = editor.probe(path)
            except Exception as e:  # noqa: BLE001
                error = tr("conv_no_ffmpeg") if str(e) == "ffmpeg" else f"{tr('edit_failed')}: {path.name}: {e}"
                self.trim_status.setText(error)
                continue
            length = round(info["duration"], editor.TRIM_DECIMALS)
            clip = {"id": next(self.clip_ids), "path": path, "name": path.name, "length": length,
                    "fps": info["fps"], "start": 0.0, "end": length, "strip": None,
                    "strip_count": editor.STRIP_COUNT}
            self.clips.append(clip)
            if first is None:
                first = len(self.clips) - 1
            out = self.tmp / f"clip_{clip['id']}.png"

            def work(cid=clip["id"], src=path, full=info["duration"], png=out):
                if editor.filmstrip(src, png, full):
                    safe_emit(self.signals, "clip_strip", cid, str(png))

            threading.Thread(target=work, daemon=True).start()
        if was_empty and self.clips:
            self.join_combo.setCurrentIndex(0 if editor.is_gif(self.clips[0]["path"]) else 1)
        if first is not None:
            self.select_clip(first)
        else:
            self.refresh_clips()

    def select_clip(self, i: int):
        if not 0 <= i < len(self.clips):
            return
        if i != self.clip_i:
            self.stop_trim_play()
            self.clip_i = i
            self.load_clip(self.clips[i])
        self.refresh_clips()

    def on_clip_strip(self, cid: int, png: str):
        for i, clip in enumerate(self.clips):
            if clip["id"] == cid:
                clip["strip"] = QPixmap(png)
                if i == self.clip_i:
                    self.timeline.set_strip(clip["strip"], clip["strip_count"])
        self.clip_strip.update()

    def on_reordered(self, a: int, b: int):
        self.clips[a], self.clips[b] = self.clips[b], self.clips[a]
        if self.clip_i == a:
            self.clip_i = b
        elif self.clip_i == b:
            self.clip_i = a
        self.refresh_clips()

    def move_clip(self, step: int):
        new = self.clip_i + step
        if self.clip_i < 0 or not 0 <= new < len(self.clips):
            return
        self.on_reordered(self.clip_i, new)

    def remove_clip(self):
        if not 0 <= self.clip_i < len(self.clips):
            return
        self.stop_trim_play()
        i = self.clip_i
        self.clips.pop(i)
        self.clip_i = -1
        if self.clips:
            self.select_clip(min(i, len(self.clips) - 1))
            return
        self.src, self.length = None, 0.0
        self.timeline.set_length(0)
        self.frames = []
        self.big_pic.clear()
        self.file_label.setText(tr("edit_none"))
        self.refresh_clips()

    def refresh_clips(self):
        self.clip_strip.set_clips(self.clips, self.clip_i)
        self.sync_trim()

    def load_clip(self, clip: dict):
        path, length = clip["path"], clip["length"]
        info = {"fps": clip["fps"]}
        self.src, self.length = path, length
        # self.file_label.setText(f"{path.name}  ·  {length:.1f} s")
        self.file_label.setText(f"{path.name}  ·  {length:.2f} s")
        digits = editor.TRIM_DECIMALS
        step = frame_step(info["fps"])
        for spin in (self.start_spin, self.end_spin):
            spin.blockSignals(True)
            # spin.setRange(0, round(length, 1))
            spin.setRange(0, round(length, digits))
            spin.setSingleStep(step)
        # self.start_spin.setValue(0)
        # self.end_spin.setValue(round(length, 1))
        # self.end_spin.setValue(round(length, digits))
        self.start_spin.setValue(clip["start"])
        self.end_spin.setValue(clip["end"])
        for spin in (self.start_spin, self.end_spin):
            spin.blockSignals(False)
        # self.timeline.set_length(round(length, 1))
        self.timeline.set_length(round(length, digits))
        self.timeline.set_range(clip["start"], clip["end"])
        # self.frames, self.scrub_t, self.last_moved = [], None, "start"
        self.frames, self.scrub_t, self.last_moved = clip.get("frames") or [], None, "start"
        self.file_ticket += 1
        # ticket, src = self.file_ticket, path
        # out = self.tmp / f"strip_{ticket}.png"
        #
        # def work():  # Hintergrund – KEINE Widgets anfassen!
        #     if editor.filmstrip(src, out, length):
        #         safe_emit(self.signals, "strip", str(out), ticket)
        #
        # threading.Thread(target=work, daemon=True).start()
        if clip["strip"] is not None:
            self.timeline.set_strip(clip["strip"], clip["strip_count"])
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
        self.last_moved, self.scrub_t = which, None
        self.timeline.set_range(self.start_spin.value(), self.end_spin.value())
        if 0 <= self.clip_i < len(self.clips):
            self.clips[self.clip_i]["start"] = self.start_spin.value()
            self.clips[self.clip_i]["end"] = self.end_spin.value()
            self.clip_strip.update()
        self.sync_trim()
        self.preview_timer.start()

    def timeline_moved(self, which: str, t: float):
        """🎞 Griff gezogen → Zahlenfeld (das prüft Mindestlänge und schiebt die Vorschau an)."""
        spin = self.start_spin if which == "start" else self.end_spin
        # spin.setValue(round(t, 1))
        spin.setValue(round(t, editor.TRIM_DECIMALS))

    def timeline_scrubbed(self, t: float):
        """🎞 Neben die Griffe geklickt → Bild an dieser Stelle zeigen."""
        if self.playing:
            self.stop_trim_play()
        self.scrub_t = t
        self.timeline.set_playhead(t)
        self.preview_timer.start()

    def on_strip(self, png: str, ticket: int):
        if ticket == self.file_ticket:
            self.timeline.set_strip(QPixmap(png), editor.STRIP_COUNT)

    def sync_trim(self):
        ready = self.src is not None and convert.ffmpeg() is not None
        for w in (self.start_spin, self.end_spin, self.trim_btn):
            w.setEnabled(ready)
        # self.trim_shrink.setVisible(self.src is not None and editor.is_gif(self.src))
        multi = len(self.clips) >= 2
        as_gif = bool(self.join_combo.currentData())
        if multi:
            self.trim_shrink.setVisible(as_gif)
        else:
            self.trim_shrink.setVisible(self.src is not None and editor.is_gif(self.src))
        for w in (self.join_out_label, self.join_combo, self.join_total):
            w.setVisible(multi)
        has = 0 <= self.clip_i < len(self.clips)
        self.clip_btns["left"].setEnabled(has and self.clip_i > 0)
        self.clip_btns["right"].setEnabled(has and self.clip_i < len(self.clips) - 1)
        self.clip_btns["remove"].setEnabled(has)
        self.trim_play.setEnabled(ready)
        self.timeline.setEnabled(self.src is not None)
        if self.src is not None:
            keep = self.end_spin.value() - self.start_spin.value()
            # self.trim_btn.setText(tr("edit_trim_start") + f"  ({self.length:.1f} → {keep:.1f} s)")
            self.trim_btn.setText(tr("edit_trim_start") + f"  ({self.length:.2f} → {keep:.2f} s)")
        else:
            self.trim_btn.setText(tr("edit_trim_start"))
        if multi:
            total = sum(c["end"] - c["start"] for c in self.clips)
            limit = editor.limit_s(as_gif)
            too_long = total > limit + 0.05
            self.join_total.setText(tr("edit_total", s=f"{total:.1f}", max=limit))
            self.join_total.setStyleSheet(f"color: {WARN_COLOR}; font-weight: bold;" if too_long else "")
            self.trim_btn.setText(tr("edit_join_start") + f"  ({len(self.clips)} · {total:.2f} s)")
            self.trim_btn.setEnabled(ready and not too_long)
            if too_long:
                self.trim_status.setText(tr("edit_too_long", max=limit))
                self.warned = True
            elif getattr(self, "warned", False):
                self.trim_status.clear()
                self.warned = False
        if convert.ffmpeg() is None:
            self.trim_status.setText(tr("conv_no_ffmpeg"))

    def load_previews(self):
        if self.src is None or self.playing:
            return
        self.preview_ticket += 1
        ticket, src = self.preview_ticket, self.src
        # Ende: ein Stück vor dem Schluss, sonst gibt es dort kein Bild mehr
        # times = {"start": self.start_spin.value(), "end": max(0.0, self.end_spin.value() - 0.05)}
        if self.scrub_t is not None:
            times = {"scrub": min(self.scrub_t, max(0.0, self.length - 0.05))}
        elif self.last_moved == "end":
            times = {"end": max(0.0, self.end_spin.value() - 0.05)}
        else:
            times = {"start": self.start_spin.value()}

        def work():  # Hintergrund – KEINE Widgets anfassen!
            for which, t in times.items():
                out = self.tmp / f"{which}_{ticket}.png"
                if editor.frame_png(src, t, out):
                    safe_emit(self.signals, "preview", which, str(out), ticket)

        threading.Thread(target=work, daemon=True).start()

    def on_preview(self, which: str, png: str, ticket: int):
        if ticket != self.preview_ticket or self.playing:
            return  # veraltet – die Zahlen haben sich inzwischen geändert
        # pic = self.start_pic if which == "start" else self.end_pic
        pic = self.big_pic
        pix = QPixmap(png)
        if not pix.isNull():
            pic.setPixmap(pix.scaled(pic.size(), Qt.AspectRatioMode.KeepAspectRatio,
                                     Qt.TransformationMode.SmoothTransformation))

    # ------------------------------------------------------------------ ✂ ▶ Abspielen
    def toggle_trim_play(self):
        """▶ nur den gewählten Teil in Schleife abspielen – ⏸ Stopp. Videos werden dafür einmal zum kleinen GIF."""
        if self.playing:
            self.stop_trim_play()
            return
        if self.src is None:
            return
        if len(self.clips) >= 2:
            self.play_all()
            return
        if self.frames:
            self.start_trim_play()
            return
        self.trim_play.setEnabled(False)
        self.trim_play.setText(tr("edit_busy"))
        ticket, src, length = self.file_ticket, self.src, self.length
        out = self.tmp / f"play_{ticket}.gif"

        def work():  # Hintergrund – KEINE Widgets anfassen!
            path = src
            if not editor.is_gif(src):
                info = editor.probe(src)
                fps = editor.trim_preview_fps(length)
                if not editor.preview_gif(src, out, editor.fit(info["w"], info["h"], BIG_W), fps, length + 1):
                    safe_emit(self.signals, "frames", [], ticket)
                    return
                path = out
            safe_emit(self.signals, "frames", load_frames(str(path)), ticket)

        threading.Thread(target=work, daemon=True).start()

    def on_frames(self, frames: list, ticket: int):
        self.trim_play.setEnabled(True)
        self.trim_play.setText(tr("edit_meme_play"))
        if ticket != self.file_ticket:
            return
        if not frames:
            self.trim_status.setText(tr("edit_failed"))
            return
        self.frames = frames
        if 0 <= self.clip_i < len(self.clips):
            self.clips[self.clip_i]["frames"] = frames
        self.start_trim_play()

    def frame_at(self, t: float) -> int:
        """Index des Bildes, das bei Sekunde t zu sehen ist."""
        index = 0
        for i, (_img, start) in enumerate(self.frames):
            if start <= t + 1e-6:
                index = i
            else:
                break
        return index

    def play_all(self):
        missing = [(c["id"], c["path"], c["length"]) for c in self.clips if c.get("frames") is None]
        if not missing:
            self.start_seq()
            return
        self.trim_play.setEnabled(False)
        self.trim_play.setText(tr("edit_busy"))
        self.seq_ticket += 1
        ticket = self.seq_ticket

        def work():  # Hintergrund – KEINE Widgets anfassen!
            for cid, src, length in missing:
                path = src
                if not editor.is_gif(src):
                    out = self.tmp / f"play_c{cid}.gif"
                    try:
                        info = editor.probe(src)
                    except Exception:  # noqa: BLE001
                        continue
                    if not editor.preview_gif(src, out, editor.fit(info["w"], info["h"], BIG_W),
                                              editor.trim_preview_fps(length), length + 1):
                        continue
                    path = out
                safe_emit(self.signals, "seq_frames", cid, load_frames(str(path)), ticket)
            safe_emit(self.signals, "seq_frames", -1, [], ticket)

        threading.Thread(target=work, daemon=True).start()

    def on_seq_frames(self, cid: int, frames: list, ticket: int):
        if ticket != self.seq_ticket:
            return
        if cid >= 0:
            for clip in self.clips:
                if clip["id"] == cid:
                    clip["frames"] = frames
            return
        self.trim_play.setEnabled(True)
        self.trim_play.setText(tr("edit_meme_play"))
        self.start_seq()

    def start_seq(self):
        order = [c for c in self.clips if c.get("frames")]
        if not order:
            self.trim_status.setText(tr("edit_failed"))
            return
        self.seq, self.seq_pos = order, 0
        self.playing = True
        self.trim_play.setText(tr("edit_meme_stop"))
        self.enter_seq_clip(0)
        if self.playing:
            self.show_frame()

    def enter_seq_clip(self, pos: int):
        clip = self.seq[pos]
        if clip not in self.clips:
            self.stop_trim_play()
            return
        self.clip_i = self.clips.index(clip)
        self.src, self.length = clip["path"], clip["length"]
        self.frames = clip["frames"]
        self.file_label.setText(f"{clip['name']}  ·  {clip['length']:.2f} s")
        for spin, value in ((self.start_spin, clip["start"]), (self.end_spin, clip["end"])):
            spin.blockSignals(True)
            spin.setRange(0, round(clip["length"], editor.TRIM_DECIMALS))
            spin.setValue(value)
            spin.blockSignals(False)
        self.timeline.set_length(round(clip["length"], editor.TRIM_DECIMALS))
        self.timeline.set_range(clip["start"], clip["end"])
        if clip["strip"] is not None:
            self.timeline.set_strip(clip["strip"], clip["strip_count"])
        self.clip_strip.set_clips(self.clips, self.clip_i)
        self.frame_i = self.frame_at(clip["start"])

    def next_seq_frame(self):
        clip = self.seq[self.seq_pos]
        self.frame_i += 1
        if self.frame_i >= len(self.frames) or self.frames[self.frame_i][1] >= clip["end"]:
            # self.seq_pos = (self.seq_pos + 1) % len(self.seq)
            if self.seq_pos + 1 >= len(self.seq):
                self.stop_trim_play()
                return
            self.seq_pos += 1
            self.enter_seq_clip(self.seq_pos)
            if not self.playing:
                return
        self.show_frame()

    def start_trim_play(self):
        self.seq = None
        self.playing = True
        self.trim_play.setText(tr("edit_meme_stop"))
        self.frame_i = self.frame_at(self.start_spin.value())
        self.show_frame()

    def next_frame(self):
        if not self.playing or not self.frames:
            return
        if self.seq is not None:
            self.next_seq_frame()
            return
        self.frame_i += 1
        end = self.end_spin.value()
        if self.frame_i >= len(self.frames) or self.frames[self.frame_i][1] >= end:
            self.frame_i = self.frame_at(self.start_spin.value())  # Schleife: zurück zum Anfang
        self.show_frame()

    def show_frame(self):
        img, t = self.frames[self.frame_i]
        self.big_pic.setPixmap(QPixmap.fromImage(img).scaled(self.big_pic.size(), Qt.AspectRatioMode.KeepAspectRatio,
                                                             Qt.TransformationMode.SmoothTransformation))
        self.timeline.set_playhead(t)
        nxt = self.frames[self.frame_i + 1][1] if self.frame_i + 1 < len(self.frames) else t + 0.1
        self.play_timer.start(max(10, round((nxt - t) * 1000)))

    def stop_trim_play(self):
        if not self.playing:
            return
        self.playing = False
        self.seq = None
        self.play_timer.stop()
        self.trim_play.setText(tr("edit_meme_play"))
        self.timeline.set_playhead(None)
        self.load_previews()

    def start_trim(self):
        if len(self.clips) >= 2:
            self.start_join()
            return
        if self.src is None or not self.src.is_file():
            return
        src, start, end = self.src, self.start_spin.value(), self.end_spin.value()
        shrink = self.shrink_mb() if self.trim_shrink.isChecked() else None
        self.trim_btn.setEnabled(False)
        self.trim_status.setText(tr("edit_busy"))

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                safe_emit(self.signals, "done", "trim", editor.trim(src, start, end, shrink))
            except Exception as e:  # noqa: BLE001
                safe_emit(self.signals, "failed", "trim", str(e))

        threading.Thread(target=work, daemon=True).start()

    def start_join(self):
        clips = [c for c in self.clips if c["path"].is_file()]
        if len(clips) < 2:
            return
        files = [c["path"] for c in clips]
        cuts = [(c["start"], c["end"]) for c in clips]
        as_gif = bool(self.join_combo.currentData())
        shrink = self.shrink_mb() if as_gif and self.trim_shrink.isChecked() else None
        fps, side = int(self.cfg.get("conv_fps", 12)), int(self.cfg.get("conv_side", 480))
        self.trim_btn.setEnabled(False)
        self.trim_status.setText(tr("edit_busy"))

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                safe_emit(self.signals, "done", "merge", editor.merge(files, as_gif, fps, side, shrink, cuts))
            except editor.TooLong as e:
                safe_emit(self.signals, "failed", "merge", tr("edit_too_long", max=e.args[1]))
            except Exception as e:  # noqa: BLE001
                safe_emit(self.signals, "failed", "merge", str(e))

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
                safe_emit(self.signals, "done", "merge", editor.merge(files, as_gif, fps, side, shrink))
            except editor.TooLong as e:
                safe_emit(self.signals, "failed", "merge", tr("edit_too_long", max=e.args[1]))
            except Exception as e:  # noqa: BLE001
                safe_emit(self.signals, "failed", "merge", str(e))

        threading.Thread(target=work, daemon=True).start()

    # ------------------------------------------------------------------ Ergebnis
    def shrink_mb(self) -> int:
        return int(self.cfg.get("conv_target_mb", 10))

    def on_done(self, kind: str, res: dict):
        text = tr("conv_done", name=Path(res["path"]).name, mb=f"{res['size'] / 1e6:.1f}")
        # if kind == "trim":
        if kind in ("trim", "merge"):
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
        # if kind == "trim":
        if kind in ("trim", "merge"):
            self.trim_status.setText(text)
            self.sync_trim()
        else:
            self.merge_status.setText(text)
            self.sync_merge()

    def save(self, key: str, value):
        self.cfg[key] = value
        config.save(self.cfg)
