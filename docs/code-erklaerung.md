# Code-Erklärung (Rust) / Code explanation (Rust)

Was wo im Rust-Code passiert – statt Kommentaren im Code.
What happens where in the Rust code – instead of comments in the code.

Plan / Schritte: [rust-port.md](rust-port.md)

---

## daemon/ – Hintergrund-Dienst + gemeinsame Bibliothek / background service + shared library

### daemon/Cargo.toml

- **DE:** Das Paket baut jetzt zwei Dinge: die Bibliothek `viewshot_core` (`src/lib.rs`) und das Programm `viewshot-daemon` (`src/main.rs`). Die neue Rust-Oberfläche nutzt später dieselbe Bibliothek – OCR, Übersetzung, Pfade, Einstellungen gibt es dann nur einmal.
- **EN:** The package now builds two things: the library `viewshot_core` (`src/lib.rs`) and the program `viewshot-daemon` (`src/main.rs`). The new Rust UI will use the same library later – OCR, translation, paths and settings exist only once.

### daemon/src/lib.rs

- **DE:** Nur die Liste aller Module mit `pub mod`. `pub` heißt: auch andere Crates (der Dienst, später die Oberfläche) dürfen sie benutzen.
- **EN:** Just the list of all modules with `pub mod`. `pub` means other crates (the service, later the UI) may use them.

| Modul / module | Was / what |
|---|---|
| `actions` | Kopieren, Teilen, Hochladen, Tags lesen / copy, share, upload, read tags |
| `app` | Hauptschleife des Dienstes: neues Foto → OCR → Übersetzung → Panel / main loop of the service |
| `convert` | 🔄 Converter: Video → GIF mit ffmpeg / video → GIF with ffmpeg |
| `app_update` | ⬆ Neue Version auf GitHub? / new version on GitHub? |
| `feedback` | 💬 Feedback / Bug melden: prüfen, Systeminfos, Logs, Senden ans Relay / check, system info, logs, send to the relay |
| `layer_install` | Layer aus AppImage/Paket nach ~/.local kopieren / copy the bundled layer |
| `pkginstall` | Systempaket per Knopf (pacman/dnf/apt/zypper + pkexec) / install a system package |
| `sort_folder` | 🗂 Foto-Ordner in picture/ und gif_vid/ aufräumen / tidy the photo folder |
| `terminal` | Befehl in einem Terminal-Fenster öffnen / open a command in a terminal |
| `desktop_shot` | 🖥 Desktop-Bereich mit Spectacle fotografieren / region screenshot via Spectacle |
| `qr` | 🔳 QR-Codes im Foto finden (rqrr) / find QR codes |
| `tags` | 📝🔳🖼 Bild-Erkennung + tags.json / photo tags |
| `editor` | ✂ Kürzen, 🔗 Zusammenfügen, 🖼 Meme, 🎞 Filmstreifen, ▶ Vorschau / trim, join, meme, film strip, preview |
| `gifshrink` | 🗜 GIF unter eine Größe bringen / shrink a GIF below a size |
| `i18n` | Texte DE/EN/FR aus `contract.json` / texts |
| `imgops` | Bild-Hilfen für OCR (zuschneiden, skalieren) / image helpers for OCR |
| `log` | Log-Datei `daemon.log` |
| `ocr` | Text lesen (ONNX-Modelle) / read text |
| `output` | 📤 Übersetzung per OSC / VRChat-Chatbox (`chatbox_message`, `/chatbox/input` an 127.0.0.1:9000, `,sTF` = Text sofort senden, ohne Ton, max. 144 Zeichen) / Datei ausgeben / send translation via OSC / VRChat chatbox (`/chatbox/input` to 127.0.0.1:9000, sent right away, no sound, max. 144 chars) / file |
| `overlay` | 🥽 Übersetzung über dem Original zeichnen / draw translation over the original |
| `panel` | 🪟 VR-Panel (Seiten, Knöpfe, Klicks) / VR panel |
| `paths` | Ordner und Dateien (Fotos, Config, State) / folders and files |
| `render` | Zeichnen mit tiny-skia + cosmic-text / drawing |
| `settings` | `ui.json` / `layer.json` lesen und einzelne Werte setzen / read settings, set single values |
| `stream` | 🎥 Desktop-GIF über den Helfer der App starten / start desktop GIF helper |
| `stream_rec` | 🎥 Aufnahme selbst (gst → ffmpeg → GIF/MP4), `viewshot-daemon --stream-rec` / the recording itself |
| `screencast` | ScreenCast-Portal: Fenster wählen, PipeWire-fd holen / pick the window, get the PipeWire fd |
| `portal` | gemeinsamer D-Bus-Teil (zbus) fürs Desktop-Portal / shared portal D-Bus code |
| `tr` | Übersetzung: Dienste, LLM, Bild-KI, Regeln / translation: services, LLM, vision, rules |

### daemon/src/main.rs

- **DE:** Die alten `mod …;`-Zeilen sind auskommentiert (die Module wohnen jetzt in `lib.rs`). Neu ist nur `use viewshot_core::{app, gifshrink, ocr};` – `main()` holt sich die drei Module, die es aufruft, aus der Bibliothek. Sonst ist `main()` unverändert.
- **EN:** The old `mod …;` lines are commented out (the modules live in `lib.rs` now). The only new line is `use viewshot_core::{app, gifshrink, ocr};` – `main()` takes the three modules it calls from the library. `main()` itself is unchanged.

### daemon/src/render.rs – `impl Default for Fonts`

- **DE:** `Fonts::new()` gab es schon. Weil `Fonts` jetzt aus einer Bibliothek kommt, verlangt clippy zusätzlich `Default` (Regel `new_without_default`). `default()` ruft einfach `new()` auf.
- **EN:** `Fonts::new()` already existed. Since `Fonts` now comes from a library, clippy also wants `Default` (rule `new_without_default`). `default()` just calls `new()`.


### daemon/src/convert.rs – 🔄 Converter (wie / like `UI/core/convert.py`)

- **DE:**
  - `which(name)` sucht ein Programm im `PATH` (wie `shutil.which`), `ffmpeg()` nutzt das für ffmpeg.
  - `gif_filter(fps, side)` baut den ffmpeg-Filter: Bilder/s → längste Seite höchstens `side` (nie vergrößern) → eigene 256-Farben-Palette. Der Text ist Zeichen für Zeichen derselbe wie in Python (Test `command_like_python`).
  - `command(…)` baut den ffmpeg-Aufruf. `-t` steht vor `-i`, damit ffmpeg nur so viel einliest.
  - `free_name(folder, stem, suffix)` → `name.gif`, sonst `name_1.gif`, `name_2.gif` …
  - `part_file(out)` → versteckte Hilfsdatei `.name.gif.part`, damit die Galerie kein halbes GIF zeigt.
  - `run_ffmpeg(cmd, out, tmp)` startet ffmpeg, benennt die fertige Datei um und räumt die Hilfsdatei immer weg. Bei Fehler kommt die letzte Zeile von ffmpeg als Text zurück.
  - `video_to_gif(…)` macht alles zusammen und komprimiert auf Wunsch danach (`gifshrink::compress`). Ergebnis: `Converted { path, size, shrunk }`. Ordner ohne Angabe: `paths::convert_dir()` (`gif_vid/convert/`).
  - Unterschied zu Python: noch kein Zeitlimit (Python: 600 s).
- **EN:**
  - `which(name)` finds a program in `PATH` (like `shutil.which`); `ffmpeg()` uses it.
  - `gif_filter(fps, side)` builds the ffmpeg filter: fps → longest side at most `side` (never upscale) → own 256-colour palette. Same string as Python, character for character (test `command_like_python`).
  - `command(…)` builds the ffmpeg call; `-t` comes before `-i` so ffmpeg only reads that much.
  - `free_name`, `part_file`, `run_ffmpeg`, `video_to_gif` – see above. Difference to Python: no time limit yet (Python: 600 s).

### daemon/src/editor.rs – ✂ Editor (wie / like `UI/core/editor.py`)

- **DE:**
  - **Befehle bauen** (ohne etwas auszuführen, darum gut testbar): `trim_command`, `merge_command`, `meme_command`, `filmstrip_command`. Der Test `commands_like_python` vergleicht sie mit den Befehlen der Python-Version – Wort für Wort gleich.
  - **Ausführen:** `trim(…)` → `<Name>_cut.gif/.mp4`, `merge(…)` → `Merge_<Datum>.gif/.mp4` (mit `cuts` = gekürzte Teile pro Clip), `meme(…)` → `<Name>_meme` bzw. `_crop`/`_rot`. Alle drei schreiben erst in `.name.part`, dann umbenennen, danach auf Wunsch 🗜 (`finish`). Ergebnis: `Converted` aus `convert.rs`.
  - Der letzte Wert `folder` ist neu gegenüber Python: `None` = `gif_vid/convert/` wie immer, sonst ein eigener Ordner (für Tests, ohne den Foto-Ordner zu verstellen).
  - **Fehler** als `EditError`: `NoFfmpeg`, `TooLong { total, limit }` (zusammen zu lang: GIF 60 s, Video 300 s), `TooShort` (kürzer als 0,1 s), `Failed(Text)`.
  - **Infos:** `probe(path)` fragt ffprobe → `Info { duration, w, h, fps }`. Das Lesen der Antwort steckt in `parse_probe(json)` (testbar ohne ffprobe). Gedrehte Handy-Videos (`rotation`): Breite und Höhe werden getauscht, wie in Python.
  - **Vorschau:** `frame_png` (ein Bild bei Sekunde t), `filmstrip` (12 Bildchen nebeneinander für die Timeline), `preview_gif` (Video als kleines GIF zum ▶ Abspielen), `trim_preview_fps`.
  - `fit(w, h, side)` → längste Seite höchstens `side`, gerade Zahlen (für H.264). `meme_size` nutzt das.
  - `fmt_g(x)` schreibt Zahlen wie Pythons `{x:g}` (z. B. `12`, `4.28571`), damit die ffmpeg-Befehle exakt gleich sind.
  - `rotate_filter` = `ROTATE_FILTERS` aus Python, `Crop { x, y, w, h }` = das `crop`-Tupel.
- **EN:**
  - **Building commands** (nothing runs, easy to test): `trim_command`, `merge_command`, `meme_command`, `filmstrip_command` – test `commands_like_python` checks them word for word against the Python version.
  - **Running:** `trim`, `merge` (with `cuts` per clip), `meme` – write `.name.part` first, rename, then optional 🗜 (`finish`). The extra last value `folder`: `None` = `gif_vid/convert/`, otherwise a folder of your own (used by tests).
  - **Errors:** `EditError` (`NoFfmpeg`, `TooLong`, `TooShort`, `Failed`). **Info:** `probe` / `parse_probe` → `Info`, rotated phone videos swap width and height. **Preview:** `frame_png`, `filmstrip`, `preview_gif`, `trim_preview_fps`. `fit`, `meme_size`, `fmt_g` (numbers like Python's `{x:g}`), `rotate_filter`, `Crop`.

### daemon/src/convert.rs – `Converted`

- **DE:** Hat jetzt `#[derive(Debug, Clone, PartialEq)]`, damit Tests Ergebnisse vergleichen können.
- **EN:** Now has `#[derive(Debug, Clone, PartialEq)]` so tests can compare results.

### daemon/src/sort_folder.rs – 🗂 aufräumen / tidy up (wie / like `UI/core/sort_folder.py`)

- **DE:** `target_in(datei, picture, gif_vid)` sagt, wohin eine Datei gehört: Fotos (png/jpg/jpeg/webp) → `picture/`, GIFs/Videos → `gif_vid/`, das versteckte Video-Vorschaubild `.X.mp4.png` mit zum Video. `.part`-Dateien, andere versteckte Dateien und Unterordner bleiben liegen. `pending_in(root)` listet, was verschoben würde, `sort_in(root)` verschiebt (nie überschreiben – gibt es den Namen schon, zählt es als `skipped`) und gibt `Counts { pictures, gif_vid, skipped }` zurück. `target_for`, `pending`, `sort_now` = dasselbe für den echten Foto-Ordner.
- **EN:** Same as the Python version: `target_in` decides where a file goes, `pending_in` lists, `sort_in` moves (never overwrites) and returns `Counts`. `target_for` / `pending` / `sort_now` use the real photo folder.

### daemon/src/app_update.rs – ⬆ Update-Prüfung / update check (wie / like `UI/core/app_update.py`)

- **DE:** `fetch_latest()` fragt GitHub einmal nach dem neuesten Release (6 s Zeitlimit, sonst `""` und eine Zeile ins Log). `parts("1.0.10")` → `[1, 0, 10]` (Zusätze wie `-alpha` zählen nicht), `is_newer(neu, jetzt)` vergleicht. `newer_version()` = alles zusammen → `Some("1.3.0")` oder `None`. Das Abfragen ohne das Fenster aufzuhalten (Thread) macht später die Oberfläche.
- **EN:** `fetch_latest()` asks GitHub once (6 s timeout), `parts` / `is_newer` compare versions, `newer_version()` puts it together. The UI will run it in a thread.

### daemon/src/feedback.rs – 💬 Feedback / Bug melden / send feedback (wie / like OSC-DreamChatbox `core/feedback.py`)

- **DE:** Kein Slint, nur Logik. Konstanten: `FEEDBACK_URL` (Cloudflare-Worker-Relay), `APP_HEADER` (`x-dcb-app: linuxvr-viewshot`), Grenzen (`MIN_TITLE` 3, `MAX_TITLE` 100, `MIN_TEXT` 10, `MAX_TEXT` 2000, `MAX_NAME` 40, `MAX_CONTACT` 100, `MAX_CONTACTS` 5, `MAX_LOGS` 60 000, `TIMEOUT_S` 15), `KINDS` (wish/feedback/bug/other), `CONTACT_TYPES`, `LOG_NAMES` (layer.log, daemon.log, stream.log). `check(kind, title, text)` → `Ok` oder `Problem` (mit `key()` = Text-Schlüssel für die App, Zeichen werden als Buchstaben gezählt, nicht Bytes). `system_info(install_kind)` → Liste `(Name, Wert)`: App-Version, OS (`PRETTY_NAME` aus `/etc/os-release` + Kernel aus `/proc/sys/kernel/osrelease`, sonst `uname -r`), Desktop (`XDG_CURRENT_DESKTOP` + `XDG_SESSION_TYPE`), Install (aur/appimage/source – sagt die App), GPU (erste VGA/3D-Zeile von `lspci`, nur wenn `lspci` da ist), VR-Runtime (aktive `active_runtime.json` bzw. `XR_RUNTIME_JSON` + ob `wivrn-server`/`monado-service` im PATH sind), Layer-Version. `preview` macht daraus genau den Text, den der Dialog zeigt. `logs_in(ordner)` / `logs()` holen das Ende jeder Log-Datei (je ein Drittel von 60 000 Zeichen, mit `===== name =====`-Überschrift) und ersetzen den Home-Pfad durch `~`. `build_payload(...)` baut das JSON `{kind, title, text, name, consent: true, sysinfo?, contacts?, logs?}` – kürzt alles auf die Grenzen, leere Kontakte fallen weg, leere Teile werden gar nicht mitgeschickt. `send(payload)` schickt per `ureq` (Header content-type, User-Agent `LinuxVR-ViewShot/<ver>`, `x-dcb-app`) und erwartet `{ok: true}`; Fehler als `SendError` (400 abgelehnt, 403 App nicht angenommen, 429 zu viele, 502 Discord, andere Codes, keine Verbindung, komische Antwort) mit `key()`/`detail()` – den Text in DE/EN/FR macht die App.
- **EN:** Pure logic, no Slint. Constants for the relay URL, app header and limits; `check` validates kind/title/text (counted in characters) and returns a `Problem` with a text key; `system_info` collects app version, OS + kernel, desktop/session, install kind (given by the app), GPU via `lspci` (if present), VR runtime (active runtime JSON / `XR_RUNTIME_JSON`, WiVRn/Monado on PATH) and the layer version; `preview` is exactly what the dialog shows. `logs_in`/`logs` take the tail of each log (a third of 60 000 chars each) with the home path replaced by `~`. `build_payload` builds the relay JSON (trimmed to the limits, empty parts left out), `send` posts it with `ureq` and maps HTTP status / transport errors to `SendError` with a text key – the app translates it. Tests cover `check`, the payload shape, `system_info` keys and the parsers (no network).

### daemon/src/pkginstall.rs – Pakete / packages (wie / like `UI/core/pkginstall.py`)

- **DE:** `distro_ids` liest `ID` + `ID_LIKE` aus `/etc/os-release`. `manager` findet den Paketmanager (erst über die IDs, sonst welcher da ist). `MANAGERS` und `NAMES` (andere Paketnamen je Distro) sind dieselben Tabellen wie in Python. `manual_command` → Text zum Selbst-Eintippen (`sudo pacman -S …`, auf rpm-ostree-Systemen `rpm-ostree install …`), `install_command` → Befehl mit pkexec für den Knopf, oder `None`.
- **EN:** Same tables and rules as Python: `distro_ids`, `manager`, `manual_command`, `install_command` (pkexec, `None` on rpm-ostree or without pkexec).

### daemon/src/terminal.rs – Terminal (wie / like `UI/core/terminal.py`)

- **DE:** `find()` nimmt das erste vorhandene Terminal aus `TERMINALS` (Konsole zuerst). `command_for` baut den Aufruf: der Befehl läuft in `bash -c …`, danach wartet das Fenster auf Enter. `quote` / `join` setzen Anführungszeichen genau wie Pythons `shlex.quote` / `shlex.join`. `run` startet das Terminal im Home-Ordner, losgelöst von der App (`setsid`, wie `start_new_session=True`).
- **EN:** `find`, `command_for`, `quote` / `join` (like `shlex`), `run` (home folder, own session).

### daemon/src/layer_install.rs – Layer kopieren / copy layer (wie / like `UI/core/layer_install.py`)

- **DE:** `install_bundled(so, vorlage)` kopiert den fertigen Layer (AppImage/Paket) nach `~/.local/lib/linuxvr-viewshot/`, schreibt das Manifest aus der Vorlage (`@LIBRARY_PATH@` wird ersetzt) und die Datei `VERSION`. Jede Datei wird erst als `.new` geschrieben und dann in einem Schritt ausgetauscht – ein laufendes Spiel behält so die alte `.so` und stürzt nicht ab. Wo der fertige Layer und die Vorlage liegen, entscheidet später die Oberfläche (AppImage oder Paket). `install_to(…)` macht dasselbe mit frei wählbaren Pfaden (für Tests). `installed`, `installed_version`, `outdated` wie in Python.
- **EN:** `install_bundled` copies the bundled layer, writes the manifest and `VERSION`; every file goes through `.new` + rename so a running game keeps the old `.so`. `install_to` takes its own paths (tests).

### daemon/src/paths.rs – noch mehr / more

- **DE:** `picture_dir()`, `make_sorted_dirs()`, `data_dir()` (`~/.local/share`), `LAYER_NAME`, `layer_lib()`, `layer_version_file()`, `layer_manifest()` – wie in `UI/core/paths.py`.
- **EN:** Same names and places as in `UI/core/paths.py`.

### daemon/src/qr.rs – 🔳 QR (wie / like `UI/core/qr.py`)

- **DE:** Python nimmt OpenCV, Rust nimmt die Bibliothek `rqrr` (stand schon in `Cargo.toml`, jetzt wird sie benutzt – die Warnung „unused dependency“ ist damit weg). `find_codes(path)` liest das Bild grau ein und sucht; findet es nichts, noch einmal in doppelter Größe (in VR sind Codes oft klein) – wie Python. Doppelte fallen weg. `is_link(text)` = fängt mit http://, https:// oder www. an. Der Test liest `daemon/testdata/qr.png`.
- **EN:** Uses `rqrr` instead of OpenCV. Searches once, then at double size if nothing was found (like Python). Test picture: `daemon/testdata/qr.png`.

#### 🔗 QR im VR-Panel / QR in the VR panel (v1.2.3)

- **DE:** `qr::link_url(text)` macht aus einem Code eine Adresse – nur `http://` / `https://` (bleibt so) oder `www.` (bekommt `https://` davor), keine Leerzeichen/Steuerzeichen; alles andere (`file:`, `javascript:` …) = `None`. `qr::open_link(text)` startet damit `xdg-open <url>` über `actions::spawn_detached` (wie Teilen: unter systemd in eigenem Bereich, stdin/out/err leer, es wird nicht gewartet), sonst Fehler `InvalidInput`. Im Dienst (`app.rs`) sucht der Arbeiter-Thread nach dem Lesen/Übersetzen eines Fotos mit `qr::find_codes` und schickt die Codes in `Msg::Photo { …, codes }` mit; `State.qr_codes` wird bei jedem neuen Foto (`start_photo`) geleert und in `view()` an `View.qr_codes` gegeben (leer, solange 🔁 Lens läuft). `panel.rs` `translate_main` nimmt unten im Übersetzungs-Bereich Platz für höchstens `QR_MAX` = 3 Zeilen (`QR_ROW_H` 40 px, unter dem Übersetzungs-Kasten und ▲ ▼; ist das Panel zu klein, werden es weniger), `Layout::qr_row` zeichnet sie im Knopf-Stil (🔗 blau für Links, ▣ für anderes, zu lang → …) und legt die Klick-Fläche `Action::QrOpen(i)` an. `State::qr_click` öffnet Links (Status „🌐 Link im Browser geöffnet“) oder kopiert den Text (`actions::copy_text`, „✔ QR-Inhalt kopiert“). Texte `vr_qr_opened` / `qr_copied` stehen in `daemon/contract.json` (DE/EN/FR). Tests: `qr::tests::open_link_only_takes_http`, `panel::tests::qr_rows_hits_and_layout` (Bild: `PANEL_OUT_QR=/tmp/qr.png`).
- **EN:** `qr::link_url` accepts only http(s) or `www.` (→ `https://`), `qr::open_link` spawns `xdg-open` detached via `actions::spawn_detached`. The service worker runs `qr::find_codes` after OCR/translation and sends the codes with `Msg::Photo`; `View.qr_codes` (empty during Lens) shows up to 3 rows at the bottom of the translation area (`Layout::qr_row`, `Action::QrOpen(i)`). Clicking opens the link in the desktop browser or copies non-link text. New texts in `daemon/contract.json`. Tests: `open_link_only_takes_http`, `qr_rows_hits_and_layout` (PNG via `PANEL_OUT_QR`).

### daemon/src/tags.rs – Bild-Erkennung / photo tags (wie / like `UI/core/tags.py`)

- **DE:**
  - **tags.json:** `get`, `set_tags` („von Hand“ gewinnt immer gegen „automatisch“), `forget` (= neu erkennen lassen), `filter_photos` (Galerie-Filter text/qr/image/gif_vid), `tags_of` (🎞 gif_vid kommt immer von der Dateiendung). Jede Funktion gibt es auch als `…_in(datei, …)` mit eigener Datei (für Tests). Ein Mutex verhindert, dass zwei Threads gleichzeitig schreiben.
  - **Namensschilder:** `is_nameplate`, `word_count`, `has_real_text` – dieselben Regeln und Beispiele wie Python (Test `nameplates_like_python`).
  - `vr_type(photo)` liest den PNG-Text „ViewShot-Type“, den der Layer im manuellen Modus schreibt.
  - `classify(photo, ocr_zeilen)`: Text-Tag, wenn nach den Namensschildern noch echter Text übrig ist, QR-Tag, wenn ein Code gefunden wird, sonst „image“. Die OCR-Zeilen gibt der Aufrufer mit (aus dem Cache oder `ocr::Engine`) – so bleibt tags.rs schnell testbar. Die Hintergrund-Warteschlange (`Tagger` in Python) kommt mit der Oberfläche.
- **EN:** tags.json store (`get`, `set_tags`, `forget`, `filter_photos`, `tags_of`, plus `…_in` variants for tests), nameplate rules like Python, `vr_type` (PNG text chunk), `classify(photo, ocr_lines)`. The background queue comes with the UI.

### daemon/src/desktop_shot.rs – 🖥 Desktop-Screenshot

- **DE:** `shot_name` / `shot_path` → `desktop/Desktop_<Datum>_<Zeit>.<ms>.png` (gleicher Name wie Python), `take(path)` startet Spectacle mit Bereichsauswahl, `missing_packages()` prüft Spectacle. **Noch nicht drin:** das Tastenkürzel über das GlobalShortcuts-Portal (D-Bus). Dafür braucht Rust eine neue Bibliothek (`zbus`) – das kommt mit der Oberfläche, zusammen mit dem 🎥 Desktop-GIF (ebenfalls Portal).
- **EN:** Same file name as Python, `take` runs Spectacle. Not yet: the global shortcut portal (D-Bus, needs `zbus`) – comes with the UI step together with the desktop GIF.

### daemon/src/gifshrink.rs – neu / new: `compress`, `make_backup`

- **DE:**
  - `compress(photo, keep_backup, target)` = `UI/core/gifshrink.py::compress`, aber direkt im Prozess statt über `viewshot-daemon gif-shrink`. Verkleinert mit dem vorhandenen `shrink()`, schreibt erst in `.name.part` und benennt dann um (nie halb geschrieben). Die Änderungszeit bleibt gleich, damit das GIF in der Galerie an derselben Stelle steht. Ergebnis: `Compressed { old, new, w, h, frames, fps, backup }`.
  - `make_backup(photo)` kopiert das Original nach `<Foto-Ordner>/backup/` (`paths::backup_dir()`), gibt es den Namen schon: `_1`, `_2` … `make_backup_in(photo, folder)` macht dasselbe mit frei wählbarem Ordner (für Tests).
  - `LIMIT` (10 MB) und `small_enough(photo)` wie in Python.
- **EN:**
  - `compress(…)` = Python's `compress`, but in-process instead of calling `viewshot-daemon gif-shrink`. Writes `.name.part` first, then renames; keeps the modification time.
  - `make_backup` / `make_backup_in` copy the original to `backup/` with a free name. `LIMIT` and `small_enough` like Python.

### 🎥 Desktop-GIF + 🖥 Fenster-Setup in Rust – `portal.rs`, `screencast.rs`, `stream_rec.rs`

- **DE:** Port von `UI/core/stream_cam.py` + `UI/main.py --stream-rec`. Damit braucht weder der Hintergrund-Dienst (VR-Panel) noch die Rust-App Python/`python-jeepney` für das Desktop-GIF.
  - `portal.rs` – gemeinsamer D-Bus-Teil für die xdg-desktop-portal-Aufrufe mit `zbus` 5 (war schon in `Cargo.lock`, kommt über Slint/accesskit; dazu `futures-lite` + `async-io`, beide ebenfalls schon im Lock). `Portal::open` verbindet sich mit dem Session-Bus und abonniert **vor** dem ersten Aufruf alle Signale unter `/org/freedesktop/portal/desktop` – so geht keine `Response` verloren (wie der Filter in Python). `request(...)` ruft eine Portal-Methode auf, nimmt den Request-Pfad aus der Antwort und wartet auf dessen `Response`-Signal (alle 0,25 s wird ⏹ geprüft, optional Zeitlimit). Antwort ≠ 0 oder ⏹ → `PortalError::Cancelled`, D-Bus-Fehler → `PortalError::Failed`. Andere Signale gibt `request` an eine Funktion weiter (fürs Tastenkürzel). `register_app` (Registry, Fehler nur ins Log), `version(iface)`, `receive(timeout)`, `close_session`. Kleine Helfer: `request_options()` (zufälliges `handle_token`), `text_of` / `result_text` / `dict_text` (lesen Werte auch durch verschachtelte Varianten).
  - `screencast.rs` – `ScreenCast` = die Python-Klasse: `CreateSession` → `SelectSources` (Fenster oder Monitor, ein Stück, Mauszeiger aus; ab Portal-Version 4 `persist_mode` 2 + `restore_token` aus `stream_token`) → `Start` (erster Strom = PipeWire-Knoten, neues `restore_token` wird gespeichert) → `OpenPipeWireRemote` (gibt den PipeWire-fd). `select_options` und `first_node` sind reine Funktionen (getestet). `close()` schließt fd + Sitzung, läuft auch beim Wegwerfen (`Drop`).
  - `stream_rec.rs` – die Aufnahme. Befehle **Wort für Wort wie Python**: `gst_command(fd, node)` (pipewiresrc → y4m auf stdout), `ffmpeg_command(out, seg)` (MP4, bei ♾ Schlüsselbild alle `seg` s), `split_command` / `split_video` (♾ in Stücke `_01`, `_02` … schneiden, zu kurzer Rest < 1 s fällt weg: `drop_last_part`). Zahlen: `limits`, `limit_of`, `segment_s`, `total_s`, `out_name` (`Stream_<Datum>_<Zeit>`). `missing_packages()` nennt nur noch `gstreamer` / `gst-plugin-pipewire` / `ffmpeg` – **kein `python-jeepney` mehr**.
    - **fd-Weitergabe:** Der PipeWire-fd hat nach dem Empfang `CLOEXEC`. `keep_fd_open(fd)` nimmt das Flag weg – aufgerufen in `pre_exec`, also nur im Kindprozess gst-launch, kurz vor dem Start. Die Nummer bleibt gleich, darum stimmt `fd=<n>` im Befehl (wie `pass_fds` in Python). gst-stdout geht direkt als stdin an ffmpeg.
    - `Recorder` = `StreamRecorder` ohne Qt: `start(setup)` (fehlende Pakete → Meldung, sonst Zustand *prepare* + ggf. „Schau auf deinen Desktop“), `run()` (Portal → 3-2-1 → Aufnahme → speichern; Fehler wie in Python: abgebrochen / kein Portal / fehlgeschlagen), `record` (Ende bei ⏹, Timer oder Höchstlänge; gst bekommt SIGINT → sauberes Dateiende; 10 s / 60 s warten, sonst abschießen), `save` (🎬 VID: MP4 nach `gif_vid/`; 🎞 GIF: `convert::video_to_gif` mit den Converter-Werten + 🗜 – genau wie Python `convert.video_to_gif`). Jede Änderung schreibt `stream_status.json` für die ⏺ Anzeige im Layer (nicht beim 🖥 Setup) und meldet sich über `on_change`. Während Countdown + Aufnahme steht `stream_rec: true` in layer.json (Rahmen-Geste pausiert).
    - `label(snapshot, short, lang)` + `report_line` bauen die JSON-Zeile `{"state", "label", "message", "busy"}` genau wie `json.dumps(…, ensure_ascii=False)` in Python. Texte kommen aus `daemon/contract.json` (neue Schlüssel in `scripts/make_daemon_contract.py`), Sprache aus ui.json.
    - `run_helper(setup)` = `stream_cam.run_helper`: Log nach `~/.local/state/linuxvr-viewshot/stream.log` (`log::start_named`), ein Thread liest stdin („stop“ = ⏹), jede geänderte Zeile geht sofort auf stdout.
  - **Programm:** `viewshot-daemon --stream-rec [--setup]` (in `main.rs` nur eine Zeile, die `stream_rec::main` aufruft) spricht dasselbe JSON-Zeilen-Protokoll wie `UI/main.py --stream-rec`. `viewshot-daemon --stream-rec --check` beendet sich sofort mit 0 – daran erkennt der Aufrufer, dass die installierte Version das schon kann (ein älterer Dienst antwortet „unbekannt“ mit Code 2).
  - **`stream.rs`:** `helper_command` nimmt jetzt zuerst den Rust-Helfer (`rust_helper`: das laufende Programm selbst, falls es `viewshot-daemon` ist, daneben liegendes `viewshot-daemon` (target/…, AppImage), `~/.local/lib/linuxvr-viewshot/`, `/usr/lib/linuxvr-viewshot/`, `PATH` – jeweils nur, wenn `--check` klappt). Python (`UI/main.py`, `app_command.json`) bleibt nur noch als letzte Möglichkeit, die alte Zeile steht auskommentiert darüber. Auch der Knopf im VR-Panel (`Stream::toggle`) startet jetzt den Dienst selbst. Dazu `load_token` / `save_token`.
- **EN:** Port of `UI/core/stream_cam.py` + `UI/main.py --stream-rec`; neither the background service (VR panel) nor the Rust app needs Python/`python-jeepney` for the desktop GIF any more.
  - `portal.rs` – shared xdg-desktop-portal code with `zbus` 5 (already in `Cargo.lock`; plus `futures-lite` + `async-io`, also already locked). Subscribes to all signals under the portal path **before** the first call, `request` waits for the matching `Response` (checks ⏹ every 0.25 s, optional timeout), non-zero answer / ⏹ → `Cancelled`, D-Bus errors → `Failed`; other signals go to a callback.
  - `screencast.rs` – `CreateSession` → `SelectSources` (`persist_mode` + `restore_token` from portal version 4) → `Start` → `OpenPipeWireRemote` (the PipeWire fd). `select_options`, `first_node` are pure and tested.
  - `stream_rec.rs` – command lines word for word like Python (`gst_command`, `ffmpeg_command`, `split_command`), limit/segment math, `missing_packages` without jeepney. `keep_fd_open` clears `CLOEXEC` in `pre_exec`, so only the gst-launch child inherits the fd under the same number. `Recorder` = `StreamRecorder` without Qt (status file, gesture pause, SIGINT → clean end, GIF via `convert::video_to_gif` like Python). `report_line` = Python's `json.dumps(ensure_ascii=False)` line. `run_helper` reads "stop" from stdin and prints each changed line.
  - **Program:** `viewshot-daemon --stream-rec [--setup]` speaks the same JSON-lines protocol; `--stream-rec --check` exits 0 so callers can tell a new binary from an old one.
  - **`stream.rs`:** `helper_command` prefers the Rust helper (own binary / sibling / `~/.local/lib/linuxvr-viewshot` / `/usr/lib/linuxvr-viewshot` / `PATH`, each only if `--check` works); Python is only the last fallback (old line kept commented out). The VR panel button (`Stream::toggle`) starts the service binary itself too.

### daemon/src/desktop_shot.rs – 🖥 Tastenkürzel übers Portal / shortcut via the portal

- **DE:** Neu: der GlobalShortcuts-Teil aus `UI/core/desktop_shot.py` (`PortalSession`) mit demselben `portal.rs`. `run_shortcut(stop, configure, beschreibung, on_event)` – Sitzung `viewshot_desktop_shot` anlegen, `BindShortcuts` mit `desktop-shot` / Wunsch-Taste `ALT+y` (muss bei **jedem** Start passieren, sonst bleibt das Kürzel ab Plasma 6.7 aus), dann warten: `Activated` → `ShortcutEvent::Activated`, `ShortcutsChanged` → `Bound(neue Taste)`, `configure` gesetzt → `ConfigureShortcuts` (vor Portal-Version 2: `OldPortal`). Kein Eintrag für uns → `Cancelled`. `triggers_of` / `trigger_of` / `shown_trigger` (leer → „Alt+Y“) sind reine Funktionen. Der Spectacle-Teil (`take`, `shot_path`) bleibt, wie er war. Damit ist der Satz „Noch nicht drin“ oben erledigt.
- **App:** `app/src/pages/options/shot/desktop.rs` startet die Sitzung in einem Thread, wenn der Haken an ist (beim Start und beim Anhaken), und stoppt sie beim Abhaken. Taste da → Text „Tastenkürzel: …“ + *Ändern* klickbar (`desktop-change` → KDE-Dialog). Taste gedrückt → Spectacle in eigenem Thread (nie zwei Auswahlen gleichzeitig), danach „✔ Gespeichert: …“ und die Galerie lädt neu. Portal lehnt ab / fehlt → Haken aus + Meldung (wie `desktop_shot_failed` in Python).
- **EN:** New: the GlobalShortcuts part of `UI/core/desktop_shot.py` using the same `portal.rs`: `run_shortcut` binds `desktop-shot` (preferred `ALT+y`) on every start and reports `Bound` / `Activated` / `OldPortal`; `configure` opens KDE's dialog. The app (`options/shot/desktop.rs`) runs it in a thread while the box is ticked, takes the Spectacle shot on `Activated`, refreshes the gallery, and unticks the box when the portal refuses or is missing.

### daemon/src/paths.rs – neu / new

- **DE:** `gif_vid_dir()` (`gif_vid/`), `convert_dir()` (`gif_vid/convert/`), `backup_dir()` (`backup/`) – wie in `UI/core/paths.py`. `sorted_dirs()` bleibt unverändert.
- **EN:** `gif_vid_dir()`, `convert_dir()`, `backup_dir()` – like `UI/core/paths.py`. `sorted_dirs()` stays unchanged.


### daemon/src/tr/mod.rs – ⚡ Regeln ohne Main + ✖ Keine je Aufgabe / rules without main + none per task (v1.2.4)

- **DE:** `TASK_NONE` = `"none"` als Wert für `tr_translate_method` / `tr_explain_method` / `tr_answer_method`. `task_method`: Kontext/Frage mit `none` → `""` (= Aufgabe gibt es nicht → `has_tasks` false, `route` nimmt 🌐 Übersetzen, `classify` wird gar nicht erst gefragt); Übersetzen mit `none` → `plain_method` (Main, wenn Main ein normaler Übersetzer ist, sonst Lingva). `main_hidden(cfg)` = 🤖 Automatisch + ⚡ Regeln: dann braucht niemand die Main-KI zum Entscheiden, App und VR-Panel blenden die Main-Zeile aus. `shown_task_choice(cfg, key)` zeigt dann statt „Wie Main“ den echten Dienst (Main-KI mit Namen). `fallback_method` = wer einspringt, wenn der Dienst ausfällt: normal Main, bei ausgeblendetem Main oder Übersetzen = ✖ Keine der 🌐 Übersetzen-Dienst – so wird die versteckte KI nie heimlich gefragt. `try_order(cfg, routed)` baut daraus die Reihenfolge (gewählter Dienst, Ersatz, Lingva, Google) – `translate_text_used` nimmt sie. Cache-Schlüssel ändern sich für alte Einstellungen nicht (`none` ergibt höchstens `#translate=lingva`). Tests: `none_skips_ai_tasks`, `none_everywhere_with_rules_never_calls_ai`, `rules_hide_main_and_fall_back_to_translate_task`.
- **EN:** `TASK_NONE` (`"none"`) for the three task keys. Explain/answer `none` → no task (only translation, no classify call); translate `none` → `plain_method` (main if it's a plain translator, else Lingva). `main_hidden` = automatic + rules → main row hidden in app and VR panel; `shown_task_choice` shows the real service instead of "Same as main". `fallback_method` / `try_order`: with main hidden or translate = none, the translate service (not the hidden main AI) steps in when a service fails. Old cache keys stay the same.
- **VR-Panel / VR panel:** `daemon/contract.json` → Eintrag `tr_method` in `vr_settings` hat `"when": "main"`; `panel.rs` `item_shown` blendet ihn bei 🤖 + ⚡ Regeln aus (ersetzt die alte `when == "auto"`-Abfrage, die bleibt drin). `app.rs`: `picks` / `model_method` nehmen `shown_task_choice`, `choice_items` hat `✖ Keine` (`tr_task_none`) und lässt „Wie Main“ bei ausgeblendetem Main weg; wählt man dort ein Modell für eine Aufgabe, die noch „Wie Main“ war, wird die Main-KI fest für die Aufgabe eingetragen (sonst würde das Modell nicht gelten). Test-Bild: `PANEL_OUT_TR3=/tmp/x.png cargo test -p linuxvr-viewshot-daemon renders_pages_and_hits`. / `"when": "main"` + `item_shown` hide the main pick; `app.rs` shows ✖ None and the real service.

### daemon/src/settings.rs – Standard für Neuinstallationen / defaults for new installs (v1.2.4)

- **DE:** `seed_new_install` schreibt `NEW_INSTALL` (LibreTranslate online + adminforge, Automatisch + ⚡ Regeln) in `ui.json`, aber nur wenn es die Datei noch nicht gibt. `app::run` ruft es vor `load_ui` auf. `UI_DEFAULTS` bleibt absichtlich bei Lingva: Diese Werte gelten auch für alte Nutzer, die den Dienst nie geändert haben. Ohne KI als Main ist der Modus immer ✋ Manuell (`tr::route_mode`).
- **EN:** `seed_new_install` writes `NEW_INSTALL` to `ui.json` only if the file doesn't exist yet; `app::run` calls it before `load_ui`. `UI_DEFAULTS` stays on Lingva on purpose, because it also applies to existing users who never changed the service. Without an AI as main the mode is always ✋ manual.

### daemon/src/needs.rs + app/src/needs.rs – 🧩 Zusatzprogramme / helper programs (v1.2.4)

- **DE:** `Need` (Dienst) kennt jedes Zusatzprogramm: `missing()` prüft, `packages()` nennt die Arch-Paketnamen, `link()` die Webseite. `pkginstall::NAMES` übersetzt die Namen für dnf/apt/zypper. `LISTED` steht in der Übersicht, Spectacle und Python werden nur dort angeboten, wo man sie braucht. App: `ask` zeigt das Fenster mit dem Befehl, `start` installiert per `pkexec` in einem Thread, ohne pkexec per `sudo` im Terminal (`in_terminal`, prüft alle 3 s nach), sonst zeigt `manual` den Befehl. Danach frischt `pages::needs_changed` alle Seiten auf. Texterkennung: auf Arch `onnxruntime-cpu` aus extra, sonst lädt das eingebaute `fetch_ocr.sh` nach `~/.local/lib/linuxvr-viewshot`. paru/yay ist nicht nötig, kein Paket kommt aus dem AUR.
- **EN:** `Need` (service) knows every helper program (check, Arch package names, website); `pkginstall::NAMES` maps names for dnf/apt/zypper. App: `ask` shows the command, `start` installs via `pkexec` in a thread, without pkexec via `sudo` in a terminal, otherwise `manual` shows the command. `pages::needs_changed` refreshes all pages afterwards. Text recognition: `onnxruntime-cpu` on Arch, elsewhere the built-in `fetch_ocr.sh`. No AUR helper needed.
- **`ocr::usable`:** lädt eine gefundene `libonnxruntime.so*` wirklich (`dlopen`) und prüft die Version (mindestens 1.22, sonst stürzt `ort` ab). `is_library_name` lässt nur `.so` + Zahlen zu, also kein `_bk`. `service::copy_ocr` kopiert keine Bibliothek aus `/usr` mehr: Die Arch-Datei hängt an genau einer protobuf-Version und die Kopie wäre nach einem Update kaputt. / loads the library for real and checks the version; system libraries are no longer copied.
- **`convert::h264_args`:** probiert einmal pro Start `libx264` → `libopenh264` → `mpeg4` mit zwei Testbildern aus / tries the encoders once per run with two test frames.

### layer/src/bindings.rs – 🎮 Quest 3 / Quest Pro (v1.2.4)

- **DE:** Manche Controller-Profile haben zwei Namen: den aus OpenXR 1.1 (`meta/touch_plus_controller`, `meta/touch_pro_controller`) und den der Erweiterung (`meta/touch_controller_plus`, `facebook/touch_controller_pro`). `PROFILES` enthält jetzt beide. Der Layer hängt seine Bindings nur an Profile, die das Spiel vorschlägt **und** die in `PROFILES` stehen; unbekannte überspringt `attach_action_sets` (`lib.rs`) ohne Meldung im Log. xrizer ab 0.6 nutzt für Quest 3 den Erweiterungs-Namen.
- **EN:** Some controller profiles have two names: the OpenXR 1.1 one and the extension one. `PROFILES` now has both. The layer only adds its bindings to profiles that the game suggests **and** that are in `PROFILES`; unknown ones are skipped by `attach_action_sets` (`lib.rs`) without a log message. xrizer 0.6+ uses the extension name for Quest 3.

---

### ⏱ Lens/Pin: getrennte Abstände + „nur einmal“ / separate intervals + "only once"

- **DE:** `layer/src/config.rs`: neues Feld `pin_interval_s` (Standard 3) neben `live_interval_s` (🔁 Lens). `live_interval(pin)` gibt den passenden Abstand zurück – `None`, wenn der Wert 0 ist (= nur einmal). `layer/src/lib.rs`: `Live::next` ist jetzt `Option<Instant>`; nach dem ersten Bild wird bei „nur einmal“ `None` gesetzt, dann ist nie wieder ein Bild fällig. Der Abstand geht als drittes Feld in `live_seq` mit und landet über `save::save_live_png_async` als `ViewShot-Interval` im PNG (0.0 = einmal). `destroy_session` löscht `live.png`, wenn noch Lens/Pin lief – sonst bliebe die Einmal-Übersetzung nach Spielende hängen.
- **DE:** Dienst + App beenden die Live-Ansicht, wenn zu lange kein neues Bild kommt. Dafür lesen sie jetzt den Abstand aus dem Bild (`daemon/src/tags.rs` `live_interval_s`), gemerkt in `live_interval_s` (`daemon/src/app.rs`) bzw. `Live::interval_s` (`app/src/pages/main_page/ctl.rs`). Bei 0 zählt nur noch „Datei weg“ (`is_stale`). Fehlt der Wert (alter Layer), gilt wie bisher `live_interval_s` aus der Config.
- **DE:** VR-Panel: zweiter Regler `pin_interval_s` in `daemon/contract.json`, beide mit `min: 0`. Neues Feld `"fmt_zero"`: Text, der bei Wert 0 statt `"fmt"` gezeigt wird (`daemon/src/panel.rs`, Slider-Zweig). Desktop: zwei `SliderRow` in `LensCard` (`app/ui/pages/options_vr.slint`), Wert in `app/src/pages/options/vr.rs` `apply`.
- **EN:** `layer/src/config.rs`: new field `pin_interval_s` (default 3) next to `live_interval_s` (🔁 Lens). `live_interval(pin)` returns the matching interval – `None` when it is 0 (= only once). `layer/src/lib.rs`: `Live::next` is now `Option<Instant>`; with "only once" it becomes `None` after the first picture, so no picture is ever due again. The interval travels as third field of `live_seq` and is written into the PNG as `ViewShot-Interval` (`save::save_live_png_async`, 0.0 = once). `destroy_session` deletes `live.png` if Lens/Pin was still running.
- **EN:** Service + app end the live view when no new picture arrives for too long. They now read the interval from the picture (`daemon/src/tags.rs` `live_interval_s`), stored in `live_interval_s` (`daemon/src/app.rs`) / `Live::interval_s` (`app/src/pages/main_page/ctl.rs`). With 0 only "file gone" counts (`is_stale`). Without the value (old layer) the config's `live_interval_s` is used as before.
- **EN:** VR panel: second slider `pin_interval_s` in `daemon/contract.json`, both with `min: 0`. New field `"fmt_zero"`: text shown at value 0 instead of `"fmt"` (`daemon/src/panel.rs`, slider branch). Desktop: two `SliderRow`s in `LensCard` (`app/ui/pages/options_vr.slint`), value set in `app/src/pages/options/vr.rs` `apply`.

### 🎮 SteamVR (OpenVR) – `steamvr/`, `backend/` (v1.2.6, erster Schritt)

- **DE:**
  - **`backend/src/lib.rs`** (Crate `viewshot_backend`): `Choice` = Auto / SteamVR / OpenXR aus `layer.json` `vr_backend`. `active_runtime()` liest die aktive OpenXR-Runtime (`XR_RUNTIME_JSON`, `~/.config/openxr/1/active_runtime.json`, `/etc/xdg/…`) und erkennt SteamVR / WiVRn / Monado am Pfad. `layer_should_run()`: OpenXR = immer, SteamVR = nie, Auto = außer die Runtime ist SteamVR. `overlay_should_run()`: alles außer OpenXR. `detected()` schaut in `/proc`, was gerade läuft (`vrserver` / `wivrn-server` / `monado-service`) – nur für die Anzeige in der App.
  - **Layer:** `create_api_layer_instance` fragt direkt nach der Ausnahme-Liste `layer_should_run` – nein = Layer bleibt passiv (wie bei ausgeschlossenen Apps). `layer/Cargo.toml` baut jetzt `cdylib` **und** `rlib`; `config`, `frame`, `gesture`, `icons`, `panel`, `save`, `log` und `daemon_hello` sind `pub`, damit `viewshot-steamvr` sie nutzt.
  - **`steamvr/src/vr.rs`:** startet OpenVR als Overlay-App (`VR_InitInternal`) und holt die C-Funktionstabellen (`FnTable:IVRSystem_026` usw. aus `openvr_sys`). `to_pose` / `to_matrix` wandeln OpenVR-Matrizen ↔ OpenXR-Posen (beide: -Z = vorne, +Y = oben), `fov_from_raw` macht aus `GetProjectionRaw` ein `xr::Fovf`. `wait_frame` = `WaitFrameSync` (sonst 11 ms schlafen).
  - **`steamvr/src/input.rs`:** schreibt `actions.json` + Bindings (Index / Touch / Vive, aus `steamvr/bindings/`) nach `~/.config/linuxvr-viewshot/steamvr/` und meldet sie bei SteamVR an. Pro Hand: Grip (analog, bei Vive als Knopf), Trigger, Knöpfe, Hand-Pose, Zeige-Pose, Vibration.
  - **`steamvr/src/run.rs`:** die Schleife. `inputs()` baut daraus `gesture::Inputs` (Handabstand, 🔫 hintereinander), dann dieselbe `Gesture` wie im Layer. Rahmen = `frame::crop_rect` + `frame::edge_quads` im Bild des gewählten Auges (`eye_mix`), Größe = `GetRecommendedRenderTargetSize`. GIF-Start und Lens/Pin werden vorerst zu einem Foto. `take_photo` liest das Spiegelbild, rechnet den Ausschnitt auf dessen echte Größe um (`scale_rect`), dreht die Zeilen um (OpenGL liegt unten zuerst; `VIEWSHOT_STEAMVR_NOFLIP=1` schaltet das zum Testen ab) und speichert wie der Layer (`save::write_png`, Typ als `ViewShot-Type`). Alle 5 s `daemon_hello` → der Dienst übersetzt wie gewohnt. Steht `vr_backend` auf OpenXR, pausiert die Schleife.
  - **`steamvr/src/overlays.rs`:** 4 Overlays für die Rahmenkanten + 1 für das Typ-Symbol. Kanten = weiße Textur im richtigen Seitenverhältnis (`edge_texture`), Farbe per `SetOverlayColor` (rot, beim Foto weiß).
  - **`steamvr/src/mirror.rs`:** eigener OpenGL-Kontext ohne Fenster (EGL, erst „surfaceless“, sonst Standard-Display), `GetMirrorTextureGL` → `glGetTexImage`. Klappt das nicht, steht der Grund im `layer.log` und es wird nach 30 s neu versucht.
  - **`steamvr/src/autostart.rs`:** `.vrmanifest` mit dem eigenen Pfad + `SetApplicationAutoLaunch`. `viewshot-steamvr --remove-autostart` nimmt es wieder raus. Nur eine Instanz: UDP-Port 47933 als Sperre (`main.rs`).
  - **App:** Karte „VR-System“ oben in *Optionen → VR* (`options_vr.slint` `VrSystemCard`, `app/src/pages/options/vr.rs`, `vr/steamvr.rs`). Status alle 3 s neu (`refresh_status`). „SteamVR-Teil starten“ sucht das Programm wie den Dienst (`service::named_candidates`) und kopiert es – außer aus `/usr/lib/linuxvr-viewshot` – nach `~/.local/lib/linuxvr-viewshot`, damit der Autostart-Pfad auch bei der AppImage gültig bleibt (`stable_copy`).
- **EN:** `backend/` decides who runs (layer vs. `viewshot-steamvr`) from `vr_backend` and the active OpenXR runtime. `steamvr/` is an OpenVR overlay app: SteamVR Input actions + default bindings, the layer's `Gesture`, frame + icon overlays, photo from `GetMirrorTextureGL` via a windowless EGL context, cropped with `frame::crop_rect` and saved like the layer, autostart via `.vrmanifest`. The app's *VR system* card sets the choice, shows what runs and starts the SteamVR part (copied to `~/.local/lib` first).

### 📢 Hinweise von GitHub / notices from GitHub (v1.2.6) – `daemon/src/notice.rs`, `app/src/notice.rs`, `notice.json`

- **DE:** `notice.json` liegt im Repo-Hauptordner. Die App lädt sie beim Start einmal über `notice::fetch()` (`raw.githubusercontent.com`, 6 s Zeitlimit, Fehler nur ins Log). `Notice::due(seen, version)` sagt, ob sie gezeigt wird: `active` muss `true` sein, die `id` darf nicht gleich `notice_seen` aus `ui.json` sein, und wenn `below_version` gesetzt ist, nur bei älteren Versionen (Vergleich mit `app_update::is_newer`). `title()`, `text()`, `button()` wählen die Sprache (sonst Englisch, dann Deutsch). `safe_link()` lässt nur `https://`-Links durch. In der App startet `notice::maybe_show` (aufgerufen in `app.rs` direkt nach `welcome::maybe_start`) einen Thread; ist ein Hinweis fällig, kommt er über `prompt::ask` in dieselbe Warteschlange wie Willkommen/Tour – also nie zwei Fenster übereinander. Egal welcher Knopf: die `id` wird als `notice_seen` gespeichert. Knopf 2 öffnet den Link mit `xdg-open`. **Hinweis einschalten:** in `notice.json` `"active": true` setzen und auf GitHub hochladen – kein Release nötig. **Neuer Hinweis:** neue `id` eintragen.
- **EN:** `notice.json` sits in the repo root. The app loads it once at start via `notice::fetch()`. `Notice::due(seen, version)` decides: `active` must be `true`, the `id` must differ from `notice_seen` in `ui.json`, and with `below_version` set only older versions see it. Texts pick the language (fallback English, then German); `safe_link()` only allows `https://`. In the app, `notice::maybe_show` (called in `app.rs` right after `welcome::maybe_start`) runs a thread and queues the pop-up via `prompt::ask`, the same queue as welcome/tour. Any button stores the `id` as `notice_seen`; button 2 opens the link. **Turn a notice on:** set `"active": true` in `notice.json` and push – no release needed. **New notice:** use a new `id`.

### 💡 Wünsche auffälliger / wishes easier to find (v1.2.6) – `app/ui/pages/options_general.slint` `FeedbackCard`

- **DE:** Die Karte hat jetzt drei Knöpfe. Jeder setzt zuerst `FeedbackState.kind` (0 = Wunsch, 2 = Bug, 1 = Feedback) und ruft dann `FeedbackState.show()` – `show` in `feedback.rs` liest `kind` und hakt bei Bug die Systeminfos an. Texte: `feedback_card`, `feedback_card_hint`, `feedback_btn_wish`, `feedback_btn_bug`, `feedback_btn`, `feedback_heading`, `feedback_intro` in `app/texts/feedback.json`.
- **EN:** The card now has three buttons. Each sets `FeedbackState.kind` first (0 = wish, 2 = bug, 1 = feedback), then calls `FeedbackState.show()`, which reads `kind` and ticks system info for bugs.

### 🟥 Rahmen: neu versuchen + neu starten / frame: retry + restart (v1.2.6) – `layer/src/lib.rs`, `layer/src/config.rs`

- **DE:** Früher reichte eine einzige Ablehnung durch die Runtime (`end_frame`) oder eine fehlgeschlagene Rahmen-Swapchain (`ensure_frame_swapchain`), und der rote Rahmen war bis zum Spielneustart weg – das Foto ging trotzdem, weil `try_capture` vorher und unabhängig läuft. Jetzt rufen beide Stellen `frame_rejected` auf: Zähler `frame_rejects` +1, dann `FRAME_RETRY` (3 s) Pause über `frame_retry`. Erst nach `FRAME_MAX_REJECTS` (5) Fehlern hintereinander wird `frame_failed` gesetzt. Ein erfolgreicher Frame mit Rahmen-Ebenen (`n_frame > 0` in `end_frame`) setzt den Zähler auf 0. `frame_paused` (in `build_frame_quads` direkt nach dem Merken der Kopf-Pose, damit der 🔫 Waffen-Schutz weiterläuft, und in `ensure_frame_swapchain`) gibt während Pause oder Aus `true` zurück.
- **DE:** Neustart: neues Feld `frame_reset` (Zahl, Standard 0) in `layer.json`. `frame_check_reset` merkt sich den ersten Wert in `frame_reset_seen`; ändert er sich (App/VR-Panel zählt hoch), werden `frame_failed`, `frame_retry` und `frame_rejects` zurückgesetzt und die alte Swapchain kommt in `overlay_trash` (wird im nächsten Frame gelöscht, dann neu angelegt). Log: „Rahmen neu gestartet“.
- **DE:** Status für die App: Ist der Rahmen endgültig aus, schreibt `frame_status(true)` die Datei `~/.local/state/linuxvr-viewshot/frame_off` (Pfad: `frame_status_path`, neben `layer.log`). Neustart und `destroy_session` (Spielende) löschen sie wieder.
- **EN:** Before, a single rejection by the runtime (`end_frame`) or a failed frame swapchain (`ensure_frame_swapchain`) turned the red frame off until the game restarted – photos still worked since `try_capture` runs first and independently. Both now call `frame_rejected`: `frame_rejects` +1, then a `FRAME_RETRY` (3 s) pause via `frame_retry`. Only after `FRAME_MAX_REJECTS` (5) failures in a row is `frame_failed` set. A successful frame with frame quads resets the counter. `frame_paused` (in `build_frame_quads` right after storing the head pose, so the 🔫 gun check keeps working, and in `ensure_frame_swapchain`) returns `true` while paused or off.
- **EN:** Restart: new number `frame_reset` (default 0) in `layer.json`. `frame_check_reset` remembers the first value in `frame_reset_seen`; when it changes (app/VR panel counts up), `frame_failed`, `frame_retry` and `frame_rejects` are reset and the old swapchain goes to `overlay_trash` (deleted next frame, then created again). Log: "Rahmen neu gestartet".
- **EN:** Status for the app: when the frame is off for good, `frame_status(true)` writes `~/.local/state/linuxvr-viewshot/frame_off` (path: `frame_status_path`, next to `layer.log`). Restart and `destroy_session` (game end) delete it.

## app/ – Desktop-App in Rust + Slint / desktop app in Rust + Slint

- **DE:** Neues Crate `app/`, Programm `linuxvr-viewshot`. Bauen: `cargo build --release -p linuxvr-viewshot-app` – danach startet `start-viewshot.sh` (bzw. der Doppelklick-Starter) automatisch die Rust-Version. Ein normales `cargo build` (AUR, AppImage, GitHub) baut weiter nur Layer + Dienst (`default-members` in `Cargo.toml`), die ausgelieferte App bleibt bis zum Umstieg die Python-Version.
- **EN:** New crate `app/`, program `linuxvr-viewshot`. Build with `cargo build --release -p linuxvr-viewshot-app`; `start-viewshot.sh` then starts the Rust version. A plain `cargo build` (AUR, AppImage, GitHub) still builds only layer + service (`default-members`); the shipped app stays Python until the switch.
- **DE/EN (Umstieg / switch):** AUR, AppImage und `install.sh` bauen und liefern jetzt diese Rust-App aus (`-p linuxvr-viewshot-app`), siehe [Pakete / packaging](#pakete--packaging). Ein normales `cargo build` baut weiter nur Layer + Dienst. / AUR, AppImage and `install.sh` now build and ship this Rust app.

### Grundgerüst / skeleton

| Datei / file | Was / what |
|---|---|
| `app/src/main.rs` | ruft nur `app::run()` / only calls `app::run()` |
| `app/src/launch.rs` | Start-Helfer / start helpers: `register()` (nach `AppWindow::new()`) schreibt `app_command.json` (`{"cmd": [$APPIMAGE oder eigenes Programm]}` – wie `stream_cam.write_app_command` in Python; liest `daemon/src/stream.rs`), legt die Foto-Unterordner an (`paths::make_sorted_dirs`, wie Python beim Start) und setzt die Wayland-App-ID `linuxvr-viewshot` (Taskleisten-Icon passt zur .desktop-Datei). `helper_requested`/`refuse_helper`: wird die App mit `--stream-rec` gestartet (alter Weg des Dienstes), öffnet sie kein Fenster, sondern meldet eine JSON-Zeile mit `main_stream_missing` und endet / with `--stream-rec` it opens no window, prints one JSON report line and exits |
| `app/src/app.rs` | `init` (Logo, Version, Texte, Design, Seiten, Tour), `run` (Fenster + 🧭 Angebot beim ersten Start), `set_language` |
| `app/src/ui.rs` | bindet die gebauten Slint-Dateien ein / includes the compiled Slint files |
| `app/src/texts.rs` | Texte DE/EN/FR: `t(key, lang)`, `t_args(…)` für `{name}` – fehlt eine Sprache, kommt Englisch |
| `app/texts/*.json` | `base.json` = alle Texte der Python-App (`scripts/export_texts.py` erzeugt sie aus `UI/core/i18n.py`), dazu neue Texte je Seite. `build.rs` fügt alles zusammen |
| `app/src/theme.rs` | 🌙/☀/💻: `apply`, `choose` (speichert `theme` in ui.json), `system_dark` (KDE `kdeglobals`, sonst GNOME `gsettings`) |
| `app/src/tour.rs` | 🧭 Tour: 13 Schritte wie `UI/core/tour_steps.py`, Seite/Tab wechseln, Texte setzen, Angebot beim ersten Start (`tour_asked`) |
| `app/src/shots.rs` | nur für Tests: zeichnet das Fenster ohne Bildschirm (Software-Renderer) und speichert PNGs (`VIEWSHOT_SHOTS=/ordner cargo test -p linuxvr-viewshot-app -- --test-threads=1`) |
| `app/ui/app.slint` | Fenster, Seitenleiste, Seitenwechsel (`Nav.page`), Tour-Karte, Tour-Angebot |
| `app/ui/theme.slint` | `Theme`: alle Farben für Dunkel/Hell (wie `UI/ui/style.py`) |
| `app/ui/texts.slint` | `Texts.t("key")`, `Texts.t1("key", "name", wert)` |
| `app/ui/widgets.slint` | `Card` (mit `tour-id` für den goldenen Tour-Rahmen), `PageTitle`, `Dim`, `Body`, Knöpfe; `TipBox` = Inhalt für Slints `Tooltip` (Knöpfe haben `tip: "…"`) / tooltip content, buttons have `tip` |
| `app/ui/tour.slint` | `Tour`-Zustand und `TourMark` (goldener Rahmen + pulsierendes ⓘ) |
| `app/src/welcome.rs` | 👋 Willkommen + 🗂 Sortier-Frage beim Start, gleiche Reihenfolge/Schlüssel wie `UI/ui/welcome.py` + `sort_dialog.py` (`welcome_done`, `folder_sort_asked`, `tour_asked`) / welcome + sort question, same order and keys as Python |
| `app/src/prompt.rs` + `app/ui/prompt.slint` | Frage-Fenster im Hauptfenster (wie `QMessageBox`), mit Warteschlange / message box overlay with a queue |
| `app/src/pages/main_page/popout.rs` + `app/ui/pages/main_popout.slint` | ⧉ Übersetzung/Verlauf im eigenen Fenster; spiegelt `MainState` ins zweite Fenster / pop-out windows, mirrors `MainState` |
| `daemon/src/tr/custom.rs` | eigene API: curl + Befehl in Rust, .py über `python3`-Unterprozess / custom API: curl + command in Rust, .py via a `python3` subprocess |

- **DE:** Jede Seite hat einen eigenen Slint-„global“ (`MainState`, `GalleryState` …), weil Seiten beim Umschalten neu gebaut werden – der Zustand bleibt im global. Rust füllt ihn in `setup(window)` der jeweiligen Seite (`app/src/pages/…`). Lange Arbeit (ffmpeg, Netz, OCR) läuft in Threads, das Ergebnis kommt mit `invoke_from_event_loop` zurück.
- **EN:** Every page has its own Slint global; Rust fills it in the page's `setup(window)`. Long work runs in threads and comes back via `invoke_from_event_loop`.
- **Hintergrund-Dienst / background service:** Die Rust-App hält `app.lock` **nicht** (das VR-Panel zeichnet sie noch nicht – das macht weiter der Dienst). Ist der Dienst eingerichtet, übersetzt er neue Fotos, und die Main-Seite zeigt nur sein Ergebnis aus dem Cache (`check_awaited`), statt doppelt zu übersetzen. Ohne Dienst übersetzt die App selbst. / The Rust app does not hold app.lock; with the service set up, Main shows the service's result instead of translating twice.
- **Galerie → Editor:** „✂ Bearbeiten“ ruft `pages::editor::trim::open_file` und wechselt zur Editor-Seite.

### Seiten / pages (Details je Seite / details per page)

- Main: [parts/main.md](parts/main.md)
- Galerie / gallery: [parts/gallery.md](parts/gallery.md)
- Converter: [parts/converter.md](parts/converter.md)
- Editor – Kürzen & Zusammenfügen / trim & join: [parts/editor_trim.md](parts/editor_trim.md)
- Editor – Meme & Zuschneiden / meme & crop: [parts/editor_meme.md](parts/editor_meme.md)
- Optionen General + Übersetzung: [parts/options_general_translation.md](parts/options_general_translation.md)
- Optionen Shot + VR: [parts/options_shot_vr.md](parts/options_shot_vr.md)

---

## Starten / launching

### start-viewshot.sh (Projektordner / project folder)

- **DE:** Startet diese Arbeitskopie. Gibt es schon die gebaute Rust-Oberfläche (`target/release/linuxvr-viewshot`, sonst `target/debug/linuxvr-viewshot`), läuft die – sonst wie bisher die Python-Oberfläche über `UI/start.sh`. Das neue Slint-Crate baut darum später ein Programm mit genau diesem Namen.
- **EN:** Starts this working copy. If the built Rust UI exists (`target/release/linuxvr-viewshot`, otherwise `target/debug/linuxvr-viewshot`) it runs that – otherwise the Python UI via `UI/start.sh` as before. That's why the new Slint crate will build a program with exactly this name.

- **DE (neu):** Ohne gebaute Rust-App startet das Skript nicht mehr die Python-Oberfläche, sondern sagt, wie man die App baut (`cargo build --release -p linuxvr-viewshot-app`). Die alte Zeile steht auskommentiert darin; `UI/start.sh` geht weiter von Hand.
- **EN (new):** Without a built Rust app the script no longer falls back to the Python UI – it prints the build command. `UI/start.sh` still works by hand.

### LinuxVR-ViewShot.desktop (nur lokal / local only)

- **DE:** Doppelklick-Starter für `start-viewshot.sh` mit festen Pfaden zu diesem Ordner – steht in `.gitignore`, kommt also nicht ins Repo.
- **EN:** Double-click launcher for `start-viewshot.sh` with fixed paths to this folder – listed in `.gitignore`, so it doesn't go into the repo.

---

## Pakete / packaging

Seit v1.2.2 liefern AUR, AppImage und `install.sh` die **Rust-App** aus – kein Python mehr. `UI/` bleibt vorerst liegen, wird aber nicht mehr eingepackt.
Since v1.2.2 AUR, AppImage and `install.sh` ship the **Rust app** – no Python. `UI/` stays for now but is not packaged.

| Datei / file | Was / what |
|---|---|
| `packaging/aur/PKGBUILD` | baut `-p linuxvr-viewshot-layer -p linuxvr-viewshot-daemon -p linuxvr-viewshot-app`; Layer + Dienst wie bisher nach `/usr/lib/linuxvr-viewshot/`, Manifest-Vorlage nach `/usr/share/linuxvr-viewshot/manifest/`, App als echtes Programm nach `/usr/bin/linuxvr-viewshot`, OCR-Modelle (eigene `source`-Einträge mit sha256) nach `/usr/share/linuxvr-viewshot/ocr-models/`. Python-Abhängigkeiten sind auskommentiert; `onnxruntime-cpu` ist optdepends / Python deps commented out, `onnxruntime-cpu` optional |
| `packaging/aur/linuxvr-viewshot.install` | Hinweis nach dem Update von < 1.2.2: PyQt6 & Co. braucht die App nicht mehr / note after updating from < 1.2.2 |
| `scripts/build_appimage.sh` | Version aus `app/Cargo.toml`. AppDir: `usr/share/linuxvr-viewshot/bin/linuxvr-viewshot` (die App), `…/lib/` (Layer, `viewshot-daemon`, `libonnxruntime.so.*`), `…/ocr-models/`, `…/manifest/`; `usr/bin/linuxvr-viewshot` ist ein Link. Weil die App in `…/bin/` liegt, findet `install.rs` `detect()` über die Ordner darüber `lib/liblinuxvr_viewshot_layer.so` → AppImage-Modus. `AppRun` startet die App direkt und meldet fehlende `libxkbcommon`/`libfontconfig`. Python-Teil auskommentiert / Python part commented out |
| `scripts/fetch_ocr.sh` | lädt die drei PP-OCRv6-Modelle (dieselben URLs + sha256 wie RapidOCR 3.10) nach `<ordner>/ocr-models/` und `libonnxruntime.so.1.22.0` (GitHub, passt zu `ort` 2.0.0-rc.10) nach `<ordner>/`; `--models-only` ohne onnxruntime. Benutzt von `build_appimage.sh` (Cache `~/.cache/linuxvr-viewshot-build/ocr`) und `install.sh` (`~/.local/lib/linuxvr-viewshot`) / downloads the OCR models and onnxruntime |
| `install.sh` | prüft git, cargo ≥ 1.95, pkg-config + fontconfig (kein Python), baut Layer (`install-layer.sh`) **und** App, lädt die Texterkennung (`VIEWSHOT_NO_OCR=1` = ohne; mit System-onnxruntime nur die Modelle), Befehl + Startmenü zeigen auf `target/release/linuxvr-viewshot` |
| `scripts/install-layer.sh` | `VERSION`-Datei jetzt aus `daemon/Cargo.toml` statt `UI/core/version.py` (= `layer_install::VERSION`) |
| `packaging/linuxvr-viewshot.desktop.in` | `StartupWMClass=linuxvr-viewshot` (= Wayland-App-ID aus `launch.rs`) |
| `scripts/bump_version.py` | setzt jetzt auch `app/Cargo.toml` + den App-Eintrag in `Cargo.lock` |

### daemon/src/ocr.rs – `bundle_dirs`

- **DE:** `bundle_dirs()` = Ordner, die zu dieser Installation gehören: jeder Ordner über dem Programm (oder dessen `share/linuxvr-viewshot`), in dem `manifest/linuxvr_viewshot.json.in` liegt (AppImage, Quellordner), plus `/usr/share/linuxvr-viewshot` (AUR). `find_onnxruntime` sucht zusätzlich in `<ordner>/lib` und `<ordner>`, `find_models` in `<ordner>/ocr-models` – so findet die App die mitgelieferte Texterkennung, und `service.rs` `copy_ocr` kopiert sie beim Einrichten des Dienstes nach `~/.local/lib/linuxvr-viewshot`. `bundle_dirs_from(exe, share)` ist die testbare Variante, doppelte Ordner fallen weg.
- **EN:** `bundle_dirs()` = folders that belong to this install: every folder above the program (or its `share/linuxvr-viewshot`) that contains the manifest template (AppImage, source folder), plus `/usr/share/linuxvr-viewshot` (AUR). `find_onnxruntime` also looks in `<dir>/lib` and `<dir>`, `find_models` in `<dir>/ocr-models` – so the app finds the bundled OCR and `copy_ocr` copies it to `~/.local/lib/linuxvr-viewshot` when setting up the service.
