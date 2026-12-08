<p align="center">
  <img src="UI/assets/linuxvr-viewshot.png" width="128" alt="LinuxVR-ViewShot icon">
</p>

<h1 align="center">LinuxVR-ViewShot</h1>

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

<p align="center"><a href="#-english">🇬🇧 English</a> · <a href="#-deutsch">🇩🇪 Deutsch</a> · <a href="#-screenshots">📷 Screenshots</a></p>

<p align="center">
  <img src="assets/main.png" width="900" alt="Main page: last photo with text recognition and translation">
</p>

---

## 🇬🇧 English

### ⚡ Install
**Arch / CachyOS / EndeavourOS (AUR) – recommended:**
```bash
yay -S linuxvr-viewshot
```
Open **LinuxVR-ViewShot** once – the welcome window installs the VR layer + background service for you. Updates: `yay -Syu`.

**Other distros – script** (no sudo, everything goes into your home folder):
```bash
curl -fsSL https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/install.sh | bash
```
- Checks the dependencies and prints the install command for your distro if something is missing
- Builds the OpenXR layer, adds **LinuxVR-ViewShot** to your app menu and the command `linuxvr-viewshot`
- **Update:** run the same line again

**AppImage** (any distro, no Rust needed): download it from [Releases](https://github.com/yakuda-stack/LinuxVR-ViewShot/releases), `chmod +x`, start it and press **Install**

**Script needs:** `git`, `python3` + **PyQt6**, **rust/cargo 1.88 or newer** – Arch: `sudo pacman -S --needed git python-pyqt6 rust` (Debian/Ubuntu/Mint ship an older Rust → use [rustup](https://rustup.rs) or the AppImage)
**Optional:** text recognition for the translation – `pip install --user rapidocr onnxruntime`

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

### 🙌 How it works
1. Hold **grip on both controllers** – don't touch trigger, A/B/X/Y or thumbstick
2. Hands at least ~15 cm apart for 0.4 s → short vibration, **red frame** appears
3. Press the **shutter trigger** (default: right) → **photo!** The frame flashes white
4. The area between your hands lands as PNG in `~/Pictures/LinuxVR-ViewShot/`
5. **The desktop app doesn't have to be open:** a small background service (Rust) starts with the VR game and translates, draws the 🪟 panel and runs 🔁 Lens / 📌 Pin incl. the translation over the original – the app is for settings and for looking at what you did (gallery, history)

### ✨ Features

**In VR**

- 📸 Photo of the area **between** your hands – fingers stay outside, like a camera frame
- 👀 Frame matches what you see with both eyes; the red frame is never in the photo
- 🎮 Shutter on left / right / both triggers
- 📐 **Fixed aspect ratio** (free / 1:1 / 16:9) like a real camera – the frame keeps the format (Options → Shot)
- 🎞 **GIF:** hold the shutter → GIF (up to 15 s, frame blinks red/white), let go to stop; a short press stays a photo. With 📌 **Pin** selected the GIF frame stays fixed in the world – hands free, stop with a new frame, the shutter again or at the max. length. GIFs play animated in the VR gallery; 🗜 *Compress* in the desktop gallery shrinks them below 10 MB for Discord (optionally with backup)
- ♾ **Endless mode** (*Options → Shot → GIF recording*, also in VR): after *At most* the frame counts down 3-2-1 (blinks yellow, short vibration) and the next GIF follows **without a gap** – for you it keeps going, it's saved in pieces. Stop: let go (📌 Pin: press again) or after **5 min**. 🎬 Videos: split too or one long video (switch). Also adds **♾** to the 🎥 desktop GIF length
- 🎬 **Video instead of GIF:** the **🎞 GIF / 🎬 VID** button (next to *Translation* on the main page and at the top of the VR panel) switches the recording to **MP4** (H.264, up to 1280 px, 24 fps, ~6 MB for 15 s – Discord plays it directly). Made inside the layer, no ffmpeg needed. Videos show up in both galleries with a ▶ preview
- 🔄 **Converter** (new page in the desktop app): turn any video (mp4, mkv, webm, mov …) into a GIF – frames/s, size and max. length adjustable, optionally compressed right after (10 / 8 / 5 MB). 🗜 *Compress GIF* shrinks one or more GIFs to a target size (optionally with backup). Both can pick straight from the gallery (*🖼 From the gallery …*). Video → GIF needs `ffmpeg`
- ✂ **Editor** (new page next to the Converter): **✂ Trim** – cut off the start and/or end of a GIF or video, with a preview picture for both points (📁 file, **🖼 from the gallery** or **✂ Edit** there) · **🔗 Join** – put several GIFs/videos one after another (pick them in the gallery in order), order with ▲ ▼, saved as **GIF (up to 60 s)** or **video (up to 5 min)**; size from the first piece, sound is dropped. Results go to `gif_vid/convert/`, the original stays. Needs `ffmpeg`
- 🎯 **Stabilizer** (*Options → Shot → GIF recording*): *Smooth* removes head jitter from GIFs/videos but keeps pans, *Locked* cancels your head movement so the picture stays where the recording started. 📌 Pin recordings are locked by default – no more swaying when you turn your head (can be switched off there). If the frame slips out of view during the recording, the **black edges are cut off automatically** (same aspect ratio, as centred as possible) – switch: *✂ Cut off black edges*, also in VR
- 🎞 **GIF/VID filter** in the desktop and VR gallery (next to All / Text / QR code / Image): shows only GIFs and videos; every GIF/video gets the 🎞 tag automatically
- 🗂 **Tidy photo folder:** new photos go to `picture/`, GIFs and videos to `gif_vid/`, Converter results to `gif_vid/convert/`. On the first start the app offers once to sort older files in; later via *Options → General → Folders & files → 🗂 Sort pictures*. Both galleries show all folders
- 🟠 **Out-of-date warning:** if the installed layer doesn't match the app, an orange **!** appears next to *Layer is installed* (click = what to do), and in VR an orange **i** at the top of the panel – tap it for the hint *please rebuild and install*
- 🌍 **Language** (*Options → General*): three buttons with flags – 🇩🇪 Deutsch · 🇬🇧 English · 🇫🇷 Français – instead of a dropdown
- 🪟 **Translation panel in VR:** a window with the photo and numbers ①②③ on the text lines, the translations 1, 2, 3 below (long text: ▼ / ▲ pages) – service (+ mode 🤖 automatic / ✋ manual), task and languages by laser (point + trigger, round laser dot) – these sit in a **side panel on the right** that folds away with **›** (then only a slim *Settings* strip is left, tap = open again, the photo gets wider). The side panel also has **frame gesture** (On / 🔫 Auto / Off) and **🥽 Overlay** on/off. **🖼 ▲** at the top hides the photo so the translation gets the whole panel (**🖼 ▼** = photo back).
- ⚙ **Settings page in the VR panel:** like a VRChat world menu – categories on the left (**📸 Shot:** GIF recording, detection & buttons, icon position, aspect ratio, frame size, eye, exceptions · **🥽 VR:** panel – size per page, opacity, attach to hand/head/world, ✥ move, ⟲ reset · 🔘 button · 🔁 Lens · 🥽 overlay · **🌐 Translation:** mode 🤖 automatic / ✋ manual + decision ⚡ rules / 🧠 main AI + translate new photos · services – main, translate, explain context, answer question, each with its model · languages), tap one → its options on the right. Tap **📸 Shot** / **🥽 VR** / **🌐 Translation** to fold their categories away. Same order as in the desktop options. Favourites and API keys stay in the desktop app
- 💾 **Free graphics memory after …** (local image LLM): when the Ollama model leaves VRAM after the last request – right away · 30 s · 2 / 5 / 10 / 30 min · never – in *Options → Translation* and in VR (⚙ → 🌐 Translation → 💾). Shorter = your VR game gets the memory back sooner
- 🌐 **Translation settings in VR:** the side panel next to the translation also has the **decision** (⚡ rules / 🧠 main AI, only in 🤖 automatic mode) and **translate new photos** on/off – everything else from *Options → Translation* (mode, services per task + model, languages) is in ⚙ → 🌐 Translation
- 🖼 **Pages + gallery in the VR panel:** tabs at the bottom switch between 🌐 translation, 🖼 gallery and ⚙ settings. Each page keeps its **own size** in VR (gallery bigger by default). Gallery: thumbnails with **month dividers** (“── 2026 October ──”) on the left, **side panel** on the right with filter, **columns 3 / 4 / 5** and ▲ / ▼ pages (folds away with **›** → bigger thumbnails); tap one → large with **📋 Copy · ☁ Upload + link · ↗ Share · 🌐 Translate · ⓘ Info · 🗑 Delete** (tap twice) and ‹ ›
- 🔘 **Button to open/close the panel** (like WayVR): sits on the same anchor as the panel (default: on top of the hand), laser + trigger = open/closed. In edit mode move, rotate and resize the button and the panel separately (e.g. next to the WayVR wrist menu) – the anchor (hand/head/world) stays the same; panel default = above the button. Colour pickable, **opens by itself after a photo** (on by default)
- 🥽 **🔁 Lens: translation over the original** (optional): a grey box with the translation exactly over every recognised line – fixed in the world, not stuck to the frame (long text gets a smaller font instead of a bigger box). Lens only translates (no explain / answer). No text anymore → the box disappears. Tilted head → the text stays straight over the original – photos are shown in the 🪟 panel
- 📌 **Pin** (between photo and Lens): mark an area and press the shutter – the blue frame stays fixed in the world, you can walk around it. Look into it and the text inside is translated, right over the original (translation only)
- 🔁 **Lens** (live translation): switch the frame icon to 🔁 with the type trigger, then press the shutter – instead of a photo the area is translated again every 1–10 s (blue frame); open a new frame to stop
- 🔀 **Type trigger** (default: left) switches the icon in the frame corner (corner selectable): automatic 🪄 Auto → 📌 Pin → 🔁 Lens · ✋ manual 🖼 → 📝 → 🔳 → 📌 Pin → 🔁 Lens – the photo is tagged with the type
- ⚙️ Frame size and eye change **live**, even while the game is running
- Works with OpenXR games and OpenVR games via xrizer / OpenComposite · Quest/Touch, Pico, Index, Vive, WMR

**Desktop app**

- 🏠 **Main:** newest photo, status in one row (📁 photo folder · 🔧 rebuild · 🗑 remove layer), pick another photo with 📁 / 🖼
- 🌐 **Translation:** text in the photo is recognised (RapidOCR) and translated – Lingva, Google, LibreTranslate (local/Docker on port 5000 is found automatically), DeepL or your own API; *From → To* and *Service* right next to the photo – the dropdown only lists services that are set up – or only your ⭐ **favourites** (Options → Translation; also used for Main / Translate / Context / Question in the options)
- 🤖 **AI translation:** Claude Code (Opus / Sonnet / Haiku), Gemini CLI, ChatGPT (Codex CLI), Grok (Grok CLI, grok-4.7) with your own login – or any command (e.g. `ollama run … {prompt}`). **Install** and **Sign in** buttons (npm, no sudo), model choice right next to *Service* for every AI (also your own command: installed Ollama models, replaces `{model}` or the model after `ollama run`); if the AI fails, Lingva/Google step in once (your service stays set) · the answer shows up **live while the AI is still writing** · ☁/🔒 note whether the text leaves your PC (only text, never the photo)
- 🖼 **Local image LLM (Ollama):** gets the photo too – reads tilted/small text, fixes OCR mistakes, finds text OCR missed; runs on your PC – **📦 Install Ollama** button picks the right package for your graphics card (Arch: `ollama-cuda` / `ollama-rocm`, other distros: official script), model is unloaded after 30 s–10 min so VR gets the graphics memory back · **TranslateGemma 4B / 12B** (Google, translation only) in the model list with its own prompt
- 🧠 **AI task** next to it: translate · explain context · answer a question in the photo (quiz, riddle …)
- 📷 **Only picture/GIF** (*Task*, main page + VR panel): translation stays off until you pick another task – no OCR, no AI, nothing goes online. 🔁 Lens and 📌 Pin then take a photo on a short press and record a GIF when held
- 🧭 **Service per task** (Options → Translation): **Mode** 🤖 automatic / ✋ manual · **Main** (e.g. local image LLM or LibreTranslate) with model selection right next to it for every AI (Ollama too) · 🌐 *Translate* with its own service (any translator or another AI/model, e.g. local LLM decides, online AI translates; *Same as main* = as before) · *Explain context* and *Answer question* each with their own AI · every task can have **its own model**, even with the same AI as main (e.g. main `translategemma:4b`, translate `translategemma:12b`) · 🤖 **Automatic** (only with an AI as main): decided for every photo – **Decision** ⚡ *Rules* (default, no AI call = saves performance: quizzes/questions by question marks, answer options A) B) 1) 2) and blanks ___) or 🧠 *Main AI* (more accurate, also finds jokes/memes, costs one AI call per photo) – normal text → main AI translates it, jokes/memes → explain AI, quizzes → answer AI; if it guesses wrong, pick the task on the main page / in the VR panel – counts for the current + next photo, then automatic again · ✋ **Manual**: you pick the task, each task always uses its AI · nothing switches by itself · the local image LLM thinks first on quizzes (💡 proverb/hint), then ➜ number
- 🏷 **Last AI** under *Task* (main page + VR panel): which AI (and model/task) wrote the answer shown – stays until the next answer
- ⚙ **Without the app** (Options → General): background service `viewshot-daemon` (Rust, same OCR models, same services, same cache) – starts with every VR game or only with selected ones (systemd socket, woken by the layer), quits when the game ends; while the app is open it steps aside and the app does everything as before
- 📋 **Copy** button right above the translation · *Recognised text* folds away (▸, folded by default)
- 📤 **Output** (Options → General, each on/off): 📡 **OSC** – every new translation as `/viewshot/translation` (translation, original, source) to e.g. `127.0.0.1:9025`, so an OSC-DreamChatbox plugin can put it into the chatbox · 📄 **file** `translation.json` with the same info (+ `id` that changes with every translation, `time`) – also from the background service
- ↻ **Send again** (fresh answer); stuck AI requests are re-sent automatically (optional, per AI)
- 🕘 **History** (optional): past translations, tap to show them again, ⧉ opens it in its own window, auto-delete: only keep the last 5–120 (default 30) · ✏ fix the **recognised text** yourself and translate it again
- ⧉ **Pop out** the translation into its own window (in VR: its own panel)
- 🔳 **QR codes** in a photo appear as **clickable links** right in the translation (📋 copy)
- ⬆ **Version & update:** the main page shows the app version top right, an arrow appears when a new release exists (asks GitHub once at start, only for the version number) · a note appears if the installed layer doesn't match the app
- 🖥 **Desktop screenshot with a key** (Options → Shot, KDE Plasma, optional): like a snipping tool – default **Alt + Y**, mark an area with the mouse or the WayVR laser, confirm with a double click or Enter · KDE asks for permission when you turn it on, *Change shortcut* opens the KDE dialog · works while the app is open · pictures go to `desktop/` in the photo folder and the gallery · needs `python-jeepney` and `spectacle` (ticking the box helps you install them)
- 🎥 **Desktop GIF (stream camera):** button in the 🌐 side panel in VR and on the main page – records what the game window shows (e.g. the VRChat stream camera pointed at you) after a **3 s countdown**, hands free for gestures; the frame gesture is paused meanwhile and the VR panel isn't in the picture. Length **5 / 10 / 15 s** (⏹ stops early) or **✋** until ⏹ (max. 15 s). 🎞 GIF / 🎬 VID applies, GIFs use the Converter settings and land in `gif_vid/`. The first time KDE asks which window (pick **VRChat**, not the whole screen), then it remembers – or do it once via **🖥 KDE setup** on the main page (🪟 asks again). Works with the app open or only the background service running (open the app once after updating). Needs `python-jeepney`, `gst-plugin-pipewire` and `ffmpeg`
- ⏺ **Recording display in VR** (on by default): a small line in your view while recording – `● 0:04 / 0:10`, with ♾ `▶▶ 3` before the next piece. For frame GIFs/videos and the 🎥 desktop GIF. Top right / bottom right / bottom left / top centre, *Edit position* shows a preview in VR, move it with ◀ ▲ ▼ ▶ (⚙ → 📸 Shot → ⏺ in VR or *Options → Shot*)
- 🖼 **Gallery:** equal tiles with size slider, large view with ‹ ›, **Copy · Share · Upload & copy link** ([directupload.eu](https://www.directupload.eu/), incl. delete link) **· Info · Delete** (trash)
- 📁 **Gallery folders** (⚙ in the gallery): photo folder + more folders (e.g. `~/Pictures/VRChat`), each with *include subfolders* – desktop and VR gallery, month dividers. Only ViewShot photos are translated
- 🏷️ **Image detection:** every photo gets 📝 text / 🔳 QR / 🖼 image – VRChat nameplates don't count as text; filter the gallery, change tags in *Info*
- ☑ **Bulk select:** tap tiles → delete them all or set their type
- 🧹 **Clean up on exit** (optional): QR / text photos go to the trash when you close the app
- 🥽 Made for the VR laser: big buttons, wide sidebar, the mouse wheel never changes dropdowns by accident · EN / DE

### 💡 Tips
- Turn it off for one game: `DISABLE_LINUXVR_VIEWSHOT=1 %command%`
- Two-handed weapons (e.g. VRChat shooters): **Frame gesture** is on **🔫 Auto** by default – it notices a weapon (hands one behind the other, a shot, or the second hand grabs later) and keeps the frame closed until you let go. Or **Off** (Options → Shot → *Detection & buttons*, also in the VR panel ⚙)
- Excluded apps (default `wayvr`): Options → Shot → *Exceptions*
- Log file: `~/.local/state/linuxvr-viewshot/layer.log` · settings: `~/.config/linuxvr-viewshot/`

### ⚠️ Limits
- The VR layer always lives in `~/.local` – Steam/Proton games (VRChat) run in Steam's container and can't see a layer in `/usr`
- Vulkan games only, 8-bit colour formats (RGBA8 / BGRA8)
- The trigger press also reaches the game

---

## 🇩🇪 Deutsch

### ⚡ Installation
**Arch / CachyOS / EndeavourOS (AUR) – empfohlen:**
```bash
yay -S linuxvr-viewshot
```
**LinuxVR-ViewShot** einmal öffnen – das Willkommen-Fenster installiert VR-Layer + Hintergrund-Dienst für dich. Updates: `yay -Syu`.

**Andere Distros – Skript** (kein sudo, alles landet in deinem Home-Ordner):
```bash
curl -fsSL https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/install.sh | bash
```
- Prüft die Abhängigkeiten und zeigt den Installationsbefehl für deine Distro, falls etwas fehlt
- Baut den OpenXR-Layer, legt **LinuxVR-ViewShot** ins Startmenü und den Befehl `linuxvr-viewshot` an
- **Update:** dieselbe Zeile nochmal ausführen

**AppImage** (jede Distro, ohne Rust): unter [Releases](https://github.com/yakuda-stack/LinuxVR-ViewShot/releases) laden, `chmod +x`, starten und **Installieren** drücken

**Das Skript braucht:** `git`, `python3` + **PyQt6**, **rust/cargo ab 1.88** – Arch: `sudo pacman -S --needed git python-pyqt6 rust` (Debian/Ubuntu/Mint haben ein älteres Rust → [rustup](https://rustup.rs) oder das AppImage nehmen)
**Optional:** Texterkennung für die Übersetzung – `pip install --user rapidocr onnxruntime`

Nach der Installation das **VR-Spiel neu starten**, damit der Layer geladen wird.

<details><summary>Entfernen · aus einem Klon installieren</summary>

```bash
# entfernen (Fotos + Einstellungen bleiben)
curl -fsSL https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/install.sh | bash -s -- uninstall

# aus einem Klon installieren
git clone https://github.com/yakuda-stack/LinuxVR-ViewShot.git
cd LinuxVR-ViewShot && ./install.sh          # ./install.sh uninstall
```
</details>

### 🙌 So funktioniert's
1. **Grip an beiden Controllern** halten – Trigger, A/B/X/Y und Stick nicht anfassen
2. Hände mind. ~15 cm auseinander, 0,4 s halten → kurzes Vibrieren, **roter Rahmen** erscheint
3. **Auslöser-Trigger** drücken (Standard: rechts) → **Foto!** Der Rahmen blitzt weiß
4. Der Bereich zwischen den Händen landet als PNG in `~/Bilder/LinuxVR-ViewShot/`
5. **Die Desktop-App muss nicht offen sein:** ein kleiner Hintergrund-Dienst (Rust) startet mit dem VR-Spiel und übersetzt, malt das 🪟 Panel und macht 🔁 Lens / 📌 Pin samt Übersetzung über dem Original – die App ist zum Einstellen und zum Ansehen (Galerie, Verlauf)

### ✨ Funktionen

**In VR**

- 📸 Foto vom Bereich **zwischen** den Händen – Finger bleiben draußen, wie bei einem Kamera-Rahmen
- 👀 Ausschnitt passt zu dem, was du mit beiden Augen siehst; der rote Rahmen ist nie im Foto
- 🎮 Auslöser auf linkem / rechtem / beiden Triggern
- 📐 **Festes Seitenverhältnis** (frei / 1:1 / 16:9) wie bei einer echten Kamera – der Rahmen hält das Format (Optionen → Shot)
- 🎞 **GIF:** Auslöser gedrückt halten → GIF (bis 15 s, Rahmen blinkt rot/weiß), loslassen beendet; kurz drücken bleibt ein Foto. Mit 📌 **Pin** bleibt der GIF-Rahmen fest in der Welt stehen – Hände frei, Ende mit neuem Rahmen, nochmal Auslöser oder nach der Höchstlänge. GIFs laufen in der VR-Galerie animiert; 🗜 *Komprimieren* in der Desktop-Galerie bringt sie für Discord unter 10 MB (wahlweise mit Backup)
- ♾ **Endlos-Modus** (*Optionen → Shot → GIF-Aufnahme*, auch in VR): nach *Höchstens* zählt der Rahmen 3-2-1 herunter (blinkt gelb, kurzes Vibrieren) und das nächste GIF schließt **ohne Lücke** an – für dich läuft es weiter, gespeichert wird in Stücken. Ende: loslassen (📌 Pin: nochmal drücken) oder nach **5 min**. 🎬 Videos: auch in Stücke teilen oder ein langes Video (Schalter). Beim 🎥 Desktop-GIF gibt es dann die Dauer **♾**
- 🎬 **Video statt GIF:** der Knopf **🎞 GIF / 🎬 VID** (neben *Übersetzung* auf der Main-Seite und oben im VR-Panel) schaltet die Aufnahme auf **MP4** um (H.264, bis 1280 px, 24 Bilder/s, ~6 MB für 15 s – Discord spielt es direkt ab). Entsteht direkt im Layer, kein ffmpeg nötig. Videos erscheinen in beiden Galerien mit ▶-Vorschau
- 🔄 **Converter** (neue Seite in der Desktop-App): beliebiges Video (mp4, mkv, webm, mov …) in ein GIF umwandeln – Bilder/s, Größe und Höchstlänge einstellbar, auf Wunsch gleich danach komprimiert (10 / 8 / 5 MB). 🗜 *GIF komprimieren* bringt ein oder mehrere GIFs auf eine Zielgröße (wahlweise mit Backup). Beides geht auch direkt aus der Galerie (*🖼 Aus der Galerie …*). Video → GIF braucht `ffmpeg`
- ✂ **Editor** (neue Seite neben dem Converter): **✂ Kürzen** – Anfang und/oder Ende eines GIFs oder Videos wegschneiden, mit Vorschaubild für beide Stellen (📁 Datei, **🖼 aus der Galerie** oder dort **✂ Bearbeiten**) · **🔗 Zusammenfügen** – mehrere GIFs/Videos hintereinander (in der Galerie der Reihe nach anklicken), Reihenfolge mit ▲ ▼, gespeichert als **GIF (bis 60 s)** oder **Video (bis 5 min)**; Größe vom ersten Stück, Ton fällt weg. Ergebnisse landen in `gif_vid/convert/`, das Original bleibt. Braucht `ffmpeg`
- 🎯 **Stabilisator** (*Optionen → Shot → GIF-Aufnahme*): *Glätten* nimmt das Kopf-Zittern aus GIFs/Videos, Schwenks bleiben; *Fest* rechnet die Kopfbewegung heraus, das Bild bleibt, wo die Aufnahme begann. 📌 Pin-Aufnahmen sind standardmäßig fest – kein Schwanken mehr beim Kopfdrehen (dort abschaltbar). Rutscht der Rahmen während der Aufnahme aus dem Blickfeld, werden die **schwarzen Ränder automatisch weggeschnitten** (gleiches Seitenverhältnis, möglichst mittig) – Schalter: *✂ Schwarze Ränder wegschneiden*, auch in VR
- 🎞 **GIF/VID-Filter** in der Desktop- und VR-Galerie (neben Alle / Text / QR-Code / Bild): zeigt nur GIFs und Videos; jedes GIF/Video bekommt automatisch den 🎞-Tag
- 🗂 **Aufgeräumter Foto-Ordner:** neue Fotos landen in `picture/`, GIFs und Videos in `gif_vid/`, Converter-Ergebnisse in `gif_vid/convert/`. Beim ersten Start bietet die App einmalig an, ältere Dateien einzusortieren; später über *Optionen → Allgemein → Ordner & Dateien → 🗂 Bilder sortieren*. Beide Galerien zeigen alle Ordner
- 🟠 **Hinweis bei veraltetem Layer:** passt der installierte Layer nicht zur App, erscheint neben *Layer ist installiert* ein oranges **!** (Klick = was zu tun ist) und in VR oben im Panel ein oranges **i** – antippen zeigt *bitte neu bauen und installieren*
- 🌍 **Sprache** (*Optionen → Allgemein*): drei Knöpfe mit Flagge – 🇩🇪 Deutsch · 🇬🇧 English · 🇫🇷 Français – statt Dropdown
- 🪟 **Übersetzungs-Panel in VR:** Fenster mit dem Foto und Nummern ①②③ auf den Textzeilen, darunter die Übersetzungen 1, 2, 3 (langer Text: ▼ / ▲ blättern) – Dienst (+ Modus 🤖 Automatisch / ✋ Manuell), Aufgabe und Sprachen per Laser (zeigen + Trigger, runder Laser-Punkt) – die stehen in einem **Seitenpanel rechts**, das sich mit **›** einklappen lässt (dann bleibt nur eine schmale Leiste *Einstellungen*, antippen = wieder auf, das Foto wird breiter). Im Seitenpanel gibt es auch **Rahmen-Geste** (An / 🔫 Auto / Aus) und **🥽 Overlay** an/aus. **🖼 ▲** oben blendet das Foto aus, dann hat die Übersetzung das ganze Panel (**🖼 ▼** = Foto wieder da).
- ⚙ **Einstellungs-Seite im VR-Panel:** wie ein VRChat-Weltmenü – links die Kategorien (**📸 Shot:** GIF-Aufnahme, Erkennung & Tasten, Symbol-Position, Seitenverhältnis, Rahmengröße, Auge, Ausnahmen · **🥽 VR:** Panel – Größe je Seite, Deckkraft, hängt an Hand/Kopf/Welt, ✥ Verschieben, ⟲ Position · 🔘 Knopf · 🔁 Lens · 🥽 Overlay · **🌐 Übersetzung:** Modus 🤖 Automatisch / ✋ Manuell + Entscheidung ⚡ Regeln / 🧠 Main-KI + neue Fotos übersetzen · Dienste – Main, Übersetzen, Kontext erklären, Frage beantworten, je mit Modell · Sprachen), antippen → rechts die Einstellungen dazu. **📸 Shot** / **🥽 VR** / **🌐 Übersetzung** antippen klappt ihre Kategorien ein. Gleiche Reihenfolge wie in den Desktop-Optionen. Favoriten und API-Keys gibt es nur in der Desktop-App
- 💾 **Grafikspeicher leeren nach …** (lokales Bild-LLM): wann das Ollama-Modell nach der letzten Anfrage aus dem VRAM fliegt – sofort · 30 s · 2 / 5 / 10 / 30 min · nie – in *Optionen → Übersetzung* und in VR (⚙ → 🌐 Übersetzung → 💾). Kürzer = dein VR-Spiel bekommt den Speicher schneller zurück
- 🌐 **Übersetzungs-Einstellungen in VR:** im Seitenpanel neben der Übersetzung stehen jetzt auch **Entscheidung** (⚡ Regeln / 🧠 Main-KI, nur bei 🤖 Automatisch) und **neue Fotos übersetzen** an/aus – alles andere aus *Optionen → Übersetzung* (Modus, Dienst je Aufgabe + Modell, Sprachen) unter ⚙ → 🌐 Übersetzung
- 🖼 **Seiten + Galerie im VR-Panel:** Tabs unten wechseln zwischen 🌐 Übersetzung, 🖼 Galerie und ⚙ Einstellungen. Jede Seite hat ihre **eigene Größe** in VR (Galerie standardmäßig größer). Galerie: links Vorschaubilder mit **Monats-Trennern** („── 2026 Oktober ──“), rechts ein **Seitenpanel** mit Filter, **Spalten 3 / 4 / 5** und ▲ / ▼ blättern (mit **›** einklappbar → größere Vorschaubilder); Antippen → groß mit **📋 Kopieren · ☁ Hochladen + Link · ↗ Teilen · 🌐 Übersetzen · ⓘ Info · 🗑 Löschen** (zweimal tippen) und ‹ ›
- 🔘 **Knopf zum Auf-/Zuklappen** (wie bei WayVR): hängt am selben Anker wie das Panel (Standard: oben auf der Hand), Laser + Trigger = auf/zu. Im Bearbeiten-Modus Knopf und Panel einzeln verschieben, drehen und vergrößern (z. B. neben das WayVR-Handgelenk-Menü) – der Anker (Hand/Kopf/Welt) bleibt gleich; Panel standardmäßig über dem Knopf. Farbe wählbar, **geht nach einem Foto von selbst auf** (Standard an)
- 🥽 **🔁 Lens: Übersetzung über dem Original** (optional): graues Kästchen mit Übersetzung genau über jeder erkannten Zeile – fest in der Welt, klebt nicht am Rahmen (zu langer Text → kleinere Schrift statt größeres Kästchen). Lens übersetzt nur (kein Erklären / Antworten). Kein Text mehr → Kästchen verschwindet. Kopf schräg → Text bleibt gerade über dem Original – Fotos stehen im 🪟 Panel
- 📌 **Pin** (zwischen Foto und Lens): Bereich markieren, Auslöser – der blaue Rahmen bleibt fest in der Welt stehen, man kann drumherum laufen. Schaut man hinein, wird der Text darin übersetzt, genau über dem Original (nur Übersetzen)
- 🔁 **Lens** (Live-Übersetzung): Rahmen-Symbol mit dem Typ-Trigger auf 🔁 stellen, dann Auslöser – statt eines Fotos wird der Bereich alle 1–10 s neu übersetzt (blauer Rahmen); neuen Rahmen aufziehen beendet es
- 🔀 **Typ-Trigger** (Standard: links) schaltet das Symbol in der Rahmen-Ecke um (Ecke wählbar): automatisch 🪄 Auto → 📌 Pin → 🔁 Lens · ✋ manuell 🖼 → 📝 → 🔳 → 📌 Pin → 🔁 Lens – das Foto wird mit dem Typ getaggt
- ⚙️ Rahmengröße und Auge ändern sich **live**, auch während das Spiel läuft
- Läuft mit OpenXR-Spielen und OpenVR-Spielen über xrizer / OpenComposite · Quest/Touch, Pico, Index, Vive, WMR

**Desktop-App**

- 🏠 **Main:** neuestes Foto, Status in einer Zeile (📁 Foto-Ordner · 🔧 Neu bauen mit %-Anzeige · 🗑 Layer entfernen), anderes Foto über 📁 / 🖼 wählen
- 🌐 **Übersetzung:** Text im Foto wird erkannt (RapidOCR) und übersetzt – Lingva, Google, LibreTranslate (lokal/Docker auf Port 5000 wird automatisch gefunden), DeepL oder eigene API; *Von → Nach* und *Dienst* direkt neben dem Foto – im Dropdown stehen nur eingerichtete Dienste – oder nur deine ⭐ **Favoriten** (Optionen → Übersetzung; gelten auch für Main / Übersetzen / Kontext / Frage in den Optionen)
- 🤖 **KI-Übersetzung:** Claude Code (Opus / Sonnet / Haiku), Gemini CLI, ChatGPT (Codex CLI), Grok (Grok CLI, grok-4.7) mit deinem Login – oder ein beliebiger Befehl (z. B. `ollama run … {prompt}`). Knöpfe **Installieren** und **Anmelden** (npm, ohne sudo), Modell direkt neben *Dienst* bei jeder KI (auch beim eigenen Befehl: installierte Ollama-Modelle, ersetzt `{model}` bzw. das Modell nach `ollama run`); geht die KI nicht, springt einmal Lingva/Google ein (dein Dienst bleibt eingestellt) · die Antwort erscheint **schon, während die KI noch schreibt** · ☁/🔒 Hinweis, ob der Text deinen PC verlässt (nur Text, nie das Foto)
- 🖼 **Lokales Bild-LLM (Ollama):** bekommt das Foto mit – liest schräge/kleine Schrift, bessert OCR-Fehler aus, findet übersehenen Text; läuft auf deinem PC – Knopf **📦 Ollama installieren** nimmt das passende Paket für deine Grafikkarte (Arch: `ollama-cuda` / `ollama-rocm`, andere Distros: offizielles Skript), Modell wird nach 30 s–10 min entladen, damit VR den Grafikspeicher zurückbekommt · **TranslateGemma 4B / 12B** (Google, nur Übersetzen) in der Modell-Liste mit eigenem Prompt
- 🧠 **KI-Aufgabe** daneben: übersetzen · Kontext erklären · Frage im Foto beantworten (Quiz, Rätsel …)
- 📷 **Nur Foto/GIF** (*Aufgabe*, Main-Seite + VR-Panel): Übersetzung bleibt aus, bis du selbst eine andere Aufgabe wählst – keine Texterkennung, keine KI, nichts geht online. 🔁 Lens und 📌 Pin machen dann bei kurzem Druck ein Foto und beim Halten ein GIF
- 🧭 **Dienst je Aufgabe** (Optionen → Übersetzung): **Modus** 🤖 Automatisch / ✋ Manuell · **Main** (z. B. lokales Bild-LLM oder LibreTranslate) mit Modell-Auswahl direkt daneben bei jeder KI (auch Ollama) · 🌐 *Übersetzen* mit eigenem Dienst (jeder Übersetzer oder eine andere KI/Modell, z. B. lokales LLM entscheidet, Online-KI übersetzt; *Wie Main* = wie bisher) · *Kontext erklären* und *Frage beantworten* je mit eigener KI · jede Aufgabe kann ihr **eigenes Modell** haben, auch mit derselben KI wie Main (z. B. Main `translategemma:4b`, Übersetzen `translategemma:12b`) · 🤖 **Automatisch** (nur mit KI als Main): wird bei jedem Foto entschieden – **Entscheidung** ⚡ *Regeln* (Standard, kein KI-Aufruf = spart Leistung: Quiz/Fragen an Fragezeichen, Antwort-Optionen A) B) 1) 2) und Lücken ___) oder 🧠 *Main-KI* (genauer, erkennt auch Witze/Memes, kostet einen KI-Aufruf pro Foto) – normalen Text übersetzt die Main-KI, Witze/Memes → Kontext-KI, Quiz → Frage-KI; liegt sie daneben, Aufgabe auf der Main-Seite / im VR-Panel umstellen – gilt fürs aktuelle + nächste Foto, dann wieder automatisch · ✋ **Manuell**: Aufgabe selbst wählen, jede Aufgabe nimmt fest ihre KI · nichts stellt sich von selbst um · das lokale Bild-LLM denkt bei Quiz erst nach (💡 Sprichwort/Hinweis), dann ➜ Nummer
- 🏷 **Letzte KI** unter *Aufgabe* (Main-Seite + VR-Panel): welche KI (mit Modell/Aufgabe) die angezeigte Antwort geschrieben hat – bleibt bis zur nächsten Antwort
- ⚙ **Ohne App** (Optionen → General): Hintergrund-Dienst `viewshot-daemon` (Rust, gleiche OCR-Modelle, gleiche Dienste, gleicher Cache) – startet bei jedem VR-Spiel oder nur bei ausgewählten (systemd-Socket, der Layer weckt ihn), beendet sich nach dem Spiel; ist die App offen, hält er sich raus und die App macht alles wie gewohnt
- 📋 **Kopieren**-Knopf direkt über der Übersetzung · *Erkannter Text* einklappbar (▸, standardmäßig zu)
- 📤 **Ausgabe** (Optionen → General, je an/aus): 📡 **OSC** – jede neue Übersetzung als `/viewshot/translation` (Übersetzung, Original, Quelle) z. B. an `127.0.0.1:9025`, damit ein OSC-DreamChatbox-Plugin sie in die Chatbox schreiben kann · 📄 **Datei** `translation.json` mit denselben Infos (+ `id`, die sich bei jeder Übersetzung ändert, `time`) – klappt auch über den Hintergrund-Dienst
- ↻ **Nochmal senden** (neue Antwort); hängt die KI, wird automatisch neu gesendet (optional, je KI)
- 🕘 **Verlauf** (optional): frühere Übersetzungen, antippen zeigt sie wieder, ⧉ öffnet ihn in einem eigenen Fenster, Auto-Löschen: nur die letzten 5–120 behalten (Standard 30) · ✏ **erkannten Text** selbst korrigieren und neu übersetzen
- ⧉ Übersetzung in ein **eigenes Fenster** ausklinken (in VR: eigenes Panel)
- 🔳 **QR-Codes** im Foto stehen als **anklickbare Links** direkt in der Übersetzung (📋 kopieren)
- ⬆ **Version & Update:** Die Main-Seite zeigt oben rechts die App-Version, bei einem neuen Release erscheint ein Pfeil (fragt beim Start einmal GitHub, nur nach der Versionsnummer) · passt der installierte Layer nicht zur App, erscheint ein Hinweis
- 🖥 **Desktop-Screenshot per Taste** (Optionen → Shot, KDE Plasma, optional): wie ein Snipping Tool – Standard **Alt + Y**, Bereich mit Maus oder WayVR-Laser markieren, mit Doppelklick oder Enter bestätigen · KDE fragt beim Einschalten nach der Erlaubnis, *Tastenkürzel ändern* öffnet den KDE-Dialog · geht, solange die App offen ist · Bilder liegen im Foto-Ordner unter `desktop/` und in der Galerie · braucht `python-jeepney` und `spectacle` (der Haken hilft beim Installieren)
- 🎥 **Desktop-GIF (Streamkamera):** Knopf im 🌐 Seitenpanel in VR und auf der Main-Seite – nimmt nach **3 s Countdown** auf, was das Spiel-Fenster zeigt (z. B. die VRChat-Streamkamera, die dich filmt), Hände frei für Gesten; die Rahmen-Geste ist so lange pausiert, das VR-Panel ist nicht im Bild. Dauer **5 / 10 / 15 s** (⏹ beendet früher) oder **✋** bis ⏹ (höchstens 15 s). 🎞 GIF / 🎬 VID gilt, GIFs nutzen die Converter-Einstellungen und landen in `gif_vid/`. Beim ersten Mal fragt KDE nach dem Fenster (**VRChat** wählen, nicht den ganzen Bildschirm), danach merkt es sich die Wahl – oder einmal über **🖥 KDE-Setup** auf der Main-Seite (🪟 fragt neu). Geht mit offener App oder nur mit dem Hintergrund-Dienst (nach dem Update die App einmal öffnen). Braucht `python-jeepney`, `gst-plugin-pipewire` und `ffmpeg`
- ⏺ **Aufnahme-Anzeige in VR** (standardmäßig an): eine kleine Zeile im Blickfeld während der Aufnahme – `● 0:04 / 0:10`, bei ♾ `▶▶ 3` vor dem nächsten Stück. Für Rahmen-GIFs/-Videos und das 🎥 Desktop-GIF. Oben rechts / unten rechts / unten links / oben Mitte, *Position bearbeiten* zeigt eine Vorschau in VR, verschieben mit ◀ ▲ ▼ ▶ (⚙ → 📸 Shot → ⏺ in VR oder *Optionen → Shot*)
- 🖼 **Galerie:** gleich große Kacheln mit Größen-Slider, große Ansicht mit ‹ ›, **Kopieren · Teilen · Hochladen & Link kopieren** ([directupload.eu](https://www.directupload.eu/), inkl. Lösch-Link) **· Info · Löschen** (Papierkorb)
- 📁 **Galerie-Ordner** (⚙ in der Galerie): Foto-Ordner + weitere Ordner (z. B. `~/Bilder/VRChat`), je mit *Unterordner einbeziehen* – Desktop- und VR-Galerie, Monats-Trenner. Übersetzt wird nur, was ViewShot fotografiert
- 🏷️ **Bild-Erkennung:** jedes Foto bekommt 📝 Text / 🔳 QR / 🖼 Bild – VRChat-Namensschilder zählen nicht als Text; Galerie danach filtern, Tags unter *Info* ändern
- ☑ **Mehrfach-Auswahl:** Kacheln antippen → alle löschen oder ihren Typ setzen
- 🧹 **Beim Beenden aufräumen** (optional): QR- / Text-Fotos kommen beim Schließen in den Papierkorb
- 🥽 Für den VR-Laser gemacht: große Knöpfe, breite Seitenleiste, das Mausrad verstellt keine Dropdowns aus Versehen · EN / DE

### 💡 Tipps
- Für ein Spiel abschalten: `DISABLE_LINUXVR_VIEWSHOT=1 %command%`
- Zwei-Hand-Waffen (z. B. Shooter in VRChat): **Rahmen-Geste** steht standardmäßig auf **🔫 Auto** – erkennt eine Waffe (Hände hintereinander, Schuss, oder zweite Hand greift später zu) und lässt den Rahmen zu, bis du loslässt. Oder **Aus** (Optionen → Shot → *Erkennung & Tasten*, auch im VR-Panel ⚙)
- Ausgenommene Programme (Standard `wayvr`): Optionen → Shot → *Ausnahmen*
- Log-Datei: `~/.local/state/linuxvr-viewshot/layer.log` · Einstellungen: `~/.config/linuxvr-viewshot/`

### ⚠️ Grenzen
- Der VR-Layer liegt immer in `~/.local` – Steam-/Proton-Spiele (VRChat) laufen im Steam-Container und sehen einen Layer in `/usr` nicht
- Nur Vulkan-Spiele, 8-Bit-Farbformate (RGBA8 / BGRA8)
- Der Trigger-Druck kommt auch im Spiel an

---

## 📷 Screenshots

<table>
  <tr>
    <td width="50%"><img src="assets/gallery.png" alt="Gallery with filter and size slider"></td>
    <td width="50%"><img src="assets/galerybig.png" alt="Large view with copy, share, upload, info and delete"></td>
  </tr>
  <tr>
    <td align="center"><b>Gallery / Galerie</b> – filter 📝 🔳 🖼, size slider, bulk select</td>
    <td align="center"><b>Large view / Große Ansicht</b> – copy, share, upload, info, delete</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/trans.png" alt="Translation options"></td>
    <td width="50%"><img src="assets/shot%20settings.png" alt="Shot options: frame size, eye, triggers"></td>
  </tr>
  <tr>
    <td align="center"><b>Translation / Übersetzung</b> – LibreTranslate, DeepL, Google, Lingva, own API</td>
    <td align="center"><b>Shot</b> – frame size, eye, triggers, manual mode</td>
  </tr>
  <tr>
    <td colspan="2"><img src="assets/general.png" alt="General options: community, language, folders, clean up, output, background service"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><b>General</b> – language, folders, clean up on exit, OSC / text file output, background service</td>
  </tr>
</table>

---

## 🗂️ Project layout / Aufbau
```
install.sh        curl | bash installer (install / update / uninstall)
layer/            OpenXR API layer (Rust)
  src/lib.rs        OpenXR hooks (entry point)
  src/gesture.rs    gesture + trigger state machine (tested)
  src/frame.rs      hands → image rectangle, frame + icon quads (tested)
  src/capture.rs    Vulkan copy GPU ↔ RAM
  src/save.rs       pixel conversion + PNG (with photo type)
  src/overlay.rs    🥽 loads images from the UI (overlay/overlay.png, panel/panel.png)
  src/panel.rs      🪟 panel: pose math, laser hit, click/move/resize (tested)
  src/icons.rs      manual photo type + frame icons
  src/config.rs     layer.json (reloaded live)
  assets/           frame icons (image / text / QR)
daemon/           ⚙ background service viewshot-daemon (Rust) – translates + draws the panel without the app
  src/ocr.rs        text recognition: RapidOCR's PaddleOCR models via onnxruntime (same results)
  src/tr/           translators, AI CLIs, Ollama, auto/manual routing, translations.json cache
  src/panel.rs      🪟 panel drawn in Rust (tiny-skia + cosmic-text), clicks via UDP
  src/app.rs        main loop: new photo / Lens → OCR → translate; steps aside while the app is open
  contract.json     texts, defaults, cache keys, prompts from the app (scripts/make_daemon_contract.py)
UI/               desktop app (PyQt6)
  start.sh          start (sets the process name, see starter.py)
  core/             paths, config, EN/DE/FR texts, OCR, translation, tags, output (OSC / file),
                    overlay.py (draws the VR translation image), vision.py (Ollama image LLM)
                    vr_settings.py (⚙ settings page of the VR panel – app and service)
                    stream_cam.py (🎥 desktop GIF: KDE screen portal → GStreamer → ffmpeg)
                    convert.py / editor.py (🔄 Converter, ✂ Editor: trim + join with ffmpeg)
  ui/vr_panel.py    🪟 invisible Qt window → panel.png, clicks from VR via UDP
  ui/               window, style, pages (main / gallery / options)
  ui/pages/main_*.py  Main page parts: translation, history, install, Lens
manifest/         OpenXR layer manifest template
packaging/        .desktop template, aur/PKGBUILD (+ README-AUR.md)
scripts/          install-layer.sh, build_appimage.sh, bump_version.py, make_daemon_contract.py
tests/            pytest + smoke test (python3 -m pytest -q, python3 tests/smoke.py)
.github/workflows/ runs cargo test + clippy + pytest + smoke test on every push
assets/           README screenshots
```

## 🙏 Credits
- Inspired by **VRHandsFrame**
- Translators shared with [**OSC-DreamChatbox**](https://github.com/yakuda-stack/OSC-DreamChatbox)
- Text recognition: [RapidOCR](https://github.com/RapidAI/RapidOCR) · Image hosting: [directupload.eu](https://www.directupload.eu/)

## 📄 License
[GPL-3.0](LICENSE) © Yakuda

> 🤖 **Transparency Note:** This project is developed with the support of AI coding assistants (**Claude by Anthropic**).
