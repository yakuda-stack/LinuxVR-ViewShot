<p align="center">
  <img src="app/assets/linuxvr-viewshot.png" width="128" alt="LinuxVR-ViewShot icon">
</p>

<h1 align="center">LinuxVR-ViewShot</h1>

<h2 align="center"><b>🇬🇧 English</b> &nbsp;|&nbsp; <a href="README.de.md">🇩🇪 Deutsch</a></h2>

<p align="center">
  <b>Take photos in VR with a hand-frame gesture – on Linux (WiVRn / Monado).</b><br>
  A Linux alternative to VRHandsFrame: an OpenXR API layer + a desktop app for your photos.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/platform-Linux-informational" alt="Platform: Linux">
  <img src="https://img.shields.io/badge/OpenXR-API%20layer-orange" alt="OpenXR API layer">
  <a href="https://github.com/yakuda-stack/LinuxVR-ViewShot/releases"><img src="https://img.shields.io/github/v/tag/yakuda-stack/LinuxVR-ViewShot?label=version&color=success" alt="Version"></a>
  <a href="https://discord.gg/ShNKvvZu74"><img src="https://img.shields.io/badge/Discord-join-5865F2" alt="Discord"></a>
</p>

<p align="center"><a href="#-screenshots">📷 Screenshots</a> · <a href="CHANGELOG.md">📝 Changelog</a></p>

<table>
  <tr>
    <td width="50%"><img src="assets/screens/lens_en.png" alt="Translation laid over the original sign in VR"></td>
    <td width="50%"><img src="assets/screens/vr_translate_en.png" alt="VR panel: photo with numbered lines and the translation"></td>
  </tr>
  <tr>
    <td align="center"><b>🥽 Translation over the original</b> – fixed in the world, right on the text</td>
    <td align="center"><b>🪟 VR panel</b> – photo, numbered lines, translation, settings on the side</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/main_en.png" alt="Desktop app main page with the last photo and its translation"></td>
    <td width="50%"><img src="assets/screens/vr_settings_en.png" alt="VR settings page with separate Lens and Pin intervals"></td>
  </tr>
  <tr>
    <td align="center"><b>Main page</b> – last photo, recognised text, translation</td>
    <td align="center"><b>⚙ Settings in VR</b> – e.g. 🔁 Lens / 📌 Pin interval, <i>only once</i></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/gallery_en.png" alt="Gallery with filters and tiles"></td>
    <td width="50%"><img src="assets/screens/editor_en.png" alt="Editor: trim and join GIFs and videos on a timeline"></td>
  </tr>
  <tr>
    <td align="center"><b>Gallery</b> – filter 📝 🔳 🖼 🎞, tags, bulk select</td>
    <td align="center"><b>✂ Editor</b> – trim & join GIFs / videos on a timeline</td>
  </tr>
</table>

---

## ⚡ Install
**Arch / CachyOS / EndeavourOS (AUR) – recommended:**
```bash
yay -S linuxvr-viewshot
```
Open **LinuxVR-ViewShot** once – the welcome window installs the VR layer + background service for you. Updates: `yay -Syu`. No Python needed – the app is written in Rust; the app offers to install missing helper programs (text recognition, ffmpeg …) with one click.

**Other distros – script** (no sudo, everything goes into your home folder):
```bash
curl -fsSL https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/install.sh | bash
```
- Checks the dependencies and prints the install command for your distro if something is missing
- Builds the OpenXR layer and the app (Rust), downloads text recognition (onnxruntime + OCR models, `VIEWSHOT_NO_OCR=1` skips it), adds **LinuxVR-ViewShot** to your app menu and the command `linuxvr-viewshot`
- **Update:** run the same line again

**AppImage** (any distro, no Rust or Python needed, text recognition included): download it from [Releases](https://github.com/yakuda-stack/LinuxVR-ViewShot/releases), `chmod +x`, start it and press **Install**

**Script needs:** `git`, **rust/cargo 1.95 or newer**, a C compiler, `pkg-config` + fontconfig headers – Arch: `sudo pacman -S --needed git rust base-devel` (Debian/Ubuntu/Mint ship an older Rust → use [rustup](https://rustup.rs) or the AppImage). No Python anymore

After installing, **restart your VR game** so the layer gets loaded.

<details><summary>Uninstall · install from a clone</summary>

```bash
# uninstall (photos + settings stay)
curl -fsSL https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/install.sh | bash -s -- uninstall

# install from a clone
git clone https://github.com/yakuda-stack/LinuxVR-ViewShot.git
cd LinuxVR-ViewShot && ./install.sh          # ./install.sh uninstall
```
</details>

## 🙌 How it works
1. Hold **grip on both controllers** – don't touch trigger, A/B/X/Y or thumbstick
2. Hands at least ~15 cm apart for 0.4 s → short vibration, **red frame** appears
3. Press the **shutter trigger** (default: right) → **photo!** The frame flashes white
4. The area between your hands lands as PNG in `~/Pictures/LinuxVR-ViewShot/`
5. **The desktop app doesn't have to be open:** a small background service (Rust) starts with the VR game and translates, draws the 🪟 panel and runs 🔁 Lens / 📌 Pin incl. the translation over the original – the app is for settings and for looking at what you did (gallery, history)

## 🧩 Why an OpenXR layer?
On Linux (WiVRn / Monado) there is no SteamVR-style overlay API that can read the game's picture. An **OpenXR API layer** is a small library the runtime loads into the game: it sits between the game and the runtime, reads the controllers for the gesture and copies the rendered image when you take a photo. That's also how the red frame and the VR panel get into your view.
- It only adds its own actions to controller profiles the game suggests itself – the game's bindings stay as they are
- Off for one game: `DISABLE_LINUXVR_VIEWSHOT=1 %command%` · exclude apps: Options → Shot → *Exceptions*

## ✨ Features
- 📸 **Photo of the area between your hands** – the red frame is never in the picture
- 🎞 **GIF and MP4 video** – also hands-free with 📌 Pin, endless mode, stabilizer
- 🌐 **Translate text in the photo** – OCR + Lingva, Google, LibreTranslate, DeepL or an AI (also local via Ollama), even live over the original sign in VR (🔁 Lens / 📌 Pin)
- 🪟 **VR panel** with translation, gallery and settings – works without the desktop app open
- 🔫 **Weapon detection** (on by default) – holding a two-handed gun in a shooter doesn't open the frame by accident
- ✂ **Editor with meme maker** – trim, join, crop and rotate GIFs/videos, add Discord-style meme text, text on the GIF, images and free meme fonts
- 🔄 **Converter** – video → GIF, compress GIFs to 10 / 8 / 5 MB so Discord takes them
- 🖼 **Gallery** in the desktop app and in VR – filters, tags, upload & share
- 📺 **VR mirror** (off by default) – shows the headset picture in its own window for OBS and live streams
- 🦀 **All Rust:** OpenXR layer, background service and desktop app (Slint) – no Python
- 🌍 English · Deutsch · Français

<details><summary><b>All features</b></summary>


**In VR**

- 📸 Photo of the area **between** your hands – fingers stay outside, like a camera frame
- 👀 Frame matches what you see with both eyes; the red frame is never in the photo
- 🎮 Shutter on left / right / both triggers
- 📐 **Fixed aspect ratio** (free / 1:1 / 16:9) like a real camera – the frame keeps the format (Options → Shot)
- 🎞 **GIF:** hold the shutter → GIF (up to 15 s, frame blinks red/white), let go to stop; a short press stays a photo. With 📌 **Pin** selected the GIF frame stays fixed in the world – hands free, stop with a new frame, the shutter again or at the max. length. GIFs play animated in the VR gallery; 🗜 *Compress* in the desktop gallery shrinks them below 10 MB for Discord (optionally with backup)
- ♾ **Endless mode** (*Options → Shot → GIF recording*, also in VR): after *At most* the frame counts down 3-2-1 (blinks yellow, short vibration) and the next GIF follows **without a gap** – for you it keeps going, it's saved in pieces. Stop: let go (📌 Pin: press again) or after **5 min**. 🎬 Videos: split too or one long video (switch). Also adds **♾** to the 🎥 desktop GIF length
- 🎬 **Video instead of GIF:** the **🎞 GIF / 🎬 VID** button (next to *Translation* on the main page and at the top of the VR panel) switches the recording to **MP4** (H.264, up to 1280 px, 24 fps, ~6 MB for 15 s – Discord plays it directly). Made inside the layer, no ffmpeg needed. Videos show up in both galleries with a ▶ preview
- 🔄 **Converter** (new page in the desktop app): turn any video (mp4, mkv, webm, mov …) into a GIF – frames/s, size and max. length adjustable, optionally compressed right after (10 / 8 / 5 MB). 🗜 *Compress GIF* shrinks one or more GIFs to a target size (optionally with backup). Both can pick straight from the gallery (*🖼 From the gallery …*). Video → GIF needs `ffmpeg`
- ✂ **Editor** (new page next to the Converter): **✂ Trim** – cut off the start and/or end of a GIF or video on a **🎞 timeline** (film strip with two handles, ▶ plays just the chosen part in a loop, big preview of the spot) (📁 file, **🖼 from the gallery** or **✂ Edit** there) · **🔗 Join** in the same card – a second timeline with one **block per clip**: ＋ adds GIFs/videos, drag blocks (or ◀ ▶) to change the order, click a block to trim it above; with 2+ clips the trimmed parts are saved as one **GIF (up to 60 s)** or **video (up to 5 min)**; size from the first piece, sound is dropped. Results go to `gif_vid/convert/`, the original stays. Needs `ffmpeg`
- ⟲ ⟳ **Rotate 90°** (✂ Editor → 🖼 Meme & crop) – e.g. for phone portrait format → `<name>_rot`
- ✂ **Crop** (✂ Editor → 🖼 Meme & crop): frame with 8 pins (corners + edges) over the preview, drag them with the mouse, **✔ Crop** cuts it off – e.g. a nametag that got into the GIF; **✕ Cancel**, **↺ Reset** → `<name>_crop`
- 🖼 **Meme maker** (✂ Editor → 🖼 Meme, on a picture, GIF or video – ▶ plays it in the preview; gallery picker filters **All · 🖼 Pictures · 🎞 GIFs**): a **border** on top/bottom (white or black) with text in it like Discord memes, **text right on the GIF** (white with black outline, any color – shows up while you type, place it with the ↖ ↑ ↗ … grid or drag it anywhere) and **images** (PNG/WebP/JPG) – drag them with the mouse, mouse wheel = size, double-click = edit text, Del = remove. Every text has its own **size field** (Aa 3 – 40 %, small to huge). **⚙ next to every text** (also top/bottom): outline on/off, width, soft glow, text and outline color, remove. Stays for the whole length. Font: **Impact** if installed (e.g. `ttf-ms-fonts`), otherwise pick any installed font and its **style** (Bold, Italic …); **⬇ More fonts** gets free meme fonts (Anton ≈ Impact, Bebas Neue, Oswald, Bangers …) with one click, no sudo → `<name>_meme.gif` / `.mp4`
- 🎯 **Stabilizer** (*Options → Shot → GIF recording*): *Smooth* removes head jitter from GIFs/videos but keeps pans, *Locked* cancels your head movement so the picture stays where the recording started. 📌 Pin recordings are locked by default – no more swaying when you turn your head (can be switched off there). If the frame slips out of view during the recording, the **black edges are cut off automatically** (same aspect ratio, as centred as possible) – switch: *✂ Cut off black edges*, also in VR
- 🎞 **GIF/VID filter** in the desktop and VR gallery (next to All / Text / QR code / Image): shows only GIFs and videos; every GIF/video gets the 🎞 tag automatically
- 🗂 **Tidy photo folder:** new photos go to `picture/`, GIFs and videos to `gif_vid/`, Converter results to `gif_vid/convert/`. On the first start the app offers once to sort older files in; later via *Options → General → Folders & files → 🗂 Sort pictures*. Both galleries show all folders
- 🟠 **Out-of-date warning:** if the installed layer doesn't match the app, an orange **!** appears next to *Layer is installed* (click = what to do), and in VR an orange **i** at the top of the panel – tap it for the hint *please rebuild and install*
- 🌍 **Language** (*Options → General*): three buttons with flags – 🇩🇪 Deutsch · 🇬🇧 English · 🇫🇷 Français – instead of a dropdown
- 🚀 **Language on first start:** the welcome popup offers 🇬🇧 English (default), 🇩🇪 Deutsch and 🇫🇷 Français – the translation target follows it (change it any time under *Translate to*)
- 🎬 **Tutorial video in the app:** last step of the 🧭 tour – shows the hand gesture, the right trigger, GIF, modes and the 🪟 panel on the hand with photo + translation (German / English)
- 🎨 **Design** (*Options → General*): 🌙 Dark · ☀ Light · 💻 System (follows the desktop)
- 🧭 **Tour** (*Options → General → Start tour*, offered once on the first start): golden ⓘ and a card explain every page step by step
- 💡 **Wishes, feedback & bug reports** (*Options → General → 💡 Make a wish / 🐞 Report a bug / 💬 Feedback*): wish for a feature, give feedback, report a bug or something else – optional name/contact, system info (you see exactly what is sent) and logs. Nothing is sent without your consent tick; a relay delivers it to the developer's Discord, hides the webhook and doesn't pass on your IP
- 🪟 **Translation panel in VR:** a window with the photo and numbers ①②③ on the text lines, the translations 1, 2, 3 below (long text: ▼ / ▲ pages) – service (+ mode 🤖 automatic / ✋ manual), task and languages by laser (point + trigger, round laser dot) – these sit in a **side panel on the right** that folds away with **›** (then only a slim *Settings* strip is left, tap = open again, the photo gets wider). The side panel also has **frame gesture** (On / 🔫 Auto / Off) and **🥽 Overlay** on/off. **🖼 ▲** at the top hides the photo so the translation gets the whole panel (**🖼 ▼** = photo back).
- ⚙ **Settings page in the VR panel:** like a VRChat world menu – categories on the left (**📸 Shot:** GIF recording, detection & buttons, icon position, aspect ratio, frame size, eye, exceptions · **🥽 VR:** panel – size per page, opacity, attach to hand/head/world, ✥ move, ⟲ reset · 🔘 button · 🔁 Lens · 🥽 overlay · **🌐 Translation:** mode 🤖 automatic / ✋ manual + decision ⚡ rules / 🧠 main AI + translate new photos · services – main, translate, explain context, answer question, each with its model · languages), tap one → its options on the right. Tap **📸 Shot** / **🥽 VR** / **🌐 Translation** to fold their categories away. Same order as in the desktop options. Favourites and API keys stay in the desktop app
- 💾 **Free graphics memory after …** (local image LLM): when the Ollama model leaves VRAM after the last request – right away · 30 s · 2 / 5 / 10 / 30 min · never – in *Options → Translation* and in VR (⚙ → 🌐 Translation → 💾). Shorter = your VR game gets the memory back sooner
- 🌐 **Translation settings in VR:** the side panel next to the translation also has the **decision** (⚡ rules / 🧠 main AI, only in 🤖 automatic mode) and **translate new photos** on/off – everything else from *Options → Translation* (mode, services per task + model, languages) is in ⚙ → 🌐 Translation
- 🖼 **Pages + gallery in the VR panel:** tabs at the bottom switch between 🌐 translation, 🖼 gallery and ⚙ settings. Each page keeps its **own size** in VR (gallery bigger by default). Gallery: thumbnails with **month dividers** (“── 2026 October ──”) on the left, **side panel** on the right with filter, **columns 3 / 4 / 5** and ▲ / ▼ pages (folds away with **›** → bigger thumbnails); tap one → large with **📋 Copy · ☁ Upload + link · ↗ Share · 🌐 Translate · ⓘ Info · 🗑 Delete** (tap twice) and ‹ ›
- 🔘 **Button to open/close the panel** (like WayVR): sits on the same anchor as the panel (default: on top of the hand), laser + trigger = open/closed. In edit mode move, rotate and resize the button and the panel separately (e.g. next to the WayVR wrist menu) – the anchor (hand/head/world) stays the same; panel default = above the button. Colour pickable, **opens by itself after a photo** (on by default)
- 🥽 **🔁 Lens: translation over the original** (optional): a grey box with the translation exactly over every recognised line – fixed in the world, not stuck to the frame (long text gets a smaller font instead of a bigger box). Lens only translates (no explain / answer). No text anymore → the box disappears. Tilted head → the text stays straight over the original – photos are shown in the 🪟 panel
- 📌 **Pin** (between photo and Lens): mark an area and press the shutter – the blue frame stays fixed in the world, you can walk around it. Look into it and the text inside is translated, right over the original (translation only). Own interval, *only once* possible – e.g. for static signs
- 🔁 **Lens** (live translation): switch the frame icon to 🔁 with the type trigger, then press the shutter – instead of a photo the area is translated again every 1–10 s or *only once* (blue frame); open a new frame to stop. 🔁 Lens and 📌 Pin have **separate intervals** (*Options → VR*, also in the VR panel) – slider all the way left = translate only once
- 🔀 **Type trigger** (default: left) switches the icon in the frame corner (corner selectable): automatic 🪄 Auto → 📌 Pin → 🔁 Lens · ✋ manual 🖼 → 📝 → 🔳 → 📌 Pin → 🔁 Lens – the photo is tagged with the type
- ⚙️ Frame size and eye change **live**, even while the game is running
- Works with OpenXR games and OpenVR games via xrizer / OpenComposite · Quest/Touch, Pico, Index, Vive, WMR

**Desktop app**

- 🏠 **Main:** newest photo, status in one row (📁 photo folder · 🔧 rebuild · 🗑 remove layer), pick another photo with 📁 / 🖼
- 🌐 **Translation:** text in the photo is recognised (RapidOCR) and translated – Lingva, Google, LibreTranslate (local/Docker on port 5000 is found automatically; online server presets incl. `translate.adminforge.de` – default on new installs, free and without a key), DeepL or your own API; *From → To* and *Service* right next to the photo – the dropdown only lists services that are set up – or only your ⭐ **favourites** (Options → Translation; also used for Main / Translate / Context / Question in the options)
- 🤖 **AI translation:** Claude Code (Opus / Sonnet / Haiku), Gemini CLI, ChatGPT (Codex CLI), Grok (Grok CLI, grok-4.7) with your own login – or any command (e.g. `ollama run … {prompt}`). **Install** and **Sign in** buttons (npm, no sudo), model choice right next to *Service* for every AI (also your own command: installed Ollama models, replaces `{model}` or the model after `ollama run`); if the AI fails, Lingva/Google step in once (your service stays set) · the answer shows up **live while the AI is still writing** · ☁/🔒 note whether the text leaves your PC (only text, never the photo)
- 🖼 **Local image LLM (Ollama):** gets the photo too – reads tilted/small text, fixes OCR mistakes, finds text OCR missed; runs on your PC – **📦 Install Ollama** button picks the right package for your graphics card (Arch: `ollama-cuda` / `ollama-rocm`, other distros: official script), model is unloaded after 30 s–10 min so VR gets the graphics memory back · **TranslateGemma 4B / 12B** (Google, translation only) in the model list with its own prompt
- 🧠 **AI task** next to it: translate · explain context · answer a question in the photo (quiz, riddle …)
- 📷 **Only picture/GIF** (*Task*, main page + VR panel): translation stays off until you pick another task – no OCR, no AI, nothing goes online. 🔁 Lens and 📌 Pin then take a photo on a short press and record a GIF when held
- 🧭 **Service per task** (Options → Translation): **Mode** 🤖 automatic / ✋ manual · **Main** (e.g. local image LLM or LibreTranslate) with model selection right next to it for every AI (Ollama too) · 🌐 *Translate* with its own service (any translator or another AI/model, e.g. local LLM decides, online AI translates; *Same as main* = as before) · *Explain context* and *Answer question* each with their own AI · every task can have **its own model**, even with the same AI as main (e.g. main `translategemma:4b`, translate `translategemma:12b`) · 🤖 **Automatic** (only with an AI as main): decided for every photo – **Decision** ⚡ *Rules* (default, no AI call = saves performance: quizzes/questions by question marks, answer options A) B) 1) 2) and blanks ___) or 🧠 *Main AI* (more accurate, also finds jokes/memes, costs one AI call per photo) – normal text → main AI translates it, jokes/memes → explain AI, quizzes → answer AI; if it guesses wrong, pick the task on the main page / in the VR panel – counts for the current + next photo, then automatic again · ✋ **Manual**: you pick the task, each task always uses its AI · nothing switches by itself · the local image LLM thinks first on quizzes (💡 proverb/hint), then ➜ number · with ⚡ *Rules* the **Main** row is hidden (app + VR panel) – each task just shows its own service · **✖ None** per task: no AI for it (Translate → plain Lingva/your translator, Explain/Answer → skipped, only translated) – all tasks on ✖ None + ⚡ Rules = no AI is ever called
- 🏷 **Last AI** under *Task* (main page + VR panel): which AI (and model/task) wrote the answer shown – stays until the next answer
- ⚙ **Without the app** (Options → General): background service `viewshot-daemon` (Rust, same OCR models, same services, same cache) – starts with every VR game or only with selected ones (systemd socket, woken by the layer), quits when the game ends; while the app is open it steps aside and the app does everything as before
- 📋 **Copy** button right above the translation · *Recognised text* folds away (▸, folded by default)
- 📤 **Output** (Options → General, each on/off): 📡 **OSC** – every new translation as `/viewshot/translation` (translation, original, source) to e.g. `127.0.0.1:9025`, so an OSC-DreamChatbox plugin can put it into the chatbox · 💬 **VRChat chatbox** – straight into your own chatbox (`/chatbox/input`, port 9000, max. 144 characters), no extra chat program needed · 📄 **file** `translation.json` with the same info (+ `id` that changes with every translation, `time`) – also from the background service
- ↻ **Send again** (fresh answer); stuck AI requests are re-sent automatically (optional, per AI)
- 🕘 **History** (optional): past translations, tap to show them again, ⧉ opens it in its own window, auto-delete: only keep the last 5–120 (default 30) · ✏ fix the **recognised text** yourself and translate it again
- ⧉ **Pop out** the translation into its own window (in VR: its own panel)
- 🔳 **QR codes** in a photo appear as **clickable links** right in the translation (📋 copy)
- 🔗 **QR links clickable in VR:** the VR panel lists up to 3 QR codes under the translation – tap a link and it opens in the browser on your desktop, tap other codes to copy their text
- ⬆ **Version & update:** the main page shows the app version top right, an arrow appears when a new release exists (asks GitHub once at start, only for the version number) · 📢 **notices:** important news (e.g. a new name) can appear once as a pop-up – read from `notice.json` in the repo at the same time · a note appears if the installed layer doesn't match the app
- 🖥 **Desktop screenshot with a key** (Options → Shot, KDE Plasma, optional): like a snipping tool – default **Alt + Y**, mark an area with the mouse or the WayVR laser, confirm with a double click or Enter · KDE asks for permission when you turn it on, *Change shortcut* opens the KDE dialog · works while the app is open · pictures go to `desktop/` in the photo folder and the gallery · needs `spectacle` (ticking the box helps you install it)
- 🌐 **VR side panel, sorted:** service, languages, task and *Last AI* are always visible (*translate new photos* is in ⚙ → 🌐 Translation); **Decision**, **Frame gesture** and **Desktop GIF** fold with the **▸ / ▾** box (state is remembered, also with the app closed)
- 🪟 **One size for all VR pages:** Translation, Gallery and Settings share width and height (⚙ → 🪟 Panel sets all at once). ⚙ **Settings scroll** (▲ ▼ and a bar – tap the bar to jump), one heading open at a time
- 🎥 **Desktop GIF (stream camera):** button in the 🌐 side panel in VR and on the main page – records what the game window shows (e.g. the VRChat stream camera pointed at you) after a **3 s countdown**, hands free for gestures; the frame gesture is paused meanwhile and the VR panel isn't in the picture. Length via one **⏱ Timer** button (opens a list in VR): **5 / 10 / 15 s** (⏹ stops early) or **✋** until ⏹ (max. 15 s). 🎞 GIF / 🎬 VID applies, GIFs use the Converter settings and land in `gif_vid/`. The first time your desktop asks which window (pick **VRChat**, not the whole screen), then it remembers – or do it once via **🖥 window setup** on the main page (🪟 asks again). Works with the app open or only the background service running (the service records by itself now, no Python needed there). Needs `gst-plugin-pipewire`, `ffmpeg` and the screen portal of your desktop (`xdg-desktop-portal-kde` / `-gnome` / `-hyprland` …). Tested on KDE Plasma; other desktops with a ScreenCast portal and PipeWire should work but are untested (wlroots/Sway portals can only record a whole monitor)
- ⏺ **Recording display in VR** (on by default): a small line in your view while recording – `● 0:04 / 0:10`, with ♾ `▶▶ 3` before the next piece. For frame GIFs/videos and the 🎥 desktop GIF. Top right / bottom right / bottom left / top centre, *Edit position* shows a preview in VR, move it with ◀ ▲ ▼ ▶ (⚙ → 📸 Shot → ⏺ in VR or *Options → Shot*)
- 📺 **VR mirror** (*Options → VR mirror*): own window with the VR picture for OBS (window capture), full screen with double-click / F11. Without the app: `linuxvr-viewshot --mirror`. Left / right eye or **both with a dominant eye**, zoom, height, smoothing. Black strips from the game (e.g. Cyberpunk VR) are cut off automatically. Switch **Only the VR mirror**: frame, panel and everything else are off in VR. Default 1080p / 60, up to 4K / 120 at your own risk. Vulkan games only; overlays like WayVR and the ViewShot panel are not in the picture
- 🔀 **Switch viewers to a desktop window** (*Options → VR mirror*): e.g. for game menus, OBS keeps the same source. With a ready-made **button for the WayVR watch** (pick the place by clicking your watch; other designs as a list) or `linuxvr-viewshot --mirror-switch`
- 🖼 **Gallery:** equal tiles with size slider, large view with ‹ ›, **Copy · Share · Upload & copy link** ([directupload.eu](https://www.directupload.eu/), incl. delete link) **· Info · Delete** (trash)
- 📁 **Gallery folders** (⚙ in the gallery): photo folder + more folders (e.g. `~/Pictures/VRChat`), each with *include subfolders* – desktop and VR gallery, month dividers. Only ViewShot photos are translated
- 🏷️ **Image detection:** every photo gets 📝 text / 🔳 QR / 🖼 image – VRChat nameplates don't count as text; filter the gallery, change tags in *Info*
- ☑ **Bulk select:** tap tiles → delete them all or set their type
- 🧹 **Clean up on exit** (optional): QR / text photos go to the trash when you close the app
- 🥽 Made for the VR laser: big buttons, wide sidebar, the mouse wheel never changes dropdowns by accident · EN / DE / FR

</details>

## 💡 Tips
- Game stutters with the VR mirror open? Some games (e.g. Portal 2) slow down when their window on the PC isn't active – click into the game window once and keep the mirror on the second screen
- Turn it off for one game: in Steam right-click the game → **Properties** → **Launch options** and enter `DISABLE_LINUXVR_VIEWSHOT=1 %command%` (if there's already something, put `DISABLE_LINUXVR_VIEWSHOT=1` in front of it)
- Two-handed weapons (e.g. VRChat shooters): **Frame gesture** is on **🔫 Auto** by default – it notices a weapon (hands one behind the other, a shot, or the second hand grabs later) and keeps the frame closed until you let go. Or **Off** (Options → Shot → *Detection & buttons*, also in the VR panel ⚙)
- Excluded apps (default `wayvr`): Options → Shot → *Exceptions*
- Log file: `~/.local/state/linuxvr-viewshot/layer.log` · settings: `~/.config/linuxvr-viewshot/`

## ⚠️ Limits
- The VR layer always lives in `~/.local` – Steam/Proton games (VRChat) run in Steam's container and can't see a layer in `/usr`
- Vulkan games only, 8-bit colour formats (RGBA8 / BGRA8)
- The trigger press also reaches the game

---

## 📷 Screenshots

<table>
  <tr>
    <td width="50%"><img src="assets/screens/viewer_en.png" alt="Large view in the gallery"></td>
    <td width="50%"><img src="assets/screens/vr_gallery_en.png" alt="Gallery inside the VR panel"></td>
  </tr>
  <tr>
    <td align="center"><b>Large view</b> – copy, share, upload, info, delete</td>
    <td align="center"><b>🖼 Gallery in VR</b> – by month, filter, 3–5 columns</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/meme_en.png" alt="Meme maker in the editor"></td>
    <td width="50%"><img src="assets/screens/vr_gif_en.png" alt="GIF recording settings in VR"></td>
  </tr>
  <tr>
    <td align="center"><b>🖼 Meme maker</b> – border text, text on the GIF, images, fonts</td>
    <td align="center"><b>🎞 GIF / video in VR</b> – endless mode, stabilizer, cut black edges</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/converter_en.png" alt="Converter: video to GIF and GIF compression"></td>
    <td width="50%"></td>
  </tr>
  <tr>
    <td align="center"><b>🔄 Converter</b> – video → GIF, compress GIFs for Discord</td>
    <td></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/lens_station_en.png" alt="Translated train board"></td>
    <td width="50%"><img src="assets/screens/lens_club_en.png" alt="Translated neon sign"></td>
  </tr>
  <tr>
    <td align="center"><b>🥽 Overlay</b> – train board</td>
    <td align="center"><b>🥽 Overlay</b> – neon sign in a club world</td>
  </tr>
</table>

---

## 🗂️ Project layout
```
install.sh        curl | bash installer (install / update / uninstall)
layer/            OpenXR API layer (Rust) – runs inside the VR game
  src/lib.rs        OpenXR hooks (entry point) · dispatch.rs: next functions in the chain
  src/bindings.rs   controller inputs for the gesture (only added to the game's own profiles)
  src/gesture.rs    gesture + trigger state machine (tested)
  src/frame.rs      hands → image rectangle, frame + icon quads (tested)
  src/capture.rs    Vulkan copy GPU ↔ RAM
  src/save.rs       pixel conversion + PNG (with photo type)
  src/gifrec.rs     🎞 GIF recording · vidrec.rs: 🎬 MP4 recording
  src/hud.rs        ⏺ recording display in VR
  src/overlay.rs    🥽 shows the translation overlay and panel images
  src/panel.rs      🪟 panel: pose math, laser hit, click/move/resize (tested)
  src/icons.rs      photo type + frame icons
  src/config.rs     layer.json (reloaded live)
daemon/           ⚙ viewshot-daemon (Rust) – background service, also used by the app
  src/app.rs        main loop: new photo / Lens → OCR → translate
  src/ocr.rs        text recognition (RapidOCR models via onnxruntime)
  src/tr/           translators, AI CLIs, Ollama image LLM, rules, routing
  src/panel.rs      🪟 VR panel drawn in Rust (tiny-skia + cosmic-text), clicks via UDP
  src/overlay.rs    🥽 translation over the original
  src/convert.rs    🔄 Converter · editor.rs: ✂ Editor · gifshrink.rs: 🗜 compress
  src/screencast.rs 🎥 desktop GIF (ScreenCast portal) · stream_rec.rs: recording
  src/output.rs     📤 OSC / VRChat chatbox / translation.json
  contract.json     texts, defaults, cache keys, prompts
app/              🦀 desktop app (Rust + Slint) – shipped by AUR, AppImage and install.sh
  src/              window logic, pages (main, gallery, converter, editor, options), tour, welcome
  ui/               Slint files for the window and every page
  texts/            texts DE / EN / FR
manifest/         OpenXR layer manifest template
packaging/        .desktop template, aur/PKGBUILD (+ README-AUR.md)
scripts/          install-layer.sh, build_appimage.sh, fetch_ocr.sh, bump_version.py
docs/             rust-port.md + code notes
.github/workflows/ cargo test + clippy on every push
assets/           README screenshots
```

## 🙏 Credits
- Inspired by **VRHandsFrame**
- Translators shared with [**OSC-DreamChatbox**](https://github.com/yakuda-stack/OSC-DreamChatbox)
- Text recognition: [RapidOCR](https://github.com/RapidAI/RapidOCR) · Image hosting: [directupload.eu](https://www.directupload.eu/)

## 📄 License
[GPL-3.0](LICENSE) © Yakuda

> 🤖 **Transparency Note:** This project is developed with the support of AI coding assistants (**Claude by Anthropic**).
