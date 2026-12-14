# 🖼 Galerie – Erklärung / Explanation

## Deutsch

Port von `UI/ui/pages/gallery_page.py`. Zwei Unterseiten (`GalleryState.page`: 0 = Raster, 1 = große Ansicht) plus drei Fenster über der Seite (Info, Nachfrage, ⚙ Ordner).

### Slint
- `app/ui/pages/gallery_state.slint` – Structs `GalleryTile`, `GalleryRow` (Monats-Trenner oder eine Kachel-Reihe), `GalleryFolder`, `GalleryShareTarget` und `global GalleryState` (alle Werte + Callbacks). `edit-requested(string)` = ✂ Bearbeiten.
- `gallery.slint` – `GalleryPage`: ruft beim Anlegen `opened()` (= neu einlesen), zeigt Raster oder Ansicht und die Fenster.
- `gallery_grid.slint` – Kopf (Titel, 🔍 Größe-Slider 120–400, Aktualisieren, ⚙), Hinweis, Filterleiste (Alle/Text/QR/Bild/GIF-VID, ☑ Auswählen bzw. Anzahl · Alle · 🏷 Typ ▾ · 🗑 Löschen (n) · Abbrechen), `ListView` mit Reihen (nur sichtbare Reihen werden gebaut; jede meldet `row-shown(i)` → Vorschaubilder laden), Spaltenzahl aus der Breite → `set-columns`.
- `gallery_viewer.slint` – Kopf (← Zurück, Name · n / gesamt · Monat, Öffnen), ‹ Foto ›, Knopfleiste (Kopieren, Teilen ▾ mit Popup, Hochladen/Link kopieren, 🗜 nur GIF, ✂ nur GIF/Video, Info, Löschen, ↻ Upload prüfen nur mit Link), Rückmeldung, Link-Kasten. Tasten ← → Esc.
- `gallery_dialogs.slint` – `InfoDialog` (Aufnahme, Auflösung, Größe, Pfad, 3 Tag-Knöpfe, Status, ↻ Neu erkennen), `ConfirmDialog` (Löschen ja/nein, Komprimieren / mit Backup / Abbrechen), `FoldersDialog` (Foto-Ordner + weitere Ordner, Unterordner, Ändern, Entfernen, ＋ Hinzufügen).
- `gallery_widgets.slint` – `GalleryLook` (Kachel-Hintergrund #14161c wie Python), `BarButton`, `ActionButton`, `ArrowButton`, `PlayBadge` (▶ bei Videos), `Tile` (roter Rahmen + ✓ im Auswahl-Modus), `MonthHeader`, `Toast`, `Overlay`, `MenuItem`.

### Rust (`app/src/pages/gallery.rs` + `gallery/`)
- `gallery.rs` – `setup` (echte Ordner; in Tests leerer Ordner + Temp-tags.json), `setup_with(window, source, tags_file)` (Quelle als Parameter, z. B. Testordner), Callbacks verbinden, `on_edit(path)` (schreibt nur ins Log – Editor muss noch angeschlossen werden). Test `gallery_shots` baut einen Temp-Ordner mit Bildern/GIF/Video und macht Screenshots.
- `state.rs` – `Gallery` (der ganze Zustand, lebt in `thread_local STATE`), `with` (Zugriff; ist er belegt, später per Timer), `background` (Arbeit im Thread, Ergebnis zurück in den UI-Thread), `notify` (Rückmeldung 3 s), `tr`/`tr_args`, `save_ui` (nur bei echter Quelle).
- `grid.rs` – `scan`/`scan_folder`, `filtered` (Tag-Filter), `layout` (Monats-Trenner + Reihen je Spaltenzahl), `tile_label` (Tag-Symbole + Name), `refresh`, `rebuild`, Auswahl-Modus (`tile_clicked`, `check_all`, `set_type_checked`, `delete_checked` → Papierkorb im Thread), `apply_thumb` (Slider, 250 ms warten, `thumb_size` speichern), `on_tagged`.
- `thumbs.rs` – Vorschaubilder: `render` (mit `image` verkleinert; Video = verstecktes Vorschau-PNG), Hintergrund-Thread mit Stapel (zuletzt sichtbare Reihen zuerst), Cache (max. 2500, Schlüssel Pfad+Änderungszeit+Größe), `row_shown`.
- `viewer.rs` – `show_photo` (sofort Vorschau aus Cache, dann volles Bild im Thread, max. 2560 px), GIF: alle Bilder mit `GifDecoder` dekodieren (max. 1280 px, Speichergrenze 768 MB) und per `slint::Timer` abspielen; `step`, `show_grid`, `sync_viewer` (Upload-/Link-/GIF-Knöpfe).
- `photo_actions.rs` – Kopieren, Teilen (Ziele im Thread), Hochladen (`actions::upload`), Upload prüfen, 🗜 Komprimieren (`gifshrink::compress`, Nachfrage mit/ohne Backup), Löschen, Nachfrage-Fenster (`ask`, `confirm_answer`), extern öffnen (`xdg-open`).
- `uploads.rs` – `is_online` (prüft den Bild-Link per `curl`, 404 oder Umleitung auf /404 = gelöscht), `forget` (Eintrag aus uploads.json).
- `info.rs` – Info-Daten (`photo_taken` aus dem Dateinamen, sonst Änderungszeit), Tags anzeigen/umschalten (manuell), ↻ neu erkennen.
- `tagger.rs` – Bild-Erkennung im Hintergrund wie Python-`Tagger`: VR-Fotos (PNG in picture/ bzw. Foto-Ordner, nicht bei „Nur Foto/GIF“) ohne Eintrag; wartet bis das PNG fertig ist; `vr_type` (in VR gewählt = manuell) sonst `tags::classify` mit QR + OCR-Zeilen aus dem Übersetzungs-Cache (keine eigene OCR).
- `folders.rs` – `FolderList` (ui.json `gallery_folders`, `gallery_main_subfolders`), Ordner-Auswahl mit `rfd` im Thread.

### Texte
Alle Texte gibt es schon in `base.json`; `app/texts/gallery.json` ist leer.

## English

Port of `gallery_page.py`: grid (filters, size slider, select mode with type/delete, month headers, lazy background thumbnails via `ListView` + `row-shown`), viewer (‹ ›, keys, copy/share/upload/check/compress/edit/info/delete, link panel, animated GIFs via `GifDecoder` + `slint::Timer`), dialogs (info with tags, confirm, gallery folders). State lives in `Gallery` (`state.rs`, thread-local); background work uses `background()`. Tests: logic unit tests per module and `gallery_shots` (temp folder via `setup_with`). ✂ Edit only logs (`on_edit`) – needs wiring to the editor. Tag detection uses QR + cached OCR lines only.

## Kacheln ohne Kasten / Tiles without box

**Deutsch:** `Tile` (`gallery_widgets.slint`) hat keinen eigenen Hintergrund mehr – nur Bild + Name. Rahmen (Akzentfarbe, 2 px, Radius 8 px) nur bei Hover oder für die zuletzt angeklickte Kachel (`GalleryState.last-tile`, wird in `gallery_grid.slint` beim Klick gesetzt, im Auswahl-Modus aus). Wie `QListWidget::item:hover/:selected` in Python. Shot `gallery_*` zeigt Kachel 1 markiert.

**English:** `Tile` no longer draws its own background – just image + name. A frame (accent, 2 px, radius 8 px) only on hover or for the last clicked tile (`GalleryState.last-tile`, set on click in `gallery_grid.slint`, off in select mode). Matches `QListWidget::item:hover/:selected` in Python. The `gallery_*` shot shows tile 1 framed.
