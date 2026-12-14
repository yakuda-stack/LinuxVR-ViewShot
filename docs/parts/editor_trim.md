# ✂ Editor – Kürzen & Zusammenfügen / Trim & join

## Deutsch

Die Karte „✂ Kürzen & Zusammenfügen“ auf der Editor-Seite (Seite 3). Vorlage: `UI/ui/pages/editor_page.py` + `editor_timeline.py`.

### Slint
- `app/ui/pages/editor_trim_state.slint` – `struct TrimClip` (ein Block unten: Beschriftung, Filmstreifen, x/Breite in px) und `global EditorTrimState` (alle Werte + Callbacks; die Seite wird beim Seitenwechsel neu gebaut, darum liegt alles hier).
- `app/ui/pages/editor_trim_parts.slint`
  - `TimeField` – Zahlenfeld mit „s“ und ▲▼ (ein Bild weiter). Tippen ruft `type-time`; der Text vom Rust wird erst übernommen, wenn das Feld nicht mehr den Fokus hat.
  - `TrimTimeline` – Filmstreifen (12 Bildchen, mittig zugeschnitten, nicht gequetscht), abgedunkelte Teile, blaue Griffe, weißer Strich beim Abspielen. Griff ziehen → `set-time`, daneben klicken/ziehen → `scrub`.
  - `ClipBox` / `ClipRow` – die Clips unten (Breite nach behaltener Zeit), Klick = auswählen, ziehen = Reihenfolge (`clip-pressed`, `clip-dragged`), ＋ = `add-clips`. Die Breite der Zeile meldet `row-resized` an Rust, das die Kästen ausrechnet.
- `app/ui/pages/editor_trim.slint` – `EditorTrim`: die Karte in der Reihenfolge der Python-Version (Dateiname, große Vorschau 480×270, Timeline, ▶ + Anfang/Ende, Hinweis, Clips, Knöpfe + „Speichern als“ + Gesamtzeit (orange, wenn zu lang), 🗜-Häkchen, Kürzen/Zusammenfügen, 📁, Statuszeile).

### Rust (`app/src/pages/editor/`)
- `trim.rs` – `setup()` verbindet die Callbacks; `open_file(window, path)` ersetzt alle Clips durch eine Datei (für „✂ Bearbeiten“ in der Galerie). Dazu: Auswählen, Entfernen, Dateien wählen (rfd, im Thread), `add_paths` (ffprobe im Thread), Filmstreifen laden, `start_job` (Kürzen oder Zusammenfügen im Thread), `refresh` (Warnung „zu lang“, ffmpeg fehlt, dann alles in die Oberfläche).
- `trim/model.rs` – reine Logik: `Clip` (Anfang/Ende mit Mindestlänge 0,1 s, auf 0,01 s gerundet), `frame_step` (Pfeil = ein Bild), `parse_time` (auch Komma), `frame_at`, `boxes` (Breiten der Clip-Kästen), `drag_target` (Tauschen beim Ziehen über die Mitte des Nachbarn), `too_long`.
- `trim/state.rs` – `Trim`: Zustand der Karte (Clips, gewählter Clip, Vorschau, Abspielen, Ziehen, Ausgabe GIF/Video, Status).
- `trim/play.rs` – ▶ Abspielen: ein Clip läuft in Schleife zwischen Anfang und Ende; ab 2 Clips alle einmal nacheinander, dann Stopp. Videos werden einmal zu einem kleinen GIF (`preview_gif`). Außerdem die Vorschau (`load_preview`, 150 ms verzögert über `schedule_preview`).
- `trim/media.rs` – Hintergrund-Arbeit: GIF-Bilder mit Zeiten lesen (`load_frames`, höchstens 300 Bilder, 360 px breit), Filmstreifen, Einzelbild, Temp-Ordner.
- `trim/jobs.rs` – `ConvCfg` (conv_shrink, conv_target_mb, conv_fps, conv_side aus ui.json), `Job` (Kürzen/Zusammenfügen mit Schnitten), Meldungstexte, Dateiendungen, 📁 öffnen.
- `trim/view.rs` – schreibt `Trim` in `EditorTrimState` (`sync`, beim Abspielen nur `sync_frame`).
- `trim/tests.rs` – Bildschirmfotos (Seite 3) und Callback-Tests.

## English

The “✂ Trim & join” card of the Editor page (page 3). Reference: `UI/ui/pages/editor_page.py` + `editor_timeline.py`.

- Slint: `editor_trim_state.slint` (global `EditorTrimState`, struct `TrimClip`), `editor_trim_parts.slint` (`TimeField`, `TrimTimeline`, `ClipRow`), `editor_trim.slint` (component `EditorTrim`, card layout).
- `trim.rs` – entry `setup()`, public `open_file(window, path)` (replaces the clips with one file), callbacks, adding files, filmstrips, running trim/join in a thread, `refresh`.
- `trim/model.rs` – pure logic (time limits, frame step, parsing, clip box widths, drag reorder, length limit).
- `trim/state.rs` – the card state `Trim`.
- `trim/play.rs` – playback (single clip loops, 2+ clips play once in order then stop) and the debounced preview picture.
- `trim/media.rs` – GIF frame decoding, filmstrip, single frame, temp folder.
- `trim/jobs.rs` – converter settings, trim/join jobs, status texts, open folder.
- `trim/view.rs` – copies the state into the Slint global.
- `trim/tests.rs` – screenshots and callback tests.

## ＋-Menü und Galerie / ＋ menu and gallery

**Deutsch:** Der „＋“-Block in `ClipRow` öffnet ein kleines Popup (`add-menu`, direkt in `ClipRow`, das von `Rectangle` erbt – wegen des Slint-1.19.1-Fehlers) mit „🖼 Aus der Galerie …“ (`add-gallery`) und „📁 Aus Dateien …“ (`add-clips`, Datei-Dialog wie vorher). Unter „＋ Video“ gibt es zusätzlich den Knopf „🖼 Aus der Galerie …“. Die Galerie-Auswahl nutzt den Picker vom Converter (`converter_picker.slint`, `converter/picker.rs`, Mehrfachauswahl, GIF + Videos): `converter::open_for_trim` setzt `ConverterState.pick-for = "trim"`, `editor.slint` zeigt den Picker dann über der Editor-Seite; „Übernehmen“ ruft `trim::add_from_gallery` → `add_paths` (wie beim Datei-Dialog). `picker::close` setzt `pick-for` zurück. `EditorTrimState.add-menu-open` öffnet/schließt das Menü von außen (für die Test-Shots `trim_add_menu_*`, `trim_gallery_*`). Neuer Text: `edit_from_files` in `app/texts/editor_trim.json`.

**English:** The “＋” block in `ClipRow` opens a small popup (`add-menu`, directly inside `ClipRow`, which inherits `Rectangle` – Slint 1.19.1 bug) with “🖼 From the gallery …” (`add-gallery`) and “📁 From files …” (`add-clips`, file dialog as before). A “🖼 From the gallery …” button sits below “＋ Video”. Gallery picking reuses the converter picker (multi-select, GIF + videos): `converter::open_for_trim` sets `ConverterState.pick-for = "trim"`, `editor.slint` shows the picker over the editor page; “Use” calls `trim::add_from_gallery` → `add_paths` (same as the file dialog). `picker::close` resets `pick-for`. `EditorTrimState.add-menu-open` opens/closes the menu from outside (test shots `trim_add_menu_*`, `trim_gallery_*`). New text: `edit_from_files` in `app/texts/editor_trim.json`.
