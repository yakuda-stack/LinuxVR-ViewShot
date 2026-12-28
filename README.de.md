<p align="center">
  <img src="app/assets/linuxvr-viewshot.png" width="128" alt="LinuxVR-ViewShot icon">
</p>

<h1 align="center">LinuxVR-ViewShot</h1>

<h2 align="center"><a href="README.md">🇬🇧 English</a> &nbsp;|&nbsp; <b>🇩🇪 Deutsch</b></h2>

<p align="center">
  <b>Fotos in VR mit einer Hand-Rahmen-Geste – unter Linux (WiVRn / Monado).</b><br>
  Eine Linux-Alternative zu VRHandsFrame: ein OpenXR-API-Layer + eine Desktop-App für deine Fotos.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/platform-Linux-informational" alt="Platform: Linux">
  <img src="https://img.shields.io/badge/OpenXR-API%20layer-orange" alt="OpenXR API layer">
  <a href="https://github.com/yakuda-stack/LinuxVR-ViewShot/releases"><img src="https://img.shields.io/github/v/tag/yakuda-stack/LinuxVR-ViewShot?label=version&color=success" alt="Version"></a>
  <a href="https://discord.gg/ShNKvvZu74"><img src="https://img.shields.io/badge/Discord-join-5865F2" alt="Discord"></a>
</p>

<p align="center"><a href="#-screenshots">📷 Screenshots</a> · <a href="CHANGELOG.md">📝 Changelog (Englisch)</a></p>

<table>
  <tr>
    <td width="50%"><img src="assets/screens/lens_de.png" alt="Übersetzung in VR direkt über dem Original-Schild"></td>
    <td width="50%"><img src="assets/screens/vr_translate_de.png" alt="VR-Panel: Foto mit nummerierten Zeilen und Übersetzung"></td>
  </tr>
  <tr>
    <td align="center"><b>🥽 Übersetzung über dem Original</b> – fest in der Welt, direkt auf dem Text</td>
    <td align="center"><b>🪟 VR-Panel</b> – Foto, nummerierte Zeilen, Übersetzung, Einstellungen daneben</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/main_de.png" alt="Main-Seite der Desktop-App mit letztem Foto und Übersetzung"></td>
    <td width="50%"><img src="assets/screens/vr_settings_de.png" alt="VR-Einstellungen mit getrennten Abständen für Lens und Pin"></td>
  </tr>
  <tr>
    <td align="center"><b>Main-Seite</b> – letztes Foto, erkannter Text, Übersetzung</td>
    <td align="center"><b>⚙ Einstellungen in VR</b> – z. B. Abstand 🔁 Lens / 📌 Pin, <i>nur einmal</i></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/gallery_de.png" alt="Galerie mit Filtern und Kacheln"></td>
    <td width="50%"><img src="assets/screens/editor_de.png" alt="Editor: GIFs und Videos auf einer Zeitleiste kürzen und zusammenfügen"></td>
  </tr>
  <tr>
    <td align="center"><b>Galerie</b> – Filter 📝 🔳 🖼 🎞, Tags, Mehrfachauswahl</td>
    <td align="center"><b>✂ Editor</b> – GIFs / Videos auf der Zeitleiste kürzen & zusammenfügen</td>
  </tr>
</table>

---

## ⚡ Installation
**Arch / CachyOS / EndeavourOS (AUR) – empfohlen:**
```bash
yay -S linuxvr-viewshot
```
**LinuxVR-ViewShot** einmal öffnen – das Willkommen-Fenster installiert VR-Layer + Hintergrund-Dienst für dich. Updates: `yay -Syu`. Kein Python nötig – die App ist in Rust; fehlende Zusatzprogramme (Texterkennung, ffmpeg …) installierst du per Klick direkt in der App.

**Andere Distros – Skript** (kein sudo, alles landet in deinem Home-Ordner):
```bash
curl -fsSL https://raw.githubusercontent.com/yakuda-stack/LinuxVR-ViewShot/main/install.sh | bash
```
- Prüft die Abhängigkeiten und zeigt den Installationsbefehl für deine Distro, falls etwas fehlt
- Baut den OpenXR-Layer und die App (Rust), lädt die Texterkennung (onnxruntime + OCR-Modelle, `VIEWSHOT_NO_OCR=1` lässt sie weg), legt **LinuxVR-ViewShot** ins Startmenü und den Befehl `linuxvr-viewshot` an
- **Update:** dieselbe Zeile nochmal ausführen

**AppImage** (jede Distro, ohne Rust und Python, Texterkennung dabei): unter [Releases](https://github.com/yakuda-stack/LinuxVR-ViewShot/releases) laden, `chmod +x`, starten und **Installieren** drücken

**Das Skript braucht:** `git`, **rust/cargo ab 1.95**, einen C-Compiler, `pkg-config` + fontconfig-Header – Arch: `sudo pacman -S --needed git rust base-devel` (Debian/Ubuntu/Mint haben ein älteres Rust → [rustup](https://rustup.rs) oder das AppImage nehmen). Kein Python mehr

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

## 🙌 So funktioniert's
1. **Grip an beiden Controllern** halten – Trigger, A/B/X/Y und Stick nicht anfassen
2. Hände mind. ~15 cm auseinander, 0,4 s halten → kurzes Vibrieren, **roter Rahmen** erscheint
3. **Auslöser-Trigger** drücken (Standard: rechts) → **Foto!** Der Rahmen blitzt weiß
4. Der Bereich zwischen den Händen landet als PNG in `~/Bilder/LinuxVR-ViewShot/`
5. **Die Desktop-App muss nicht offen sein:** ein kleiner Hintergrund-Dienst (Rust) startet mit dem VR-Spiel und übersetzt, malt das 🪟 Panel und macht 🔁 Lens / 📌 Pin samt Übersetzung über dem Original – die App ist zum Einstellen und zum Ansehen (Galerie, Verlauf)

## 🧩 Warum ein OpenXR-Layer?
Unter Linux (WiVRn / Monado) gibt es keine Overlay-Schnittstelle wie bei SteamVR, die das Bild des Spiels lesen kann. Ein **OpenXR-API-Layer** ist eine kleine Bibliothek, die die Runtime ins Spiel lädt: Er sitzt zwischen Spiel und Runtime, liest die Controller für die Geste und kopiert beim Foto das gerenderte Bild. So kommen auch der rote Rahmen und das VR-Panel in dein Blickfeld.
- Er hängt seine eigenen Actions nur an Controller-Profile, die das Spiel selbst vorschlägt – die Belegung des Spiels bleibt, wie sie ist
- Für ein Spiel aus: `DISABLE_LINUXVR_VIEWSHOT=1 %command%` · Apps ausnehmen: Optionen → Shot → *Ausnahmen*

## ✨ Funktionen
- 📸 **Foto vom Bereich zwischen deinen Händen** – der rote Rahmen ist nie mit drauf
- 🎞 **GIF und MP4-Video** – auch freihändig mit 📌 Pin, Endlos-Modus, Stabilisator
- 🌐 **Text im Foto übersetzen** – OCR + Lingva, Google, LibreTranslate, DeepL oder eine KI (auch lokal über Ollama), sogar live über dem Original-Schild in VR (🔁 Lens / 📌 Pin)
- 🪟 **VR-Panel** mit Übersetzung, Galerie und Einstellungen – klappt auch ohne offene Desktop-App
- 🔫 **Waffen-Erkennung** (standardmäßig an) – eine zweihändige Waffe im Shooter öffnet nicht aus Versehen den Rahmen
- ✂ **Editor mit Meme-Maker** – GIFs/Videos kürzen, zusammenfügen, zuschneiden und drehen, Meme-Text wie auf Discord, Text aufs GIF, Bilder und kostenlose Meme-Schriften
- 🔄 **Converter** – Video → GIF, GIFs auf 10 / 8 / 5 MB komprimieren, damit Discord sie nimmt
- 🖼 **Galerie** in der Desktop-App und in VR – Filter, Tags, Hochladen & Teilen
- 📺 **VR-Spiegel** (standardmäßig aus) – zeigt das Bild aus der Brille in einem eigenen Fenster für OBS und Livestreams
- 🦀 **Komplett Rust:** OpenXR-Layer, Hintergrund-Dienst und Desktop-App (Slint) – kein Python
- 🌍 English · Deutsch · Français

<details><summary><b>Alle Funktionen</b></summary>


**In VR**

- 📸 Foto vom Bereich **zwischen** den Händen – Finger bleiben draußen, wie bei einem Kamera-Rahmen
- 👀 Ausschnitt passt zu dem, was du mit beiden Augen siehst; der rote Rahmen ist nie im Foto
- 🎮 Auslöser auf linkem / rechtem / beiden Triggern
- 📐 **Festes Seitenverhältnis** (frei / 1:1 / 16:9) wie bei einer echten Kamera – der Rahmen hält das Format (Optionen → Shot)
- 🎞 **GIF:** Auslöser gedrückt halten → GIF (bis 15 s, Rahmen blinkt rot/weiß), loslassen beendet; kurz drücken bleibt ein Foto. Mit 📌 **Pin** bleibt der GIF-Rahmen fest in der Welt stehen – Hände frei, Ende mit neuem Rahmen, nochmal Auslöser oder nach der Höchstlänge. GIFs laufen in der VR-Galerie animiert; 🗜 *Komprimieren* in der Desktop-Galerie bringt sie für Discord unter 10 MB (wahlweise mit Backup)
- ♾ **Endlos-Modus** (*Optionen → Shot → GIF-Aufnahme*, auch in VR): nach *Höchstens* zählt der Rahmen 3-2-1 herunter (blinkt gelb, kurzes Vibrieren) und das nächste GIF schließt **ohne Lücke** an – für dich läuft es weiter, gespeichert wird in Stücken. Ende: loslassen (📌 Pin: nochmal drücken) oder nach **5 min**. 🎬 Videos: auch in Stücke teilen oder ein langes Video (Schalter). Beim 🎥 Desktop-GIF gibt es dann die Dauer **♾**
- 🎬 **Video statt GIF:** der Knopf **🎞 GIF / 🎬 VID** (neben *Übersetzung* auf der Main-Seite und oben im VR-Panel) schaltet die Aufnahme auf **MP4** um (H.264, bis 1280 px, 24 Bilder/s, ~6 MB für 15 s – Discord spielt es direkt ab). Entsteht direkt im Layer, kein ffmpeg nötig. Videos erscheinen in beiden Galerien mit ▶-Vorschau
- 🔄 **Converter** (neue Seite in der Desktop-App): beliebiges Video (mp4, mkv, webm, mov …) in ein GIF umwandeln – Bilder/s, Größe und Höchstlänge einstellbar, auf Wunsch gleich danach komprimiert (10 / 8 / 5 MB). 🗜 *GIF komprimieren* bringt ein oder mehrere GIFs auf eine Zielgröße (wahlweise mit Backup). Beides geht auch direkt aus der Galerie (*🖼 Aus der Galerie …*). Video → GIF braucht `ffmpeg`
- ✂ **Editor** (neue Seite neben dem Converter): **✂ Kürzen** – Anfang und/oder Ende eines GIFs oder Videos wegschneiden, auf einer **🎞 Timeline** (Filmstreifen mit zwei Griffen, ▶ spielt nur den gewählten Teil in Schleife, große Vorschau der Stelle) (📁 Datei, **🖼 aus der Galerie** oder dort **✂ Bearbeiten**) · **🔗 Zusammenfügen** in derselben Karte – eine zweite Timeline mit einem **Block pro Clip**: ＋ fügt GIFs/Videos hinzu, Blöcke ziehen (oder ◀ ▶) ändert die Reihenfolge, Klick auf einen Block = oben kürzen; ab 2 Clips werden die gekürzten Teile als ein **GIF (bis 60 s)** oder **Video (bis 5 min)** gespeichert; Größe vom ersten Stück, Ton fällt weg. Ergebnisse landen in `gif_vid/convert/`, das Original bleibt. Braucht `ffmpeg`
- ⟲ ⟳ **90° drehen** (✂ Editor → 🖼 Meme & Zuschneiden) – z. B. fürs Handy-Hochformat → `<Name>_rot`
- ✂ **Zuschneiden** (✂ Editor → 🖼 Meme & Zuschneiden): Rahmen mit 8 Pins (Ecken + Kanten) über der Vorschau, mit der Maus ziehen, **✔ Zuschneiden** schneidet weg – z. B. ein Nametag, der mit ins GIF gerutscht ist; **✕ Abbrechen**, **↺ Zurücksetzen** → `<Name>_crop`
- 🖼 **Meme-Maker** (✂ Editor → 🖼 Meme, auf Bild, GIF oder Video – ▶ spielt es in der Vorschau ab; Galerie-Auswahl filtert **Alle · 🖼 Bilder · 🎞 GIFs**): ein **Rand** oben/unten (weiß oder schwarz) mit Text wie bei Discord-Memes, **Text direkt aufs GIF** (weiß mit schwarzer Umrandung, Farbe wählbar – erscheint schon beim Tippen, Platz per ↖ ↑ ↗ …-Raster oder frei mit der Maus) und **Bilder** (PNG/WebP/JPG) – mit der Maus verschieben, Mausrad = Größe, Doppelklick = Text ändern, Entf = löschen. Jeder Text hat ein eigenes **Größen-Feld** (Aa 3 – 40 %, klein bis riesig). **⚙ neben jedem Text** (auch oben/unten): Umrandung an/aus, Dicke, weicher Schatten, Text- und Randfarbe, Entfernen. Bleibt über die ganze Länge. Schrift: **Impact**, wenn installiert (z. B. `ttf-ms-fonts`), sonst jede installierte Schrift samt **Stil** (Bold, Italic …); **⬇ Weitere Schriften** holt per Klick freie Meme-Schriften (Anton ≈ Impact, Bebas Neue, Oswald, Bangers …), ohne sudo → `<Name>_meme.gif` / `.mp4`
- 🎯 **Stabilisator** (*Optionen → Shot → GIF-Aufnahme*): *Glätten* nimmt das Kopf-Zittern aus GIFs/Videos, Schwenks bleiben; *Fest* rechnet die Kopfbewegung heraus, das Bild bleibt, wo die Aufnahme begann. 📌 Pin-Aufnahmen sind standardmäßig fest – kein Schwanken mehr beim Kopfdrehen (dort abschaltbar). Rutscht der Rahmen während der Aufnahme aus dem Blickfeld, werden die **schwarzen Ränder automatisch weggeschnitten** (gleiches Seitenverhältnis, möglichst mittig) – Schalter: *✂ Schwarze Ränder wegschneiden*, auch in VR
- 🎞 **GIF/VID-Filter** in der Desktop- und VR-Galerie (neben Alle / Text / QR-Code / Bild): zeigt nur GIFs und Videos; jedes GIF/Video bekommt automatisch den 🎞-Tag
- 🗂 **Aufgeräumter Foto-Ordner:** neue Fotos landen in `picture/`, GIFs und Videos in `gif_vid/`, Converter-Ergebnisse in `gif_vid/convert/`. Beim ersten Start bietet die App einmalig an, ältere Dateien einzusortieren; später über *Optionen → Allgemein → Ordner & Dateien → 🗂 Bilder sortieren*. Beide Galerien zeigen alle Ordner
- 🟠 **Hinweis bei veraltetem Layer:** passt der installierte Layer nicht zur App, erscheint neben *Layer ist installiert* ein oranges **!** (Klick = was zu tun ist) und in VR oben im Panel ein oranges **i** – antippen zeigt *bitte neu bauen und installieren*
- 🌍 **Sprache** (*Optionen → Allgemein*): drei Knöpfe mit Flagge – 🇩🇪 Deutsch · 🇬🇧 English · 🇫🇷 Français – statt Dropdown
- 🚀 **Sprache beim ersten Start:** das Willkommens-Popup bietet 🇬🇧 English (Standard), 🇩🇪 Deutsch und 🇫🇷 Français an – die Zielsprache der Übersetzung richtet sich danach (jederzeit änderbar unter *Übersetzen nach*)
- 🎬 **Tutorial-Video in der App:** letzter Schritt der 🧭 Tour – zeigt Handgeste, rechten Trigger, GIF, Modi und das 🪟 Panel an der Hand mit Foto + Übersetzung (Deutsch / Englisch)
- 🎨 **Design** (*Optionen → General*): 🌙 Dunkel · ☀ Hell · 💻 System (folgt dem Desktop)
- 🧭 **Tour** (*Optionen → General → Tour starten*, beim ersten Start einmal angeboten): goldenes ⓘ und eine Karte erklären Schritt für Schritt jede Seite
- 💡 **Wünsche, Feedback & Bugmeldungen** (*Optionen → General → 💡 Wunsch einreichen / 🐞 Bug melden / 💬 Feedback*): Funktion wünschen, Feedback geben, Bug melden oder Sonstiges – optional Name/Kontakt, Systeminfos (du siehst genau, was mitgeht) und Logs. Ohne dein Einverständnis-Häkchen wird nichts gesendet; ein Relay bringt es zum Discord des Entwicklers, versteckt den Webhook und gibt deine IP nicht weiter
- 🪟 **Übersetzungs-Panel in VR:** Fenster mit dem Foto und Nummern ①②③ auf den Textzeilen, darunter die Übersetzungen 1, 2, 3 (langer Text: ▼ / ▲ blättern) – Dienst (+ Modus 🤖 Automatisch / ✋ Manuell), Aufgabe und Sprachen per Laser (zeigen + Trigger, runder Laser-Punkt) – die stehen in einem **Seitenpanel rechts**, das sich mit **›** einklappen lässt (dann bleibt nur eine schmale Leiste *Einstellungen*, antippen = wieder auf, das Foto wird breiter). Im Seitenpanel gibt es auch **Rahmen-Geste** (An / 🔫 Auto / Aus) und **🥽 Overlay** an/aus. **🖼 ▲** oben blendet das Foto aus, dann hat die Übersetzung das ganze Panel (**🖼 ▼** = Foto wieder da).
- ⚙ **Einstellungs-Seite im VR-Panel:** wie ein VRChat-Weltmenü – links die Kategorien (**📸 Shot:** GIF-Aufnahme, Erkennung & Tasten, Symbol-Position, Seitenverhältnis, Rahmengröße, Auge, Ausnahmen · **🥽 VR:** Panel – Größe je Seite, Deckkraft, hängt an Hand/Kopf/Welt, ✥ Verschieben, ⟲ Position · 🔘 Knopf · 🔁 Lens · 🥽 Overlay · **🌐 Übersetzung:** Modus 🤖 Automatisch / ✋ Manuell + Entscheidung ⚡ Regeln / 🧠 Main-KI + neue Fotos übersetzen · Dienste – Main, Übersetzen, Kontext erklären, Frage beantworten, je mit Modell · Sprachen), antippen → rechts die Einstellungen dazu. **📸 Shot** / **🥽 VR** / **🌐 Übersetzung** antippen klappt ihre Kategorien ein. Gleiche Reihenfolge wie in den Desktop-Optionen. Favoriten und API-Keys gibt es nur in der Desktop-App
- 💾 **Grafikspeicher leeren nach …** (lokales Bild-LLM): wann das Ollama-Modell nach der letzten Anfrage aus dem VRAM fliegt – sofort · 30 s · 2 / 5 / 10 / 30 min · nie – in *Optionen → Übersetzung* und in VR (⚙ → 🌐 Übersetzung → 💾). Kürzer = dein VR-Spiel bekommt den Speicher schneller zurück
- 🌐 **Übersetzungs-Einstellungen in VR:** im Seitenpanel neben der Übersetzung stehen jetzt auch **Entscheidung** (⚡ Regeln / 🧠 Main-KI, nur bei 🤖 Automatisch) und **neue Fotos übersetzen** an/aus – alles andere aus *Optionen → Übersetzung* (Modus, Dienst je Aufgabe + Modell, Sprachen) unter ⚙ → 🌐 Übersetzung
- 🖼 **Seiten + Galerie im VR-Panel:** Tabs unten wechseln zwischen 🌐 Übersetzung, 🖼 Galerie und ⚙ Einstellungen. Jede Seite hat ihre **eigene Größe** in VR (Galerie standardmäßig größer). Galerie: links Vorschaubilder mit **Monats-Trennern** („── 2026 Oktober ──“), rechts ein **Seitenpanel** mit Filter, **Spalten 3 / 4 / 5** und ▲ / ▼ blättern (mit **›** einklappbar → größere Vorschaubilder); Antippen → groß mit **📋 Kopieren · ☁ Hochladen + Link · ↗ Teilen · 🌐 Übersetzen · ⓘ Info · 🗑 Löschen** (zweimal tippen) und ‹ ›
- 🔘 **Knopf zum Auf-/Zuklappen** (wie bei WayVR): hängt am selben Anker wie das Panel (Standard: oben auf der Hand), Laser + Trigger = auf/zu. Im Bearbeiten-Modus Knopf und Panel einzeln verschieben, drehen und vergrößern (z. B. neben das WayVR-Handgelenk-Menü) – der Anker (Hand/Kopf/Welt) bleibt gleich; Panel standardmäßig über dem Knopf. Farbe wählbar, **geht nach einem Foto von selbst auf** (Standard an)
- 🥽 **🔁 Lens: Übersetzung über dem Original** (optional): graues Kästchen mit Übersetzung genau über jeder erkannten Zeile – fest in der Welt, klebt nicht am Rahmen (zu langer Text → kleinere Schrift statt größeres Kästchen). Lens übersetzt nur (kein Erklären / Antworten). Kein Text mehr → Kästchen verschwindet. Kopf schräg → Text bleibt gerade über dem Original – Fotos stehen im 🪟 Panel
- 📌 **Pin** (zwischen Foto und Lens): Bereich markieren, Auslöser – der blaue Rahmen bleibt fest in der Welt stehen, man kann drumherum laufen. Schaut man hinein, wird der Text darin übersetzt, genau über dem Original (nur Übersetzen). Eigener Abstand, auch *nur einmal* möglich – z. B. für feste Schilder
- 🔁 **Lens** (Live-Übersetzung): Rahmen-Symbol mit dem Typ-Trigger auf 🔁 stellen, dann Auslöser – statt eines Fotos wird der Bereich alle 1–10 s oder *nur einmal* übersetzt (blauer Rahmen); neuen Rahmen aufziehen beendet es. 🔁 Lens und 📌 Pin haben **getrennte Abstände** (*Optionen → VR*, auch im VR-Panel) – Regler ganz links = nur einmal übersetzen
- 🔀 **Typ-Trigger** (Standard: links) schaltet das Symbol in der Rahmen-Ecke um (Ecke wählbar): automatisch 🪄 Auto → 📌 Pin → 🔁 Lens · ✋ manuell 🖼 → 📝 → 🔳 → 📌 Pin → 🔁 Lens – das Foto wird mit dem Typ getaggt
- ⚙️ Rahmengröße und Auge ändern sich **live**, auch während das Spiel läuft
- Läuft mit OpenXR-Spielen und OpenVR-Spielen über xrizer / OpenComposite · Quest/Touch, Pico, Index, Vive, WMR

**Desktop-App**

- 🏠 **Main:** neuestes Foto, Status in einer Zeile (📁 Foto-Ordner · 🔧 Neu bauen mit %-Anzeige · 🗑 Layer entfernen), anderes Foto über 📁 / 🖼 wählen
- 🌐 **Übersetzung:** Text im Foto wird erkannt (RapidOCR) und übersetzt – Lingva, Google, LibreTranslate (lokal/Docker auf Port 5000 wird automatisch gefunden; Online-Server zur Auswahl, auch `translate.adminforge.de` – Standard bei Neuinstallation, kostenlos und ohne Key), DeepL oder eigene API; *Von → Nach* und *Dienst* direkt neben dem Foto – im Dropdown stehen nur eingerichtete Dienste – oder nur deine ⭐ **Favoriten** (Optionen → Übersetzung; gelten auch für Main / Übersetzen / Kontext / Frage in den Optionen)
- 🤖 **KI-Übersetzung:** Claude Code (Opus / Sonnet / Haiku), Gemini CLI, ChatGPT (Codex CLI), Grok (Grok CLI, grok-4.7) mit deinem Login – oder ein beliebiger Befehl (z. B. `ollama run … {prompt}`). Knöpfe **Installieren** und **Anmelden** (npm, ohne sudo), Modell direkt neben *Dienst* bei jeder KI (auch beim eigenen Befehl: installierte Ollama-Modelle, ersetzt `{model}` bzw. das Modell nach `ollama run`); geht die KI nicht, springt einmal Lingva/Google ein (dein Dienst bleibt eingestellt) · die Antwort erscheint **schon, während die KI noch schreibt** · ☁/🔒 Hinweis, ob der Text deinen PC verlässt (nur Text, nie das Foto)
- 🖼 **Lokales Bild-LLM (Ollama):** bekommt das Foto mit – liest schräge/kleine Schrift, bessert OCR-Fehler aus, findet übersehenen Text; läuft auf deinem PC – Knopf **📦 Ollama installieren** nimmt das passende Paket für deine Grafikkarte (Arch: `ollama-cuda` / `ollama-rocm`, andere Distros: offizielles Skript), Modell wird nach 30 s–10 min entladen, damit VR den Grafikspeicher zurückbekommt · **TranslateGemma 4B / 12B** (Google, nur Übersetzen) in der Modell-Liste mit eigenem Prompt
- 🧠 **KI-Aufgabe** daneben: übersetzen · Kontext erklären · Frage im Foto beantworten (Quiz, Rätsel …)
- 📷 **Nur Foto/GIF** (*Aufgabe*, Main-Seite + VR-Panel): Übersetzung bleibt aus, bis du selbst eine andere Aufgabe wählst – keine Texterkennung, keine KI, nichts geht online. 🔁 Lens und 📌 Pin machen dann bei kurzem Druck ein Foto und beim Halten ein GIF
- 🧭 **Dienst je Aufgabe** (Optionen → Übersetzung): **Modus** 🤖 Automatisch / ✋ Manuell · **Main** (z. B. lokales Bild-LLM oder LibreTranslate) mit Modell-Auswahl direkt daneben bei jeder KI (auch Ollama) · 🌐 *Übersetzen* mit eigenem Dienst (jeder Übersetzer oder eine andere KI/Modell, z. B. lokales LLM entscheidet, Online-KI übersetzt; *Wie Main* = wie bisher) · *Kontext erklären* und *Frage beantworten* je mit eigener KI · jede Aufgabe kann ihr **eigenes Modell** haben, auch mit derselben KI wie Main (z. B. Main `translategemma:4b`, Übersetzen `translategemma:12b`) · 🤖 **Automatisch** (nur mit KI als Main): wird bei jedem Foto entschieden – **Entscheidung** ⚡ *Regeln* (Standard, kein KI-Aufruf = spart Leistung: Quiz/Fragen an Fragezeichen, Antwort-Optionen A) B) 1) 2) und Lücken ___) oder 🧠 *Main-KI* (genauer, erkennt auch Witze/Memes, kostet einen KI-Aufruf pro Foto) – normalen Text übersetzt die Main-KI, Witze/Memes → Kontext-KI, Quiz → Frage-KI; liegt sie daneben, Aufgabe auf der Main-Seite / im VR-Panel umstellen – gilt fürs aktuelle + nächste Foto, dann wieder automatisch · ✋ **Manuell**: Aufgabe selbst wählen, jede Aufgabe nimmt fest ihre KI · nichts stellt sich von selbst um · das lokale Bild-LLM denkt bei Quiz erst nach (💡 Sprichwort/Hinweis), dann ➜ Nummer · bei ⚡ *Regeln* ist die Zeile **Main** ausgeblendet (App + VR-Panel) – jede Aufgabe zeigt einfach ihren eigenen Dienst · **✖ Keine** je Aufgabe: keine KI dafür (Übersetzen → normaler Übersetzer wie Lingva, Kontext/Frage → übersprungen, es wird nur übersetzt) – alle Aufgaben auf ✖ Keine + ⚡ Regeln = es wird nie eine KI gefragt
- 🏷 **Letzte KI** unter *Aufgabe* (Main-Seite + VR-Panel): welche KI (mit Modell/Aufgabe) die angezeigte Antwort geschrieben hat – bleibt bis zur nächsten Antwort
- ⚙ **Ohne App** (Optionen → General): Hintergrund-Dienst `viewshot-daemon` (Rust, gleiche OCR-Modelle, gleiche Dienste, gleicher Cache) – startet bei jedem VR-Spiel oder nur bei ausgewählten (systemd-Socket, der Layer weckt ihn), beendet sich nach dem Spiel; ist die App offen, hält er sich raus und die App macht alles wie gewohnt
- 📋 **Kopieren**-Knopf direkt über der Übersetzung · *Erkannter Text* einklappbar (▸, standardmäßig zu)
- 📤 **Ausgabe** (Optionen → General, je an/aus): 📡 **OSC** – jede neue Übersetzung als `/viewshot/translation` (Übersetzung, Original, Quelle) z. B. an `127.0.0.1:9025`, damit ein OSC-DreamChatbox-Plugin sie in die Chatbox schreiben kann · 💬 **VRChat-Chatbox** – direkt in deine eigene Chatbox (`/chatbox/input`, Port 9000, max. 144 Zeichen), ohne extra Chat-Programm · 📄 **Datei** `translation.json` mit denselben Infos (+ `id`, die sich bei jeder Übersetzung ändert, `time`) – klappt auch über den Hintergrund-Dienst
- ↻ **Nochmal senden** (neue Antwort); hängt die KI, wird automatisch neu gesendet (optional, je KI)
- 🕘 **Verlauf** (optional): frühere Übersetzungen, antippen zeigt sie wieder, ⧉ öffnet ihn in einem eigenen Fenster, Auto-Löschen: nur die letzten 5–120 behalten (Standard 30) · ✏ **erkannten Text** selbst korrigieren und neu übersetzen
- ⧉ Übersetzung in ein **eigenes Fenster** ausklinken (in VR: eigenes Panel)
- 🔳 **QR-Codes** im Foto stehen als **anklickbare Links** direkt in der Übersetzung (📋 kopieren)
- 🔗 **QR-Links in VR anklickbar:** Das VR-Panel zeigt bis zu 3 QR-Codes unter der Übersetzung – Link antippen öffnet ihn im Browser auf dem Desktop, andere Codes antippen kopiert ihren Text
- ⬆ **Version & Update:** Die Main-Seite zeigt oben rechts die App-Version, bei einem neuen Release erscheint ein Pfeil (fragt beim Start einmal GitHub, nur nach der Versionsnummer) · 📢 **Hinweise:** wichtige Neuigkeiten (z. B. ein neuer Name) erscheinen einmal als Pop-up – gleichzeitig aus `notice.json` im Repo gelesen · passt der installierte Layer nicht zur App, erscheint ein Hinweis
- 🖥 **Desktop-Screenshot per Taste** (Optionen → Shot, KDE Plasma, optional): wie ein Snipping Tool – Standard **Alt + Y**, Bereich mit Maus oder WayVR-Laser markieren, mit Doppelklick oder Enter bestätigen · KDE fragt beim Einschalten nach der Erlaubnis, *Tastenkürzel ändern* öffnet den KDE-Dialog · geht, solange die App offen ist · Bilder liegen im Foto-Ordner unter `desktop/` und in der Galerie · braucht `spectacle` (der Haken hilft beim Installieren)
- 🌐 **VR-Seitenpanel, sortiert:** Dienst, Sprachen, Aufgabe und *Letzte KI* sind immer sichtbar (*neue Fotos übersetzen* steht in ⚙ → 🌐 Übersetzung); **Entscheidung**, **Rahmen-Geste** und **Desktop-GIF** klappen mit dem **▸ / ▾**-Kasten auf und zu (der Zustand wird gemerkt, auch ohne App)
- 🪟 **Eine Größe für alle VR-Seiten:** Übersetzung, Galerie und Einstellungen sind gleich breit und hoch (⚙ → 🪟 Panel stellt alle zugleich ein). ⚙ **Einstellungen scrollen** (▲ ▼ und eine Leiste – antippen springt), immer nur eine Überschrift offen
- 🎥 **Desktop-GIF (Streamkamera):** Knopf im 🌐 Seitenpanel in VR und auf der Main-Seite – nimmt nach **3 s Countdown** auf, was das Spiel-Fenster zeigt (z. B. die VRChat-Streamkamera, die dich filmt), Hände frei für Gesten; die Rahmen-Geste ist so lange pausiert, das VR-Panel ist nicht im Bild. Dauer über einen **⏱ Timer**-Knopf (öffnet in VR eine Liste): **5 / 10 / 15 s** (⏹ beendet früher) oder **✋** bis ⏹ (höchstens 15 s). 🎞 GIF / 🎬 VID gilt, GIFs nutzen die Converter-Einstellungen und landen in `gif_vid/`. Beim ersten Mal fragt dein Desktop nach dem Fenster (**VRChat** wählen, nicht den ganzen Bildschirm), danach merkt es sich die Wahl – oder einmal über **🖥 Fenster-Setup** auf der Main-Seite (🪟 fragt neu). Geht mit offener App oder nur mit dem Hintergrund-Dienst (der Dienst nimmt jetzt selbst auf, ohne Python). Braucht `gst-plugin-pipewire`, `ffmpeg` und das Bildschirm-Portal deines Desktops (`xdg-desktop-portal-kde` / `-gnome` / `-hyprland` …). Getestet auf KDE Plasma; andere Desktops mit ScreenCast-Portal und PipeWire sollten gehen, sind aber ungetestet (Portale von wlroots/Sway können nur einen ganzen Monitor aufnehmen)
- ⏺ **Aufnahme-Anzeige in VR** (standardmäßig an): eine kleine Zeile im Blickfeld während der Aufnahme – `● 0:04 / 0:10`, bei ♾ `▶▶ 3` vor dem nächsten Stück. Für Rahmen-GIFs/-Videos und das 🎥 Desktop-GIF. Oben rechts / unten rechts / unten links / oben Mitte, *Position bearbeiten* zeigt eine Vorschau in VR, verschieben mit ◀ ▲ ▼ ▶ (⚙ → 📸 Shot → ⏺ in VR oder *Optionen → Shot*)
- 📺 **VR-Spiegel** (*Optionen → VR-Spiegel*): eigenes Fenster mit dem VR-Bild für OBS (Fensteraufnahme), Vollbild per Doppelklick / F11. Ohne die App: `linuxvr-viewshot --mirror`. Linkes / rechtes Auge oder **beide mit dominantem Auge**, Zoom, Höhe, Glätten. Schwarze Ränder vom Spiel (z. B. Cyberpunk VR) werden automatisch abgeschnitten. Schalter **Nur VR-Spiegel**: Rahmen, Panel und alles andere sind in VR aus. Standard 1080p / 60, bis 4K / 120 auf eigenes Risiko. Nur Vulkan-Spiele; Overlays wie WayVR und das ViewShot-Panel sind nicht im Bild
- 🔀 **Zuschauer auf ein Desktop-Fenster umschalten** (*Optionen → VR-Spiegel*): z. B. für Spielmenüs, in OBS bleibt es dieselbe Quelle. Mit fertigem **Knopf für die WayVR-Uhr** (Platz direkt auf deiner Uhr anklicken; andere Designs als Liste) oder `linuxvr-viewshot --mirror-switch`
- 🖼 **Galerie:** gleich große Kacheln mit Größen-Slider, große Ansicht mit ‹ ›, **Kopieren · Teilen · Hochladen & Link kopieren** ([directupload.eu](https://www.directupload.eu/), inkl. Lösch-Link) **· Info · Löschen** (Papierkorb)
- 📁 **Galerie-Ordner** (⚙ in der Galerie): Foto-Ordner + weitere Ordner (z. B. `~/Bilder/VRChat`), je mit *Unterordner einbeziehen* – Desktop- und VR-Galerie, Monats-Trenner. Übersetzt wird nur, was ViewShot fotografiert
- 🏷️ **Bild-Erkennung:** jedes Foto bekommt 📝 Text / 🔳 QR / 🖼 Bild – VRChat-Namensschilder zählen nicht als Text; Galerie danach filtern, Tags unter *Info* ändern
- ☑ **Mehrfach-Auswahl:** Kacheln antippen → alle löschen oder ihren Typ setzen
- 🧹 **Beim Beenden aufräumen** (optional): QR- / Text-Fotos kommen beim Schließen in den Papierkorb
- 🥽 Für den VR-Laser gemacht: große Knöpfe, breite Seitenleiste, das Mausrad verstellt keine Dropdowns aus Versehen · EN / DE / FR

</details>

## 💡 Tipps
- Für ein Spiel abschalten: in Steam Rechtsklick aufs Spiel → **Eigenschaften** → **Startoptionen** und `DISABLE_LINUXVR_VIEWSHOT=1 %command%` eintragen (steht dort schon etwas, `DISABLE_LINUXVR_VIEWSHOT=1` einfach davor setzen)
- Spiel ruckelt mit offenem VR-Spiegel? Manche Spiele (z. B. Portal 2) bremsen, wenn ihr Fenster am PC nicht aktiv ist – einmal ins Spielfenster klicken und den Spiegel auf den zweiten Bildschirm legen
- Zwei-Hand-Waffen (z. B. Shooter in VRChat): **Rahmen-Geste** steht standardmäßig auf **🔫 Auto** – erkennt eine Waffe (Hände hintereinander, Schuss, oder zweite Hand greift später zu) und lässt den Rahmen zu, bis du loslässt. Oder **Aus** (Optionen → Shot → *Erkennung & Tasten*, auch im VR-Panel ⚙)
- Ausgenommene Programme (Standard `wayvr`): Optionen → Shot → *Ausnahmen*
- Log-Datei: `~/.local/state/linuxvr-viewshot/layer.log` · Einstellungen: `~/.config/linuxvr-viewshot/`

## ⚠️ Grenzen
- Der VR-Layer liegt immer in `~/.local` – Steam-/Proton-Spiele (VRChat) laufen im Steam-Container und sehen einen Layer in `/usr` nicht
- Nur Vulkan-Spiele, 8-Bit-Farbformate (RGBA8 / BGRA8)
- Der Trigger-Druck kommt auch im Spiel an

---

## 📷 Screenshots

<table>
  <tr>
    <td width="50%"><img src="assets/screens/viewer_de.png" alt="Große Ansicht in der Galerie"></td>
    <td width="50%"><img src="assets/screens/vr_gallery_de.png" alt="Galerie im VR-Panel"></td>
  </tr>
  <tr>
    <td align="center"><b>Große Ansicht</b> – kopieren, teilen, hochladen, Info, löschen</td>
    <td align="center"><b>🖼 Galerie in VR</b> – nach Monat, Filter, 3–5 Spalten</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/meme_de.png" alt="Meme-Maker im Editor"></td>
    <td width="50%"><img src="assets/screens/vr_gif_de.png" alt="GIF-Aufnahme-Einstellungen in VR"></td>
  </tr>
  <tr>
    <td align="center"><b>🖼 Meme-Maker</b> – Rand-Text, Text aufs GIF, Bilder, Schriften</td>
    <td align="center"><b>🎞 GIF / Video in VR</b> – Endlos-Modus, Stabilisator, schwarze Ränder weg</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/converter_de.png" alt="Converter: Video zu GIF und GIF komprimieren"></td>
    <td width="50%"></td>
  </tr>
  <tr>
    <td align="center"><b>🔄 Converter</b> – Video → GIF, GIFs für Discord komprimieren</td>
    <td></td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screens/lens_station_de.png" alt="Übersetzte Zuganzeige"></td>
    <td width="50%"><img src="assets/screens/lens_club_de.png" alt="Übersetztes Neon-Schild"></td>
  </tr>
  <tr>
    <td align="center"><b>🥽 Overlay</b> – Zuganzeige</td>
    <td align="center"><b>🥽 Overlay</b> – Neon-Schild in einer Club-Welt</td>
  </tr>
</table>

---

## 🗂️ Aufbau
```
install.sh        curl | bash-Installer (installieren / aktualisieren / entfernen)
layer/            OpenXR API layer (Rust) – läuft im VR-Spiel
  src/lib.rs        OpenXR-Hooks (Einstieg) · dispatch.rs: nächste Funktionen in der Kette
  src/bindings.rs   Controller-Eingänge für die Geste (nur an die Profile des Spiels angehängt)
  src/gesture.rs    Geste + Auslöser-Zustandsmaschine (getestet)
  src/frame.rs      Hände → Bildrechteck, Rahmen + Icon-Quads (getestet)
  src/capture.rs    Vulkan-Kopie GPU ↔ RAM
  src/save.rs       Pixel umwandeln + PNG (mit Foto-Typ)
  src/gifrec.rs     🎞 GIF-Aufnahme · vidrec.rs: 🎬 MP4-Aufnahme
  src/hud.rs        ⏺ Aufnahme-Anzeige in VR
  src/overlay.rs    🥽 zeigt Übersetzungs-Overlay und Panel-Bilder
  src/panel.rs      🪟 Panel: Posen-Mathe, Laser-Treffer, Klick/Verschieben/Größe (getestet)
  src/icons.rs      Foto-Typ + Rahmen-Icons
  src/config.rs     layer.json (wird live neu geladen)
daemon/           ⚙ viewshot-daemon (Rust) – Hintergrund-Dienst, wird auch von der App genutzt
  src/app.rs        Hauptschleife: neues Foto / Lens → OCR → übersetzen
  src/ocr.rs        Texterkennung (RapidOCR-Modelle über onnxruntime)
  src/tr/           Übersetzer, KI-CLIs, Ollama-Bild-LLM, Regeln, Verteilung
  src/panel.rs      🪟 VR-Panel in Rust gemalt (tiny-skia + cosmic-text), Klicks über UDP
  src/overlay.rs    🥽 Übersetzung über dem Original
  src/convert.rs    🔄 Converter · editor.rs: ✂ Editor · gifshrink.rs: 🗜 komprimieren
  src/screencast.rs 🎥 Desktop-GIF (ScreenCast-Portal) · stream_rec.rs: Aufnahme
  src/output.rs     📤 OSC / VRChat-Chatbox / translation.json
  contract.json     Texte, Standardwerte, Cache-Schlüssel, Prompts
app/              🦀 Desktop-App (Rust + Slint) – die App, die AUR, AppImage und install.sh ausliefern
  src/              Fenster-Logik, Seiten (Main, Galerie, Converter, Editor, Optionen), Tour, Willkommen
  ui/               Slint-Dateien für Fenster und alle Seiten
  texts/            Texte DE / EN / FR
manifest/         Vorlage fürs OpenXR-Layer-Manifest
packaging/        .desktop-Vorlage, aur/PKGBUILD (+ README-AUR.md)
scripts/          install-layer.sh, build_appimage.sh, fetch_ocr.sh, bump_version.py
docs/             rust-port.md + Code-Notizen
.github/workflows/ cargo test + clippy bei jedem Push
assets/           README-Screenshots
```

## 🙏 Danke
- Inspiriert von **VRHandsFrame**
- Übersetzer geteilt mit [**OSC-DreamChatbox**](https://github.com/yakuda-stack/OSC-DreamChatbox)
- Texterkennung: [RapidOCR](https://github.com/RapidAI/RapidOCR) · Bild-Hosting: [directupload.eu](https://www.directupload.eu/)

## 📄 Lizenz
[GPL-3.0](LICENSE) © Yakuda

> 🤖 **Hinweis zur Transparenz:** Dieses Projekt wird mit Unterstützung von KI-Coding-Assistenten entwickelt (**Claude von Anthropic**).
