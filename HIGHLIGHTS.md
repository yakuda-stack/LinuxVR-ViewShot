# Highlights

The short version of every release — what you will actually notice.
The full details are in the changelog.

## v1.3.1 – 2026-12-28

- **🔀 Show viewers a desktop window:** some game menus (e.g. Cyberpunk) are missing in the VR picture. Now you can switch the mirror to a desktop window and back – OBS keeps the same source. Choose the window once in *Options → VR mirror*.
- **⌚ Switch it from your wrist:** add a button to your WayVR watch. Click the place you want on a picture of your watch and ViewShot adds it, with undo. It lights up while viewers see the desktop. Works with the WayVR default design and Cubee's design, other designs get a list of their buttons.

## v1.3.0 – 2026-12-27

- **⬛ VR mirror without black bars:** some games (e.g. Cyberpunk VR) deliver a black strip at the side of the picture. ViewShot now finds it and cuts it off on its own – good for your live stream. Update the layer and restart the game first.
- **📦 AppImage fix:** the AppImage starts on older systems again (Ubuntu 22.04 / Mint 21 and newer).

## v1.2.9 – 2026-12-24

- **📺 VR mirror for streaming:** shows what you see in the headset in its own window on your PC – perfect for OBS and live streams, even if the game shows no picture on the PC. WayVR and the ViewShot panel stay out of the picture. Turn it on in *Options → VR mirror*; update the layer and restart the game first.
- **👁 Nice wide picture:** pick left or right eye as the main one, the other eye only fills in the edge. 1080p at 60 fps by default, more if your PC can take it.
- **🎯 Only want the mirror?** One switch turns off everything else in VR – no frame, no panel, no translation. Your settings stay saved.
- **⌨ No app needed:** `linuxvr-viewshot --mirror` opens the mirror window directly.

## v1.2.8 – unreleased

- **🎬 Tutorial video in the app:** the tour now ends with a short video that shows the hand gesture, which button takes the photo, and the panel on your hand with your picture and its translation. Already installed? *Options → General → Start tour*.
- **🚀 Pick your language on first start:** English, Deutsch or Français right in the welcome window – translations go into that language too. New installs start in English.
- **🌍 Fix:** the font hint in the meme editor now switches language together with the rest of the app.
- **📖 New README:** short overview, real screenshots and a quick explanation why ViewShot is an OpenXR layer.

## v1.2.7 – unreleased

- **🎮 SteamVR part paused:** SteamVR on Linux doesn't let other programs read the VR image yet, so photos were unreliable. It's out for now and will come back once Valve fixes it. If you play OpenXR games with SteamVR as runtime: ViewShot works there again like before 1.2.6. If you started the SteamVR part in 1.2.6, you can remove its entry under *SteamVR → Settings → Startup / Shutdown*.

## v1.2.6 – 2026-12-21

- **🟥 Fix: the red frame no longer disappears for good:** if the VR runtime refuses it once, ViewShot now tries again after a few seconds instead of keeping it off until you restart the game. Update the layer and restart the game.
- **🎮 SteamVR support (first step):** Valve Index & other SteamVR users on Linux can now use the frame gesture and take photos – no WiVRn needed. Pick the VR system in *Options → VR* (Auto works for most), press **▶ Start the SteamVR part** once, and ViewShot starts with SteamVR from then on. Panel, GIF/video and Lens/Pin follow later. Still untested on real Index hardware – please tell us how it goes!
- **💡 Wish for features:** *Options → General* now has a big **💡 Make a wish** button next to *Report a bug* – tell us what you're missing!
- **📢 Notices:** important news (like a new name) can now show up once in the app, without waiting for an update.

## v1.2.5 – 2026-12-17

- **⏱ Lens and Pin each get their own interval:** set 📌 Pin and 🔁 Lens separately (Options → VR or in the VR panel). Slider at **0 = translate only once** – great for static signs with Pin while Lens keeps live-translating. Update the layer and restart the game.
- **📷 New screenshots** in the README – desktop app and VR panel.

## v1.2.4 – 2026-12-16

- **🎮 Fix for Quest 3 controllers:** frame gesture, hand button and laser could be missing in games running through newer xrizer versions. Update the layer and restart the game.
- **🌐 Works right after installing:** new installs translate with LibreTranslate online (translate.adminforge.de) – free, no key, no AI needed. Your existing settings stay.
- **🧭 Translation settings:** two buttons, Translators and AI, instead of one long list.
- **ℹ What does this do?** The translation settings now explain themselves: hover the small **i** to see what each option does and which model is recommended.
- **🐞 Feedback & bug reports** now have their own card in Options → General, and theme and rendering share one card.
- **🧩 Something missing? Install it with one click:** text recognition, ffmpeg and the other helper programs now have an install button and a link, on Arch, Fedora, Debian/Ubuntu and openSUSE.
- **🌐 Translation without AI:** every task can now be set to **✖ None**, and with ⚡ Rules the "Main" row disappears – plain Lingva/LibreTranslate translation without any AI is now easy to set up (app + VR panel). New LibreTranslate server preset: translate.adminforge.de.

## v1.2.3 – 2026-12-14

- **🔗 QR links in VR:** QR codes in a photo now show up in the VR panel – tap a link to open it in your desktop browser.
- **Fix:** in the meme editor, "from the gallery" scrolls again – you can pick every photo and GIF.

## v1.2.2 – 2026-12-14

- **🦀 Now fully in Rust:** the desktop app is a new, faster Rust/Slint app – no Python needed anymore (AUR, AppImage and install.sh). Same pages, plus pop-out windows, tooltips and a welcome guide.
- **🎥 Desktop GIF without Python:** window setup, desktop GIF and the screenshot shortcut now work straight from the app and the VR panel.
- **💬 Feedback button:** send wishes, feedback or bug reports (optionally with system info and logs) right from Options → General.
- **💬 VRChat chatbox:** translations can go straight into your VRChat chatbox – no extra chat program needed (Options → General → Output).
- **🌐 Better translation with local image AIs:** sentences over two lines are no longer doubled, and short words/headings get translated too.

## v1.2.1 – 2026-12-11

- **Fix:** builds cleanly again with the newest Rust (AUR).

## v1.2.0 – 2026-12-10

- **🧭 Tour:** a guided tour shows you every part of the app – on the first start or any time in Options → General.
- **🎨 Light theme:** Dark, Light or follow the system – in Options → General.
- **🎞 Trim & join together:** add clips to a second timeline, drag them into order, click one to trim it, save everything as one GIF or video.
- **🖼 Text size per text:** top text, bottom text and text on the picture each have their own size – from small to huge.
- **⚙ Text settings:** a ⚙ next to every text – outline on/off, thickness, soft glow, text and outline color, remove.

## v1.1.9 – 2026-12-10

- **🎞 Trim with a timeline:** drag start and end on a film strip, ▶ plays just that part in a loop.
- **🖼 Make memes:** the ✂ Editor has a new **🖼 Meme** card – border with text (like Discord memes), text and images right on the GIF, drag them where you want. Impact font by default.

## v1.1.8 – 2026-12-09

- **🎥 One Timer button:** in the VR panel the length is now **⏱ Timer: 10 s ▸** – tap it and pick 5 / 10 / 15 s, ✋ manual or ♾ endless from a list, instead of five small buttons.
- **🪟 Same size on every page + scrolling settings:** Translation, Gallery and Settings are now equally big. ⚙ Settings scroll with ▲ ▼ and a bar, one heading open at a time.
- **Tidier VR side panel:** the translation settings and *Last AI* stay on top, *Decision*, *Frame gesture* and *Desktop GIF* fold with a ▸ / ▾ box – and remember their state. Buttons are a bit lower; *Translate new photos* now lives only in the settings.
- **Service restarts after an update:** the background service now restarts itself when a new version is installed – no more old panel because the old service was still running.

## v1.1.7 – 2026-12-08

- **🎥 Desktop GIF (stream camera):** record what the game window shows – e.g. the VRChat stream camera filming you. Start in the 🌐 side panel in VR or on the main page, 3 s countdown, hands free for gestures. Length 5 / 10 / 15 s or ✋ until stop.
- **✂ Editor:** new page – trim the start/end of GIFs and videos with a preview, or join several into one GIF (up to 60 s) or video (up to 5 min). *✂ Edit* in the gallery opens a file right there.
- **⏺ Recording display in VR:** while recording you see `● 0:12` (♾: `▶▶ 3` before the next piece) – position top right / bottom right / left / top centre, fine-tune with arrows and a live preview in VR.
- **Everything without the app too:** the desktop GIF and the display also work when only the background service runs – just open the app once after updating.
- **♾ Endless mode:** GIFs no longer stop after 15 s – the frame counts down 3-2-1 (yellow, short vibration) and the next GIF follows without a gap, up to 5 min. Videos can be split too or stay one long video.

## v1.1.6 – 2026-12-01

- **No black edges in stabilized GIFs/videos:** with 🎯 Smooth / Locked or 📌 Pin, the black part you get when the frame slips out of view is cut off automatically – can be switched off under GIF in the options and in VR.
- **Last AI** now says **Ollama** with the model (local image LLM and your own `ollama run` command) and no longer shows the AI of the previous photo.
- **⚡ Rules first:** fill-in quizzes like 「花より○○」 go straight to *Answer question*, also with 🧠 Main AI as decision.

## v1.1.5 – 2026-11-29

- **💾 Graphics memory in VR:** *Free graphics memory after …* – choose when the local AI model leaves VRAM after an answer, right in VR (⚙ → 🌐 Translation) or in the desktop options.
- **New choices:** *Right away* (most VRAM for your game), 5 min and 30 min.

## v1.1.4 – 2026-11-29

- **Translation settings in VR:** ⚙ Settings has a new **🌐 Translation** section – mode, decision, services per task (Main / Translate / Explain / Answer) **with model**, and languages.
- **Side panel:** switch the decision **⚡ Rules / 🧠 Main AI** and **translate new photos** on/off right next to the translation.
- **Own model per task:** e.g. Main = `translategemma:4b`, Translate = `translategemma:12b` – changing the Translate model no longer changes Main.

## v1.1.3 – 2026-11-26

- **New look for the VR panel:** dark with blue lines like the VRChat world menus, tabs at the bottom (🌐 Translation · 🖼 Gallery · ⚙ Settings).
- **Side panel on the right:** translation and gallery settings sit in a side panel you can fold away with **›** – then the photo / thumbnails get bigger.
- **Quick switches while translating:** frame gesture (On / 🔫 Auto / Off) and 🥽 Overlay right in the side panel. **🖼 ▲** hides the photo so the translation gets the whole panel.
- **The panel keeps its size:** a small photo, little text or the photo switched off no longer shrink it – the boxes just stay empty.
- **Gallery:** filter, **3 / 4 / 5 columns** and paging in the side panel.
- **Settings like a world menu:** categories on the left, options on the right – 📸 Shot / 🥽 VR fold away.
- **🔫 Auto is the new default** for the frame gesture (new users) – no more frame popping up while holding a two-handed weapon.
- Panels are a bit wider now – if you resized yours before, make it a little bigger once in VR.
- **TranslateGemma for local translation:** Google's translation-only models (4B fast, 12B better, 55 languages) are now in the local image LLM model list, marked with ⭐ – pick one and press *📥 Load model*. They only translate (no explaining or quiz answers).
