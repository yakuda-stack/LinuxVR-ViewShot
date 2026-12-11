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
| translators.py, custom_translator.py | daemon/src/tr/services.rs | ✅ (custom: check / prüfen) |
| llm_translator.py | daemon/src/tr/llm.rs | ✅ |
| vision.py | daemon/src/tr/vision.rs | ✅ |
| task_rules.py | daemon/src/tr/rules.rs | ✅ |
| overlay.py | daemon/src/overlay.rs | ✅ |
| output.py | daemon/src/output.rs | ✅ |
| paths.py | daemon/src/paths.rs | ✅ |
| config.py, layer_config.py | daemon/src/settings.rs | 🟡 read + single values / lesen + einzelne Werte |
| gifshrink.py | daemon/src/gifshrink.rs | ✅ |
| clipboard.py, share.py, uploader.py | daemon/src/actions.rs | ✅ |
| i18n.py, i18n_fr.py | daemon/src/i18n.rs (contract.json) | 🟡 DE/EN only? FR check / prüfen |
| history.py | tr/mod.rs, app.rs | 🟡 check / prüfen |
| tags.py, qr.py | actions.rs reads tags.json | ❌ detection missing (crate `rqrr` is in Cargo.toml but unused) / Erkennung fehlt |
| convert.py (ffmpeg) | – | ❌ |
| app_update.py | – | ❌ |
| desktop_shot.py (KDE portal) | – | ❌ |
| pkginstall.py, osinfo.py, terminal.py | – | ❌ |
| layer_install.py, sort_folder.py | – | ❌ |
| version.py | Cargo.toml version | 🟡 |
| tour_steps.py + ui/tour.py (🧭 Tour) | – | ❌ Slint: same steps, golden frame + ⓘ + card / gleiche Schritte |

## 2. Desktop UI / Desktop-Oberfläche

`UI/ui/` (mainwindow, pages, welcome, dialogs, ~7k lines) → new crate with **Slint**
(like Dream-LLMChatBox / wie bei Dream-LLMChatBox). `vr_panel.py` is already `daemon/src/panel.rs`.

## 3. Order / Reihenfolge

- [ ] Split `daemon` into lib + bin (`src/lib.rs` with the modules, `main.rs` only calls) –
      so a new UI crate can use the same code / damit eine neue UI denselben Code nutzt
- [ ] Missing core parts (table ❌) into the lib / Fehlende Core-Teile (❌) in die lib
- [ ] New crate `ui/` (Slint): main window + sidebar / Hauptfenster + Seitenleiste
- [ ] Pages one by one: Main → Gallery → Options → Converter / Seiten nacheinander
- [ ] Packaging (AppImage, AUR) without Python / Pakete ohne Python
- [ ] Remove `UI/` / `UI/` entfernen

## Notes / Hinweise

- Python and Rust must use the same files (ui.json, layer.json, translations.json, tags.json)
  until the switch / Bis zum Umstieg dieselben Dateien nutzen.
- `scripts/make_daemon_contract.py` + `tests/` keep Python and Rust in sync – keep them until the end.
