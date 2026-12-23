# Main-Seite / Main page (Rust + Slint)

DE: Port von `UI/ui/pages/main_page.py`, `main_translation.py`, `main_history.py`, `main_install.py`, `main_live.py`.
EN: Port of the same Python files.

## Slint
| Datei / File | Was / What |
|---|---|
| `app/ui/pages/main_state.slint` | `global MainState` (alle Werte + Callbacks der Seite / all page state + callbacks), Structs `MainQr`, `MainHistoryRow`, `MainThumb` |
| `app/ui/pages/main.slint` | `MainPage`: Kopf (⬆ + Version), Status-Karte (Layer, Fotos, 📁, 🔧, 🗑, Log mit ✕), Foto-Karte, 🕘 Verlauf, So geht's, Overlays (🖼 Auswahl, ⓘ Info, Entfernen-Frage, ❗ Layer veraltet). Re-exportiert `MainState`. |
| `app/ui/pages/main_translation.slint` | `TranslationPanel`: 🎞/🎬, ↻, Übersetzen, 🎥 (aus), Von/Nach/Dienst/Modell/Aufgabe, Letzte KI, Status, 📋, Text, QR-Links, ▸ Erkannter Text, Korrigiert übersetzen |
| `app/ui/pages/main_parts.slint` | Kleine Bausteine / small widgets: `IconButton`, `DangerButton`, `WarnDot`, `LinkText`, `Overlay` |

## Rust (`app/src/pages/main_page.rs` + `main_page/`)
| Datei / File | Was / What |
|---|---|
| `main_page.rs` | `setup()`: legt `Main` im thread_local an, verbindet alle Callbacks (`wire`), startet 1-s-Timer (`Main::poll`). `hold_app_lock()` (aus `lock.rs`) für `app.rs`. Screenshot-Tests. |
| `ctl.rs` | `Main` = ganzer Zustand. `refresh` (Status, Fotos zählen, gezeigtes Foto, nicht fertige PNG → 250 ms später nochmal), `poll` (neue Fotos, ui.json/layer.json geändert, Sprache geändert, Lens), Installieren/Entfernen, Ordner, 📁/🖼/ⓘ, Erkennung auto/manuell, Verlauf, Update-Prüfung (`start`). |
| `translation.rs` | Übersetzungs-Panel: Dropdowns füllen/ändern, `update_translation` / `start_translation` (Cache → sonst Worker), Fortschritt, Ergebnis (`on_translated`: Verlauf, Letzte KI, OSC/Datei, Panel-Öffnen-Datei, Ersatz-Dienst-Hinweis), korrigierten Text übersetzen, QR (Thread), Kopieren. |
| `live.rs` | 🔁 Lens: `live/live.png` neuer? → lesen + übersetzen (nur „Übersetzen“), nach 3×Intervall (min. 10 s) ohne neues Bild zurück zum Foto. |
| `work.rs` | Hintergrund-Thread: hält die OCR-Engine (1 min ohne Arbeit → entladen), Aufträge Foto / Text / Lens mit `viewshot_core::tr` (wie `daemon/src/app.rs`), Lens schreibt Overlay. Ergebnisse per `invoke_from_event_loop`. |
| `choices.rs` | Reine Funktionen: Sprachen, Dienste (mit Überschriften, ⭐ Favoriten), Aufgaben (🤖 Auto · 1×, 📷), Modelle (+ ✏ Anderes), Dauer-Liste, `set_main`, „Letzte KI“-Text, Cache-Treffer. |
| `install.rs` | `detect(bases, package_dir, share_dirs)` → AppImage (`lib/<layer>.so`) / Quellcode (`scripts/install-layer.sh`) / Paket (`/usr/lib/linuxvr-viewshot`). `run_script` (Ausgabe gestreamt), `build_progress` (cargo-% + Log säubern), `uninstall_user_layer`. |
| `service.rs` | ⚙ Hintergrund-Dienst wie `core/daemon.py`: Binary + onnxruntime + Modelle nach `~/.local/lib/linuxvr-viewshot`, systemd-Units, `systemctl --user`. |
| `lock.rs` | `app.lock` per `flock` (std `File::try_lock`), 40 × 50 ms versuchen. |
| `history.rs` | `history.json` laden/hinzufügen (keine Doppelten, Limit)/leeren, Listenzeile. |
| `photos.rs` | VR-Fotos (neueste zuerst), PNG fertig?, Bild laden/verkleinern, Info (Datum, Größe, MB). |

## Nicht möglich / Not possible
- 🎥 Desktop-GIF, 🖥 Fenster-Setup, 🪟: brauchen PipeWire/Portal → Knöpfe aus + Hinweis.
- ⧉ Übersetzung/Verlauf in eigenem Fenster: braucht ein weiteres exportiertes Fenster in `app.slint`.
- Tooltips (Qt) gibt es in Slint nicht.

## 🎥 Desktop-GIF · 🖥 Fenster-Setup · 🪟 (jetzt da / now available)
DE:
- Der Punkt „🎥/🖥/🪟 nicht möglich“ oben gilt nicht mehr. Die Rust-App startet dafür den **Python-Helfer** als Unterprozess – genau wie der Dienst (`daemon/src/stream.rs`): `python3 UI/main.py --stream-rec` (🎥) bzw. `… --stream-rec --setup` (🖥). Portal-Fensterwahl, gst/ffmpeg-Aufnahme und GIF-Umwandlung sind damit 1:1 wie in Python. An Python wurde nichts geändert (die Flags gab es schon).
- Helfer finden (`viewshot_core::stream::helper_command`): erst `UI/main.py` in den Suchordnern (Ordner der .exe + aktueller Ordner und ihre Eltern, dazu `/usr/share/linuxvr-viewshot`, `/usr/lib/linuxvr-viewshot`), sonst der Befehl aus `app_command.json` (schreibt die Python-App bei jedem Start). Nichts gefunden → Hinweis `main_stream_no_helper`.
- `app/src/pages/main_page/stream.rs`: `stream_toggle` (Start oder „stop“ an stdin = ⏹), `stream_setup`, `stream_forget` (🪟 = `stream_token` löschen → `stream_forgot`). Ein Thread liest die JSON-Zeilen des Helfers (`stream::parse` + `stream::state_of`) und schickt sie per `slint::invoke_from_event_loop` an `Main::stream_report`. Prozess zu → `stream_finished`; wurde etwas gespeichert (Meldung „✔ …“), wird die Galerie neu geladen (`GalleryState.refresh`) – wie `on_desktop_shot` in Python.
- `sync_stream`: Knopf-Text = Label des Helfers während er läuft (blauer `SendButton`), sonst „🎥 Desktop-GIF aufnehmen“. Meldung darunter nur im Zustand idle/prepare, sonst `stream_hint` (wie `sync_stream` in Python). 🖥-Knopf: „✔ Fenster-Setup“ (normal) wenn `stream_token` da ist, sonst „🖥 Fenster-Setup“ blau; 🖥 und 🪟 sind aus, solange aufgenommen wird.
- Slint: `MainState.stream-busy`, `stream-setup-text`, `stream-setup-done`, Callbacks `stream-toggle`, `stream-setup`, `stream-forget`. 🖥 sitzt in der Status-Zeile rechts neben 📁.
- **Update:** Der Helfer ist jetzt Rust – `viewshot-daemon --stream-rec [--setup]` (`daemon/src/stream_rec.rs`), gleiche JSON-Zeilen. `stream::helper_command` nimmt ihn zuerst, Python nur noch als letzte Möglichkeit; `main_stream_no_helper` nennt jetzt den Dienst. / The helper is Rust now (`viewshot-daemon --stream-rec`), Python is only the last fallback.

EN:
- The "🎥/🖥/🪟 not possible" item above is obsolete. The Rust app now runs the **Python helper** as a subprocess, exactly like the daemon (`daemon/src/stream.rs`): `python3 UI/main.py --stream-rec` (🎥) or `… --stream-rec --setup` (🖥). Portal window picking, gst/ffmpeg recording and GIF conversion are therefore identical to Python. No Python change was needed (the flags already existed).
- Finding the helper (`viewshot_core::stream::helper_command`): first `UI/main.py` in the search folders (exe folder + current folder and their parents, plus `/usr/share/linuxvr-viewshot`, `/usr/lib/linuxvr-viewshot`), otherwise the command from `app_command.json` (written by the Python app on every start). Nothing found → hint `main_stream_no_helper`.
- `app/src/pages/main_page/stream.rs`: `stream_toggle` (start, or "stop" to stdin = ⏹), `stream_setup`, `stream_forget` (🪟 = delete `stream_token` → `stream_forgot`). A thread reads the helper's JSON lines (`stream::parse` + `stream::state_of`) and hands them to `Main::stream_report` via `slint::invoke_from_event_loop`. Process ends → `stream_finished`; if something was saved (message "✔ …") the gallery is reloaded (`GalleryState.refresh`) – like `on_desktop_shot` in Python.
- `sync_stream`: button text = helper label while running (blue `SendButton`), otherwise "🎥 Record desktop GIF". Message below only in idle/prepare, otherwise `stream_hint` (like Python's `sync_stream`). 🖥 button: "✔ Window setup" (plain) when `stream_token` exists, otherwise "🖥 Window setup" in blue; 🖥 and 🪟 are disabled while recording.
- Slint: `MainState.stream-busy`, `stream-setup-text`, `stream-setup-done`, callbacks `stream-toggle`, `stream-setup`, `stream-forget`. 🖥 sits in the status row right of 📁.

## ⧉ Eigene Fenster · Tooltips · 👋 Willkommen (jetzt da / now available)
DE:
- Der Punkt „⧉ … braucht ein weiteres Fenster“ und „Tooltips gibt es nicht“ oben gilt nicht mehr.
- ⧉ **Übersetzung / Verlauf in eigenem Fenster** wie `UI/ui/panel_window.py`: `app/ui/pages/main_popout.slint` = `PopWindow` (zweites Slint-Fenster, in `app.slint` exportiert) zeigt `TranslationPanel` bzw. `HistoryList`. Im Hauptfenster steht dann `tr_popped_out` / `history_popped_out` + „⧉ Zurück ins Hauptfenster“ (`MainState.tr-popped`, `history-popped`). Fenster schließen (✕) = zurück.
- Slint-Globals gehören zu **einem** Fenster – das zweite Fenster hat ein eigenes `MainState`. Darum spiegelt `app/src/pages/main_page/popout.rs` alle 100 ms die Werte vom Hauptfenster ins Zweitfenster (`sync`, Makro `mirror!`: nur geänderte Werte werden gesetzt; Sprache + Design gleich mit). Klicks im Zweitfenster gehen an die Callbacks des Hauptfensters (`forward`/`forward1`), vorher werden die Dropdown-Nummern zurückkopiert (`back`). Verlauf ausgeschaltet → Verlaufsfenster geht zu. Hauptfenster zu → alle Zweitfenster zu (`dock_all`).
- `HistoryCard` ist aufgeteilt: `HistoryList` (Liste + 🗑) kann ins Zweitfenster, Kopf mit Hinweis + ⧉ bleibt.
- **Tooltips:** Slint 1.19 hat ein eingebautes `Tooltip`-Element (erscheint nach 0,5 s beim Darüberfahren). `TipBox` in `app/ui/widgets.slint` ist der Inhalt im App-Design. `LinkButton`, `SendButton` und `IconButton` haben `tip: "…"` – gleiche Texte wie `setToolTip` in Python (📁 🖼 ⓘ, Erkennung, 🎞, ⧉, ↻, 🎥, Dauer, 🪟, Modell, 📋, ✕, 🖥 Fenster-Setup, ⬆, Verlaufszeilen; außerdem 🧭 Tour, Galerie-⚙, ⟲/⟳ im Meme-Editor, ⓘ beim Desktop-Screenshot).
- 👋 **Willkommen + 🗂 Sortier-Frage** (`app/src/welcome.rs`, statt `tour::maybe_offer` in `app::run`) – gleiche Reihenfolge und Schlüssel wie `UI/ui/welcome.py` + `sort_dialog.py`:
  - `welcome_done` fehlt: `folder_sort_asked = true` (ganz neu → nichts zu sortieren), dann `welcome_1` [Weiter, English, Deutsch, Français – Sprachknopf zeigt das Fenster neu in der Sprache] → nur wenn der Layer fehlt/veraltet ist (`main_page::needs_install`) `welcome_2` [Jetzt installieren → Main + `MainState.install`, Später] → Tour-Frage (`tour_asked = true`; Ja → `welcome_done`, Tour startet) → sonst `welcome_3` [OK] → `welcome_done`, Optionen → Tab Übersetzung.
  - `welcome_done` gesetzt: einmal `folder_sort_asked` (nur wenn lose Dateien da sind: `sort_question` [Jetzt sortieren, Später] → Ergebnis `sort_done`/`sort_skipped`), dazu wie bisher `tour::maybe_offer`.
  - Die Fenster sind ein gemeinsames Overlay im Hauptfenster: `app/ui/prompt.slint` (`Prompt` + `PromptOverlay`, erster Knopf blau = Standard), `app/src/prompt.rs` (`ask(…, then)` mit Warteschlange – kommt eine zweite Frage, wartet sie, bis die erste beantwortet ist).

EN:
- The "⧉ needs another window" and "no tooltips" items above are obsolete.
- ⧉ **Translation / history in their own window** like `UI/ui/panel_window.py`: `PopWindow` (`main_popout.slint`, second exported Slint window) shows `TranslationPanel` or `HistoryList`; the main window shows a placeholder + "⧉ Back to main window". Closing the window docks it again.
- Slint globals belong to one window, so `popout.rs` mirrors the main window's `MainState` into the pop-out every 100 ms (`mirror!` sets only changed values, language + theme too) and forwards the pop-out's callbacks to the main window (dropdown indices are copied back first). History switched off → its window closes; main window closed → all pop-outs close.
- **Tooltips:** Slint 1.19's built-in `Tooltip` element with `TipBox` content; `LinkButton`/`SendButton`/`IconButton` got a `tip` property, using the same texts as Python's `setToolTip`.
- 👋 **Welcome + 🗂 sort question** (`welcome.rs`) in the same order and with the same `ui.json` keys as Python (`welcome_done`, `folder_sort_asked`, `tour_asked`). The dialogs are one shared overlay (`prompt.slint`, `prompt.rs` with a queue).
- Not testable here: real second OS window, tooltip popups and window close (no desktop in the test container) – the headless tests render the pop-out content and the dialogs.
