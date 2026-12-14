# Rust port – plan / Rust-Umbau – Plan

Goal: replace the Python UI (`UI/`, ~15k lines) with Rust, step by step.
Ziel: die Python-UI (`UI/`, ~15k Zeilen) Schritt für Schritt durch Rust ersetzen.

Good news / Gute Nachricht: `daemon/` already does most of `UI/core/` in Rust.
`daemon/` kann schon das meiste aus `UI/core/` – in Rust.

## 1. `UI/core` → Rust

| Python | Rust today / Rust heute | Status |
|---|---|---|
| ocr.py | daemon/src/ocr.rs (+ imgops.rs) | ✅ |
| translation.py | daemon/src/tr/mod.rs | ✅ |
| translators.py, custom_translator.py | daemon/src/tr/services.rs, daemon/src/tr/custom.rs | ✅ (custom: curl + command in Rust, .py via `python3`) |
| llm_translator.py | daemon/src/tr/llm.rs | ✅ |
| vision.py | daemon/src/tr/vision.rs | ✅ |
| task_rules.py | daemon/src/tr/rules.rs | ✅ |
| overlay.py | daemon/src/overlay.rs | ✅ |
| output.py | daemon/src/output.rs | ✅ |
| paths.py | daemon/src/paths.rs | ✅ |
| config.py, layer_config.py | daemon/src/settings.rs | 🟡 read + single values / lesen + einzelne Werte |
| gifshrink.py | daemon/src/gifshrink.rs (+ `compress`, `make_backup`) | ✅ |
| clipboard.py, share.py, uploader.py | daemon/src/actions.rs | ✅ |
| i18n.py, i18n_fr.py | daemon/src/i18n.rs (contract.json) | 🟡 DE/EN only? FR check / prüfen |
| history.py | tr/mod.rs, app.rs | 🟡 check / prüfen |
| tags.py, qr.py | daemon/src/tags.rs, qr.rs (rqrr) | ✅ (background queue / Warteschlange → UI) |
| convert.py (ffmpeg) | daemon/src/convert.rs | ✅ |
| editor.py (✂ trim, 🔗 join, 🖼 meme, 🎞 strip) | daemon/src/editor.rs | ✅ |
| app_update.py | daemon/src/app_update.rs | ✅ |
| desktop_shot.py (KDE portal) | daemon/src/desktop_shot.rs | 🟡 spectacle ✅, shortcut portal (D-Bus, needs `zbus`) → UI step |
| pkginstall.py, terminal.py | daemon/src/pkginstall.rs, terminal.rs | ✅ |
| osinfo.py | – | ➖ not needed on Linux / unter Linux nicht nötig (Windows later: `CREATE_NO_WINDOW`) |
| layer_install.py, sort_folder.py | daemon/src/layer_install.rs, sort_folder.rs | ✅ |
| version.py | Cargo.toml version | 🟡 |
| tour_steps.py + ui/tour.py (🧭 Tour) | – | ❌ Slint: same steps, golden frame + ⓘ + card / gleiche Schritte |

## 2. Desktop UI / Desktop-Oberfläche

`UI/ui/` (mainwindow, pages, welcome, dialogs, ~7k lines) → crate `app/` with **Slint** (✅, see / siehe [code-erklaerung.md](code-erklaerung.md))
(like Dream-LLMChatBox / wie bei Dream-LLMChatBox). `vr_panel.py` is already `daemon/src/panel.rs`.

## 3. Order / Reihenfolge

- [x] Split `daemon` into lib + bin (`src/lib.rs` with the modules, `main.rs` only calls) –
      so a new UI crate can use the same code / damit eine neue UI denselben Code nutzt
- [x] Missing core parts (table ❌) into the lib / Fehlende Core-Teile (❌) in die lib
- [x] New crate `app/` (Slint): main window + sidebar, dark/light/system, DE/EN/FR / Hauptfenster + Seitenleiste
- [x] Pages: Main → Gallery → Options → Converter → Editor → 🧭 Tour / Seiten
- [ ] Still missing in the Rust app / Fehlt noch in der Rust-App:
  - 🪟 VR panel drawn by the app (the background service keeps doing it – the Rust app does NOT hold app.lock) / VR-Panel zeichnet weiter der Dienst
  - ✅ 🎥 desktop GIF + 🖥 window setup + 🖥 screenshot shortcut (PipeWire / portal via `zbus`) / Desktop-GIF, Fenster-Setup, Screenshot-Kürzel – done: `daemon/src/portal.rs`, `screencast.rs`, `stream_rec.rs` (`viewshot-daemon --stream-rec [--setup]`), `desktop_shot::run_shortcut`; Python helper only as last fallback / Python-Helfer nur noch als letzte Möglichkeit
  - ✅ 👋 welcome dialog + 🗂 sort question on first start / Willkommen + Sortier-Frage beim ersten Start – `app/src/welcome.rs`, `app/src/prompt.rs`, `app/ui/prompt.slint`
  - ✅ ⧉ pop-out windows (translation, history), tooltips / ausklinkbare Fenster, Tooltips – `app/src/pages/main_page/popout.rs`, `app/ui/pages/main_popout.slint`, `TipBox` + Slint `Tooltip`
  - ✅ custom API (curl / command / .py file) / eigene API – `daemon/src/tr/custom.rs` (curl + command in Rust, .py via `python3` subprocess / Unterprozess)
- [x] Packaging (AppImage, AUR, install.sh) without Python / Pakete ohne Python – ship the Rust app (`linuxvr-viewshot`), OCR via `scripts/fetch_ocr.sh` / AUR sources (see [code-erklaerung.md](code-erklaerung.md#pakete--packaging))
- [x] Remove `UI/` / `UI/` entfernen (+ `tests/`, `scripts/export_texts.py`, `scripts/make_daemon_contract.py` – `app/texts/*.json` und `daemon/contract.json` sind jetzt selbst die Quelle / are the source now)

## Notes / Hinweise

- Python and Rust must use the same files (ui.json, layer.json, translations.json, tags.json)
  until the switch / Bis zum Umstieg dieselben Dateien nutzen.
- `scripts/make_daemon_contract.py` + `tests/` keep Python and Rust in sync – keep them until the end.
