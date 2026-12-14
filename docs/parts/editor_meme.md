# 🖼 Meme & Zuschneiden / Meme & crop (Editor, Karte 2)

## Deutsch

Port von `UI/ui/pages/editor_meme.py` (+ `core/editor.py` meme, `core/fonts.py`).

**Slint**
- `app/ui/pages/editor_meme_state.slint` – global `EditorMemeState` (alle Werte + Callbacks der Karte), Structs `MemePick` (Kachel im Galerie-Fenster) und `MemeSwatch` (Farbfeld im ⚙-Pop-up).
- `app/ui/pages/editor_meme.slint` – `EditorMeme` (die Karte in Python-Reihenfolge), `MemeView` (380 px Vorschau: zeigt das fertig gerechnete Bild, rechnet Maus-Koordinaten in Szenen-Pixel um, Ziehen / Mausrad / Doppelklick / Entf), `BarRow` (Text oben/unten + Aa-Feld + ⚙).
- `app/ui/pages/editor_meme_parts.slint` – `MiniButton` (Positions-Raster), `SizeBox` („Aa [3–40] %“), `Gear` (⚙ + Stil-Pop-up: Umrandung, Textfarbe, Randfarbe mit Auto, Dicke 0–30 %, Weich 0–60 %, Entfernen; eigene Farbe als `#rrggbb` oder `#aarrggbb`), `EditPopup` (Doppelklick = Text ändern), `PickerPopup` (🖼 Aus der Galerie).

**Rust** (`app/src/pages/editor/meme.rs` + `meme/`)
- `meme.rs` – `setup()`: lädt ui.json, baut die Schriften-Datenbank im Hintergrund, verbindet alle Callbacks. Zustand liegt in `thread_local MEME` (nur UI-Thread). Hintergrund-Arbeit (erstes Bild, ▶ Bilder, Galerie-Kacheln, ⬇ Schriften, Speichern) läuft in Threads, Ergebnis über `on_ui()` zurück. `schedule_tick()` spielt GIF/Video ab.
- `controller.rs` – `Meme`: alle Abläufe wie in `MemeCard` (open_file, rotate, enter/finish/reset_crop, play, text_typed, new_text, place, Stil-Pop-up, Maus, Speichern `save_job` → `SaveJob::run` → `viewshot_core::editor::meme`). `redraw()` rechnet die Vorschau neu.
- `scene.rs` – `Scene`: Bild-Größe, Rand (`Bar`), Rand-Texte, freie Texte/Bilder (`Item`) in Ausgabe-Pixeln; `relayout` (Rand wächst mit dem Text), `place` (Raster), `resize` (Mausrad, Mitte bleibt), `move_items` (neue Größe nach ⟳/✂).
- `source.rs` – `Source` (Datei, Drehung, ✂ `Cut`, Ausgabegröße, Namensendung _meme/_crop/_rot/_edit) und `CropFrame` (Rahmen mit 8 Pins + Verschieben).
- `text.rs` – `TextEngine` (cosmic-text): Schriftfamilien/Stile aus fontdb, `shape()` = Text umbrechen, Zeilen mittig, Glyphen als tiny-skia-Pfad (bunte Emojis als Bild).
- `draw.rs` – Malen mit tiny-skia: Text mit Umrandung (Strich mit runden Ecken) und weichem Schein (12 breiter werdende, fast durchsichtige Striche – wie Python), Bilder, Auswahl-Rahmen.
- `render.rs` – `overlay()` (Rand + Texte + Bilder), `overlay_image()` = durchsichtiges PNG in Ausgabegröße fürs Speichern; `preview()` = dasselbe verkleinert + Vorschaubild + Auswahl / ✂ Rahmen (gleicher Renderer → was du siehst, kommt raus); `picture()` dreht/schneidet/skaliert das Vorschaubild.
- `media.rs` – erstes Bild (Foto direkt, sonst ffmpeg), Bilder fürs Overlay (WebP/BMP über ffmpeg), GIF-Bilder fürs ▶ (Video → kleines GIF), Galerie-Liste + Kacheln.
- `fonts.rs` – ⬇ Weitere Schriften: Google-Fonts nach `~/.local/share/fonts/linuxvr-viewshot/` (per `curl`), danach `fc-cache`.
- `style.rs` – Farben (`Rgba`, Qt-Format `#aarrggbb`), `TextStyle` (wie in ui.json gespeichert), `Look` (Strichstärke/Weich in % der Schriftgröße).

Gespeicherte Einstellungen (ui.json): `meme_bar`, `meme_bar_color`, `meme_top_size`, `meme_bottom_size`, `meme_text_size`, `meme_font`, `meme_font_style`, `meme_top_style`, `meme_bottom_style`, `meme_text_style`.

## English

Port of `UI/ui/pages/editor_meme.py`.
- Slint: `editor_meme_state.slint` (global + structs), `editor_meme.slint` (card, preview with mouse handling, bar rows), `editor_meme_parts.slint` (place buttons, size box, ⚙ style popup, edit-text popup, gallery picker).
- Rust: `meme.rs` (setup, callback wiring, background threads, playback timer), `meme/controller.rs` (all card behaviour), `meme/scene.rs` (layout of bars/texts/images in output pixels), `meme/source.rs` (file, rotation, crop + crop frame with pins), `meme/text.rs` (cosmic-text shaping → glyph outline paths, font families/styles), `meme/draw.rs` + `meme/render.rs` (tiny-skia: outline + soft glow, overlay PNG for ffmpeg and the same renderer for the live preview), `meme/media.rs` (frames, images, gallery thumbnails), `meme/fonts.rs` (download free Google fonts with curl), `meme/style.rs` (colors and text styles).

## Schrift-Auswahl mit Vorschau / Font picker with preview

**Deutsch**
- `editor_meme_parts.slint` → `FontPicker` (erbt von `Rectangle`, wegen Slint-1.19.1-Absturz bei `PopupWindow` in Komponenten, die von eigenen Komponenten erben). Ersetzt die alte `ComboBox` für „Schrift“ in `editor_meme.slint` (alte Zeilen auskommentiert darüber).
- Feld zeigt den Namen der gewählten Schrift in genau dieser Schrift (`font-family`), wie `QFontComboBox` in Python. Klick öffnet ein `PopupWindow` mit `ListView` (höchstens 300 px hoch, scrollbar, virtualisiert – auch bei vielen Schriften schnell). Jeder Eintrag ist in seiner eigenen Schrift gezeichnet, Hover = abgerundete `Theme.button-hover`-Fläche, gewählter Eintrag = `Theme.nav-checked`. Beim Öffnen wird zur gewählten Schrift gescrollt.
- Gleiche Anbindung wie vorher: `model: EditorMemeState.fonts`, `current-index <=> EditorMemeState.font-index`, `selected(name)` → `EditorMemeState.font-changed(name)`. Rust-Seite unverändert.
- Test `meme_card_shots_and_save` (`meme.rs`) klickt per `click()` auf das Feld und speichert zusätzlich `editor_meme_de_dark.fonts.png` mit offener Liste.

**English**
- `FontPicker` in `editor_meme_parts.slint` (inherits `Rectangle` to avoid the Slint 1.19.1 PopupWindow crash) replaces the font `ComboBox` in `editor_meme.slint` (old lines kept commented out).
- The field renders the current font name in its own font; clicking opens a `PopupWindow` with a `ListView` (max 300 px, scrollable, virtualized), each row rendered with `font-family: <name>`, rounded hover highlight, selected row highlighted, scrolled to the current font on open.
- Same bindings/callback as before (`fonts`, `font-index`, `font-changed`), so the Rust side is unchanged.
- The meme shot test clicks the field and saves an extra `*.fonts.png` with the list open.
