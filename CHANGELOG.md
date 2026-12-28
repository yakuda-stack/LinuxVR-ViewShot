# Changelog

## [v1.3.1] – 2026-12-28
- **🔀 VR mirror: switch viewers to a desktop window:** for game menus that are missing in the VR picture (e.g. Cyberpunk). *Options → VR mirror → Switch what viewers see*: choose a window once, then switch between VR and desktop. It happens inside the mirror window, so OBS keeps the same source. The mirror always starts with VR; if the window closes, it goes back to VR on its own. Also as a command: `linuxvr-viewshot --mirror-switch` (or `… vr` / `… desktop`) (`app/src/mirror/desktop.rs`, `app/src/mirror/switch.rs`, `app/src/pages/options/mirror/source.rs`, `daemon/src/screencast.rs` `with_token`, `pick_again`)
- **⌚ Button for it on the WayVR watch:** the app detects the WayVR default design and Cubee's design and shows your watch (with your time zones). Click any button to replace it, or a plus to add the new one there, then *Add it now*. Other designs: all buttons are listed, each with *Replace* and *Next to it*. Asks before dashboard, edit mode or keyboard are replaced; with backup and undo; the code can still be copied. The button lights up while viewers see the desktop (`app/src/wayvr.rs`, `app/src/wayvr/`, `app/src/pages/options/mirror/wayvr.rs`, `app/ui/pages/options_mirror_wayvr.slint`)
- **💡 Good to know:** the layer itself didn't change. If you installed it through the app, the app still offers the layer update because of the new version number – your current one keeps working until then. The desktop window needs `gstreamer`, `gst-plugins-base` and `gst-plugin-pipewire`

## [v1.3.0] – 2026-12-27
- **⬛ VR mirror: no more black bar (Cyberpunk VR):** some games deliver the eye picture with a black strip at the side. With *both eyes* the mirror blended into that strip, so a black bar was in the stream. The layer now finds such a strip on its own and cuts it off before the eyes are put together – with *both eyes* the other eye fills the gap, with one eye the picture gets a little narrower. Dark scenes don't count as a strip (`layer/src/mirror/border.rs`, `gpu.rs` `record` / `work`, `mod.rs` `draw`, `view.rs` `cropped`). **Needs the new layer:** update the layer once and restart the VR game
- **📦 AppImage starts on older systems again:** the 1.2.9 AppImage needed a very new glibc. It is now built with `cargo zigbuild` against glibc 2.35, and the build stops if a program needs more (`scripts/build_appimage.sh`, `docs/appimage.md`)

## [v1.2.9] – 2026-12-24
- **📺 VR mirror (off by default):** new tab *Options → VR mirror* – opens a window that shows what you see in the headset, made for OBS / live streams. Also works with games that show no picture on the PC. Only the game's picture is copied: WayVR, the red frame and the ViewShot panel are never in it. The game doesn't wait for the copy, and while the mirror is off nothing is copied. Vulkan games only (`layer/src/mirror/`, `app/src/mirror.rs`, `app/src/pages/options/mirror.rs`, details in `docs/parts/mirror.md`)
- **👁 Left or right eye dominant:** left eye only, right eye only, or **both eyes with one dominant** – the dominant eye is the main picture, the other one only fills in the edge, so the picture is wider and nothing is blended half and half. Plus zoom, height and smoothing against head shake
- **⚙ Quality:** **1080p / 60 fps** by default, up to 4K / 120 at your own risk. Full screen with double-click or F11, Esc = back
- **🎯 Use only the VR mirror:** one switch turns off frame gesture, panel, hand button, translation, recording display and background service in VR – for people who only want the mirror. All settings are kept (`mirror_only` in `layer.json`, `layer/src/config.rs` `applied`)
- **⌨ Open it without the app:** `linuxvr-viewshot --mirror` opens just the mirror window, e.g. from a terminal or a keyboard shortcut
- **💡 Good to know:** some games (e.g. Portal 2) slow down when their window on the PC isn't active – click into the game window once and keep the mirror on the second screen
- **Needs the new layer:** update the layer once and restart the VR game

## [v1.2.8] –  23.12.26
- **🚀 Choose the language on first start:** the welcome popup now has the buttons *English / Deutsch / Français*, and new installs start in **English** instead of German (existing settings are not changed). The **translation target follows the chosen language** on the first start – as long as it still matches the app language; it can be changed any time under *Translate to* (`app/src/welcome.rs` `run`, `app/src/app.rs` `set_first_language`, `app/src/tour.rs` `start_first`, `daemon/src/settings.rs` `NEW_INSTALL`). Idea from the community
- **🎬 Tutorial video inside the app:** new last step of the 🧭 tour (14 instead of 13) plays a 96 s video: which finger on grip and trigger, hands apart → red frame, tap the right trigger = photo, hold = GIF, left trigger = mode, what to do if no frame appears, and the 🪟 panel on the hand: photo with numbers on top, translation below, open/close it with the button + laser. German and English (French shows the English one), with play/pause and a clickable progress bar. No ffmpeg needed – the app decodes it itself with `openh264` + `mp4`, which the layer already uses (`app/src/tutorial.rs`, `app/ui/tutorial.slint`, `app/assets/tutorial_*.mp4`). Idea from the community
- **🌍 Meme editor hint follows the language:** the note *Impact isn't installed …* (and *Downloading fonts …*) stayed in the language the app had when the fonts were loaded – switching the language in *Options* left it in English/German. The note now stores its text key and Slint translates it live (`app/src/pages/editor/meme/controller.rs` `install_engine`, `fonts_done`, `app/src/pages/editor/meme.rs` `on_install_fonts`, new property `font-note-key` in `app/ui/pages/editor_meme_state.slint`, `app/ui/pages/editor_meme.slint`)
- **📖 README updated for the Rust app:** short feature overview at the top (incl. 🔫 weapon detection, ✂ editor with meme maker, 🔄 converter), the full list folds away under *All features*, new section *Why an OpenXR layer?*, the project layout lists the real Rust files (`layer/`, `daemon/`, `app/`) instead of the old Python ones, and the tip *turn it off for one game* explains where the Steam launch option goes
- **📷 Real screenshots:** main page, gallery, editor, meme maker and the new converter picture are now taken from the app itself, EN + DE (`assets/screens/`)

## [v1.2.7] –  23.12.26
- **🎮 SteamVR part removed for now:** on Linux SteamVR currently gives an overlay app neither a readable mirror texture (`GetMirrorTextureGL` returns scrambled stripes on AMD) nor screenshots (`TakeStereoScreenshot` → "Failed to get the correct textures", the built-in screenshot fails too). Capturing the "VR View" window worked, but only with the window open and the crop was unreliable. So `viewshot-steamvr`, the `backend/` crate, the *VR system* card in *Options → VR* and the `vr_backend` setting are gone again; the OpenXR layer works with every runtime again, **including SteamVR as OpenXR runtime** (in 1.2.6 the layer stepped aside there). Reported to Valve; the work is kept in the git branch `steamvr-wip` and comes back once SteamVR is fixed. Building no longer needs `cmake` / `clang`

## [v1.2.6] – 2026-12-21
- **🟥 Frame comes back on its own:** if the runtime (e.g. WiVRn) rejects the red frame, the layer now pauses 3 s and tries again – before, the frame was gone until the game restarted. Only after 5 rejects in a row it stays off and writes `~/.local/state/linuxvr-viewshot/frame_off`. New `layer.json` key `frame_reset`: when the number changes, the layer rebuilds the frame (for an upcoming restart button). Swapchain errors count the same way (`layer/src/lib.rs` `frame_rejected`, `frame_paused`, `frame_check_reset`, `layer/src/config.rs`). **Needs a layer rebuild.** Reported by the community
- **🎮 SteamVR (OpenVR) – first step, for Valve Index & co. on Linux:** new program `viewshot-steamvr` (`steamvr/`) runs as a SteamVR overlay instead of the OpenXR layer. It reads the controllers through SteamVR Input (own action set + default bindings for Index, Touch and Vive, `steamvr/bindings/`), uses the same frame gesture as the layer (`gesture.rs`, incl. 🔫 Auto), draws the red frame and the type icon as overlays (`steamvr/src/overlays.rs`), vibrates, and takes the **photo from SteamVR's mirror image** of the eye (OpenGL via EGL, `steamvr/src/mirror.rs`) – cropped the same way as in the layer (`frame::crop_rect`) and saved into the same photo folder, so the background service translates it as usual. It registers itself for **autostart with SteamVR** (`.vrmanifest`, `steamvr/src/autostart.rs`; `viewshot-steamvr --remove-autostart` undoes it). Not yet under SteamVR: 🪟 panel, 🔘 hand button, GIF/video and 🔁 Lens / 📌 Pin (holding the shutter takes a photo). **Untested on real SteamVR hardware so far** – feedback welcome
- **🥽 VR system: Auto / SteamVR / OpenXR** (*Options → VR → VR system*, `layer.json` key `vr_backend`): Auto = if SteamVR is the active OpenXR runtime, the OpenXR layer stays out of the way and `viewshot-steamvr` takes over; otherwise the layer works as before (WiVRn / Monado). The card shows what is running right now and has a **▶ Start the SteamVR part** button (copies the program out of the AppImage to `~/.local/lib/linuxvr-viewshot` first, so the autostart path stays valid). Detection lives in the new small crate `backend/` (`viewshot_backend`), shared by layer, app and `viewshot-steamvr`
- **🧱 Layer as library too:** `layer/` is now also an `rlib`, and `config`, `frame`, `gesture`, `icons`, `panel`, `save`, `log` are public – `viewshot-steamvr` reuses them instead of copying. Building needs `cmake` + `clang` for the SteamVR part (AUR makedepends; `install.sh` skips it if they're missing)
- **📢 Notices from GitHub without an update:** the app reads `notice.json` from the repo once at start (`raw.githubusercontent.com`, same moment as the update check) and shows it as a pop-up in DE/EN/FR – only when `"active": true`, only once per `id` (stored as `notice_seen` in `ui.json`), optionally only for versions below `below_version`, with an optional "Learn more" link (https only). No internet = nothing shown. First use: the upcoming rename to **ViewShot** / AUR package `vr-viewshot` – the notice is already prepared but switched off (`daemon/src/notice.rs`, `app/src/notice.rs`, `notice.json`, texts `notice_ok` / `notice_more`)
- **💡 Wishes are easier to find:** the card in *Options → General* is now called *💡 Wishes, feedback & bug reports* and has three buttons – **💡 Make a wish**, **🐞 Report a bug** and **💬 Feedback** – each opens the dialog with the right type already picked. Many users didn't know they can send feature wishes there (`app/ui/pages/options_general.slint` `FeedbackCard`, `app/texts/feedback.json`)

## [v1.2.5] – 2026-12-17
- **⏱ Separate intervals for 🔁 Lens and 📌 Pin + "only once":** Pin got its own slider (`pin_interval_s`, default 3 s) next to Lens (`live_interval_s`), in *Options → VR* and in the VR panel (⚙ → 🥽 VR → 🔁 Lens / 📌 Pin). Slider at **0 = translate only once** – e.g. Pin for static signs while Lens keeps live-translating every 3–5 s. The translation stays until a new frame is opened. The layer writes the interval into the live picture (`ViewShot-Interval`), so service and app know when a picture is "old" (`layer/src/config.rs` `live_interval(pin)`, `layer/src/lib.rs` `Live::next`, `layer/src/save.rs`, `daemon/src/tags.rs` `live_interval_s`, `daemon/src/app.rs`, `app/src/pages/main_page/live.rs`, `"fmt_zero"` in `daemon/contract.json`). Ending the VR session now also removes the live picture. **Needs a layer rebuild.** Idea from the community
- **📷 New README screenshots:** 6 pictures right at the top (translation over the original, VR panel, main page, VR settings, gallery, editor) and 6 more under *Screenshots* – desktop app and VR panel, separate English and German versions (`assets/screens/`)

## [v1.2.4] – 2026-12-16
- **🎮 Quest 3 / Quest Pro controllers:** the layer now also knows the extension names of these controller profiles (`meta/touch_controller_plus`, `facebook/touch_controller_pro`), not only the OpenXR 1.1 names. xrizer 0.6+ uses the extension name for Quest 3, so ViewShot got no controller input there: no frame gesture, no button on the hand, no laser (`layer/src/bindings.rs` `PROFILES`). **Needs a layer rebuild.**
- **⚡ Rules mode hides "Main":** with 🤖 automatic + decision ⚡ *Rules* no AI decides anything, so the **Main** service/model row is hidden in *Options → Translation* and in the VR panel (⚙ → 🌐 Translation → 🧩 Services). Each task row then shows the service it really uses (former *Same as main* shows the main AI by name; picking a model there stores it for that task). If a task's service fails, the 🌐 Translate service (then Lingva/Google) steps in instead of the hidden main AI (`daemon/src/tr/mod.rs` `main_hidden`, `shown_task_choice`, `fallback_method`, `try_order`, `app/src/pages/options/translation/view.rs`, `daemon/src/panel.rs` `item_shown`, `"when": "main"` in `daemon/contract.json`)
- **✖ None per task:** *Translate*, *Explain context* and *Answer question* get the choice **✖ None** (app + VR panel, ui.json value `none`): Explain/Answer are skipped and the text is only translated; Translate uses no AI – your main service if it is a plain translator, otherwise Lingva. All tasks on ✖ None + ⚡ Rules = no AI is ever called (`daemon/src/tr/mod.rs` `TASK_NONE`, `task_method`, `plain_method`, `translate_without_ai`, `daemon/src/app.rs` `picks` / `choice_items`, new texts `tr_task_none*`, `tr_main_hidden_hint`)
- **🌐 New default for new installs:** translation starts with **LibreTranslate online** on `https://translate.adminforge.de` (free, no API key) instead of Lingva, with ⚡ *Rules* as decision once an AI is picked as Main (without an AI the mode stays ✋ manual). Existing settings are not changed (`daemon/src/settings.rs` `NEW_INSTALL`, `seed_new_install`, `app/src/app.rs`)
- **🧭 Easier to find translators:** *Options → Translation → Settings for* has two buttons **🌐 Translators** / **🤖 AI**; the list below only shows that group, so translators are no longer hidden above the AIs (`app/ui/pages/options_translation_blocks.slint`)
- **ℹ Why is Mode greyed out?** *Options → Translation → Mode* shows an **i** next to the locked field; hover it to read why automatic needs an AI as Main (`app/ui/pages/options_translation_widgets.slint` `InfoTip`)
- **ℹ Short explanations for every task:** *Main*, *Decision*, *Translate*, *Explain context* and *Answer question* have an **i** too: what it does and which model is recommended (local e.g. `qwen3-vl:8b` / `gemma3:12b`, online e.g. ChatGPT) (`app/texts/options_general_translation.json` `tr_info_*`)
- **🐞 Feedback has its own card:** *Options → General* shows **Feedback & bug reports** right below Community, the button is no longer hidden between the links. **🎨 Theme & rendering** are now one card (`app/ui/pages/options_general.slint` `FeedbackCard`, `AppearanceCard`)
- **🧩 Missing programs can be installed from the app:** text recognition, ffmpeg, GStreamer/PipeWire (desktop GIF), clipboard tool, Spectacle and Python get **⬇ Install** + **🔗 Website** right where they are missing, plus one overview in *Options → General → Helper programs* with *Install everything missing*. New installs are asked once in the welcome dialog. Uses pacman / dnf / apt / zypper with the right package names (password dialog, otherwise a terminal); if neither works the command is shown. Outside Arch, text recognition is downloaded without root (`scripts/fetch_ocr.sh` is built in) (`daemon/src/needs.rs`, `daemon/src/pkginstall.rs`, `app/src/needs.rs`, `app/ui/needs.slint`)
- **🐧 Other distros:** videos no longer need `libx264` – if ffmpeg lacks it (Fedora `ffmpeg-free`, openSUSE), `libopenh264` or `mpeg4` is used (`convert::h264_args`). The desktop GIF check now also finds missing GStreamer plugins (`y4menc`, `videoconvert`). onnxruntime is also found in Debian/Ubuntu's library folder
- **🔤 Text recognition check is real now:** the app loads onnxruntime before it says ✔. Renamed, broken or too old copies (older than 1.22, e.g. on Fedora 43 – they crashed the OCR) are skipped, and the system library is no longer copied to `~/.local` (the copy broke after protobuf updates). The overview shows which file is used (`daemon/src/ocr.rs` `usable`, `app/src/pages/main_page/service.rs`, `install.sh`)
- **📦 AUR:** `onnxruntime` is a normal dependency now, so text recognition works right after installing (any variant: cpu, cuda, rocm)
- **🖼 `qwen3-vl:8b`** is in the model list of the local image LLM
- **LibreTranslate online:** new server preset `https://translate.adminforge.de` next to de.libretranslate.com and libretranslate.com (`app/src/pages/options/translation/logic.rs` `LIBRE_ONLINE_PRESETS`, `app/ui/pages/options_translation_blocks.slint`)

## [v1.2.3] – 2026-12-14
- **🔗 QR codes in the VR panel:** the background service now also looks for QR codes when it reads a new photo (same worker thread as OCR/translation). Up to 3 codes show as rows at the bottom of the translation area (🔗 links, ▣ other text, long ones cut with …) – also with the photo hidden or the side panel closed, not during 🔁 Lens. Tapping a link opens it in the desktop browser (`xdg-open`, only http(s)/www links), tapping other codes copies the text (`daemon/src/qr.rs` `link_url` / `open_link`, `daemon/src/actions.rs` `spawn_detached`, `daemon/src/panel.rs` `qr_row`, `Action::QrOpen`, `daemon/src/app.rs` `qr_click`, new texts `vr_qr_opened` / `qr_copied` in `daemon/contract.json`)
- **🖼 Gallery picker in the meme editor scrolls again:** "GIF / video from the gallery" showed only a few tiles in the middle and could not scroll, so older photos could not be picked. The tiles now fill the window and the list scrolls (`app/ui/pages/editor_meme_parts.slint`, `PickerPopup` – same way as the converter picker)
- **🧹 clippy with newer Rust:** `as_chunks::<4>()` instead of `chunks_exact(4)` for emoji pixels (`app/src/pages/editor/meme/text.rs`)
- **CI:** GitHub tests install the fontconfig dev files the Rust app needs

## [v1.2.2] – 2026-12-14
- **🧹 Python app removed:** the old PyQt6 UI (`UI/`), its Python tests (`tests/`) and the two scripts that read it (`scripts/export_texts.py`, `scripts/make_daemon_contract.py`) are gone – the Rust app is the only app now. Texts live in `app/texts/*.json`, the service contract in `daemon/contract.json`, the version in `app/Cargo.toml` (`scripts/bump_version.py`). Update check and the "layer outdated" hint work as before (Main page + VR panel)
- **🦀 Rust port, step 1 + start of step 2** (nothing changes in the app yet): the background service is now a library (`viewshot_core`, `daemon/src/lib.rs`) plus the program (`main.rs` only calls) – the future Rust UI will use the same code. New in the library: **🔄 Converter** (`daemon/src/convert.rs`, video → GIF like `UI/core/convert.py`), **✂ Editor** (`daemon/src/editor.rs` – trim, join with cut parts, meme, film strip, preview; commands word for word like `UI/core/editor.py`) **🗜 compress GIF** in-process (`gifshrink::compress`, `make_backup`), **🗂 tidy photo folder** (`sort_folder.rs`), **⬆ update check** (`app_update.rs`), **layer copy** for AppImage/AUR (`layer_install.rs`), **package install** via pkexec (`pkginstall.rs`) **open in terminal** (`terminal.rs`), **🔳 QR codes** with `rqrr` (`qr.rs` – the *unused dependency* warning is gone), **📝 photo tags** (`tags.rs`) and the Spectacle part of the **🖥 desktop screenshot** (`desktop_shot.rs`). Plan: `docs/rust-port.md`, what is where: `docs/code-erklaerung.md`
- **🦀 Rust desktop app (preview, step 3):** new crate `app/` with **Slint** – program `linuxvr-viewshot`, built with `cargo build --release -p linuxvr-viewshot-app` (AUR/AppImage still ship the Python app; a plain `cargo build` builds only layer + service). All pages are there: **Main** (install/status, last photo + translation panel, 🔁 Lens, 🕘 history), **Gallery** (tiles, filters, viewer with animated GIFs, copy/share/upload/compress/delete, info + tags, folders), **Converter**, **Editor** (✂ trim & join with both timelines, 🖼 meme & crop with outline/soft glow), **Options** (General, Shot, VR, Translation incl. AI CLI install/login, Ollama), 🌙/☀/💻 design, DE/EN/FR, 🧭 tour. While the background service is set up it keeps translating and drawing the VR panel – the Rust app shows its result. Still missing: VR panel drawn by the app, 🎥 desktop GIF / window setup / screenshot shortcut (portal), welcome dialog, pop-out windows (`docs/rust-port.md`). Texts come from the Python app (`scripts/export_texts.py` → `app/texts/base.json`). GitHub tests now also run the app tests (headless screenshots)
- **🦀 Rust app looks more like the Python app:** rounded check boxes and radio buttons (22 px, blue when on), slimmer tabs, more compact Options cards with rounded input fields; gallery tiles without a box, only a rounded frame on hover/selection; **Trim & join**: ＋ opens *🖼 From gallery* / *📁 From files*, plus a *🖼 From gallery* button; **Meme**: font list shows every font in its own style; **VR button color**: own color picker next to the presets; **Options → General → Rendering**: Software (default) or GPU (after restart, `ui.json` key `renderer`); **🖥 Window setup, 🎥 desktop GIF and 🪟 forget window** work in the Rust app (it starts the Python helper `UI/main.py --stream-rec`)
- **🌐 Better line-by-line translation with the image LLM (Ollama):** a sentence that continues on the next line is translated once and no longer repeated, and short words, headings and loanwords (e.g. katakana like アラーム) get translated instead of copied (`UI/core/vision.py` / `daemon/src/tr/vision.rs` `build_prompt`, `daemon/contract.json`)
- **💬 Straight to the VRChat chatbox:** *Options → General → Output* has a new switch **💬 Send straight to the VRChat chatbox** – every new translation goes to VRChat's own chatbox (`/chatbox/input` on `127.0.0.1:9000`, shown right away without the notification sound, cut to 144 characters), no extra chat program needed. 🧪 Send test works too. Python app, Rust app and background service (`UI/core/output.py`, `daemon/src/output.rs` `chatbox_message`, `ui.json` key `out_vrchat`)
- **▶ Starter for the working copy:** `start-viewshot.sh` starts the Rust UI once it's built (`target/release/linuxvr-viewshot`), otherwise the Python UI
- **📦 No more Python:** AUR, AppImage and `install.sh` now ship the **Rust app** (`linuxvr-viewshot`) instead of the Python UI – no PyQt6/python packages needed anymore (`UI/` stays in the repo for now, but isn't packaged). Layer and background service keep their install paths. Text recognition comes along without Python: the AUR package carries the OCR models (`/usr/share/linuxvr-viewshot/ocr-models`, plus `onnxruntime-cpu` as optional dependency), the AppImage bundles models + onnxruntime, `install.sh` downloads them (`scripts/fetch_ocr.sh`). The Rust app writes `app_command.json` for the background service on every start, sets its Wayland app id (`linuxvr-viewshot`, matching taskbar icon) and creates the photo subfolders like the Python app (`app/src/launch.rs`, `daemon/src/ocr.rs` `bundle_dirs`, `packaging/aur/PKGBUILD`, `scripts/build_appimage.sh`)
- **🎥 Desktop GIF + 🖥 window setup + 🖥 screenshot shortcut without Python:** the portal part is now Rust with `zbus` (`daemon/src/portal.rs`, `screencast.rs`), the recording too (`daemon/src/stream_rec.rs` – same gst-launch → ffmpeg commands, ♾ pieces, GIF via the Converter settings, `stream_status.json`, `stream_token`). New mode `viewshot-daemon --stream-rec [--setup]` speaks the same JSON lines as `UI/main.py --stream-rec`; the VR panel button and the Rust app use it first, the Python helper is only the last fallback. No more `python-jeepney` in the missing-packages message. The Rust app's **🖥 desktop screenshot shortcut** works now too (GlobalShortcuts portal, *Change shortcut* opens the KDE dialog)
- **🦀 Rust app catches up:** 👋 **welcome** on the first start and the one-time 🗂 **sort question** (same order and `ui.json` keys as the Python app, then the 🧭 tour offer), ⧉ **translation and history in their own window** (closing it docks them back), **tooltips** on the main buttons (same texts as in Python), and the **custom translator** works without the Python app: curl commands and other programs run in Rust, a `.py` file runs through `python3` (clear hint when `python3` is missing) – in the Rust app and in the background service (`app/src/welcome.rs`, `app/src/pages/main_page/popout.rs`, `daemon/src/tr/custom.rs`)
- **💬 Feedback / bug report from the app:** *Options → General → Community → 💬 Send feedback / report a bug* opens a dialog: type (💡 wish · 💬 feedback · 🐞 bug · ❓ other), title, text, optional name and contact (Discord / e-mail / Fluxer / VRChat / other), ☐ attach system info (on for bugs – shows exactly what is sent: app version, OS + kernel, desktop, install type, GPU, VR runtime, layer version), ☐ attach logs (end of `layer.log`, `daemon.log`, `stream.log`, home folder shown as `~`). Nothing is sent without the consent tick; it goes through the same relay as OSC-DreamChatbox (Cloudflare Worker, hides the Discord webhook, doesn't pass on your IP). Sent in the background, clear messages for rejected / too many reports / no connection (`daemon/src/feedback.rs`, `app/src/pages/options/general/feedback.rs`, `app/ui/pages/options_general_feedback.slint`, `app/texts/feedback.json`)

## [v1.2.1] – 2026-12-11
- **Fix: tests on GitHub** – the newer Rust (1.100) has a new clippy rule (`chunks_exact_to_as_chunks`), so the Rust check failed. The recording display in VR now uses `as_chunks_mut::<4>()` instead of `chunks_exact_mut(4)` – works the same (`layer/src/hud.rs` `render()`). Nothing changes for you; the AUR build works again with the newest Rust

## [v1.2.0] – 2026-12-10
- **🧭 Tour through the app** (like in Yakuda Connect): step by step it switches to every page/tab, frames the part with a **golden border** and a pulsing **ⓘ**, and a card explains it (← Back / Next → / End tour, Esc ends it too). Step 1 has the **language flags** – the whole app switches right away. 13 steps: install & status, how it works in VR, last photo & translation, gallery, converter, trim & join, meme, Options General / Shot / VR, the VR panel, translation setup. Offered **once** after the welcome on the first start (and once for existing users after this update), and any time via **Options → General → 🧭 Start tour**. Everything stays inside the main window, so it works in WayVR too. Own pictures per step: `UI/assets/tour/<id>.png` (`UI/ui/tour.py`, `UI/core/tour_steps.py`, `ui.json` key `tour_asked`)
- **🎨 Light theme:** *Options → General → Design* – **🌙 Dark** (default, as before), **☀ Light** or **💻 System** (follows the desktop, also when you switch it while the app is open). Switches right away, no restart. Picture previews and timelines stay dark (`UI/ui/style.py` `LIGHT` / `theme_style()`, `UI/ui/mainwindow.py`, `UI/ui/pages/options_page.py`, `ui.json` key `theme`)
- **🎞 Trim & join in one card:** the 🔗 Join card is gone (still in the code, commented out). The ✂ card is now **✂ Trim & join** with a second timeline below: every GIF/video is a **block** with its pictures, name and length. **＋** (or *＋ Video* / *🖼 Gallery …*) adds clips, **drag a block** left/right (or ◀ ▶) to change the order, **✕ Remove** takes it out. **Click a block** → it shows up in the trim timeline above, each clip keeps its own start/end. With one clip the button is **✂ Trim** like before, with 2 or more it's **🔗 Join and save** – the trimmed parts are joined into one GIF (up to 60 s) or video (up to 5 min) → `Merge_….gif/.mp4`. *Total: x / max s* turns orange when too long. **▶ Play** with 2 or more clips plays all trimmed parts once, one after another (clip 1, 2, 3 …), then stops – the playing clip is marked and shown on the timeline above. **📁 Open folder** next to *Join and save* and next to *Save meme*. ✂ Edit in the gallery starts fresh with that one file (`UI/ui/pages/editor_timeline.py` `ClipStrip`, `UI/ui/pages/editor_page.py`, `UI/core/editor.py` `merge(cuts=…)`)
- **⚙ Text settings per text:** a ⚙ button next to *Top text*, *Bottom text* and *Text for the picture* opens a small pop-up: **Outline** on/off, **🎨 Color** of the text and **⬛ Outline color** (any color, see-through works too, **Auto** = back to the automatic color), **Width 0 – 30 %** (hard edge, in % of the text size) and **Soft 0 – 60 %** (soft glow around the text), plus **🗑 Remove** (deletes the picture text / empties top or bottom). Width 0 + Soft gives only a shadow, both together the sticker look. The outline is off for top/bottom by default and on for text on the picture (white text needs it on bright GIFs). The border grows with the outline, nothing is cut off. Remembered per place (`meme_top_style`, `meme_bottom_style`, `meme_text_style`); the old *Color* / *Outline* row under the text is gone (`UI/ui/pages/editor_meme.py`)
- **🖼 Text size next to every text:** in the 🖼 Meme & crop card *Top text*, *Bottom text* and *Text for the picture* each get their own size field (**Aa 3 – 40 %** of the picture width – small to huge). Top and bottom no longer share one size. The field next to *Text for the picture* changes the chosen text and is the size for new ones; the mouse wheel keeps it up to date (`UI/ui/pages/editor_meme.py`)

## [v1.1.9] – 2026-12-10
- **Fixes:** videos that are stored rotated (phone videos in portrait) no longer get squashed in ✂ Trim, 🖼 Meme and ✂ Crop – width and height now come out the way ffmpeg reads them (`UI/core/editor.py` `probe()`). Single pictures (🖼 Meme on a photo) use `-update 1`, so newer ffmpeg doesn't complain. ⬇ More fonts respects `$XDG_DATA_HOME`. In ✂ crop mode Del no longer removes hidden texts/images. Checked with ffmpeg 4.4 (Ubuntu 22.04) up to 6.1
- **✂ Trim to 0.01 s:** start and end now have two decimals, the ▲ ▼ arrows jump exactly one frame (10 fps GIF → 0.10 s, 30 fps video → 0.03 s), the handles on the timeline snap to 0.01 s – good for very short GIFs. Shortest result is now 0.1 s instead of 0.2 s
- **🎞 Trim with a timeline:** the ✂ Trim card shows a **film strip** (12 small pictures over the whole length) with two **handles** for start and end – drag them, the part that gets cut off is darkened, the big preview shows the picture at the handle. Click next to the handles to see that spot. **▶ Play** loops only the chosen part, a line on the timeline shows where you are (videos are turned into a small preview GIF once). The number fields stay for exact tenths of a second and move with the handles (`UI/ui/pages/editor_timeline.py`, `UI/ui/pages/editor_page.py`, `UI/core/editor.py`)
- **🖼 Gallery picker with filters:** choosing from the gallery (Editor, Converter) shows **All · 🖼 Pictures · 🎞 GIFs** on top when both are there – *Pictures* is everything except GIFs (`UI/ui/photo_picker.py`)
- **⟲ ⟳ Rotate 90°:** in the 🖼 Meme & crop card – e.g. to get phone portrait format. Rotating happens before cropping, preview and result match; only rotated (no text/border) saves as `<name>_rot` (`UI/ui/pages/editor_meme.py`, `UI/core/editor.py`)
- **✂ Crop:** in the same card (now **🖼 Meme & crop**) – **✂ Crop** shows the whole original with a frame and **8 pins** (4 corners + 4 edges, grab inside to move the frame), the part that gets cut off is darkened and the new size shows next to the file name. **✔ Crop** cuts it off (e.g. a nametag that got into the GIF), **✕ Cancel** keeps everything, **↺ Reset** brings the whole picture back. Texts and images move along; only cropped (no text/border) saves as `<name>_crop.gif` / `.mp4` / `.png`
- **🖼 Meme maker in the ✂ Editor:** new card **🖼 Meme** – pick a picture, GIF or video, its first picture shows up big (**▶ Play** runs the GIF/video in the preview; a picture gives `<name>_meme.png`). Add a **border** on top, bottom or both (white or black) with text in it – the border grows with the text and the GIF gets taller, nothing is cut off. Put **text right on the picture** (meme style: white with black outline, any color) – it shows up while you type (also with *No border*), **➕ New text** starts another one, clicking a text loads it back into the field; place it with the **position grid** (↖ ↑ ↗ ← · → ↙ ↓ ↘) or drag it anywhere with the mouse – and **images** (PNG / WebP / JPG, transparency works) in the border or on the picture – they stay for the whole length. Drag with the mouse, mouse wheel = bigger/smaller, double-click = edit text, Del = remove. **Font:** Impact if installed, otherwise Anton or any installed font (click = list of installed fonts), plus a **Style** dropdown (Regular, Bold, Italic … of that font). **⬇ More fonts** downloads free meme fonts from Google Fonts with one click (Anton – looks almost like Impact –, Bebas Neue, Oswald, Bangers, Comic Neue, Permanent Marker) into `~/.local/share/fonts/linuxvr-viewshot/`, no sudo (`UI/core/fonts.py`). What you see is what you get: text, border and images are drawn by Qt as one transparent picture and ffmpeg lays it over every frame → `<name>_meme.gif` / `.mp4` in `gif_vid/convert/`, optional 🗜 compress (`UI/ui/pages/editor_meme.py`, `UI/core/editor.py`)

## [v1.1.8] – 2026-12-09
- **🎥 Desktop GIF in VR: one *Timer* button** instead of five – **⏱ Timer: 10 s ▸** opens a list (5 s · 10 s · 15 s · ✋ Manual · ♾ Endless, ♾ only with endless mode), same in the app's VR panel and in the background service (`UI/ui/vr_panel.py`, `daemon/src/panel.rs`, `daemon/src/app.rs`). The old button row is still in the code, commented out
- **🌐 VR side panel sorted:** service, languages, task and **last AI** are always visible at the top (*translate new photos* is in ⚙ → 🌐 Translation only). **Decision**, **Frame gesture** and **Desktop GIF** are sections you fold with the **▸ / ▾** box on the right – the buttons are a bit lower, same width – Decision and Desktop GIF start closed, Frame gesture open; it's remembered (`ui.json`: `side_decide`, `side_gesture`, `side_stream`, same in the app's panel and the background service)
- **🪟 One size for all VR pages:** 🌐 Translation, 🖼 Gallery and ⚙ Settings now share the same width (41 cm by default – new installs start there too, `layer/src/panel.rs` `DEFAULT_WIDTH`, needs a layer rebuild) and a fixed height – no more jumping when you switch pages (the Gallery is physically a bit smaller than before). The size slider in ⚙ → 🪟 Panel sets all pages at once; corner dragging works as before. `UNIFIED_SIZE` in `UI/ui/vr_panel.py` / `daemon/src/panel.rs` switches back to per-page sizes
- **⚙ Settings scroll:** categories (left) and sub menu (right) scroll on their own with **▲ ▼** and a bar – tapping the bar jumps there (VR only sends clicks, no dragging). Only one heading (📸 Shot / 🥽 VR / 🌐 Translation) is open at a time, rows are a bit smaller (`UI/ui/vr_panel.py`, `daemon/src/panel.rs`, `daemon/src/render.rs`)
- **🖥 Window setup instead of KDE setup:** the 🎥 Desktop GIF uses the standard ScreenCast portal + PipeWire, so the button and texts no longer say KDE (your desktop asks which window). Tested on KDE Plasma only; README lists what other desktops need
- **📖 README in two files:** English (`README.md`) and German (`README.de.md`), switch with the 🇬🇧 / 🇩🇪 links at the top – shorter and easier to read. The AUR package installs both
- **Background service restarts itself after an update:** `scripts/install-layer.sh` and the app (`UI/core/daemon.py`, when it copies a new `viewshot-daemon`) now run `systemctl --user try-restart linuxvr-viewshot-daemon.service`. Before, the old service kept running with the old panel (e.g. the 🎥 section missing without the app) until you restarted it by hand. A running VR game keeps its layer until you restart it – the service is picked up right away

## [v1.1.7] – 2026-12-08
- **🎥 Desktop GIF (stream camera)** – record what the game window shows, e.g. the VRChat stream camera pointed at you. Hands stay free for gestures (`UI/core/stream_cam.py`)
  - **VR:** new section *Desktop GIF (stream camera)* in the 🌐 side panel – **🎥 Start** and the length **5 s · 10 s · 15 s · ✋** (✋ = until ⏹, max. 15 s). With a timer, ⏹ stops early
  - **Desktop app:** same button on the main page under *Translation*, with length and **🪟** (next recording asks for the window again)
  - **3 s countdown** before it starts, the **frame gesture is paused** meanwhile (`layer.json` key `stream_rec`, set by the app) – **needs a layer rebuild**. The VR panel isn't in the picture
  - 🎞 GIF / 🎬 VID applies here too, GIFs use the Converter settings (incl. 🗜 below 10 MB) and land in `gif_vid/` as `Stream_…`
  - The first time KDE asks which window, then it remembers (`~/.config/linuxvr-viewshot/stream_token`)
  - **🖥 KDE setup** button on the main page (next to *Photo folder*, blue until done): pick the window once, then a 1 s test that isn't saved. Without a remembered window, the button in VR and on the desktop says **👀 Desktop: pick VRChat** – pick the game window, not the whole screen (otherwise edges and taskbar are in it)
  - Needs `python-jeepney`, `gst-plugin-pipewire` and `ffmpeg` – missing packages are shown at the button (AUR: new optdepend `gst-plugin-pipewire`)
  - **Works without the desktop app too:** the background service shows the same section in the VR side panel and starts the app's helper (`<app> --stream-rec`, `daemon/src/stream.rs`) – recording, GIF/video and the KDE window choice work like in the app. The app writes how to start it to `~/.local/state/linuxvr-viewshot/app_command.json` on every start, so **open the app once** after updating – **needs a service rebuild**
- **⏺ Recording display in VR** – a small line fixed in your view while recording: `● 0:04 / 0:10`, with ♾ `● 1:12  ▶▶ 3` before the next piece, `● 3` during the desktop-GIF countdown. For GIF/video from the frame **and** the 🎥 desktop GIF, also without the app (the layer draws it itself, `layer/src/hud.rs`; the desktop GIF writes `~/.config/linuxvr-viewshot/stream_status.json`) – **needs a layer rebuild**
  - **On by default**, top right (not too far out, so it stays visible with a smaller field of view). Settings in VR under ⚙ → 📸 Shot → **⏺ Recording display** and in *Options → Shot*: on/off · top right / bottom right / bottom left / top centre · **Edit position (preview)** shows it at the real spot in VR, move it with **◀ ▲ ▼ ▶** (2 cm steps, up to 40 cm), **⟲** back to the corner, then switch editing off (`layer.json`: `hud`, `hud_pos`, `hud_dx`, `hud_dy`, `hud_edit`)
- **♾ Endless mode** for GIF/video recordings (*Options → Shot → GIF recording* and in VR under ⚙ → 📸 Shot → 🎞 GIF, default off, `layer.json` key `gif_endless`)
  - After *At most* the recording doesn't stop: in the last 3 s the frame **blinks yellow/white** and **vibrates briefly at 3-2-1**, then the next GIF follows **without a gap** (same crop, 📌 Pin / 🎯 stabilizer stay). For you it just keeps going, it's saved in pieces
  - End: let go of the shutter (📌 Pin: press again) or after **5 min**
  - **🎬 Videos:** *Split videos too* (default on, `video_split`) – off = one long video up to 5 min
  - **🎥 Desktop GIF:** the length **♾** shows up – records until ⏹ / 5 min in one go, then cuts exactly into pieces (`Stream_…_00`, `_01` …, a rest under 1 s is dropped). The button shows `⏭ 3-2-1` before each new piece
  - Layer + background service (`layer/src/lib.rs`, `layer/src/config.rs`, `daemon/src/settings.rs`) – **needs a layer and service rebuild**
- **✂ Editor** – new page in the desktop app next to the Converter (`UI/ui/pages/editor_page.py`, `UI/core/editor.py`, ffmpeg)
  - **✂ Trim:** choose a GIF or video, set *Start* and *End* (0.1 s steps) – a preview picture shows both points. Saves `<name>_cut.gif` / `.mp4`, GIFs optionally 🗜 compressed right after
  - **🔗 Join:** several GIFs/videos in a list, order with ▲ ▼, saved as **🎞 GIF (up to 60 s)** or **🎬 video (up to 5 min)** – for longer things a real video editor is better. Size from the first piece (others scaled with black edges if needed), sound is dropped. *Total: x / max s* turns orange when it's too long
  - **Gallery:** new **✂ Edit** button for GIFs and videos – opens the file right in the editor
  - **🔄 Converter:** *🖼 From the gallery …* too – videos for *Video → GIF*, several GIFs for *Compress*
  - **🖼 From the gallery …** for *Trim* and *Join*: all GIFs/videos of the gallery as thumbnails, one click picks it. For *Join*, click several one after another – the number shows the order – then *✔ Use*
  - Results go to `gif_vid/convert/` (show up in the gallery), the original always stays
- **🔍 Click log:** every click from the VR panel is written to `ui.log` (app) / `daemon.log` (service) with position and what it hit – helps with "the click landed somewhere else" reports
- **After updating:** press *Rebuild & install* once (layer **and** background service changed), open the app once, then restart the VR game



## [v1.1.6] – 2026-12-01
- **✂ No more black edges in stabilized GIFs/videos** – with 🎯 *Smooth* / *Locked* or 📌 Pin, the part of the frame that slipped out of view was black. Now every recording is cut to the biggest area that was visible the **whole time** (same aspect ratio, as centred as possible, even sizes for MP4). If less than about a third would be left, the edges stay. Recordings without stabilizer work like before (`layer/src/gifrec.rs`) – **needs a layer rebuild**
  - **On/off:** *Options → Shot → GIF recording → ✂ Cut off black edges* and in VR under ⚙ → 📸 Shot → 🎞 GIF (default: on, `layer.json` key `gif_crop`)
  - Saving takes a moment longer after the recording, because the frames are kept in a hidden `.….frames.part` file next to it until the cut is known
- **⚡ Rules first, also with 🧠 Main AI as decision:** if the rules clearly see a quiz (e.g. 「花より○○」), it goes straight to *Answer question* (the AI often took fill-in quizzes for plain translation). Saves the AI call too. Everything else the AI still decides (incl. 💡 explain context)
- **Fix: *Last AI* didn't say "Ollama"** – the local image LLM showed as *🖼 Local image LLM (model)*, now **🖼 Ollama (model)**. Your own command with `ollama run …` now shows **Ollama (model)** too (app + service)
- **Fix: *Last AI* kept the AI of the previous photo** – a saved photo without that info now shows **–** (app + service)
- **Fix: Clippy** (`result_large_err` in `daemon/src/tr/vision.rs`) – the GitHub test run is green again


## [v1.1.5] – 2026-11-29
- **💾 Graphics memory time for the local image LLM – now in VR too**
  - **VR panel:** ⚙ Settings → 🌐 Translation → **💾 AI graphics memory** → *Free graphics memory after* Right away · 30 s · 2 · 5 · 10 · 30 min · Never, with a short explanation
  - **Desktop app:** *Options → Translation → Local image LLM* – same choices + explanation below the dropdown
  - **Clearer name:** *Keep in graphics memory* is now **Free graphics memory after …** (*Always* → *Never*)
  - **New:** *Right away* (`0`, Ollama unloads the model straight after the answer – saves the most VRAM, loads again every time), **5 min** and **30 min**
  - The model only computes while it answers – this setting is just how long it stays in VRAM after the last request (shorter = VR gets the memory back sooner, longer = next answer is faster)
  - Applies from the next request, nothing is translated again. Changes in VR show up in the desktop options right away
  - Same in the app and the background service (`UI/core/vision.py`, `UI/core/vr_settings.py`, `daemon/src/panel.rs`) – **needs a service rebuild**
- **Fix: ⚡ Rules didn't see fill-in quizzes like 「花より○○」** – the photo was only translated instead of answered. **○○ (two or more circles in a row) now counts as a gap**, like `___` or `□` → 🤖 automatic sends it to *Answer question*. Also when the OCR reads the circles as `OO` / `00` behind Japanese/Chinese characters (app + service: `UI/core/task_rules.py`, `daemon/src/tr/rules.rs`)
- **Fix: *Last AI* showed the wrong model** – with Main and Translate on the same AI (e.g. Main `qwen3-vl:8b`, Translate `translategemma:12b`) it always showed the Main model, although the translation was really done by the Translate model. Now it shows the model that actually answered (app + service)


## [v1.1.4] – 2026-11-29
- **🌐 Translation settings in VR** – no need to take off the headset to switch services anymore
  - **Side panel** (🌐 Translation tab): new **Decision ⚡ Rules / 🧠 Main AI** (only shown in 🤖 automatic mode) and **✔ Translate new photos** on/off (`tr_auto`)
  - **⚙ Settings → 🌐 Translation** (new third heading next to 📸 Shot / 🥽 VR, folds away like them):
    - **🤖 Mode:** 🤖 Automatic / ✋ Manual (without an AI as main only ✋ Manual), Decision ⚡ Rules / 🧠 Main AI, translate new photos
    - **🧩 Services:** Main, 🌐 Translate, 💡 Explain context, ❓ Answer question – each as **[service ▸]** and, for AIs, **[model ▸]** next to it. Lists like in *Options → Translation* (only set-up services, ⭐ favourites count, *Same as main*). Local image LLM: installed Ollama models first, ⭐ TranslateGemma marked
    - **🗣 Languages:** Translate from / Translate to
  - Values are stored in `ui.json` – the desktop options follow right away (decision, task services, checkbox)
  - API keys, favourites and installing stay in the desktop app (no keyboard in VR)
  - Same in the app and the background service (`UI/core/vr_settings.py`, `UI/ui/vr_panel.py`, `daemon/src/panel.rs`, `daemon/src/app.rs`, model list in `daemon/contract.json`) – **needs a service rebuild**
- **🧩 Own model per task** – *Translate* / *Explain context* / *Answer question* can now use the **same AI as Main with a different model** (e.g. Main = Ollama `translategemma:4b`, Translate = Ollama `translategemma:12b`)
  - **Fix:** changing the model next to *Translate* changed the Main model too (both used the one setting of the AI)
  - New `ui.json` keys `tr_translate_model` / `tr_explain_model` / `tr_answer_model` ("" = the model set for that AI, as before) – reset when you pick another service for the task
  - Old translation cache keys stay the same as long as no own model is set
  - Same in *Options → Translation*, the VR panel and the background service (`UI/core/llm_translator.py`, `UI/core/translation.py`, `daemon/src/tr/`)


## [v1.1.3] – 2026-11-26
- **🎨 New look for the VR panel** – dark with blue lines like the VRChat world menus
  - **Tabs at the bottom** (🌐 Translation · 🖼 Gallery · ⚙ Settings) instead of ◀ ▶
  - **🌐 Translation:** photo + translation on the left, service / languages / task in a **side panel on the right** – **›** folds it into a slim *Settings* strip (tap = open again, the photo gets wider). Saved in `layer.json` (`panel_side_closed`)
  - **Side panel quick switches:** frame gesture (On / 🔫 Auto / Off) and 🥽 Overlay on/off
  - **🖼 ▲ / ▼** next to the title: hide the photo → the translation gets the whole panel (`panel_hide_photo`)
  - **Fixed size:** photo box and translation box always keep their size – a small photo, little or no text, or the photo switched off no longer shrink the panel to a thin strip (the rest of the box just stays empty). With a hand-dragged height the boxes fill that height. The status line now sits at the bottom of the translation box
  - **🖼 Gallery:** grid on the left, side panel on the right with filter, **columns 3 / 4 / 5** (`gallery_cols`) and ▲ / ▼ pages – folds away like the translation one (`gallery_side_closed`), then the thumbnails get bigger. Gallery is 1000 px wide now too (default 62 cm in VR)
  - **⚙ Settings:** categories on the left (📸 Shot / 🥽 VR), tap one → its options on the right (no more fold-out groups). Tap 📸 Shot / 🥽 VR to fold their categories away
  - **Frame gesture: 🔫 Auto is the default for new users** (layer, app and service) – existing `layer.json` files keep their setting
  - Translation and settings page are wider now (1000 px) → default size in VR 44 / 56 cm. **Already resized your panel? Make it a bit bigger once in VR** (✥ edit mode or ⚙ → 🪟 Panel)
  - Same in the app and the background service (`UI/ui/vr_panel.py`, `daemon/src/panel.rs`) – **needs a layer + service rebuild** (new gesture default is in the layer too)
- **🖼 TranslateGemma for the local image LLM** – `translategemma:4b` (~3 GB, fast) and `translategemma:12b` (~8 GB, better) are now in the model list (*Options → Translation*), download with *📥 Load model* like the others. Google's models made only for translation (55 languages), they also see the photo
  - They get the official TranslateGemma prompt (no system prompt), the OCR lines go along line by line
  - They can only translate: *Explain context* / *Answer question* and the 🧠 decision fall back to plain translating with these models
  - Same in the app and the background service (`UI/core/vision.py`, `daemon/src/tr/vision.rs`, `daemon/contract.json`)
  - Marked in the model list: *⭐ Best for translation* (12B) and *⭐ Good for translation (fast)* (4B)
  - **Needs a service rebuild**


## [v1.1.2] – 2026-11-23
- **🖐 Frame gesture: On / 🔫 Auto / Off** – replaces the two switches from v1.1.1 (*Frame gesture* + *Re-grab*). In *Options → Shot → Detection & buttons* and in the VR panel ⚙ (📸 Shot → 🎮). Default *On* (as before v1.1.1)
  - **Fix:** with *Re-grab* on, the frame often didn't open at all (e.g. when you pressed the grips with your hands still close together and then moved them apart)
  - **🔫 Auto (weapon guard)** – for two-handed weapons, e.g. VRChat shooters. A weapon is detected when your hands are one behind the other (in your view direction, like on a rifle), when you fire (trigger fully pressed) before the frame is open, or when the second hand grabs more than 1 s later. Then the frame stays closed until you let go of a grip. Small things (hands still close, trigger lightly touched) don't block anymore
  - **Off** – the frame never opens (an open frame closes right away)
  - The layer log shows why a weapon was detected (`🔫 Waffe erkannt …`)
  - **Needs a layer + service rebuild**


## [v1.1.1] – 2026-11-23
- **✋ Re-grab (weapon guard)** – the frame no longer pops up while you hold a two-handed weapon (e.g. VRChat shooters). It only opens when both grips are pressed almost at the same time (≤ 0.4 s). If a trigger/button is pressed while holding, or one hand grabs later, you have to let go and grab again. On by default
- **🖐 Frame gesture on/off** – switch the hand-frame gesture off completely (an open frame closes right away). Both in *Options → Shot → Detection & buttons* and in the VR panel ⚙ (📸 Shot → 🎮)
- **Needs a layer + service rebuild**


## [v1.1.0] – 2026-11-12
- **⚙ New settings page in the VR panel** – replaces the old ⚙ drop-down sheet. It's now the third page next to 🌐 *Translation* and 🖼 *Gallery* (◀ ▶ at the bottom, ⚙ at the top jumps straight there)
  - Two tabs: **📸 Shot** – GIF recording · Detection & buttons · Icon position · Aspect ratio · Frame size · Eye · Exceptions (tap = remove) – and **🥽 VR** – Panel (size per page, opacity, attach to, ✥ move, ⟲ reset) · 🔘 Button · 🔁 Lens · 🥽 Overlay. Same order as the desktop options
  - Every group folds open on its own (only one at a time), so the panel stays small; the page always fits its content
  - 🪟 *Size* can now be set for every page (Translation / Gallery / Settings) from one place
  - Translation settings and ⭐ favourites stay in the desktop app – the VR menus already only show your favourites
  - Works the same with and without the app (background service); the list of settings lives in one place (`UI/core/vr_settings.py`) and the service gets it via `daemon/contract.json`
  - **Needs a service rebuild**
- **🔄 Desktop options follow VR changes** – things changed in the VR panel (GIF, eye, frame size, exceptions, panel, Lens …) show up in the open options right away, and the options no longer overwrite them with an old state
- **📸 Options → Shot re-sorted** – same order as the VR panel: GIF recording → Detection & buttons → Icon position → Aspect ratio → Frame size → Eye → Exceptions → Desktop screenshot
- **⭐ Favourites in the options too** – when favourites are ticked, the dropdowns *Main / Translate / Explain context / Answer question* in *Options → Translation* only list them (nothing ticked = all, as before). *Settings for …* still lists every service so you can set them up
- **🕘 History auto-delete** – *Options → General → Main page*: *Only keep the last* 5 / 10 / 15 / 30 / 45 / 60 / 120 entries (default 30) or *Off* (up to 200 as before). Older entries are deleted right away and with every new one – also by the background service
- **📁 Folders & files** moved to the very bottom of *Options → General*
- **🎨 Fix: “Pick colour …” button** (VR button colour) – the colour now shows as a round dot next to the button instead of a broken grey block


## [v1.0.9] – 2026-11-11
- **🎯 Laser fix with the panel on a controller** – when the VR panel hangs on the right (or left) controller, the other hand's laser works again. The hand that holds the panel no longer gets a laser, so it can't block the other one
- **🎬 Video recording (MP4)** – new button **🎞 GIF / 🎬 VID** next to *Translation* (main page) and at the top of the VR panel. On VID, holding the shutter records an MP4 instead of a GIF (H.264, up to 1280 px, 24 fps, ~3 Mbit/s → about 6 MB for 15 s, fine for Discord). Works with 📌 Pin too
  - Encoded inside the layer (OpenH264, no ffmpeg) – also works when the game runs in the Steam container
  - Videos show up in the desktop and VR gallery with a ▶ preview; 📋 copy hands them over as a file
  - If the encoder can't keep up, single frames are skipped instead of eating memory (the length stays right)
  - **Needs a layer + service rebuild**
- **🔄 Converter / Compression (new page)** – in the desktop app between *Gallery* and *Options*
  - **🎬 Video → GIF:** pick any video (mp4, mkv, webm, mov, avi), set frames/s (8–20), size (320–800 px longest side) and max. length; optionally compressed right after to 10 / 8 / 5 MB (Discord). Uses `ffmpeg` with its own colour palette per GIF; the GIF lands in the photo folder → gallery
  - **🗜 Compress GIF:** one or more GIFs at once to a target size (10 / 8 / 5 MB), optionally with backup. GIFs that are already small enough are skipped
- **🎯 Stabilizer for GIF + video** – *Options → Shot → GIF recording → Stabilizer*: **Off** (as before) / **Smooth** (follows your head gently, no jitter, pans stay) / **Locked** (head movement is cancelled out, the picture stays where the recording started)
  - Runs live while recording (no extra step afterwards), each frame is straightened in perspective – also against head tilt
  - **📌 Pin GIFs/videos no longer sway** when you turn your head: they used the box around the slanted frame before (stretched differently every frame), now every frame is straightened back to the start view. On by default, can be switched off in *GIF recording* (*Keep Pin recordings locked*)
- **🎞 GIF/VID filter in both galleries** – desktop: new filter button next to All / Text / QR code / Image; VR panel (app and background service): new filter row *All · 📝 · 🔳 · 🖼 · 🎞 GIF/VID*. Every GIF and video counts as 🎞 automatically (by file type, also old ones) and shows 🎞 on its tile
- **🗂 Sorted photo folder** – inside `LinuxVR-ViewShot/`: photos → `picture/`, GIFs + videos → `gif_vid/`, Converter results → `gif_vid/convert/`
  - The layer saves straight into the new folders; desktop + VR galleries (app and service) show them automatically, also without *subfolders*
  - On the first start of this version a popup offers **once** to sort the old loose files (name and date stay the same → tags, translations and gallery order are kept). Afterwards only via *Options → General → Folders & files → 🗂 Sort pictures*
  - Files with a name that already exists in the target folder are left alone (nothing is overwritten); `live/`, `panel/`, `desktop/` … stay as they are
  - **Needs a layer + service rebuild** (an old layer still saves into the main folder – that keeps working)
- **🟠 Layer out-of-date warning** – when the installed layer version doesn't match the app: orange **!** next to *Layer is installed* on the main page (tooltip + click explains: rebuild & install, then restart the game); in VR an orange **i** at the top of the panel, tap it to show the hint. The background service checks its own version against the installed layer the same way
- **🌍 Language buttons** – *Options → General → Language*: three buttons side by side with a small flag (Deutsch · English · Français) instead of the dropdown; the chosen one is blue
  - **Needs a layer rebuild**


## [v1.0.8] – 2026-11-03
- ** Appimage Fix (permissions)


## [v1.0.7] – 2026-11-03
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a layer + service rebuild.**

- **📷 Only picture/GIF (new task)** – on the main page and in the VR panel, *Task* now has **📷 Only picture/GIF**. It stays on until you pick another task yourself, also with 🤖 Automatic
  - Nothing is read or translated: no OCR, no AI, no online service – new photos, the gallery and ↻ *Send again* included
  - **🔁 Lens and 📌 Pin don't translate either:** a short press takes a normal photo, holding records a GIF. With 📌 Pin the GIF frame still stays fixed in the world
  - A running Lens/Pin stops as soon as you pick it
  - *Task* is now always shown, also without an AI as main service – for example with Lingva
- **🖥 Desktop screenshot with a key (Options → Shot, KDE Plasma)** – optional, off by default. Works like a snipping tool while the app is open: press the key, mark an area with the mouse or the WayVR laser, confirm with a double click or Enter. Esc cancels
  - KDE asks for permission when you turn it on. Default key: **Alt + Y**, change it with *Change shortcut*
  - Pictures go to `desktop/` in the photo folder and show up in the gallery. They are not translated automatically
  - Needs `python-jeepney` and `spectacle`. If one is missing, ticking the box opens `sudo pacman -S …` in a terminal on Arch, other systems get a message with the command
- **⚠ Layer check at start** – the app compares the installed layer with its own version. If they don't match, a note above the button tells you to reinstall the layer. AppImage and AUR still update it on their own when the app opens
- **⬆ Version on the main page** – top right shows the app version. An arrow appears next to it when a newer release exists on GitHub and opens the release page. The app asks GitHub once at start, only for the version number
- **Fix: copying a GIF only copied the first frame** – in the VR panel and the gallery, GIFs now go to the clipboard as a file, so Discord should get the whole animation. Sharing to Discord uses the same way
- Texts in DE / EN / FR, README updated

## [v1.0.6] – 2026-10-21
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a service rebuild.**

- **⚡ 🤖 Automatic decides without AI (new default)** – before, the main AI was asked for every photo whether it is normal text, a joke/meme or a quiz. With the local image LLM that was one more full image pass per photo. Now simple text rules decide – no AI call, costs nearly no performance. The AI is only used afterwards for the task itself (translate / answer)
  - New in Options → Translation: **Decision** ⚡ *Rules (fast, no AI)* / 🧠 *Main AI (more accurate, slower)* – only shown with 🤖 Automatic. Want the old behaviour? Pick 🧠 *Main AI*
  - With ⚡ Rules, *Explain context* (jokes, memes) is never picked automatically – rules can't recognise that reliably. Pick it by hand on the main page / in the VR panel (counts for the current + next photo)
- **Better quiz rules** (also used when the AI can't be reached): points instead of one check – question mark at the end of a line (also か / 吗 / 까) +2, question word at the start (who, welche, quel, 何 …) +1, ≥ 2 answer options (A) B) / 1. 2. / ① ②) +2, blank (___ / □ / （　）) +3, ○ / 〇 +1, words like *quiz / Rätsel / 問題* +1, ≥ 2 short answer-like lines after the question +1. Quiz from 3 points – and it has to look like one (≥ 3 lines, answer options or a blank). So a sign like “Where is the exit?” or a numbered rule list stays a normal translation
- Same rules in the app (`UI/core/task_rules.py`) and the background service (`daemon/src/tr/rules.rs`), tested with the same examples
- **Fix: error in the log when closing the window while loading** – the QR search (main page) and the thumbnails (gallery) load in the background; if the window was already closed, they hit the deleted window (`RuntimeError: wrapped C/C++ object … has been deleted`). Now they just stop quietly
- Texts in DE / EN / FR, README updated

## [v1.0.5] – 2026-10-09
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a layer + service rebuild.**

- **🎞 GIF with 📌 Pin** – with 📌 Pin selected, **holding** the shutter (~0.45 s) records a GIF whose frame stays **fixed in the world** (like Pin) instead of sticking to your head. You can let go of the grips and the shutter and move your head – the GIF keeps filming the same spot. A short press is still 📌 Pin (translation) as before
  - Stops with a **new frame**, **pressing the shutter again** or at the max. length (Options → Shot, 1–15 s)
  - Not looking into the frame (less than half in view) → that moment is skipped. Every picture is scaled to the size at the start, so the GIF keeps one size
- **🎞 GIFs are animated in the VR gallery** – open a GIF in the 🖼 gallery of the 🪟 VR panel and it plays (app and background service, ~8 frames/s). Only while the panel is open – a closed panel doesn't redraw
- **🗜 Compress GIF** (desktop gallery, only for GIFs) – shrinks the GIF below **10 MB** so Discord takes it, also 15 s GIFs. Asks first: *Compress* or *Compress + backup* (the original is kept in `backup/` inside the photo folder, hidden from the gallery). Fewer frames per second (max. 10) and a smaller picture until it fits – the length stays the same; already below 10 MB → nothing to do. Name and date stay, so the GIF keeps its place in the gallery. Done by the background service binary (`viewshot-daemon gif-shrink IN OUT [MAX_BYTES]`), no extra Python package
- Texts in DE / EN / FR, README updated

## [v1.0.4] – 2026-10-09
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a layer + service rebuild.**

- **Fix: 🔁 Lens / 📌 Pin showed no translation (only the frame)** – when the runtime rejected one overlay layer once (`ERROR_POSE_INVALID`, e.g. a controller briefly lost tracking), the layer turned the overlay **and** the 🪟 panel off until the game was restarted. Now it only pauses for 3 s and tries again; only after 5 rejections in a row it stays off
- **Broken poses are no longer sent to the runtime** – quads with an invalid rotation (0 / NaN), position or size are left out for that frame, rotations are normalised before every frame. So one bad quad can't make the runtime reject the whole frame anymore
- **Better logs for Lens / Pin** – `layer.log`: “Translation over the original shown” once per Lens/Pin, and a note when a translation belongs to an unknown picture. `daemon.log`: live picture received, translated → overlay written, no text, translation failed (only changes are logged, no spam every 3 s)
- **`daemon.log` from the last start is kept** as `daemon.log.1` – before, a game restart overwrote it

## [v1.0.3] – 2026-10-07
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a layer + service rebuild.**

- **🥽 Lens overlay is fixed in the world** – the translation no longer sticks to the blue frame in front of your face. The layer remembers where you looked for every Lens picture (`ViewShot-Seq` in `live.png` → copied into `overlay.png`), and the translation is placed exactly there, over the original text. Turn your head and it stays on the text. Placed 2 m away (real text distance is unknown – further away = less shifting when you move)
- **🔁 Lens only translates** – no 🤖 Auto / explain / answer anymore, also when another task is chosen for photos
- **🥽 No text anymore → overlay disappears** – Lens removes the old translation when the picture has no text, so you have a clear view again
- **Fix: Lens translation jumping into the frame** – the translation was sometimes shown in the frame first and then at the right place. It is now only shown at the right place in the world (the layer keeps the last 16 pictures in order; unknown picture = nothing shown)
- **📌 New type: Pin** – between photo and Lens in the type cycle (🪄 Auto → 📌 Pin → 🔁 Lens · 🖼 → 📝 → 🔳 → 📌 Pin → 🔁 Lens). Mark an area and press the shutter: the blue frame stays **fixed in the world** – you can walk around it. Whenever you look into it, the part of the picture inside the frame is translated and shown right over the original text, like Lens. Translation only. Not looking into it (less than half in view) → nothing is captured. New frame = off
- **🥽 Tilted head: translation stays straight** (Lens + Pin) – the layer writes the head tilt into `live.png` (`ViewShot-Roll`), app / service turn the picture until the text is level (OCR reads it better too) and the layer turns the box back. So the translation lies exactly over the original text instead of tilting with your head (from 2° tilt)
- **🔘 Panel doesn't open for a photo without translation** – with *Open when translating*, the closed panel now opens when a new photo has actually been translated (app / service writes `panel_open_request`), not right at the shutter

## [v1.0.2] – 2026-10-07
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a service rebuild.**

- **🥽 Lens overlay: translation sits exactly over the original** – the grey box now has the size and position of the recognised line instead of being up to 25 % wider and growing downwards, so it no longer covers half the view. Text is centred vertically in the box
- **Long translations get a smaller font** instead of a bigger box (German texts are often longer) – the font shrinks until the text fits in width *and* height. Smallest font is now ~1/90 of the image height (was 1/40); only if it still doesn't fit, the box grows downwards
- Same for the photo overlay (desktop app), so both look the same

## [v1.0.1] – 2026-10-05
Update: **AUR** `yay -Syu linuxvr-viewshot` or the **AppImage** – open the app once (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game. **Needs a layer + service rebuild.**

- **📐 Fixed aspect ratio** (Options → Shot): free / 1:1 / 16:9 – like a real camera, the frame always keeps the format so shared photos look cleaner. It uses as much of the space between your hands as it can and stays centred. Works for photos, 🔁 Lens and GIFs, changes live in VR (`aspect` in layer.json)
- **🎞 GIF recording:** hold the shutter in the frame (~0.45 s) → GIF. The frame blinks red/white while recording; let go, release the grips or reach the limit to stop. Max. length 1–15 s (Options → Shot, default 15 s), 10 frames/s, longest side 512 px. A short press is still a normal photo – **with GIF on, the photo is taken when you let go** (turn *Hold shutter = record GIF* off for the old instant shutter). With 🔁 Lens selected, holding starts Lens as before. GIFs go to the gallery (animated in the desktop viewer, first frame in the VR gallery) but aren't translated. Encoding runs in its own thread; the file appears only when it's finished (`gif_hold`, `gif_max_s`, `gif_fps` in layer.json)
- **📤 Output: OSC / file** (Options → General, each on/off): every new translation is passed on – also by the background service when the app is closed
  - 📡 **OSC** to `127.0.0.1:9025` (host + port adjustable): message `/viewshot/translation` with 3 strings – translation, original text, source (`photo` / `lens`). Meant for an OSC-DreamChatbox plugin that puts the translation into the chatbox. Don't use port 9000 (VRChat)
  - 📄 **File** `translation.json` with the same info as OSC, latest translation only: `{"id", "time", "translation", "original", "source"}` – `id` (ms since 1970) changes with every new translation, even with the same text, so a plugin only has to watch the id. Replaced in one step (never half written). Default `~/.local/state/linuxvr-viewshot/translation.json`, path adjustable, 📂 opens the folder
  - 🧪 *Send test* button; 🔁 Lens only sends when the text changed
- **Options sorted into 4 tabs:**
  - ⚙ **General:** community, language, main page, folders, clean up, 📤 output (OSC / file), ⚙ without the app (background service), about
  - 📸 **Shot:** frame size, eye, 📐 aspect ratio, 🎞 GIF, detection & buttons, icon corner, exceptions
  - 🥽 **VR (new):** 🪟 panel + 🔘 button, 🔁 Lens, 🥽 overlay – moved out of Shot
  - 🌐 **Translation:** unchanged
- **Removed: WayVR theme** – the *Install Cubee's WayVR theme + ViewShot watch button* card (Options → General) is gone. An already installed theme in `~/.config/wayvr` stays untouched
- **Removed: clipboard mirror** – the *Clipboard* card (copy to the desktop via `wl-copy` when the app runs inside WayVR, incl. the wl-clipboard install button). Copying in the app now only uses the normal Qt clipboard; the background service still uses `wl-copy` / `xclip` for the VR panel (`wl-clipboard` stays an optional dependency for that)
- Texts for all new options in DE / EN / FR

## [v1.0.0] – 2026-10-02
**First stable release.** Update: **AUR** `yay -Syu linuxvr-viewshot` or the new **AppImage** – open the app once, it copies the new layer + background service to `~/.local` by itself (or press ⬆ *Update layer*). From a clone: 🔧 *Rebuild & install*. Then restart the VR game.

- **👋 Welcome on first start:** three short windows – the app is only for setup/installing, afterwards everything happens in VR · install now (🔧 Install now / Later, skipped if already installed) · set up your translators → OK opens Options → Translation. Shown once (`welcome_done` in ui.json)
- **🇫🇷 French** as app language (Options → General → Language), all texts in `UI/core/i18n_fr.py`; missing texts fall back to English. The VR panel of the background service speaks French too
- **🔘 Button to open/close the panel** (like WayVR) – drawn by the layer on the same anchor as the panel (default: on top of the anchor hand, 3 cm, right hand mirrored; head: bottom left; world: in front). Laser + trigger toggles the panel (white ring = open), state is kept in `panel_state.json`. **Edit mode:** button and panel move/rotate (grip) and resize (bottom right corner + trigger) separately – own `button_pose.json`; a new panel appears above the button. ⟲ resets both. Options → Shot and ⚙ in VR: button on/off, **Open when translating** (closed panel opens after a photo, on by default), button size (2–20 cm), button colour (7 colours in VR, colour picker in the app).
- **Faster size switch** between translation and gallery: the layer checks `panel_pose.json` every 80 ms instead of 500 ms
- **🖼 VR panel: pages + gallery** – at the bottom **◀** left / **▶** right switch between 🌐 translation and 🖼 gallery (● ○ shows where you are), ⚙ stays at the top. **Size per page:** translation and gallery each keep their own width/height in VR (`panel_sizes.json`), the gallery is bigger by default (48 cm) and opens big right away. The gallery fills the whole panel: 4 thumbnails per row with **month dividers**, ▲ / ▼ pages next to ⚙. Tap = photo large with **📋 Copy · ☁ Upload + link · ↗ Share · 🌐 Translate · ⓘ Info · 🗑 Delete** (tap twice → trash) and ‹ ›. Same in the app and in the background service (it copies via wl-copy/xclip, uploads to directupload.eu, shares, moves files to the trash itself). The app's panel works right away
- **📁 Gallery folders** – ⚙ in the desktop gallery: photo folder (fixed) + more folders (e.g. `~/Pictures/VRChat`), change / remove, *include subfolders* for each. Desktop + VR gallery show all of them, newest first; only ViewShot photos are translated. Thumbnails load in the background (no freeze with thousands of screenshots)
- **📅 Month dividers** in the desktop and VR gallery (“──── 2026 October ────”)
- **Options → Translation:** *Settings for* dropdown – set up any service without switching Main; 🧪 Test checks the service shown
- **Service dropdowns grouped:** “── Translation ──” (Lingva, Google, LibreTranslate, DeepL, own API) and “── AI translation ──” (Claude, Gemini, ChatGPT, own command, image LLM) – main page, options and VR panel
- **🕘 History on the main page** moved to Options → General (card *Main page*)
- **Fix – share to Discord:** Vesktop / Discord / WebCord are also found as Flatpak (e.g. `dev.vencord.Vesktop`)
- **🪟 Panel: ⚙ settings** instead of the edit/reset buttons – they slide down from the top like on a phone (a few frames; the layer now checks the panel image every 80 ms): **size** slider (panel width 15–80 cm, also in Options → Shot), opacity slider (click anywhere on the bar with the laser), attach to 🤚 left / ✋ right hand, 👤 head, 🌍 world, ✥ move (grip), ⟲ reset position, detection & buttons (auto/manual, shutter, type button). Same in the app's panel and in the background service
- **🪟 Panel: long translations** are split into pages that fit – ▼ below the text shows the next page, ▲ goes back (1 / 3)
- **🪟 Panel: mode 🤖 automatic / ✋ manual** right in the service list
- **Round laser dot** instead of the small square
- **🔧 Rebuild shows %** – cargo's progress (`Building … 120/231`) becomes the percentage on the button; the progress lines stay out of the log
- **⚙ Works without the desktop app:** new background service `viewshot-daemon` (Rust, `daemon/`). It does what the app did in the background – new photo → text recognition → translation → 🪟 VR panel, and 🔁 Lens with the overlay – so the app is mainly for settings and for looking at what you did (gallery, history). Same PaddleOCR models as RapidOCR via onnxruntime (identical text, boxes ±1 px), same services, same auto/manual routing, same `translations.json` cache and history – the app shows the service's results without asking again. Start: the layer sends `hello` to 127.0.0.1:47932 during a VR game and systemd (socket activation) starts the service; it quits ~2 min after the game (the OCR model leaves memory after 1 min idle). Options → Shot → *Without the app*: off / every VR game / only selected games (recently played games to tick + own names). While the app is open it holds `~/.local/state/linuxvr-viewshot/app.lock` and the service steps aside. The app copies the service, onnxruntime and the OCR models to `~/.local/lib/linuxvr-viewshot/` and sets up the systemd user units (also AppImage / AUR). Custom snippet translator ("Eigene API") only with the app. Log: `~/.local/state/linuxvr-viewshot/daemon.log`. `daemon/contract.json` (texts, defaults, cache keys, prompts) is generated from the app and checked by tests on both sides.
- **↻ Send again** really asks again (the saved answer used to come back)
- **🪟 Translation panel in VR** (Options → Shot, on by default): a window with the photo and numbers ①②③ on the recognised lines and the translations 1, 2, 3 below (AI answers as text). Service, task, from → to and ↻ right in VR: point with the controller (laser) and press the trigger – lists instead of dropdowns. Attached to the left/right hand, head or world. ✥ Edit mode (yellow border): grip = move, corner lights up + hold trigger: bottom right = width, top left = height; opacity − / + (30–100 %, also in Options); ⟲ reset position in the panel or in Options. The app draws the panel (invisible Qt window → `panel/panel.png`), clicks come back via UDP (port 47931). Grip/trigger still reach the game.
- **🥽 🔁 Lens: translation over the original** (Options → Shot, off by default): a grey box with the translation over every recognised line inside the blue frame, updated with every new picture. Photos are shown in the 🪟 panel instead (photo overlay removed from the layer too, `overlay_seconds` is gone). The app draws the image (`overlay/overlay.png`), the layer shows it. If the number of lines doesn't match (e.g. AI answers) there is one big box over the text.
- **🖼 Local image LLM (Ollama)** – new AI service: gets the photo plus the OCR lines, answers line by line (fits the VR overlay), fixes OCR mistakes and reads text OCR missed. Streaming, all AI tasks, model dropdown with the installed image models, 📥 *Download model*, and *Keep in graphics memory* (30 s … always) so VR gets the memory back. **📦 Install Ollama** button: on Arch/CachyOS the pacman package that fits the graphics card (NVIDIA → `ollama-cuda`, AMD → `ollama-rocm`, else `ollama`) + `systemctl enable --now ollama`, on other distros the official script from ollama.com – runs in a terminal, hidden once Ollama is installed.
- Text recognition now also keeps the position of every line (cached)
- **Answer question:** the lines go to the AI numbered (1), 2), …) – the answer names the number (➜ ③ …), the same number as on the photo in the panel. Image LLM: first a short *quiz? yes/no*, then either a quiz prompt or a line-by-line translation (small models do two small steps much better than one big one)
- **🧭 Service per task** (Options → Translation, one card): **Mode** 🤖 automatic / ✋ manual, **Main**, *Explain context* AI, *Answer question* AI (model = the one set for that AI, also changeable there). 🤖 Automatic (only with an AI as main – LibreTranslate & Co. switch the mode to manual): for every photo the main AI decides with a one-word question (QUIZ / EXPLAIN / TEXT), translates normal text itself and hands the rest to the task's AI. Picking a task on the main page / in the VR panel overrides it for the current + next photo, then it's automatic again. ✋ Manual: the task you pick stays, with its fixed AI
- **🏷 Last AI** under *Task* (main page + VR panel): which AI, model and task wrote the answer shown; remembered per photo in the cache, stays until the next answer
- **The service no longer switches automatically:** if a service fails, Lingva/Google step in once and your setting stays
- **Image LLM thinks first:** for quizzes it first writes the full proverb/idiom/fact (💡 line), then picks the number – small models no longer just pick the first option as often

## [v0.4.6] – 2026-09-28
- **RUST ERROR** new rust patch

## [v0.4.5] – 2026-09-28
- **🔁 Lens** (live translation): the type trigger now works in automatic mode too – 🪄 Auto ↔ 🔁 Lens (manual: 🖼 → 📝 → 🔳 → 🔁 Lens). With 🔁 the shutter takes no photo but photographs the same area again every 1–10 s (Options → Shot; blue frame in VR, stays in front of your head) and the app translates it – fastest with LibreTranslate. Pictures go to `live/live.png`, not the gallery; unchanged text isn't translated again. Open a new frame to stop. New icons 🪄 Auto and 🔁 Lens. **Needs a layer rebuild.**
- **AI answers appear live** while Claude / Gemini / a custom command (e.g. Ollama) is still writing (ChatGPT/Codex usually delivers the answer in one piece)
- **☁/🔒 privacy note** for every service (Options → Translation + tooltip in the Main dropdown): whether the recognised text is sent to the internet – only text, never the photo
- Tests: layer.json defaults in Python and Rust are compared automatically; new GitHub Actions workflow runs `cargo test`, `clippy`, `pytest` and the smoke test on every push
- Code: `main_page.py` split into `main_translation.py`, `main_history.py`, `main_install.py`, `main_live.py` (Lens) (+ `ui/panel_window.py`)

## [v0.4.4] – 2026-09-28
- **⭐ Favourite services** (Options → Translation): tick services – then only those appear in the Main dropdown; nothing ticked = as before
- Main: **🕘 History pop-out** – ⧉ opens the history in its own window (in VR its own panel); closing it docks it back
- **Fix – AI task *Answer question* (ChatGPT only):** with a blank (○○) plus answer buttons ChatGPT now names the WHOLE button to click (e.g. 下暗し), not just the missing character; its old saved answers are asked again
- **Fix – Options → Shot:** moving *Frame size* changed the *Eye* label instead of its own, and its *Default* button reset the eye slider
- **Manual mode: icon corner selectable** (Options → Shot): bottom left (new default) / bottom right / top left / top right – applies instantly in VR
- **Fix – history missed photos:** results that were already saved (e.g. text read earlier) now go into the history too; duplicates (same photo + same translation) are skipped
- Main: **🕘 History** card above *How it works* (off by default – Options → Translation): scrollable list of past translations; tap one to show recognised text + translation (no image, the photo may be gone)
- Main: **recognised text is editable** – fix OCR mistakes or type text yourself, then *Translate corrected text* (the correction is remembered for that photo)
- Main: *Recognised text* can be folded (▸ / ▾), folded by default – more room for the translation in VR; the choice is remembered
- Main: **📋 Copy** button right above the translation
- AI: **Send again if it takes longer than … s** (Options → Translation, per AI; off by default, 60 s): a stuck request is cancelled (whole process group) and sent again up to 2×, then Lingva/Google; off = wait up to 300 s
- Main: **↻** button next to the pop-out button – sends again and gets a fresh answer
- AI prompts: short answers, no tools / web search / file reading (Gemini sometimes took minutes); AI timeout 120 s → 60 s, a timeout says when the rate limit (429) was hit
- Main shows what the translation is doing right now (reading text / waiting for image detection / translating with X); new **app log** `~/.local/state/linuxvr-viewshot/ui.log` with timings (Options → General → Folders)
- AI task *Answer question*: made for quiz / puzzle / escape rooms – names the button to click EXACTLY as written in the photo, or what to type into a gap (○○), first line starts with ➜; old saved answers are asked again
- **Fix – Gemini "not running in a trusted directory" (error 55):** the app now runs Gemini in trusted mode; a Gemini API-key login (settings.json / ~/.gemini/.env) counts as signed in; colour codes removed from error messages; the Sign-in terminal starts in the home folder
- **Fix – "No text found" for minutes after start:** at start the background detection reads ALL photos; the translation had to wait until it was done and showed "No text found" meanwhile. The translation now goes first, and "No text found" only appears after text recognition really ran
- **Translation pop-out:** ⧉ opens the translation in its own window (in VR its own panel); closing it docks it back
- **QR codes inside the translation:** links are clickable right in the translation field, 📋 copies – no extra box anymore
- **AI task** (Main, only with an AI service): 🌐 translate · 💡 explain context · ❓ answer a question in the photo (quiz, riddle …, otherwise translate)
- **AI translation:** Claude Code (Opus / Sonnet / Haiku), Gemini CLI, ChatGPT (Codex CLI) with model choice, plus a custom command (e.g. Ollama). Falls back to Lingva/Google if it fails
- Main: the service dropdown only lists services that are set up (key entered / program installed); model dropdown right next to it
- Models: Gemini `flash` / `pro` / `flash-lite` (CLI aliases, always the current model), ChatGPT `gpt-5.6-luna` (fast, default) / `terra` / `sol` / `gpt-5.5`; Codex gets the prompt via stdin and low reasoning effort, Gemini answers as JSON (no status lines in the translation)
- Model dropdown is a normal dropdown again (click opens the list); new model names via *✏ Other model …*
- AI tools get a **Sign in** button (opens a terminal with `claude` / `gemini` / `codex login`) and show whether you are signed in; not signed in → skipped right away, Lingva takes over
- Claude Code is installed with the official installer (`curl -fsSL https://claude.ai/install.sh | bash`) instead of npm – the npm version could end up without its program ("claude native binary not installed"); a broken install is detected and offered as **Reinstall**. npm installs for Gemini/Codex now force optional deps + install scripts
- AI tools get an **Install** button (`npm install -g --prefix ~/.local …`, installs npm via pkexec if missing)
- Options → Translation: *Test* checks ONLY the chosen service (no Lingva/Google stand-in), and the service is never switched automatically while Options is open
- If the chosen service fails, Main switches the service to the one that actually translated (e.g. Claude Code → Lingva) and says why
- **Fix – copy in WayVR didn't reach the desktop:** copied text/images are also handed to the desktop clipboard via `wl-copy` (Options → General → Clipboard) – with a button that installs `wl-clipboard` (pacman / dnf / apt / zypper, password via pkexec)

## [v0.4.3] – 2026-09-27
- **Fix – new VR photo not shown ("Take a photo in VR first"):** the app noticed the photo while it was still being written. It now waits until the file is complete; text/QR detection no longer runs on half-written files
- VR layer saves photos atomically (hidden `.part` file → rename) – needs *Rebuild & install* once

## [v0.4.2] – 2026-09-27
- **AppImage** (any distro, no Rust needed): the finished VR layer is inside; **Install** copies it to `~/.local`, after an AppImage update it is refreshed automatically
- **Fix – VR layer not loaded in VRChat with the AUR package:** Steam/Proton games run in Steam's container and can't see `/usr`. The package no longer registers the layer system-wide; the app copies it to `~/.local` (like the AppImage). Old system-wide registrations are detected and shown
- **Fix:** after *Rebuild & install* the button stayed disabled – *Remove → Install* works again
- **Fix:** text recognition crashed with newer omegaconf versions ("PosixPath is not a supported primitive type")

## [v0.4.1] – 2026-09-27
- Main: status, photo count and buttons in one compact row; new **Remove** button for the VR layer
- AUR package `linuxvr-viewshot` (system-wide); the app hides "Rebuild" when installed from a package and warns if the layer is installed twice
- Tests: pytest + smoke test; fixed a crash on exit in the smoke test (mouse-wheel filter is now removed before Qt shuts down)
- README with screenshots

## [v0.4.0] – 2026-09-27
First public release.

### VR (OpenXR layer)
- Hand-frame gesture: hold both grips → red frame → shutter trigger takes the photo
- Shutter on left / right / both triggers (default: right)
- Manual photo type: icon in the frame corner (🖼 / 📝 / 🔳), switched with a second trigger; stored in the PNG
- Frame size, eye (left/right) and excluded apps change live via `layer.json`

### Desktop app
- Main: last photo with OCR + translation (Lingva, Google, LibreTranslate, DeepL, custom API), QR codes with open/copy
- Gallery: equal tiles, large view, copy / share / upload (directupload.eu) / info / delete, filter by type, bulk select → delete or set type
- Image detection: text / QR / image tags, VRChat nameplates don't count as text
- Clean up QR / text photos on exit (optional)
- WayVR: Cubee's theme + a watch button that opens this app inside VR
- App icon, correct name in task managers, EN/DE

### Install
- `install.sh` for `curl | bash` (install / update / uninstall), AUR package `linuxvr-viewshot`
