# Optionen → 📸 Shot + 🥽 VR / Options → 📸 Shot + 🥽 VR

## Deutsch

Beide Tabs speichern in `layer.json` – immer nur EINEN Schlüssel, frisch geladen (wie `save_layer` / `layer_config.update` in Python), damit Änderungen aus dem VR-Panel nicht überschrieben werden. Jede Sekunde wird `layer.json` neu gelesen (wie `watch()` in Python): wurde in VR etwas geändert, ziehen die Regler nach.

| Datei | Was |
|---|---|
| `app/ui/pages/options_shot.slint` | Shot-Tab: Karten 🎞 GIF (GIF/VID, Länge, Bilder/s, ♾, 🎬 teilen, 🎯, 📌, ✂), ⏺ Aufnahme-Anzeige (◀ ▲ ▼ ▶ ⟲), Erkennung & Tasten, Symbol-Position, 📐, Rahmengröße, Auge, Ausnahmen, 🖥 Desktop-Screenshot. Global `OptionsShotState`. |
| `app/ui/pages/options_vr.slint` | VR-Tab: 🪟 Panel (Anker, Deckkraft, Größe, Bearbeiten, ⟲, 🔘 Knopf, Knopf-Größe, Farbe), 🔁 Lens, 🥽 Overlay. Global `OptionsVrState`. |
| `app/ui/pages/options_shot_vr_widgets.slint` | Kleine Bausteine: `Radio`, `SliderRow` (Text – Regler – Wert), `ValueText`, `RowLabel`, `Swatch` (Farbkreis), `InfoBox`. |
| `app/src/pages/options/shot.rs` | `setup` (Callbacks + 1-s-Timer), `apply` (layer.json → Global), `with_app` / `without` (Ausnahmen-Liste), `eye_text` (Text unter dem Augen-Regler). |
| `app/src/pages/options/shot/layer.rs` | Gemeinsam für beide Tabs: `choices` / `index` / `choice` (Dropdown ↔ Wert), `changes` (Auslöser und Typ-Taste nie gleich), `nudge` (⏺ verschieben, ±40 cm, Schritt 2 cm), `set` / `write` (einzelne Schlüssel speichern), `Watcher` (merkt Datei-Änderungen, Timer). |
| `app/src/pages/options/shot/desktop.rs` | 🖥 Desktop-Screenshot: Haken (speichert `desktop_shot` in ui.json), fehlendes `spectacle` → Arch: pacman im Terminal, sonst Befehl im Info-Kasten; ⓘ zeigt die Erklärung. Neu: Tastenkürzel übers GlobalShortcuts-Portal (`desktop_shot::run_shortcut` im Thread, *Ändern* → `desktop-change`, Taste → Spectacle → Galerie neu). |
| `app/src/pages/options/vr.rs` | `setup`, `apply`, `apply_sizes` (Größe aus `panel_pose.json` / `button_pose.json`), `reset_position` (beide Dateien löschen → Layer legt sie neu an, auch bei anderem Anker), `normalize_hex` (Farbe `#rgb` / `#rrggbb`). Overlay aus → `overlay::clear()`. |
| `app/texts/options_shot_vr.json` | Neue Texte: `rec_format`, `desktop_shot_no_portal`. |

Noch nicht möglich: Das globale Tastenkürzel für 🖥 braucht D-Bus (XDG-Portal) – der Haken wird gespeichert, ein Hinweis erklärt das. Statt Farb-Dialog gibt es 7 Farbkreise + Hex-Feld (Enter).

## English

Both tabs write `layer.json` – always ONE key, freshly loaded (like Python's `save_layer` / `layer_config.update`), so changes made in the VR panel are never overwritten. `layer.json` is re-read every second (Python `watch()`), so the controls follow changes made in VR.

| File | What |
|---|---|
| `app/ui/pages/options_shot.slint` | Shot tab cards: 🎞 GIF (GIF/VID, length, fps, ♾, 🎬 split, 🎯, 📌, ✂), ⏺ recording display (◀ ▲ ▼ ▶ ⟲), detection & buttons, icon position, 📐, frame size, eye, exceptions, 🖥 desktop screenshot. Global `OptionsShotState`. |
| `app/ui/pages/options_vr.slint` | VR tab: 🪟 panel (anchor, opacity, size, edit, ⟲, 🔘 button, button size, colour), 🔁 Lens, 🥽 overlay. Global `OptionsVrState`. |
| `app/ui/pages/options_shot_vr_widgets.slint` | Small parts: `Radio`, `SliderRow`, `ValueText`, `RowLabel`, `Swatch`, `InfoBox`. |
| `app/src/pages/options/shot.rs` | `setup` (callbacks + 1 s timer), `apply` (layer.json → global), `with_app` / `without` (exception list), `eye_text`. |
| `app/src/pages/options/shot/layer.rs` | Shared by both tabs: `choices` / `index` / `choice`, `changes` (shutter ≠ type button), `nudge`, `set` / `write`, `Watcher`. |
| `app/src/pages/options/shot/desktop.rs` | 🖥 desktop screenshot box (saves `desktop_shot` in ui.json), missing `spectacle` → pacman in a terminal on Arch, otherwise the command in an info box; ⓘ shows the explanation. New: shortcut via the GlobalShortcuts portal (`desktop_shot::run_shortcut` in a thread, *Change* → `desktop-change`, key → Spectacle → gallery refresh). |
| `app/src/pages/options/vr.rs` | `setup`, `apply`, `apply_sizes` (from `panel_pose.json` / `button_pose.json`), `reset_position`, `normalize_hex`. Overlay off → `overlay::clear()`. |
| `app/texts/options_shot_vr.json` | New texts: `rec_format`, `desktop_shot_no_portal`. |

Not possible yet: the 🖥 global shortcut needs D-Bus (XDG portal) – the box is saved and a hint explains it. Instead of a colour dialog: 7 colour dots + a hex field (Enter).

## Runde Radio-Knöpfe + eigene Farbe / Rounded radios + custom colour

### Deutsch
- `Radio` (options_shot_vr_widgets.slint) sieht jetzt wie die `CheckBox` aus: 20 px Kreis, 1 px Rand, ausgewählt = blau gefüllt mit weißem Punkt, Text 15 px.
- VR-Tab → Knopf-Farbe: neben Farbpunkten und Hex-Feld gibt es „🎨 Eigene Farbe“ (`panel_button_custom`). Öffnet unter der Zeile `ColorPicker`: Sättigung/Helligkeit-Feld, Farbton-Leiste, Vorschau, Hex-Feld (Enter übernimmt), OK / Abbrechen.
- Zustand in `OptionsVrState`: `picker-open`, `picker-hue/-sat/-val`, `picker-hex`; Callbacks `picker-start` (aktuelle Farbe → HSV), `picker-changed` (HSV → Hex), `picker-hex-entered` (Hex → HSV), `picker-ok` (speichert `panel_button_color` in layer.json, wie die Farbpunkte).
- Umrechnung in `src/pages/options/vr/color.rs` (`hsv_to_hex`, `hex_to_hsv`, mit Test).

### English
- `Radio` now matches the `CheckBox`: 20 px circle, 1 px border, checked = filled blue with a white dot, 15 px text.
- VR tab → button colour: next to the dots and the hex field there is "🎨 Custom colour". It opens `ColorPicker` below the row: saturation/value square, hue bar, preview, hex field (Enter applies), OK / Cancel.
- State in `OptionsVrState`: `picker-open`, `picker-hue/-sat/-val`, `picker-hex`; callbacks `picker-start`, `picker-changed`, `picker-hex-entered`, `picker-ok` (saves `panel_button_color` to layer.json, same as the presets).
- Conversion in `src/pages/options/vr/color.rs` (`hsv_to_hex`, `hex_to_hsv`, tested).
