# 🔄 Converter – Erklärung / Explanation

## Deutsch

Seite „Converter / Compression“ (Python: `UI/ui/pages/converter_page.py`). Zwei Karten:
🎬 Video → GIF (ffmpeg, danach auf Wunsch 🗜 unter eine Zielgröße) und 🗜 GIF komprimieren (ein oder mehrere GIFs).

### Slint
- `app/ui/pages/converter_state.slint` – `struct PickItem` (eine Kachel im Galerie-Wähler) und `global ConverterState`: alle Werte der Seite (Auswahllisten, gewählte Indizes, Video-Name, Anzahl/Namen der GIFs, Status-Texte, „läuft gerade“) und alle Callbacks. Lebt weiter, auch wenn die Seite beim Umschalten neu gebaut wird.
- `app/ui/pages/converter.slint` – `ConverterPage` mit `VideoCard`, `GifCard` und der Fußzeile (Hinweis + 📁 Foto-Ordner). Reicht `ConverterState` an `app.slint` weiter. Auswahllisten binden `current-index` an den Global, `selected` → `choose(key, index)`. Beide Zielgrößen-Listen (Video und GIF) zeigen denselben Wert `conv_target_mb`.
- `app/ui/pages/converter_picker.slint` – `ConverterPicker`: „🖼 Aus der Galerie …“ als Fenster über der Seite (abgedunkelter Hintergrund). Kachel-Raster (`PickTile`, 160 px Vorschau, Spaltenzahl aus der Breite). Video: ein Klick wählt. GIFs: anklicken = Nummer (Reihenfolge), nochmal = raus, „✔ Übernehmen (n)“.

### Rust
- `app/src/pages/converter.rs`
  - `setup` – Einstellungen laden, Callbacks verbinden, ffmpeg prüfen.
  - `load_settings` – `conv_fps`, `conv_side`, `conv_max_s`, `conv_shrink`, `conv_target_mb`, `conv_backup` aus ui.json (Standard wie Python: 12, 480, 15, an, 10, an).
  - `save` – ein Wert sofort in ui.json (`settings::update_file`).
  - `sync_ffmpeg` – ohne ffmpeg Knopf aus + Hinweis `conv_no_ffmpeg`.
  - `pick_video` / `pick_gifs` – Dateidialog (rfd) im Thread, Start im Foto-Ordner.
  - `set_video` / `set_gifs` – Auswahl merken (`CHOSEN`), Anzeige setzen.
  - `clicked` / `take_picked` – Antworten aus dem Galerie-Wähler.
  - `start_convert` – `convert::video_to_gif` im Thread, Ergebnis/Fehler als Text zurück.
  - `start_compress` – `work::compress_all` im Thread, Fortschritt „Komprimiere i/n“ live.
  - `open_folder` – öffnet `gif_vid/convert/` (wird angelegt).
- `app/src/pages/converter/work.rs` – Logik ohne UI (getestet): Auswahllisten ↔ Werte (`choices`, `labels`, `index_of`, `value_at`), `gallery_media` (nur passende Endungen, höchstens 300), `names_preview` (erste 3 Namen + „ …“), `compress_all` (zu kleine überspringen, Rest mit `gifshrink::compress`), Status-Texte (`converted_text`, `shrunk_text`, Fehlertexte).
- `app/src/pages/converter/picker.rs` – Galerie-Wähler: `open` (Galerie im Thread durchsuchen, Kacheln füllen, Vorschaubilder nacheinander laden; `GENERATION` verwirft alte Ergebnisse), `close`, `toggle` (Klick-Reihenfolge), `picked`, `path_at`, `display_name` (ohne „ViewShot_“).

### Texte
Alle Texte gibt es schon in `base.json`; `app/texts/converter.json` ist leer.

## English

Page "Converter / Compression" (Python: `converter_page.py`). Two cards: 🎬 Video → GIF (ffmpeg, then optional 🗜 to a target size) and 🗜 Compress GIF (one or more GIFs).

- `converter_state.slint` – `PickItem` struct + `ConverterState` global (all page state and callbacks; survives page switches).
- `converter.slint` – `ConverterPage`: video card, GIF card, footer (hint + 📁 photo folder). Both target-size combos share `conv_target_mb`.
- `converter_picker.slint` – in-page "From the gallery" picker overlay: tile grid; single click picks a video; for GIFs clicks number them in order, "✔ Use (n)" takes them.
- `converter.rs` – `setup` wiring, settings load/save (ui.json), ffmpeg check, file dialogs (rfd, in a thread), convert/compress in threads with live status.
- `converter/work.rs` – UI-free logic (unit tested): choice ↔ value mapping, gallery media filter (max 300), name preview, `compress_all`, status texts.
- `converter/picker.rs` – picker model: scan gallery in a thread, load 160 px thumbnails one by one (stale results dropped via `GENERATION`), click order toggle, picked paths.
