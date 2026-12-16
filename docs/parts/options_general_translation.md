# Optionen → General + Übersetzung / Options → General + Translation

## Deutsch

### General-Tab
| Datei | Was |
|---|---|
| `app/ui/pages/options_general_state.slint` | Global `OptionsGeneralState` (alle Werte + Callbacks des Tabs), Structs `GeneralGame`, `GeneralFolder` |
| `app/ui/pages/options_general.slint` | Karten Community, Sprache (Knöpfe mit gemalter Flagge `Flag`/`FlagButton`), Design, Main-Seite, Aufräumen, Über – und die Reihenfolge aller Karten (`OptionsGeneral`, ruft beim Öffnen `refresh()`) |
| `app/ui/pages/options_general_cards.slint` | 📤 Ausgabe (OSC / Datei), ⚙ Hintergrund-Dienst, 📁 Ordner & Dateien (inkl. Sortier-Frage statt Dialog) |
| `app/src/pages/options/general.rs` | `setup` verbindet alle Callbacks; `refresh` liest ui.json/layer.json und füllt das Global; `test_output` (🧪 OSC + Datei), `sort_ask`/`sort_now` (🗂 über `viewshot_core::sort_folder`), Links (Discord, Ko-fi, VRChat, GitHub) per `xdg-open` |
| `app/src/pages/options/general/daemon.rs` | Dienst: installiert? (`~/.local/lib/linuxvr-viewshot/viewshot-daemon` + systemd-Socket), läuft? (`systemctl --user is-active`), zuletzt gespielte Spiele aus `layer.log`, Auswahl in layer.json (`daemon`, `daemon_apps`) |
| `app/src/pages/options/general/history.rs` | 🕘 „Nur die letzten behalten“: Auswahl-Werte, `trim` kürzt `history.json` sofort |

- Sprache: `crate::app::set_language` → ganze UI wechselt; danach `refresh` (Texte, die Rust baut).
- Design: `crate::theme::choose`.
- 🧭 Tour starten: Callback `start-tour()` – noch nicht verbunden, schreibt nur eine Log-Zeile (stderr).

### Übersetzungs-Tab
| Datei | Was |
|---|---|
| `app/ui/pages/options_translation_state.slint` | Global `OptionsTranslationState`, Structs `TrFavorite`, `TrTask` |
| `app/ui/pages/options_translation.slint` | ⭐ Favoriten (2 Spalten), Karte Übersetzungsdienst (Modus, Entscheidung, Main + Modell, Aufgaben-Zeilen, Sprachen, ☁/🔒-Hinweis, Auto-Übersetzen, Texterkennung) |
| `app/ui/pages/options_translation_blocks.slint` | Karte „Einstellungen“: „Einstellungen für“ + je Dienst ein Block (Lingva, Google, LibreTranslate lokal/online, DeepL, eigene API, Claude/Gemini/ChatGPT/Grok, Bild-LLM, eigener Befehl) + 🧪 Testen |
| `app/ui/pages/options_translation_widgets.slint` | `StatusText` (Farbe ok/bad/dim), `FormRow` (Beschriftung links), `Indented`, `ModelPicker` (Dropdown + „✏ Anderes Modell …“ mit Eingabefeld) |
| `app/src/pages/options/translation.rs` | `setup`: verbindet alle Callbacks mit `actions` |
| `translation/view.rs` | `Ctl` (Zustand: cfg, Sprache, Ollama-Modelle, Einträge der Dropdowns, gezeigter Dienst) und `push` – baut alles im Global aus ui.json neu |
| `translation/actions.rs` | Was bei jedem Klick passiert: speichern (`settings::update_file`), Main/Modus/Aufgabe wechseln, LibreTranslate suchen, KI installieren/anmelden, Ollama prüfen/installieren/Modell laden, Test |
| `translation/logic.rs` | Reine Regeln wie in translation.py: Favoriten, Gruppen (── Übersetzung ── / ── KI ──), `set_main`, `set_route`, Neu-senden-Schlüssel, Grafikspeicher-Werte, `translate_only` |
| `translation/models.rs` | Modell-Listen je KI (Liste aus `viewshot_core::i18n::models`, Bild-LLM/eigener Befehl: installierte Ollama-Modelle) + ⭐-Hinweis |
| `translation/setup_llm.rs` | KI-Programme: Status-Text, angemeldet?, kaputte npm-Version, Installier-Schritte (npm per pkexec, npm install / offizielles Skript), Login-Befehl, Ollama-Installier-Skript je Distro/Grafikkarte |
| `translation/net.rs` | Mini-HTTP (nur `http://`, std): LibreTranslate antwortet? Ollama läuft? |

- Beim Öffnen des Tabs (`init`) liest `refresh` ui.json neu (Änderungen von Main-Seite / VR-Panel sind dann drin) und baut alle Texte in der aktuellen Sprache.
- Dropdown-Überschriften (── … ──) sind nicht wählbar: Auswahl wird zurückgesetzt.
- Lange Dinge (LibreTranslate-Suche, Ollama, KI-Status, Installieren, Test) laufen im Thread.

## English

### General tab
- `options_general_state.slint`: global `OptionsGeneralState`; `options_general.slint`: community, language (flag buttons), theme, main page, cleanup, about + card order; `options_general_cards.slint`: output (OSC/file), background service, folders (inline sort question instead of a dialog).
- `general.rs`: callbacks, `refresh` (reads ui.json/layer.json), output test, folder sorting via `viewshot_core::sort_folder`, links via `xdg-open`. `general/daemon.rs`: service installed/running, recent games from `layer.log`, layer.json `daemon`/`daemon_apps`. `general/history.rs`: keep choices + trimming `history.json`.
- Language → `crate::app::set_language`, theme → `crate::theme::choose`. `start-tour()` is not connected yet (only logs to stderr).

### Translation tab
- Slint: state file, main file (favorites + service card), blocks file (per-service settings + test), widgets file (`StatusText`, `FormRow`, `Indented`, `ModelPicker`).
- Rust: `translation.rs` (wiring), `view.rs` (state `Ctl` + `push` rebuilding the global from ui.json), `actions.rs` (all click handlers), `logic.rs` (pure rules ported from translation.py), `models.rs` (model lists + badges), `setup_llm.rs` (CLI install/login/status, Ollama install script), `net.rs` (tiny std HTTP for LibreTranslate/Ollama checks).
- Opening the tab re-reads ui.json and relabels everything in the current language; header rows in dropdowns can't be picked; slow work runs in threads.

## Kompakteres Aussehen + Darstellung (Renderer) / Compact look + rendering

### Deutsch
- Alle Options-Seiten nutzen jetzt `OptCard` (neu in `widgets.slint`, importiert als `OptCard as Card`): Innenabstand 16/12 px, Abstand 8 px, Kartentitel 17 px, Radius wie Python (`Theme.radius` = 12 px). Kartenabstand 16 → 12 px, Seitenrand 24 → 20 px, Seitentitel 23 px. Die alte `Card` bleibt für die anderen Seiten unverändert.
- Eingabefelder: `RoundEdit` (neu in `widgets.slint`, importiert als `RoundEdit as LineEdit`) – rund (8 px) wie Pythons `QLineEdit`, blauer Rand bei Fokus, scrollt bei langem Text mit dem Cursor mit. Gleiche Schnittstelle wie `LineEdit` (`text`, `placeholder-text`, `enabled`, `input-type`, `edited`, `accepted`).
- Sprach-/Design-Knöpfe flacher (34 px statt 44 px). Die Flaggen sind keine Emojis, sondern aus Rechtecken/Pfaden gezeichnet → der Software-Renderer zeigt sie ohne Bilder an.
- Neue Karte „Darstellung“: Software (Standard) oder GPU. Gespeichert als `renderer` in ui.json (`renderer::choose`). `src/renderer.rs`: `apply` setzt beim Start (in `app::run`, vor dem ersten Fenster) `SLINT_BACKEND=winit-software` bzw. `winit-femtovg` – nur, wenn der Nutzer `SLINT_BACKEND` nicht selbst gesetzt hat. Hinweis „Wird nach Neustart aktiv“ wird orange, sobald die Wahl vom Startwert abweicht (`renderer-start`).
- `Cargo.toml`: slint-Features `backend-winit`, `renderer-software`, `renderer-femtovg`.
- Neue Texte: `renderer`, `renderer_hint`, `renderer_software`, `renderer_gpu`, `renderer_restart`.

### English
- All option pages now use `OptCard` (new in `widgets.slint`, imported as `OptCard as Card`): padding 16/12 px, spacing 8 px, card title 17 px, radius as in Python (12 px). Card gap 16 → 12 px, page margin 24 → 20 px, page title 23 px. The old `Card` stays unchanged for other pages.
- Text fields: `RoundEdit` (new in `widgets.slint`, imported as `RoundEdit as LineEdit`) – rounded (8 px) like Python's `QLineEdit`, blue border on focus, scrolls with the cursor for long text. Same interface as `LineEdit`.
- Language/theme buttons slimmer (34 px instead of 44 px). Flags are not emoji but drawn from rectangles/paths, so the software renderer shows them without images.
- New card "Rendering": Software (default) or GPU, saved as `renderer` in ui.json. `src/renderer.rs`: `apply` sets `SLINT_BACKEND=winit-software` / `winit-femtovg` at startup (in `app::run`, before the first window) unless the user already set `SLINT_BACKEND`. The "Takes effect after restart" hint turns orange once the choice differs from the start value.
- `Cargo.toml`: slint features `backend-winit`, `renderer-software`, `renderer-femtovg`.

## Eigene API (curl / Befehl / .py) / Custom API

### Deutsch
- `daemon/src/tr/custom.rs` = `UI/core/custom_translator.py` in Rust, gleiche Regeln: Kommentarzeilen weg, `\`/`^`-Zeilenumbrüche zusammen, `# response: pfad` merkt sich das Antwortfeld.
- **curl-Befehl** (`parse_curl`, `build_request`): wird nicht über eine Shell ausgeführt, sondern gelesen und mit `ureq` geschickt (15 s). `{text}` `{source}` `{target}` werden ausgefüllt (URL: `quote`, JSON: JSON-escaped, Formular: `quote_plus`); Doku-Beispiele ohne Platzhalter bekommen die üblichen Schlüssel (`q`/`text`, `source`/`from`, `target`/`to` …) gefüllt. Antwort: `extract_answer` sucht `translatedText`, `translation`, `translations.0.text` … oder den `# response:`-Pfad.
- **anderer Befehl** (`run_command`): direkt gestartet (keine Shell), ohne `{text}` kommt der Text über stdin; Fehlertexte wie in Python (`command not found`, `exited with`, `took longer than 15 s`).
- **.py-Datei** (`run_python`): Rust kann kein Python im selben Prozess ausführen – darum startet es `python3 -c <RUNNER> datei.py`. Der kleine Runner lädt die Datei wie `_run_python`, ruft `translate(text, source, target)` auf (Eingabe als JSON über stdin) und schreibt `{"result": …}` oder `{"error": "Typ: Text"}` als JSON auf stdout (`print` aus der Datei landet auf stderr). Die .py-Datei kann über `tr_custom_file` kommen (wie der `custom_file`-Parameter in Python) oder einfach als einziger Pfad im Schnipsel-Feld stehen (so wie der Hinweis „curl-Befehl, Programm oder .py-Datei“ es verspricht). Fehlt `python3`: klare Fehlermeldung beim Übersetzen und ⚠ `tr_custom_python_missing` unter dem Schnipsel-Feld (`OptionsTranslationState.custom-python-missing`, `logic::python_missing`).
- `services.rs`: `CUSTOM` ruft jetzt `custom::translate` (vorher nur „geht nur mit offener App“). `tr::is_configured`: eingerichtet = eigener Schnipsel (nicht leer, nicht das LibreTranslate-Beispiel) – wie `translation.is_configured`. Läuft damit in der Rust-App **und** im Hintergrund-Dienst. `LIBRE_EXAMPLE` liegt jetzt in `custom.rs`, die Optionen nehmen es von dort.

### English
- `daemon/src/tr/custom.rs` ports `UI/core/custom_translator.py`: curl commands are parsed and sent with `ureq` (no shell), other commands run directly (text via stdin when there's no `{text}`), answers are found like in Python (`# response:` path or the usual fields).
- `.py` files run in a `python3` subprocess with a tiny runner: same contract `translate(text, source, target) -> str`, input as JSON on stdin, `{"result"|"error"}` JSON on stdout, the file's own prints go to stderr. Picked via `tr_custom_file` or as the only path in the snippet field. Missing `python3` → clear error text + ⚠ hint below the snippet field.
- `services::translate` now runs the custom translator (Rust app and background service); `is_configured` matches Python.

## 💬 Feedback / Bug melden / Send feedback

### Deutsch
- Knopf **💬 Feedback / Bug melden** in der Community-Karte (`options_general.slint`, eigene Zeile unter den Links) → `FeedbackState.show()`.
- `app/ui/pages/options_general_feedback.slint`: Global `FeedbackState` (Art, Titel, Text, Name, 2 Kontakt-Zeilen, Häkchen, Vorschau, Status) und `FeedbackOverlay` – ein Overlay im Hauptfenster wie `PromptOverlay` (erbt von `Rectangle`, kein `PopupWindow` wegen des Slint-1.19.1-Fehlers). In `app.slint`: `if FeedbackState.open: FeedbackOverlay { }` (unter dem Prompt, damit Rückfragen darüber liegen). Inhalt in einer `ScrollView` (Breite = `visible-width`, damit lange Texte umbrechen statt den Dialog zu verbreitern); `WrapCheck` = Häkchen mit umbrechendem Text. Zähler `x / 100` über `character-count`.
- Art-Knöpfe: 💡 Wunsch · 💬 Feedback · 🐞 Bug · ❓ Sonstiges; Klick setzt „Systeminfos anhängen“ auf an bei Bug, sonst aus. Bei angehaktem Kasten zeigt ein Feld **genau** den Text, der mitgeht (`feedback::preview`). Logs: Hinweis, wie viele Zeichen aus welchen Dateien.
- **Senden** ist nur aktiv, wenn `problem(...)` leer ist (pure Callback → `feedback::check`, Hinweis in Orange, sobald etwas getippt ist) **und** das Einverständnis-Häkchen gesetzt ist.
- `app/src/pages/options/general/feedback.rs`: `setup` (von `general::setup` aufgerufen), `show` (Status leeren, Systeminfos + Log-Hinweis im Thread laden), `send` (Payload + Senden im Thread, Ergebnis per `upgrade_in_event_loop` → `finished`: grün + Titel/Text/Häkchen leeren, oder rote Fehlermeldung). `install_kind` macht aus `main_page::install::Mode` aur/appimage/source (dafür ist `install` jetzt `pub mod`).
- Logik: `daemon/src/feedback.rs` (siehe `docs/code-erklaerung.md`). Texte: `app/texts/feedback.json` (`feedback_*`, DE/EN/FR).
- Tests: `feedback::tests::helpers`, `feedback_dialog_screenshots` (leer + ausgefüllter Bug, dunkel/hell).

### English
- **💬 Send feedback / report a bug** button in the Community card opens `FeedbackOverlay` (overlay in the main window like the prompt, inherits `Rectangle` – no `PopupWindow` because of the Slint 1.19.1 bug). State in the global `FeedbackState`.
- Kind buttons (wish/feedback/bug/other; bug switches "attach system info" on), title/text with counters, optional name, two contact rows (Discord/E-Mail/Fluxer/VRChat/Other), system info preview showing exactly what is sent, logs hint, required consent tick. Send is enabled only when `feedback::check` passes and consent is ticked.
- `general/feedback.rs`: wiring, loading the preview in a thread, sending in a thread and showing success/error via `upgrade_in_event_loop`. Logic lives in `daemon/src/feedback.rs`; texts in `app/texts/feedback.json`.

## ⚡ Regeln ohne Main + ✖ Keine + adminforge / rules without main + none + adminforge (v1.2.4)

### Deutsch
- `OptionsTranslationState.main-visible` (neu): `view::push_service` setzt es auf `!tr::main_hidden(cfg)`. In `options_translation.slint` steht die Main-Zeile (Dienst + Modell) jetzt in `if OptionsTranslationState.main-visible:`; ist sie weg, erscheint der Hinweis `tr_main_hidden_hint` unter „Entscheidung“. Der ☁/🔒-Hinweis unten nennt dann den 🌐 Übersetzen-Dienst statt Main.
- `logic::task_entries`: zuerst „Wie Main“ (`""`, nur wenn Main sichtbar), dann `✖ Keine` (`tr::TASK_NONE`, Text `tr_task_none`), dann die Dienste. `view::task_row` nimmt `tr::shown_task_choice` (bei ausgeblendetem Main steht da die Main-KI mit Namen + ihr Modell) und zeigt bei ✖ Keine `tr_task_none_hint` bzw. bei Übersetzen `tr_task_none_hint_translate` („übersetzt wird mit {service}“).
- `actions::set_model` + `logic::resolved_task_key`: Modell gewählt in einer Aufgabe, die noch „Wie Main“ (`""`) war, während Main ausgeblendet ist → die Main-KI wird fest für die Aufgabe gespeichert, damit das Aufgaben-Modell gilt.
- LibreTranslate online: `logic::LIBRE_ONLINE_PRESETS` hat jetzt 3 Einträge (`""` = de.libretranslate.com, libretranslate.com, `https://translate.adminforge.de`); in `options_translation_blocks.slint` steht der neue Eintrag in der Liste, „Custom server …“ ist jetzt Index 3 (Textfeld bei `online-server-index == 3`). Der Standard (`DEFAULT_LIBRE_ONLINE_URL`) bleibt.
- Tests: `logic::tests::rules_drop_same_as_main_and_offer_none`, `tests::rules_hide_main_and_none_screenshots` (Bilder `options_translation_rules_none_de_dark.png`, `options_translation_ai_none_de_dark.png`).

### English
- New `main-visible` state; the main row (service + model) is only shown when `!tr::main_hidden(cfg)` (i.e. not automatic + ⚡ rules); otherwise the hint `tr_main_hidden_hint` shows and the privacy line names the translate service.
- Task combos: "Same as main" (only while main is visible), then `✖ None`, then the services. Rows show `tr::shown_task_choice` (the real main AI + model when main is hidden) and a short hint for ✖ None. Picking a model in a row that was still "Same as main" stores the main AI for that task so the task model applies.
- LibreTranslate online presets: added `https://translate.adminforge.de`; "Custom server …" moved to index 3. Default URL unchanged.

## 🧭 Einstellungen für: 🌐 Übersetzer / 🤖 KI (v1.2.4)

- **DE:** `TrSettingsCard` hat zwei `TabButton` (`settings-ai`, Callback `settings-group-chosen`). Die Auswahlliste darunter kommt aus `logic::settings_entries(ai)` und zeigt nur die gewählte Gruppe, ohne Überschriften. Beim Wechsel wählt `logic::group_start` den Main-Dienst, sonst den Übersetzen-Dienst, sonst den ersten der Gruppe.
- **EN:** `TrSettingsCard` has two `TabButton`s; the list below only shows the chosen group (`logic::settings_entries`). `logic::group_start` picks main, else the translate service, else the first one of the group.

## ℹ Modus ausgegraut / mode greyed out (v1.2.4)

- **DE:** `InfoTip` (`options_translation_widgets.slint`) ist ein kleines „i“ mit Tooltip. Es steht im Label von „Modus“ (`FormRow.info`), solange `route-enabled` false ist (keine KI als Main), und zeigt `tr_route_hint_noai`. Die Hinweiszeile unter dem Feld erscheint nur noch, wenn der Modus wählbar ist.
- **EN:** `InfoTip` is a small "i" with a tooltip. It sits next to "Mode" while `route-enabled` is false (no AI as main) and shows `tr_route_hint_noai`. The hint line below the field only shows while the mode can be changed.
- **DE:** `FormRow` hat die Eigenschaft `info`: Ist sie nicht leer, steht das „i“ rechts im Label. Main und Entscheidung nehmen `tr_info_main` / `tr_info_classify`, die Aufgaben bekommen `TrTask.info` aus `view::task_row` (`tr_info_translate`, `tr_info_explain`, `tr_info_answer`). Die lange Zeile `tr_classify_hint` unter „Entscheidung“ wird nicht mehr angezeigt. Ändern sich empfohlene Modelle, nur diese Texte anpassen.
- **EN:** `FormRow` has an `info` property that puts the "i" into the label. Main and Decision use `tr_info_main` / `tr_info_classify`, the tasks get `TrTask.info` from `view::task_row`. The long `tr_classify_hint` line is no longer shown. If recommended models change, only edit these texts.

## 🐞 Feedback-Karte + 🎨 Design & Darstellung / feedback card + theme & rendering (v1.2.4)

- **DE:** In `options_general.slint` ist der Feedback-Knopf aus `CommunityCard` in die neue `FeedbackCard` direkt darunter gewandert (öffnet weiter `FeedbackState.show()`). `ThemeCard` und `RendererCard` sind jetzt zusammen `AppearanceCard`. Texte: `feedback_card`, `feedback_card_hint`, `appearance_card`.
- **EN:** The feedback button moved from `CommunityCard` to the new `FeedbackCard` right below it. `ThemeCard` and `RendererCard` are merged into `AppearanceCard`.
