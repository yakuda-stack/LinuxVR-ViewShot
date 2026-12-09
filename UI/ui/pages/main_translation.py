"""
ui/pages/main_translation.py – Main-Seite: 🌐 Übersetzung neben dem Foto
(Dienst/Sprache/KI-Aufgabe, erkannter Text, ⧉ eigenes Fenster, Hintergrund-Übersetzung).
"""

import html
import threading
from pathlib import Path

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import (QComboBox, QGridLayout, QHBoxLayout, QLabel,
                             QPlainTextEdit, QPushButton, QTextBrowser, QVBoxLayout)

from core import llm_translator as llm
from core import clipboard, config, layer_config, ocr, output, qr, stream_cam, translation
from core.i18n import tr
from ui.panel_window import PanelWindow
from ui.widgets import fill_methods, select_data


class TranslationMixin:
    """Teil von MainPage (wird dort mit eingemischt)."""

    # ------------------------------------------------------------------
    # Übersetzung des letzten Fotos (rechts neben dem Bild)
    # ------------------------------------------------------------------
    def build_translation_panel(self) -> QVBoxLayout:
        col = QVBoxLayout()
        col.setSpacing(8)
        head = QHBoxLayout()
        title = QLabel("🌐  " + tr("translation"))
        title.setObjectName("cardtitle")
        head.addWidget(title)
        # 🎞 GIF / 🎬 VID: was beim Halten des Auslösers aufgenommen wird
        self.rec_btn = QPushButton()
        self.rec_btn.setObjectName("linkbtn")
        self.rec_btn.setToolTip(tr("rec_mode_tip"))
        self.rec_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.rec_btn.setFixedHeight(36)
        self.rec_btn.setMinimumWidth(88)
        self.rec_btn.clicked.connect(self.toggle_rec)
        head.addWidget(self.rec_btn)
        self.layer_changed.connect(self.sync_rec_btn)
        self.sync_rec_btn()
        head.addStretch()
        # ⧉ Übersetzung in eigenes Fenster (in VR: eigenes Panel, frei platzierbar)
        self.popout_btn = QPushButton("⧉")
        self.popout_btn.setObjectName("linkbtn")
        self.popout_btn.setToolTip(tr("tr_popout"))
        self.popout_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.popout_btn.setFixedSize(52, 36)
        self.popout_btn.setStyleSheet("font-size: 20px; padding: 0;")
        self.popout_btn.clicked.connect(self.toggle_popout)
        head.addWidget(self.popout_btn)
        # ↻ nochmal senden (ohne gespeichertes Ergebnis) – z. B. wenn die KI Unsinn schrieb
        self.refresh_btn = QPushButton("↻")
        self.refresh_btn.setObjectName("linkbtn")
        self.refresh_btn.setToolTip(tr("tr_refresh"))
        self.refresh_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.refresh_btn.setFixedSize(52, 36)
        self.refresh_btn.setStyleSheet("font-size: 20px; padding: 0;")
        self.refresh_btn.clicked.connect(lambda: self.start_translation(force=True))
        head.addWidget(self.refresh_btn)
        self.translate_btn = QPushButton(tr("translate_btn"))
        self.translate_btn.setObjectName("sendbtn")
        self.translate_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.translate_btn.setMinimumHeight(36)
        self.translate_btn.clicked.connect(lambda: self.start_translation(force=True))
        head.addWidget(self.translate_btn)
        col.addLayout(head)

        # 🎥 Desktop-GIF: Streamkamera / Spiel-Fenster aufnehmen (core/stream_cam.py) · Dauer · 🪟 neu wählen
        stream_row = QHBoxLayout()
        self.stream_btn = QPushButton()
        self.stream_btn.setObjectName("linkbtn")
        self.stream_btn.setToolTip(tr("stream_tip"))
        self.stream_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.stream_btn.setMinimumHeight(36)
        self.stream_btn.clicked.connect(stream_cam.recorder().toggle)
        stream_row.addWidget(self.stream_btn)
        self.stream_limit_combo = QComboBox()
        self.stream_limit_combo.setToolTip(tr("stream_limit"))
        self.stream_limit_combo.currentIndexChanged.connect(lambda _: self.stream_limit_changed())
        stream_row.addWidget(self.stream_limit_combo)
        self.stream_window_btn = QPushButton("🪟")
        self.stream_window_btn.setObjectName("linkbtn")
        self.stream_window_btn.setToolTip(tr("stream_rechoose"))
        self.stream_window_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.stream_window_btn.setFixedSize(52, 36)
        self.stream_window_btn.clicked.connect(self.stream_forget_window)
        stream_row.addWidget(self.stream_window_btn)
        stream_row.addStretch()
        col.addLayout(stream_row)
        self.stream_msg = QLabel()  # eigene Zeile darunter – die Meldungen sind für neben den Knöpfen zu lang
        self.stream_msg.setObjectName("dim")
        self.stream_msg.setWordWrap(True)
        col.addWidget(self.stream_msg)
        stream_cam.recorder().changed.connect(self.sync_stream)
        self.layer_changed.connect(self.sync_stream)  # ♾ in VR ein-/ausgeschaltet
        self.sync_stream()

        # Von / Nach / Dienst – die Einstellungen des Dienstes (Keys, Server …)
        # kommen aus Optionen → Übersetzung
        from ui.pages.options_page import language_combo  # gleiche Sprachliste wie dort
        self.src_combo = language_combo(with_auto=True)
        self.dst_combo = language_combo(with_auto=False)
        self.method_combo = QComboBox()
        self.fill_method_combo()

        # Zeile 1:  Von [Automatisch ▾]  →  [Deutsch ▾]
        # Zeile 2:  Dienst [Lingva ▾]
        grid = QGridLayout()
        grid.setHorizontalSpacing(8)
        grid.addWidget(QLabel(tr("tr_from")), 0, 0)
        lang_row = QHBoxLayout()
        lang_row.addWidget(self.src_combo, 1)
        arrow = QLabel("→")
        arrow.setObjectName("cardtitle")
        lang_row.addWidget(arrow)
        lang_row.addWidget(self.dst_combo, 1)
        grid.addLayout(lang_row, 0, 1)
        grid.addWidget(QLabel(tr("tr_via")), 1, 0)
        # Dienst [Claude Code ▾] [sonnet ▾]  – Modell nur bei KI-Vorlagen sichtbar
        from ui.pages.options_page import model_combo
        service_row = QHBoxLayout()
        service_row.addWidget(self.method_combo, 1)
        self.model_combo = model_combo("", "", self.model_changed)
        self.model_combo.setMinimumWidth(150)
        self.model_combo.setToolTip(tr("tr_model"))
        service_row.addWidget(self.model_combo)
        grid.addLayout(service_row, 1, 1)
        # Aufgabe [Übersetzen ▾]  – nur bei KI: übersetzen / Kontext erklären / Frage beantworten
        self.mode_label = QLabel(tr("tr_task"))
        grid.addWidget(self.mode_label, 2, 0)
        self.mode_combo = QComboBox()  # Einträge: sync_model (🤖 Auto nur im Modus Automatisch)
        self.mode_combo.currentIndexChanged.connect(lambda _: self.mode_changed())
        grid.addWidget(self.mode_combo, 2, 1)
        # Letzte KI: wer hat die angezeigte Antwort geschrieben (bleibt bis zur nächsten)
        grid.addWidget(QLabel(tr("tr_last_ai")), 3, 0)
        self.last_ai_label = QLabel("–")
        self.last_ai_label.setObjectName("dim")
        grid.addWidget(self.last_ai_label, 3, 1)
        grid.setColumnStretch(1, 1)
        col.addLayout(grid)

        for combo, key in ((self.src_combo, "tr_source"), (self.dst_combo, "tr_target"),
                           (self.method_combo, "tr_method")):
            # k=key, c=combo: merkt sich die Werte DIESES Dropdowns
            combo.currentIndexChanged.connect(lambda _, k=key, c=combo: self.combo_changed(k, c))
        self.sync_combos()

        # Statuszeile links, 📋 Kopieren rechts (direkt über dem Übersetzungs-Feld)
        status_row = QHBoxLayout()
        self.tr_status = QLabel()
        self.tr_status.setObjectName("dim")
        self.tr_status.setWordWrap(True)
        status_row.addWidget(self.tr_status, 1)
        self.copy_btn = QPushButton("📋  " + tr("copy"))
        self.copy_btn.setObjectName("linkbtn")
        self.copy_btn.setToolTip(tr("tr_copy_tip"))
        self.copy_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.copy_btn.setMinimumHeight(36)
        self.copy_btn.clicked.connect(self.copy_translation)
        self.copy_btn.setEnabled(False)
        status_row.addWidget(self.copy_btn, alignment=Qt.AlignmentFlag.AlignBottom)
        col.addLayout(status_row)

        # Übersetzung groß (+ QR-Links), erkannter Text klein darunter
        self.tr_text = QTextBrowser()
        self.tr_text.setObjectName("translation")
        self.tr_text.setOpenLinks(False)  # Klicks selbst behandeln (on_link)
        self.tr_text.document().setDefaultStyleSheet(
            "a { color: #7fb0ea; text-decoration: underline; }")
        self.tr_text.anchorClicked.connect(self.on_link)
        col.addWidget(self.tr_text, 3)
        # "▸ Erkannter Text" – einklappbar, Standard zu (in VR am Handgelenk ist Platz knapp)
        self.ocr_title = QPushButton()
        self.ocr_title.setObjectName("foldbtn")
        self.ocr_title.setCursor(Qt.CursorShape.PointingHandCursor)
        self.ocr_title.setMinimumHeight(32)
        self.ocr_title.clicked.connect(self.toggle_ocr)
        col.addWidget(self.ocr_title, alignment=Qt.AlignmentFlag.AlignLeft)
        # selbst korrigierbar – falls die Texterkennung sich verlesen hat
        self.ocr_text = QPlainTextEdit()
        self.ocr_text.setPlaceholderText(tr("ocr_edit_hint"))
        self.ocr_text.textChanged.connect(self.ocr_edited)
        col.addWidget(self.ocr_text, 2)
        self.retranslate_btn = QPushButton("🌐  " + tr("ocr_retranslate"))
        self.retranslate_btn.setObjectName("sendbtn")
        self.retranslate_btn.setCursor(Qt.CursorShape.PointingHandCursor)
        self.retranslate_btn.setMinimumHeight(36)
        self.retranslate_btn.clicked.connect(self.translate_corrected)
        col.addWidget(self.retranslate_btn, alignment=Qt.AlignmentFlag.AlignRight)
        self.has_ocr_text = False
        self.ocr_dirty = False       # Text von Hand geändert, noch nicht übersetzt
        return col

    def fill_method_combo(self):
        """Nur eingerichtete Dienste (Key da / Programm installiert) anbieten."""
        self.method_combo.blockSignals(True)
        self.method_combo.clear()
        # gegliedert: ── Übersetzung ── / ── KI-Übersetzung ──
        # Maus drüber: bleibt der Text auf dem PC oder geht er ins Internet?
        fill_methods(self.method_combo, translation.menu_methods(self.cfg), translation.privacy_text)
        self.method_combo.blockSignals(False)

    def sync_combos(self):
        """Dropdowns an ui.json anpassen (z. B. nach Änderung in den Optionen)."""
        for combo, key in ((self.src_combo, "tr_source"), (self.dst_combo, "tr_target"),
                           (self.method_combo, "tr_method")):
            combo.blockSignals(True)  # sonst meldet das Setzen selbst "geändert"
            select_data(combo, self.cfg[key])
            combo.blockSignals(False)
        self.sync_model()

    def sync_model(self):
        """Modell-Dropdown passend zum Dienst (alle KIs: Claude Code / Gemini / ChatGPT /
        Bild-LLM / eigener Befehl mit {model} bzw. „ollama run …“)."""
        from ui.pages.options_page import fill_model_combo
        method = self.cfg["tr_method"]
        key = llm.MODEL_KEYS.get(method)
        if method == llm.METHOD_LLM_CUSTOM and not llm.custom_has_model(self.cfg):
            key = None  # Befehl ohne Modell → nichts zum Auswählen
        self.model_combo.setVisible(key is not None)
        # KI als Haupt-Dienst oder eigener Kontext-/Rätsel-Dienst – sonst gibt es nur „Übersetzen“
        modes = llm.MODES if llm.has_tasks(self.cfg) else [llm.MODE_TRANSLATE]
        self.mode_combo.blockSignals(True)
        self.mode_combo.clear()
        if translation.route_mode(self.cfg) == translation.ROUTE_AUTO:
            # 🤖 Auto – eine Aufgabe wählen gilt nur fürs aktuelle + nächste Foto (Haupt-KI irrt sich)
            self.mode_combo.addItem(tr("tr_mode_auto"), "")
            for mode in modes:
                self.mode_combo.addItem(tr("tr_mode_" + mode) + "  · 1×", mode)
            current = self.cfg.get("tr_auto_once") or ""
        else:
            for mode in modes:
                self.mode_combo.addItem(tr("tr_mode_" + mode), mode)
            current = self.cfg.get("tr_llm_mode") or llm.MODE_TRANSLATE
        self.mode_combo.addItem(tr("tr_mode_photo"), llm.MODE_PHOTO)
        if layer_config.photo_only():
            current = llm.MODE_PHOTO
        self.mode_combo.setCurrentIndex(max(0, self.mode_combo.findData(current)))
        self.mode_combo.blockSignals(False)
        if key is not None:
            fill_model_combo(self.model_combo, method, llm.model_of(method, self.cfg))

    def set_last_ai(self, method: str, task: str = ""):
        """„Letzte KI: Claude Code · ❓ Frage beantworten“ – bleibt stehen bis zur nächsten Antwort.
        Ohne Dienst (Foto ohne gespeicherte Angabe) → „–“, sonst stünde noch die KI vom vorigen Foto da."""
        if not method:
            self.last_ai_label.setText("–")
            return
        short = lambda t: t.split(" (")[0].removeprefix("KI: ").removeprefix("AI: ").removeprefix("IA : ")  # noqa: E731
        if llm.is_ollama(method, self.cfg):  # „(Ollama)“ würde short() abschneiden
            text = ("🖼 " if method == llm.METHOD_VISION else "") + "Ollama"
        else:
            text = short(tr("tr_m_" + method))
        model = llm.task_model_of(self.cfg, task or llm.MODE_TRANSLATE, method)  # 🧩 eigenes Modell der Aufgabe
        if model:
            text += f" ({model})"
        if task and task != llm.MODE_TRANSLATE:
            text += "  ·  " + short(tr("tr_mode_" + task))
        self.last_ai_label.setText(text)

    def last_task(self, used: str) -> str:
        """Aufgabe der eben fertigen Antwort (🤖 Auto: wie entschieden; Ersatz-Dienst: übersetzen)."""
        if used not in llm.planned_methods(self.cfg):
            return llm.MODE_TRANSLATE
        task = getattr(self, "auto_task", "") or translation.task_cfg(self.cfg)["tr_llm_mode"]
        return llm.MODE_TRANSLATE if task == llm.MODE_AUTO else task

    def photo_cfg(self, photo) -> dict:
        """Einstellungen mit der Aufgabe für DIESES Foto (🤖 Auto + einmal umgestellt → 1× zurück)."""
        cfg, changed = translation.photo_task_cfg(self.cfg, Path(photo).name if photo else "")
        if changed:
            config.save(self.cfg)
            self.sync_model()  # Aufgabe-Dropdown wieder auf 🤖 Auto
            self.settings_changed.emit()
        return cfg

    def mode_changed(self):
        """Aufgabe der KI geändert (Übersetzen / Kontext / Antworten) → neu fragen.
        Manuell: bleibt so. 🤖 Auto: gilt fürs aktuelle + nächste Foto, dann wieder Auto.
        📷 Nur Foto/GIF bleibt an, bis man hier selbst etwas anderes wählt."""
        mode = self.mode_combo.currentData()
        if mode == llm.MODE_PHOTO:
            layer_config.update("photo_only", True)
            self.layer_changed.emit()
            self.update_translation()
            return
        if layer_config.photo_only():
            layer_config.update("photo_only", False)
            self.layer_changed.emit()
            self.translate_btn.setEnabled(True)
            self.refresh_btn.setEnabled(True)
        if translation.route_mode(self.cfg) == translation.ROUTE_AUTO:
            self.cfg["tr_auto_once"] = mode or ""
            self.cfg["tr_auto_once_photo"] = self.last_photo.name if mode and self.last_photo else ""
            self.cfg["tr_auto_once_next"] = ""
        else:
            self.cfg["tr_llm_mode"] = mode
        config.save(self.cfg)
        self.settings_changed.emit()
        self.clear_translation()
        self.start_translation()

    def model_changed(self, model: str):
        key = llm.MODEL_KEYS.get(self.cfg["tr_method"])
        if key is None or not model or model == llm.model_of(self.cfg["tr_method"], self.cfg):
            return
        self.cfg[key] = model
        config.save(self.cfg)
        self.settings_changed.emit()
        self.clear_translation()
        self.start_translation()

    def combo_changed(self, key: str, combo: QComboBox):
        if combo.currentData() is None:
            return  # Überschrift (── KI-Übersetzung ──) – nicht wählbar
        if key == "tr_method":
            translation.set_main(self.cfg, combo.currentData())  # evtl. Aufgabe → Übersetzen
        else:
            self.cfg[key] = combo.currentData()
        config.save(self.cfg)
        if key == "tr_method":
            self.sync_model()
        self.settings_changed.emit()
        # direkt neu übersetzen (Cache wird benutzt, falls schon mal gemacht)
        self.clear_translation()
        self.start_translation()

    def toggle_rec(self):
        """🎞 GIF ↔ 🎬 VID – gilt sofort in VR (Layer liest layer.json neu)."""
        layer_config.toggle_rec_video()
        self.sync_rec_btn()
        self.layer_changed.emit()

    def sync_rec_btn(self):
        self.rec_btn.setText(layer_config.rec_label(layer_config.rec_video()))

    def sync_stream(self):
        """🎥 Knopf, Dauer und Meldung wie die Aufnahme gerade steht (auch nach Wahl in VR)."""
        rec = stream_cam.recorder()
        self.stream_btn.setText(rec.label())
        self.stream_btn.setObjectName("sendbtn" if rec.busy else "linkbtn")
        self.stream_btn.style().polish(self.stream_btn)
        self.stream_window_btn.setEnabled(not rec.busy)
        self.stream_limit_combo.blockSignals(True)
        wanted = stream_cam.limits()  # ♾ nur mit Endlos-Modus
        if [self.stream_limit_combo.itemData(i) for i in range(self.stream_limit_combo.count())] != list(wanted):
            self.stream_limit_combo.clear()
            for value in wanted:
                self.stream_limit_combo.addItem(stream_cam.limit_label(value), value)
        select_data(self.stream_limit_combo, stream_cam.limit_of(self.cfg))
        self.stream_limit_combo.blockSignals(False)
        show = rec.message and rec.state in (stream_cam.IDLE, stream_cam.PREPARE)
        self.stream_msg.setText(rec.message if show else tr("stream_hint"))
        self.sync_stream_setup()

    def sync_stream_setup(self):
        """🖥 Fenster-Setup-Knopf (Main, neben Foto-Ordner): blau hervorgehoben, solange kein Fenster gemerkt ist."""
        btn = getattr(self, "stream_setup_btn", None)  # die Status-Zeile entsteht erst nach der Übersetzung
        if btn is None:
            return
        done = stream_cam.has_window()
        btn.setText(("✔  " if done else "🖥  ") + tr("stream_setup"))
        btn.setObjectName("linkbtn" if done else "sendbtn")
        btn.style().polish(btn)
        btn.setEnabled(not stream_cam.recorder().busy)

    def stream_limit_changed(self):
        self.cfg["stream_limit"] = self.stream_limit_combo.currentData()
        config.save(self.cfg)

    def stream_forget_window(self):
        stream_cam.forget_window()
        self.stream_msg.setText(tr("stream_forgot"))
        self.sync_stream_setup()

    def on_options_changed(self):
        """Optionen → Übersetzung wurde geändert."""
        self.fill_method_combo()  # z. B. Key eingetragen → Dienst taucht auf
        self.sync_combos()
        self.sync_history()
        self.update_translation()

    def clear_translation(self):
        """Feld leeren (neues Foto / andere Einstellung). NICHT "Kein Text gefunden"
        zeigen – das weiß man erst, wenn die Texterkennung wirklich gelaufen ist."""
        self.tr_result = ""
        self.history_entry = None
        self.render_translation()
        self.set_ocr_text("")
        self.has_ocr_text = False
        self.sync_ocr()
        busy = self.translating is not None
        self.tr_status.setText("⏳  " + tr("translating") if busy else "")

    def show_translation(self, original: str, translated: str):
        self.tr_result = translated
        self.render_translation()
        self.set_ocr_text(original)
        has_text = bool(original or translated)  # Bild-LLM kann ohne OCR-Text übersetzen
        # Feld auch ohne erkannten Text zeigen – dann kann man den Text selbst eintippen
        self.has_ocr_text = True
        self.sync_ocr()
        self.tr_status.setText("" if has_text else tr("no_text"))

    # ------------------------------------------------------------------
    # Erkannten Text von Hand korrigieren → neu übersetzen
    # ------------------------------------------------------------------
    def set_ocr_text(self, text: str):
        self._setting_ocr = True
        self.ocr_text.setPlainText(text)
        self._setting_ocr = False
        self.ocr_dirty = False
        self.sync_ocr()

    def ocr_edited(self):
        if self._setting_ocr:
            return
        self.ocr_dirty = True
        self.sync_ocr()

    def translate_corrected(self):
        """Den (korrigierten) Text übersetzen statt nochmal das Foto zu lesen."""
        text = self.ocr_text.toPlainText().strip()
        if not text or self.translating is not None:
            return
        entry = self.history_entry
        photo = self.last_photo
        if entry is None and photo is not None:
            # fürs aktuelle Foto merken: ab jetzt gilt der korrigierte Text
            translation.set_ocr(photo, text)
            self.start_translation(force=True)
            return
        # Verlauf-Eintrag (Foto evtl. gelöscht): nur den Text übersetzen
        self.translating = "text"
        self.translate_btn.setEnabled(False)
        self.refresh_btn.setEnabled(False)
        self.tr_status.setText("⏳  " + tr("translating"))
        cfg = translation.task_cfg(self.cfg)
        errors = []

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                out, used = translation.translate_text_used(text, cfg, log=errors.append)
                self._text_translated.emit(text, out, "; ".join(errors), used)
            except Exception as e:  # noqa: BLE001
                self._text_translated.emit(text, "", "; ".join(errors) or str(e), "")

        threading.Thread(target=work, daemon=True).start()

    def on_text_translated(self, text: str, translated: str, error: str, used: str):
        self.translating = None
        self.translate_btn.setEnabled(True)
        self.refresh_btn.setEnabled(True)
        if not used:
            self.tr_status.setText(f"{tr('tr_failed')}: {error}")
            return
        photo = self.history_entry.get("photo", "") if self.history_entry else ""
        entry = self.history_entry
        self.show_translation(text, translated)
        self.set_last_ai(used, self.last_task(used))
        self.history_entry = entry  # bleibt im Verlauf-Modus
        self.add_history(photo, text, translated, used)

    def toggle_ocr(self):
        """▸/▾ Erkannter Text auf-/zuklappen (wird gemerkt)."""
        self.cfg["ocr_expanded"] = not self.cfg.get("ocr_expanded", False)
        config.save(self.cfg)
        self.sync_ocr()

    def sync_ocr(self):
        expanded = bool(self.cfg.get("ocr_expanded", False))
        self.ocr_title.setText(("▾  " if expanded else "▸  ") + tr("recognized"))
        self.ocr_title.setVisible(self.has_ocr_text)
        self.ocr_text.setVisible(self.has_ocr_text and expanded)
        self.retranslate_btn.setVisible(self.has_ocr_text and expanded and self.ocr_dirty)

    def copy_translation(self):
        """📋 Übersetzung/Antwort in die Zwischenablage (auch an den Desktop, falls WayVR)."""
        if self.tr_result:
            clipboard.set_text(self.tr_result)
            self.tr_status.setText(tr("tr_copied"))

    def render_translation(self):
        """Übersetzung + darunter die QR-Codes als anklickbare Links."""
        self.copy_btn.setEnabled(bool(self.tr_result))
        parts = []
        if self.tr_result:
            parts.append(html.escape(self.tr_result).replace("\n", "<br>"))
        codes = [] if self.history_entry is not None else self.qr_codes
        for i, text in enumerate(codes):
            label = html.escape(text)
            if qr.is_link(text):
                url = text if "://" in text else "https://" + text
                line = f'<a href="{html.escape(url, quote=True)}">{label}</a>'
            else:
                line = label
            # 📋 = kopieren (groß genug für den VR-Laser)
            line += f'&nbsp;&nbsp;<a href="copy:{i}">📋&nbsp;{html.escape(tr("copy"))}</a>'
            parts.append(f"🔳&nbsp;<b>{html.escape(tr('qr_in_text'))}:</b> {line}")
        self.tr_text.setHtml("<br><br>".join(parts))

    # ------------------------------------------------------------------
    # Übersetzung in eigenem Fenster (⧉) – schließen = zurück
    # ------------------------------------------------------------------
    def toggle_popout(self):
        if self.tr_window is None:
            self.popout_translation()
        else:
            self.dock_translation()

    def popout_translation(self):
        win = PanelWindow(self, tr("translation"), self.dock_translation)
        self.photo_row.removeWidget(self.tr_panel)
        win.layout().addWidget(self.tr_panel)
        self.tr_panel.show()
        self.tr_placeholder.show()
        self.popout_btn.setToolTip(tr("tr_dock"))
        self.tr_window = win
        win.show()

    def dock_translation(self):
        win, self.tr_window = self.tr_window, None
        if win is None:
            return
        win.layout().removeWidget(self.tr_panel)
        self.tr_placeholder.hide()
        # gleiche Stelle wie vorher: direkt neben das Foto
        self.photo_row.insertWidget(self.photo_row.indexOf(self.tr_placeholder), self.tr_panel, 1)
        self.tr_panel.show()
        self.popout_btn.setToolTip(tr("tr_popout"))
        win.docking = True
        win.close()
        win.deleteLater()

    def update_translation(self):
        """Aufgerufen bei neuem Foto oder geänderten Einstellungen."""
        self.clear_translation()
        photo = self.last_photo
        self.translate_btn.setEnabled(photo is not None)
        if layer_config.photo_only():
            self.translate_btn.setEnabled(False)
            self.refresh_btn.setEnabled(False)
            self.tr_status.setText(tr("tr_photo_only_status"))
            return
        if photo is None:
            return
        if not ocr.available():
            self.tr_status.setText(tr("ocr_missing", cmd=ocr.INSTALL_HINT))
            self.tr_status.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
            self.translate_btn.setEnabled(False)
            return
        hit = translation.cached(photo, self.photo_cfg(photo))
        if hit is not None:
            self.show_translation(*hit)
            self.set_last_ai(*(translation.last_ai(photo, self.photo_cfg(photo)) or ("", "")))
            # auch gespeicherte Ergebnisse in den Verlauf – sonst fehlen z. B. Fotos,
            # deren Text schon vorher gelesen/übersetzt wurde (doppelte fliegen raus)
            self.add_history(str(photo), hit[0], hit[1], self.cfg["tr_method"])
        elif self.cfg["tr_auto"]:
            self.start_translation()

    def start_translation(self, force: bool = False):
        photo = self.last_photo
        if photo is None or layer_config.photo_only():
            return
        self.history_entry = None  # zurück vom Verlauf zum aktuellen Foto
        if self.translating is not None:
            # läuft schon – on_translated fängt neues Foto / neue Einstellung ab
            self.tr_status.setText("⏳  " + tr("translating"))
            return
        hit = None if force else translation.cached(photo, self.photo_cfg(photo))
        if hit is not None:
            self.show_translation(*hit)
            self.set_last_ai(*(translation.last_ai(photo, self.photo_cfg(photo)) or ("", "")))
            # auch gespeicherte Ergebnisse in den Verlauf – sonst fehlen z. B. Fotos,
            # deren Text schon vorher gelesen/übersetzt wurde (doppelte fliegen raus)
            self.add_history(str(photo), hit[0], hit[1], self.cfg["tr_method"])
            return
        self.translating = photo
        self.translate_btn.setEnabled(False)
        self.refresh_btn.setEnabled(False)
        self.tr_status.setText("⏳  " + tr("translating"))
        cfg = self.photo_cfg(photo)
        self.translating_key = translation._key(cfg)  # mit welchen Einstellungen?
        errors = []

        def done(*result):
            try:
                self._translated.emit(*result)
            except RuntimeError:
                pass  # Fenster wurde inzwischen geschlossen

        def work():  # Hintergrund – KEINE Widgets anfassen!
            try:
                original, translated, used = translation.translate_photo(
                    photo, cfg, log=errors.append, force=force,
                    progress=lambda step, arg="": self._progress.emit(str(photo), step, arg))
                done(str(photo), original, translated, "; ".join(errors), used)
            except Exception as e:  # noqa: BLE001
                done(str(photo), "", "", "; ".join(errors) or str(e), "")

        threading.Thread(target=work, daemon=True).start()

    def on_progress(self, photo: str, step: str, arg: str):
        """Zeigt, was gerade passiert: Text lesen / auf Texterkennung warten / Dienst X."""
        if self.translating is None or Path(photo) != self.translating:
            return
        if step == "partial":
            # KI schreibt noch – bisherigen Text schon zeigen (Endergebnis ersetzt ihn)
            self.tr_text.setPlainText(arg)
            self.tr_text.verticalScrollBar().setValue(self.tr_text.verticalScrollBar().maximum())
            self.tr_status.setText("⏳  " + tr("tr_step_partial"))
            return
        if step == "service":
            text = tr("tr_step_service", name=tr("tr_m_" + arg))
        elif step == "classify":
            text = tr("tr_step_classify", name=tr("tr_m_" + arg))
        elif step == "auto":
            self.auto_task = arg  # 🤖 so hat Auto entschieden (Statuszeile danach)
            text = "🤖 → " + tr("tr_mode_" + arg)
        elif step == "retry":
            method, _, attempt = arg.rpartition(":")
            text = tr("tr_step_retry", name=tr("tr_m_" + method), n=attempt)
            self.tr_text.clear()  # halbe Antwort vom hängenden Versuch weg
        else:
            text = tr("tr_step_" + step)
        self.tr_status.setText("⏳  " + text)

    def on_translated(self, photo: str, original: str, translated: str, error: str, used: str):
        self.translating = None
        self.translate_btn.setEnabled(True)
        self.refresh_btn.setEnabled(True)
        if layer_config.photo_only():  # während des Übersetzens umgestellt → verwerfen
            self.update_translation()
            return
        if Path(photo) != self.last_photo:
            self.update_translation()  # inzwischen kam ein neueres Foto
            return
        if self.translating_key != translation._key(self.photo_cfg(Path(photo))):
            # während des Übersetzens wurde Von/Nach/Dienst geändert → nochmal
            self.start_translation()
            return
        if not used:  # alle Dienste ausgefallen
            self.tr_status.setText(f"{tr('tr_failed')}: {error}")
            return
        self.show_translation(original, translated)
        self.add_history(photo, original, translated, used)
        if translated:
            self.set_last_ai(used, self.last_task(used))
            output.publish(self.cfg, translated, original, "photo")  # 📡 OSC / 📄 Textdatei
            layer_config.request_panel_open()  # 🔘 Panel erst jetzt aufklappen (nicht schon beim Foto)
        if (translation.route_mode(self.cfg) == translation.ROUTE_AUTO and getattr(self, "auto_task", "")
                and translated):
            self.tr_status.setText(f"🤖 → {tr('tr_mode_' + self.auto_task)} · {tr('tr_m_' + used)}")
        elif translated and used != self.cfg["tr_method"]:
            # z. B. Manuell + „Kontext“ → Claude: zeigen, WARUM nicht der Main-Dienst dran war
            task = translation.task_cfg(self.cfg)["tr_llm_mode"]
            self.tr_status.setText(f"{tr('tr_mode_' + task)} · {tr('tr_m_' + used)}")
        self.auto_task = ""
        # Ersatz-Dienst (z. B. Lingva) hat übernommen → nur Bescheid sagen. Der Dienst wird
        # NIE automatisch umgestellt – was du eingestellt hast, bleibt fest.
        if used not in llm.planned_methods(self.cfg):
            self.tr_status.setText(tr("tr_fallback_once", failed=tr("tr_m_" + self.cfg["tr_method"]),
                                      used=tr("tr_m_" + used), error=error))

