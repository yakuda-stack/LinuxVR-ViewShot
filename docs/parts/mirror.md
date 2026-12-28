# 📺 VR-Spiegel / VR mirror

## Deutsch

**Ablauf:** Haken in *Optionen → VR-Spiegel* → die App startet sich selbst ein zweites Mal mit `--mirror`. Dieser Prozess zeigt nur das Spiegel-Fenster und legt einen gemeinsamen Speicher an (`/dev/shm/linuxvr-viewshot-mirror-<uid>`). Der Layer im Spiel schaut alle 0,5 s nach, ob es ihn gibt. Ja → er kopiert Bilder hinein. Fenster zu → der Layer hört auf.

| Datei | Was |
|---|---|
| `layer/src/mirror/mod.rs` | `Mirror`: `wanted` (Fenster offen? nächstes Bild fällig?), `frame` / `draw` (Auge und Größe wählen, GPU-Auftrag), `stop`, `count` (alle 10 s fps + Zeit pro Bild ins `layer.log`). `schedule` hält den Takt, auch wenn das Spiel eine andere Bildrate hat. |
| `layer/src/mirror/view.rs` | Rechnet, welcher Ausschnitt gezeigt wird. `window` = 16:9-Fenster aus den Blickwinkeln, Zoom, Höhe; bei „Beide“ so breit wie beide Augen zusammen. `Smoother` = Glätten. `push` = fertige Zahlen für den Shader; bei Glätten wird die Kamera so weit zurückgeholt, dass nie ein schwarzer Rand entsteht. |
| `layer/src/mirror/gpu.rs` | Vulkan. `frame`: Augenbild(er) in eigene Bilder kopieren → Shader → Puffer im RAM. Wartet **nicht** auf die Grafikkarte; das macht der Thread `viewshot-mirror` (`work`). Sind alle 3 Plätze belegt, fällt ein Bild aus – das Spiel wird nie gebremst. |
| `layer/src/mirror/border.rs` | Schwarzer Rand im Augenbild (z. B. Cyberpunk VR). `measure` = wie breit ist der schwarze Streifen links/rechts (kleines Probebild 256×32)? `Track::update` merkt sich den Wert: nach 3 Bildern abschneiden, erst nach 2 s ohne Streifen wieder zurück. `cut` = Ausschnitt fürs Kopieren. |
| `layer/src/mirror/mirror.comp` / `.spv` | Shader (Quelltext / übersetzt). Dominantes Auge = Hauptbild, am inneren Rand weich ins andere Auge (`inset`, `feather`). Schreibt fertiges RGB. Nach Änderungen neu übersetzen, siehe unten. |
| `layer/src/mirror/shm.rs` | Gemeinsamer Speicher, von Layer **und** App benutzt (`#[path]` in `app/src/mirror.rs`). 3 Bildplätze: Schreiber nimmt nie den Platz, der gerade gelesen wird oder der neueste ist → kein halbes Bild. Lebenszeichen auf beiden Seiten. Nur ein Spiel darf schreiben (`claim`). Bei Änderungen am Aufbau `VERSION` erhöhen. |
| `layer/src/lib.rs` | `try_mirror` (in `end_frame`, vor Rahmen und Panel – die sind also nie im Bild), `mirror_source`. |
| `app/src/mirror.rs` | `spawn` (zweiten Prozess starten), `run` / `show` (Fenster), `read` (Thread: Bilder holen), `quit_with_parent` (App zu → Spiegel zu). Zeichnet immer über die Grafikkarte; geht das nicht, startet er sich mit Software-Zeichnen neu. |
| `app/src/pages/options/mirror.rs`, `app/ui/pages/options_mirror.slint` | Der Tab. Werte in `layer.json`: `mirror_view` (`left` / `right` / `both_left` / `both_right`), `mirror_height`, `mirror_fps`, `mirror_zoom`, `mirror_shift`, `mirror_smooth`. |
| `app/ui/mirror.slint` | Das Fenster: Bild oder Hinweistext. F11 / F / Doppelklick, Esc. |

**Befehl:** `linuxvr-viewshot --mirror` öffnet nur das Fenster. Startet die App den Prozess selbst, setzt sie `VIEWSHOT_MIRROR_CHILD` – nur dann schließt sich das Fenster zusammen mit der App. Strg+C räumt auf (`on_signal` → `quit`). Ist schon eins offen: Exit-Code 3.

**Nur VR-Spiegel:** `mirror_only` in `layer.json`. `LayerConfig::applied` (`layer/src/config.rs`) schaltet beim Laden Geste, Panel, Knopf, Overlay, Aufnahme-Anzeige und Dienst aus – nur im Speicher, die Datei bleibt, wie sie ist. `applied` läuft einmal in `config::get`, darum muss sonst nirgends danach gefragt werden. Laufende GIFs beendet `lib.rs`.

**Warum keine Overlays im Bild sind:** `try_mirror` liest nur die Projektions-Ebene des Spiels. WayVR ist eine eigene Overlay-Session, das ViewShot-Panel kommt erst danach dazu.

**Warum am Übergang kurz etwas versetzt sein kann:** Beide Augen passen nur in einer Entfernung genau zusammen (`SEAM_DEPTH` = 3 m). Sehr nahe Dinge (Hand) liegen am Übergang etwas daneben.

**Schwarzer Rand:** `gpu.rs` kopiert jedes Augenbild zusätzlich ganz klein (`PROBE`) und hängt es hinten an den Puffer. Der Thread `work` misst daraus den Streifen und legt ihn in `Borders` ab. Beim nächsten Bild schneidet `draw` ihn ab: Blickwinkel (`Eye::cropped`) und Bildausschnitt (`border::cut`) werden um denselben Anteil kleiner, der Shader merkt davon nichts. Als Rand zählt nur eine gerade, harte Kante von Schwarz zu hell, höchstens 25 % breit. Ist es zu dunkel zum Messen, bleibt der letzte Wert. Im `layer.log`: „schwarzer Rand, Auge …“.

**Grenzen:** nur Vulkan, nur das 3D-Bild des Spiels (Menüs auf eigener Ebene fehlen), Flatpak-Steam ungetestet (hat evtl. ein eigenes `/dev/shm`).

## 🔀 Umschalten auf ein Desktop-Fenster

**Ablauf:** Knopf in der App oder `linuxvr-viewshot --mirror-switch` schreibt `vr` / `desktop` in `~/.local/state/linuxvr-viewshot/mirror_source.json`. Das Spiegel-Fenster schaut alle 0,1 s hinein. `desktop` → Fenster über das ScreenCast-Portal holen und statt des VR-Bilds zeigen. Bis das erste Desktop-Bild da ist, läuft das VR-Bild weiter. Geht etwas schief, schreibt der Spiegel selbst wieder `vr` und den Grund in die Datei; die App zeigt ihn an.

| Datei | Was |
|---|---|
| `app/src/mirror/switch.rs` | `State` lesen/schreiben, `run` = der Befehl (Exit-Code 4 = Spiegel nicht offen), `lamp` = WayVR-Knopf leuchten lassen (`wayvrctl panel-modify watch btn_viewshot set-sticky-state 1`). |
| `app/src/mirror/desktop.rs` | `Desktop::want` startet/stoppt den Thread, `show` = Portal öffnen, `gst-launch-1.0` starten, Bilder holen. `pipeline` skaliert auf die Spiegel-Größe mit schwarzem Rand, höchstens 60 fps. `fill` liest ein ganzes Bild und merkt spätestens nach 0,1 s, wenn gestoppt wird. `pick` = Fenster neu wählen. |
| `daemon/src/screencast.rs` | `with_token` = eigene Datei fürs gemerkte Fenster (`mirror_token`, das Desktop-GIF behält seins), `pick_again` = immer fragen. |
| `app/src/wayvr.rs` | `Watch::find` = was ist installiert (immer die Uhr **ohne** unseren Knopf, damit Design und Nummern gleich bleiben), `install` / `undo` = ein- und ausbauen, `Found::suggestion` = Vorauswahl. |
| `app/src/wayvr/xml.rs` | `design_of` erkennt das Design an seinen Knöpfen. `buttons` = alle Knöpfe mit Name, Befehl, Icon und Reihe. `Target` = Platz (ersetzen, daneben, über / links / unter der Uhrzeit), `edit` = passender Text vorher/nachher. Kommentare und Vorlagen in der XML zählen nicht. |
| `app/src/wayvr/clock.rs` | Uhrzeit und Zeitzonen fürs Bild, aus `~/.config/wayvr/config.yaml` und `conf.d/` (letzte Datei gewinnt, wie bei WayVR). Gezeigt werden nur die Zonen, die das Design benutzt. Unbekannte Zone = Ortszeit, auch wie bei WayVR. |
| `app/src/pages/options/mirror/source.rs` | Karte „Zuschauer-Bild umschalten“. |
| `app/src/pages/options/mirror/wayvr.rs`, `app/ui/pages/options_mirror_wayvr.slint` | Karte „Knopf in WayVR“: Uhr zum Anklicken (`Watch`) oder Liste (`ButtonList`). `kind` / `index` = gewählter Platz. Wurde die Datei seit dem Anzeigen geändert, wird nicht eingebaut, sondern neu geladen. |

**Standard-Design:** Dafür gibt es keine Datei auf der Platte, es steckt im Programm `wayvr`. `built_in` liest es dort heraus – so passt es zur installierten Version. Danach liegt es als eigene `watch.xml` da; Neuerungen an der Uhr aus WayVR-Updates kommen erst nach „Rückgängig“ wieder an. Ist das Design im Programm nicht lesbar (z. B. WayVR als AppImage), wird nichts geändert.

**Rückgängig:** `~/.config/linuxvr-viewshot/wayvr_button.json` merkt sich den Text vorher/nachher. Nur diese Stelle wird zurückgetauscht, andere Änderungen bleiben. Zusätzlich liegt eine Kopie neben der Datei (`watch.xml.viewshot-backup`).

**Icons:** `app/ui/icons/wayvr/` aus WayVR (GPL-3.0) und Cubees Theme (Material Symbols, Apache 2.0). Ein Knopf mit unbekanntem Icon zeigt „?“.

**Testdateien:** `app/tests/wayvr/standard.xml` (aus WayVR) und `cubee.xml` (aus cubee-cb/linux-vr-compat), beide GPL-3.0.

## English

**Flow:** the checkbox in *Options → VR mirror* starts the app a second time with `--mirror`. That process only shows the mirror window and creates shared memory (`/dev/shm/linuxvr-viewshot-mirror-<uid>`). The layer inside the game checks every 0.5 s whether it exists. Yes → it copies pictures into it. Window closed → the layer stops.

| File | What |
|---|---|
| `layer/src/mirror/mod.rs` | `Mirror`: `wanted` (window open? next picture due?), `frame` / `draw`, `stop`, `count` (fps + time per picture to `layer.log` every 10 s). `schedule` keeps the pace even if the game runs at another rate. |
| `layer/src/mirror/view.rs` | Works out which part is shown: `window` (16:9 from the fields of view, zoom, height), `Smoother`, `push` (numbers for the shader; smoothing never leaves the picture). |
| `layer/src/mirror/gpu.rs` | Vulkan. `frame`: eye image(s) → own images → shader → buffer in RAM. Does **not** wait for the GPU, the thread `viewshot-mirror` (`work`) does. All 3 slots busy → a picture is skipped, the game is never held up. |
| `layer/src/mirror/border.rs` | Black strip in the eye picture (e.g. Cyberpunk VR). `measure` = strip width left/right from a small 256×32 probe picture. `Track::update`: cut after 3 pictures, back only after 2 s without a strip. `cut` = the part that gets copied. |
| `layer/src/mirror/mirror.comp` / `.spv` | Shader source / compiled. Dominant eye = main picture, soft blend into the other eye at the inner edge. |
| `layer/src/mirror/shm.rs` | Shared memory, used by layer **and** app (`#[path]`). 3 slots, no torn pictures, heartbeat on both sides, one writer (`claim`). Raise `VERSION` when the layout changes. |
| `layer/src/lib.rs` | `try_mirror` (in `end_frame`, before frame and panel – they are never in the picture), `mirror_source`. |
| `app/src/mirror.rs` | `spawn`, `run` / `show`, `read` (thread), `quit_with_parent`. Always draws with the GPU, falls back to software. |
| `app/src/pages/options/mirror.rs`, `app/ui/pages/options_mirror.slint`, `app/ui/mirror.slint` | The tab and the window. |

**Command:** `linuxvr-viewshot --mirror` opens just the window. When the app starts it, `VIEWSHOT_MIRROR_CHILD` is set – only then the window closes together with the app. Ctrl+C cleans up. Already open: exit code 3.

**Only the VR mirror:** `mirror_only` in `layer.json`. `LayerConfig::applied` switches gesture, panel, button, overlay, recording display and service off when loading – in memory only, the file stays as it is.

**Why no overlays are in the picture:** `try_mirror` reads only the game's projection layer. WayVR is its own overlay session, the ViewShot panel is added afterwards.

**Black strip:** `gpu.rs` also copies each eye picture very small (`PROBE`) behind the picture in the buffer. The thread `work` measures the strip and stores it in `Borders`; for the next picture `draw` crops the field of view (`Eye::cropped`) and the copied part (`border::cut`) by the same share. Only a straight, hard edge from black to bright counts, up to 25 %. Too dark to measure = the last value stays.

**Limits:** Vulkan only, only the game's 3D picture (menus on their own layer are missing), Flatpak Steam untested (may have its own `/dev/shm`).

## 🔀 Switching to a desktop window

**Flow:** the app or `linuxvr-viewshot --mirror-switch` writes `vr` / `desktop` to `~/.local/state/linuxvr-viewshot/mirror_source.json`; the mirror window checks it every 0.1 s and shows the window from the ScreenCast portal instead of VR. If something fails it writes `vr` and the reason itself.

| File | What |
|---|---|
| `app/src/mirror/switch.rs` | State file, the command (exit code 4 = mirror not open), `lamp` = light up the WayVR button. |
| `app/src/mirror/desktop.rs` | Thread: portal → `gst-launch-1.0` → pictures. `pick` = choose the window. |
| `daemon/src/screencast.rs` | `with_token` (own file for the chosen window), `pick_again`. |
| `app/src/wayvr.rs`, `app/src/wayvr/xml.rs` | Detects the design, lists the buttons, adds and removes ours. The default design is read from the `wayvr` program itself. Undo only swaps back this one spot. |
| `app/src/wayvr/clock.rs` | Time and time zones for the picture, from the WayVR config. |
| `app/src/pages/options/mirror/wayvr.rs`, `app/ui/pages/options_mirror_wayvr.slint` | The card: clickable watch or list. |

## Shader neu übersetzen / rebuild the shader

```bash
glslangValidator -V --target-env vulkan1.0 layer/src/mirror/mirror.comp -o layer/src/mirror/mirror.spv
```
