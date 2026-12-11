"""
core/i18n.py – Übersetzungen DE/EN/FR.

Benutzung:   tr("nav_main")   → "Main"
Neuer Text?  Unten in TEXTS eine Zeile mit "de" und "en" eintragen,
             Französisch in core/i18n_fr.py (fehlt es dort, kommt Englisch).
"""

TEXTS = {
    # Seitenleiste
    "nav_main":        {"de": "Main",            "en": "Main"},
    "nav_gallery":     {"de": "Galerie",         "en": "Gallery"},
    "nav_options":     {"de": "Optionen",        "en": "Options"},
    "nav_convert":     {"de": "Converter",       "en": "Converter"},
    "nav_editor":      {"de": "Editor",          "en": "Editor"},

    # Main
    "status":          {"de": "Status",          "en": "Status"},
    "layer_ok":        {"de": "✔  Layer ist installiert",
                        "en": "✔  Layer is installed"},
    "layer_missing":   {"de": "✘  Layer ist nicht installiert",
                        "en": "✘  Layer is not installed"},
    "install":         {"de": "Installieren",    "en": "Install"},
    "reinstall":       {"de": "Neu bauen & installieren", "en": "Rebuild & install"},
    "installing":      {"de": "Baut … (kann 1–2 Minuten dauern)",
                        "en": "Building … (may take 1–2 minutes)"},
    "install_ok":      {"de": "✔ Fertig – Spiel neu starten, damit der neue Layer geladen wird",
                        "en": "✔ Done – restart the game to load the new layer"},
    "install_failed":  {"de": "✘ Fehlgeschlagen – siehe Ausgabe oben",
                        "en": "✘ Failed – see output above"},
    "layer_legacy":    {"de": "⚠ alte systemweite Kopie – Paket aktualisieren",
                        "en": "⚠ old system-wide copy – update the package"},
    "layer_legacy_tip": {"de": "Eine alte Version des AUR-Pakets hat den Layer in /usr/share/openxr "
                               "registriert. Steam-/Proton-Spiele wie VRChat sehen das nicht, andere "
                               "Programme laden ihn dann doppelt.\nAbhilfe: Paket aktualisieren "
                               "(yay -Syu) oder entfernen (sudo pacman -R linuxvr-viewshot) und hier "
                               "„Installieren“ drücken.",
                         "en": "An old version of the AUR package registered the layer in "
                               "/usr/share/openxr. Steam/Proton games like VRChat can't see it, other "
                               "programs then load it twice.\nFix: update the package (yay -Syu) or "
                               "remove it (sudo pacman -R linuxvr-viewshot) and press “Install” here."},
    "layer_packaged":  {"de": "Installiert über ein Paket (AUR) – „Installieren“ kopiert den Layer "
                              "nach ~/.local, nach Paket-Updates passiert das automatisch.",
                        "en": "Installed from a package (AUR) – “Install” copies the layer to "
                              "~/.local; after package updates this happens automatically."},
    "uninstall":       {"de": "Entfernen",       "en": "Remove"},
    "uninstall_question": {"de": "Den VR-Layer entfernen?\n\nViewShot ist danach in VR aus. Diese App, "
                                 "deine Fotos und Einstellungen bleiben – mit „Installieren“ ist er wieder da.",
                           "en": "Remove the VR layer?\n\nViewShot is then off in VR. This app, your "
                                 "photos and settings stay – “Install” brings it back."},
    "uninstall_ok":    {"de": "✔ Layer entfernt – Spiel neu starten, dann ist ViewShot in VR aus",
                        "en": "✔ Layer removed – restart the game and ViewShot is off in VR"},
    "uninstall_failed": {"de": "✘ Entfernen fehlgeschlagen", "en": "✘ Removing failed"},
    # AppImage: Layer liegt fertig bei und wird nur kopiert
    "layer_outdated":  {"de": "⚠ Der Layer ist veraltet (v{old}, App v{new}) – bitte „{button}“ drücken "
                              "und das Spiel neu starten.",
                        "en": "⚠ The layer is out of date (v{old}, app v{new}) – please press “{button}” "
                              "and restart the game."},
    "layer_old_title": {"de": "Layer veraltet", "en": "Layer out of date"},
    "layer_old_short": {"de": "Veraltet – bitte neu bauen und installieren (Layer v{old}, App v{new})",
                        "en": "Out of date – please rebuild and install (layer v{old}, app v{new})"},
    "layer_old_steps": {"de": "Die App ist neuer als der installierte Layer. Neue Funktionen (z. B. Video, "
                              "Stabilisator) gehen erst, wenn du „{button}“ drückst und danach das VR-Spiel neu startest.",
                        "en": "The app is newer than the installed layer. New features (e.g. video, stabilizer) "
                              "only work after you press “{button}” and then restart the VR game."},
    "layer_old_vr":    {"de": "⚠ Layer veraltet (v{old}, App v{new}) – bitte am PC neu bauen und installieren, "
                              "dann das Spiel neu starten.",
                        "en": "⚠ Layer out of date (v{old}, app v{new}) – please rebuild and install on the PC, "
                              "then restart the game."},
    "app_update_tip":  {"de": "Neue Version v{v} verfügbar – zur Release-Seite",
                        "en": "New version v{v} available – open the release page"},
    "layer_update":    {"de": "Layer aktualisieren", "en": "Update layer"},
    "layer_reinstall": {"de": "Layer neu installieren", "en": "Reinstall layer"},
    "layer_updated":   {"de": "✔ Layer auf v{v} aktualisiert – Spiel neu starten",
                        "en": "✔ Layer updated to v{v} – restart the game"},
    "install_failed_copy": {"de": "✘ Layer konnte nicht nach ~/.local kopiert werden",
                            "en": "✘ Could not copy the layer to ~/.local"},
    "no_script":       {"de": "Install-Skript nicht gefunden", "en": "Install script not found"},
    "photo_count":     {"de": "Fotos: {n}",      "en": "Photos: {n}"},
    "last_photo":      {"de": "Letztes Foto",    "en": "Last photo"},
    "no_photo":        {"de": "Noch kein Foto – mach eins in VR!",
                        "en": "No photo yet – take one in VR!"},
    "chosen_photo":    {"de": "Ausgewähltes Foto", "en": "Selected photo"},
    "pick_file":       {"de": "Bild aus Datei wählen …", "en": "Choose image file …"},
    "pick_gallery":    {"de": "Foto aus der Galerie wählen …", "en": "Choose photo from gallery …"},
    "use_last_photo":  {"de": "Letztes Foto", "en": "Last photo"},
    "image_files":     {"de": "Bilder",          "en": "Images"},
    "pick_photo_title": {"de": "Foto wählen",    "en": "Choose photo"},
    "pick_photo_hint": {"de": "Klick auf ein Foto wählt es aus.",
                        "en": "Click a photo to select it."},
    "cancel":          {"de": "Abbrechen",       "en": "Cancel"},
    "qr_title":        {"de": "QR-Code im Foto", "en": "QR code in photo"},
    "qr_open":         {"de": "Öffnen",          "en": "Open"},
    "howto":           {"de": "So geht's",       "en": "How it works"},
    "howto_1":         {"de": "1.  Grip an beiden Controllern halten (sonst nichts drücken)",
                        "en": "1.  Hold grip on both controllers (don't press anything else)"},
    "howto_2":         {"de": "2.  Hände auseinander → kurzes Vibrieren, roter Rahmen erscheint",
                        "en": "2.  Hands apart → short vibration, red frame appears"},
    "howto_3":         {"de": "3.  Auslöser-Trigger drücken (Standard: rechts) → Foto! Der Rahmen blitzt weiß",
                        "en": "3.  Press the shutter trigger (default: right) → photo! The frame flashes white"},
    "howto_4":         {"de": "4.  Manuell: Typ-Trigger (Standard: links) schaltet das Symbol im Rahmen um – "
                              "🖼 Bild → 📝 Text → 🔳 QR → 📌 Pin → 🔁 Lens. Das Foto bekommt diesen Typ.",
                        "en": "4.  Manual: the type trigger (default: left) switches the icon in the frame – "
                              "🖼 Image → 📝 Text → 🔳 QR → 📌 Pin → 🔁 Lens. The photo gets that type."},
    "howto_4_auto":    {"de": "4.  Typ-Trigger (Standard: links) schaltet das Symbol im Rahmen um: "
                              "🪄 Auto (Foto) → 📌 Pin → 🔁 Lens (Live-Übersetzung).",
                        "en": "4.  The type trigger (default: left) switches the icon in the frame: "
                              "🪄 Auto (photo) → 📌 Pin → 🔁 Lens (live translation)."},
    "howto_5":         {"de": "5.  🔁 Lens + Auslöser → kein Foto, sondern ein blauer Rahmen: der Bereich wird "
                              "alle paar Sekunden neu übersetzt. 📌 Pin: der Rahmen bleibt fest in der Welt stehen – "
                              "schau hinein und der Text darin wird übersetzt. Neuer Rahmen = aus.",
                        "en": "5.  🔁 Lens + shutter → no photo but a blue frame: the area is translated again "
                              "every few seconds. 📌 Pin: the frame stays fixed in the world – look into it and "
                              "the text inside is translated. New frame = off."},
    "open_folder":     {"de": "Foto-Ordner",     "en": "Photo folder"},

    # Galerie
    "refresh":         {"de": "Aktualisieren",   "en": "Refresh"},
    "tile_size":       {"de": "Größe",           "en": "Size"},
    "gallery_hint":    {"de": "Klick zeigt das Foto groß  ·  ← → blättern  ·  Esc zurück",
                        "en": "Click shows the photo large  ·  ← → browse  ·  Esc back"},
    "back":            {"de": "Zurück",          "en": "Back"},
    "open_external":   {"de": "Im Bildbetrachter öffnen", "en": "Open in image viewer"},
    "copy":            {"de": "Kopieren",        "en": "Copy"},
    "share":           {"de": "Teilen",          "en": "Share"},
    "upload":          {"de": "Hochladen & Link kopieren", "en": "Upload & copy link"},
    "uploading":       {"de": "Lädt hoch …",     "en": "Uploading …"},
    "copy_link":       {"de": "Link kopieren",   "en": "Copy link"},
    "info":            {"de": "Info",            "en": "Info"},
    "copied_image":    {"de": "✔ Bild in die Zwischenablage kopiert",
                        "en": "✔ Image copied to clipboard"},
    "copied_link":     {"de": "✔ Link kopiert",  "en": "✔ Link copied"},
    "share_none":      {"de": "Kein Programm gefunden (Discord, Telegram …)",
                        "en": "No app found (Discord, Telegram …)"},
    "share_paste":     {"de": "✔ Bild kopiert – in Discord mit Strg+V einfügen",
                        "en": "✔ Image copied – paste in Discord with Ctrl+V"},
    "share_opened":    {"de": "✔ Geöffnet",      "en": "✔ Opened"},
    "share_failed":    {"de": "✘ Teilen fehlgeschlagen", "en": "✘ Sharing failed"},
    "upload_done":     {"de": "✔ Hochgeladen – Link ist in der Zwischenablage",
                        "en": "✔ Uploaded – link is in the clipboard"},
    "upload_failed":   {"de": "✘ Upload fehlgeschlagen", "en": "✘ Upload failed"},
    "link_view":       {"de": "Link zum Bild",   "en": "Image link"},
    "link_delete":     {"de": "Link zum Löschen", "en": "Delete link"},
    "info_taken":      {"de": "Aufgenommen",     "en": "Taken"},
    "info_resolution": {"de": "Auflösung",       "en": "Resolution"},
    "info_size":       {"de": "Dateigröße",      "en": "File size"},
    "tags_title":      {"de": "Bild-Erkennung",  "en": "Image detection"},
    "tags_hint":       {"de": "Automatisch erkannt – anklicken zum Ändern. "
                              "VRChat-Namensschilder zählen nicht als Text.",
                        "en": "Detected automatically – click to change. "
                              "VRChat nameplates don't count as text."},
    "tag_text":        {"de": "Text",            "en": "Text"},
    "tag_qr":          {"de": "QR-Code",         "en": "QR code"},
    "tag_image":       {"de": "Bild",            "en": "Image"},
    "tag_gif_vid":     {"de": "GIF/VID",         "en": "GIF/VID"},
    "tags_pending":    {"de": "Wird noch erkannt …", "en": "Still detecting …"},
    "tags_auto":       {"de": "Automatisch erkannt", "en": "Detected automatically"},
    "tags_manual":     {"de": "Von Hand geändert", "en": "Changed by hand"},
    "tags_redo":       {"de": "Neu erkennen",    "en": "Detect again"},
    "close":           {"de": "Schließen",       "en": "Close"},
    "detect_auto":     {"de": "🤖  Automatisch erkennen", "en": "🤖  Detect automatically"},
    "detect_manual":   {"de": "✋  Manuell in VR wählen", "en": "✋  Choose manually in VR"},
    "detect_tip":      {"de": "Automatisch: die App erkennt Text / QR / Bild.\n"
                              "Manuell: du wählst den Typ in VR mit dem Typ-Trigger.",
                        "en": "Automatic: the app detects text / QR / image.\n"
                              "Manual: you choose the type in VR with the type trigger."},
    "buttons_title":   {"de": "Erkennung & Tasten", "en": "Detection & buttons"},
    "buttons_hint":    {"de": "Welche Trigger bei offenem Rahmen was tun. Wirkt sofort – "
                              "nur beim ersten Mal Layer neu bauen (Main → Neu bauen).",
                        "en": "What the triggers do while the frame is open. Applies instantly – "
                              "rebuild the layer once (Main → Rebuild)."},
    "gesture_mode":    {"de": "Rahmen-Geste", "en": "Frame gesture"},
    "gesture_on":      {"de": "✅  An", "en": "✅  On"},
    "gesture_auto":    {"de": "🔫  Auto (Waffen-Schutz)", "en": "🔫  Auto (weapon guard)"},
    "gesture_off":     {"de": "⛔  Aus", "en": "⛔  Off"},
    "gesture_short_on":   {"de": "An", "en": "On"},
    "gesture_short_auto": {"de": "🔫 Auto", "en": "🔫 Auto"},
    "gesture_short_off":  {"de": "Aus", "en": "Off"},
    "gesture_hint":    {"de": "🔫 Auto: Hältst du eine Waffe (Hände hintereinander, Schuss, oder zweite Hand "
                              "greift später zu), bleibt der Rahmen zu, bis du einen Grip loslässt. "
                              "Aus: Rahmen geht nie auf.",
                        "en": "🔫 Auto: while you hold a weapon (hands one behind the other, a shot, or the "
                              "second hand grabs later) the frame stays closed until you let go of a grip. "
                              "Off: the frame never opens."},
    "detect_mode":     {"de": "Erkennung",       "en": "Detection"},
    "shutter":         {"de": "Foto auslösen",   "en": "Take photo"},
    "mode_button":     {"de": "Typ wechseln",    "en": "Switch type"},
    "combo_left":      {"de": "Linker Trigger",  "en": "Left trigger"},
    "combo_right":     {"de": "Rechter Trigger", "en": "Right trigger"},
    "combo_both":      {"de": "Beide Trigger gleichzeitig", "en": "Both triggers together"},
    "buttons_auto_note": {"de": "Im Rahmen erscheint ein Symbol: 🪄 Auto (Foto, die App erkennt den Typ) ↔ "
                                "📌 Pin ↔ 🔁 Lens. Auslöser und Typ-Taste können nicht gleich sein.",
                          "en": "An icon appears in the frame: 🪄 Auto (photo, the app detects the type) ↔ "
                                "📌 Pin ↔ 🔁 Lens. Shutter and type button can't be the same."},
    "buttons_manual_note": {"de": "Im Rahmen erscheint ein Symbol: 🖼 / 📝 / 🔳 / 📌 Pin / 🔁 Lens. "
                                  "Auslöser und Typ-Taste können nicht gleich sein.",
                            "en": "An icon appears in the frame: 🖼 / 📝 / 🔳 / 📌 Pin / 🔁 Lens. "
                                  "Shutter and type button can't be the same."},
    "icon_position":   {"de": "Symbol-Position",   "en": "Icon position"},
    "icon_position_hint": {"de": "In welcher Ecke des Rahmens das Typ-Symbol sitzt. Wirkt sofort.",
                           "en": "Which corner of the frame shows the type icon. Applies instantly."},
    "bottom_left":     {"de": "↙ Unten links",     "en": "↙ Bottom left"},
    "bottom_right":    {"de": "↘ Unten rechts",    "en": "↘ Bottom right"},
    "top_left":        {"de": "↖ Oben links",      "en": "↖ Top left"},
    "top_right":       {"de": "↗ Oben rechts",     "en": "↗ Top right"},
    "filter_all":      {"de": "Alle",            "en": "All"},
    "select":          {"de": "Auswählen",       "en": "Select"},
    "select_all":      {"de": "Alle",            "en": "All"},
    "set_type":        {"de": "Typ",             "en": "Type"},
    "type_set":        {"de": "✔ {n} Fotos sind jetzt {tag}", "en": "✔ {n} photos are now {tag}"},
    "selected_count":  {"de": "{n} ausgewählt",  "en": "{n} selected"},
    "delete_many_question": {"de": "{n} Fotos in den Papierkorb verschieben?",
                        "en": "Move {n} photos to the trash?"},
    "deleted_many":    {"de": "✔ {n} Fotos wurden gelöscht (Papierkorb)",
                        "en": "✔ {n} photos were deleted (trash)"},
    "cleanup_title":   {"de": "Beim Beenden aufräumen", "en": "Clean up on exit"},
    "cleanup_hint":    {"de": "Wenn du die App schließt, kommen diese Fotos in den Papierkorb. "
                              "Fotos, die zusätzlich 🖼 Bild getaggt sind, bleiben.",
                        "en": "When you close the app, these photos go to the trash. "
                              "Photos also tagged 🖼 Image are kept."},
    "cleanup_qr":      {"de": "🔳  QR-Code-Fotos löschen", "en": "🔳  Delete QR code photos"},
    "cleanup_text":    {"de": "📝  Text-Fotos löschen", "en": "📝  Delete text photos"},

    # Upload prüfen
    "check_upload":    {"de": "Upload prüfen",   "en": "Check upload"},
    "checking":        {"de": "Prüfe …",         "en": "Checking …"},
    "still_online":    {"de": "✔ Bild ist noch online", "en": "✔ Image is still online"},
    "was_deleted":     {"de": "✔ Bild wurde online gelöscht – Links entfernt",
                        "en": "✔ Image was deleted online – links removed"},
    "check_failed":    {"de": "✘ Prüfen fehlgeschlagen", "en": "✘ Check failed"},

    # Löschen
    "delete":          {"de": "Löschen",         "en": "Delete"},
    "delete_title":    {"de": "Foto löschen?",   "en": "Delete photo?"},
    "delete_question": {"de": "„{name}“ in den Papierkorb verschieben?",
                        "en": "Move “{name}” to the trash?"},
    "deleted":         {"de": "✔ Foto {name} wurde gelöscht (Papierkorb)",
                        "en": "✔ Photo {name} was deleted (trash)"},
    "delete_failed":   {"de": "✘ Löschen fehlgeschlagen", "en": "✘ Delete failed"},
    "yes":             {"de": "Ja",              "en": "Yes"},
    "no":              {"de": "Nein",            "en": "No"},

    # Optionen – Tabs
    "tab_general":     {"de": "General",         "en": "General"},
    "tab_shot":        {"de": "Shot",            "en": "Shot"},
    "tab_vr":          {"de": "VR",              "en": "VR"},
    "community":       {"de": "Community",       "en": "Community"},
    "community_hint":  {"de": "Fragen, Ideen und Fehlermeldungen gerne auf Discord.",
                        "en": "Questions, ideas and bug reports are welcome on Discord."},
    "kofi":            {"de": "Unterstützen auf Ko-fi", "en": "Support on Ko-fi"},
    "about_text":      {"de": "VR-Fotos per Hand-Rahmen-Geste unter Linux (WiVRn / Monado). "
                              "Entwickelt mit Unterstützung von Claude (Anthropic).",
                        "en": "VR photos with a hand-frame gesture on Linux (WiVRn / Monado). "
                              "Developed with the support of Claude (Anthropic)."},
    "reset":           {"de": "Standard",        "en": "Default"},
    "frame_size":      {"de": "Rahmengröße",     "en": "Frame size"},
    "frame_size_hint": {"de": "Wie weit der rote Rahmen von deinen Händen nach innen rückt. "
                              "Wirkt sofort – auch während das Spiel läuft.",
                        "en": "How far the red frame sits inside your hands. "
                              "Applies instantly – even while the game is running."},
    "frame_bigger":    {"de": "größer",          "en": "bigger"},
    "frame_smaller":   {"de": "kleiner",         "en": "smaller"},
    "frame_value":     {"de": "{cm} cm Abstand zu den Händen", "en": "{cm} cm away from your hands"},
    "eye":             {"de": "Auge",            "en": "Eye"},
    "eye_hint":        {"de": "Von welchem Auge aus fotografiert wird. Stell es auf dein "
                              "Führungsauge, wenn der Ausschnitt verschoben wirkt. Das Bild "
                              "selbst kommt immer aus einem Auge (bis 50 % links, darüber "
                              "rechts) – beide mischen gäbe Doppelbilder.",
                        "en": "Which eye the photo is taken from. Set it to your dominant "
                              "eye if the crop looks shifted. The picture itself always comes "
                              "from one eye (up to 50 % left, above that right) – mixing both "
                              "would give double images."},
    "left":            {"de": "Links",           "en": "Left"},
    "right":           {"de": "Rechts",          "en": "Right"},
    "eye_value":       {"de": "Links {left} %  ·  Rechts {right} %   (Bild: {source})",
                        "en": "Left {left} %  ·  Right {right} %   (image: {source})"},
    "excluded":        {"de": "Ausnahmen",       "en": "Exceptions"},
    "excluded_hint":   {"de": "In diesen Programmen ist ViewShot aus (z. B. Overlays). "
                              "Ein Teil des Namens reicht, Groß-/Kleinschreibung egal.",
                        "en": "ViewShot is off in these programs (e.g. overlays). "
                              "Part of the name is enough, case doesn't matter."},
    "excluded_placeholder": {"de": "Programmname, z. B. wlx-overlay-s",
                             "en": "Program name, e.g. wlx-overlay-s"},
    "excluded_restart": {"de": "Gilt ab dem nächsten Start des Programms.",
                         "en": "Applies the next time the program starts."},
    "add":             {"de": "Hinzufügen",      "en": "Add"},
    "remove":          {"de": "Entfernen",       "en": "Remove"},
    "settings_folder": {"de": "Einstellungen",   "en": "Settings"},

    # Übersetzung
    "tab_translation": {"de": "Übersetzung",     "en": "Translation"},
    "tr_service":      {"de": "Übersetzungsdienst", "en": "Translation service"},
    "tr_service_hint": {"de": "Der Text im Foto wird erkannt (OCR) und übersetzt. Fällt der "
                              "gewählte Dienst aus, wird automatisch Lingva bzw. Google benutzt.",
                        "en": "The text in the photo is recognised (OCR) and translated. If the "
                              "chosen service fails, Lingva or Google is used automatically."},
    "tr_m_lingva":     {"de": "Lingva (anonym, kein Key)", "en": "Lingva (anonymous, no key)"},
    "tr_m_google":     {"de": "Google Translate (API-Key optional)",
                        "en": "Google Translate (API key optional)"},
    "tr_m_libre":      {"de": "LibreTranslate lokal (selbst installieren)",
                        "en": "LibreTranslate local (install yourself)"},
    "tr_m_libre_online": {"de": "LibreTranslate online (Key optional)",
                          "en": "LibreTranslate online (key optional)"},
    "tr_m_deepl":      {"de": "DeepL (API-Key nötig)", "en": "DeepL (API key required)"},
    "tr_m_custom":     {"de": "Eigene API (LibreTranslate als Vorlage)",
                        "en": "Custom API (LibreTranslate as template)"},
    "tr_m_llm_claude": {"de": "KI: Claude Code (Opus / Sonnet / Haiku)",
                        "en": "AI: Claude Code (Opus / Sonnet / Haiku)"},
    "tr_m_llm_gemini": {"de": "KI: Gemini CLI", "en": "AI: Gemini CLI"},
    "tr_m_llm_chatgpt": {"de": "KI: ChatGPT (Codex CLI)", "en": "AI: ChatGPT (Codex CLI)"},
    "tr_m_llm_grok":    {"de": "KI: Grok (Grok CLI)", "en": "AI: Grok (Grok CLI)"},
    "tr_m_llm_custom": {"de": "KI: eigener Befehl (z. B. Ollama)",
                        "en": "AI: custom command (e.g. Ollama)"},
    "tr_task":         {"de": "Aufgabe",         "en": "Task"},
    "rec_mode_tip":    {"de": "Auslöser halten nimmt auf: 🎞 GIF oder 🎬 Video (MP4) – klicken zum Umschalten",
                        "en": "Holding the trigger records: 🎞 GIF or 🎬 video (MP4) – click to switch"},
    "tr_last_ai":      {"de": "Letzte KI", "en": "Last AI"},
    "tr_mode_auto":    {"de": "🤖 Auto (Main-KI entscheidet)", "en": "🤖 Auto (main AI decides)"},
    "tr_step_classify": {"de": "{name} schaut, was es ist …", "en": "{name} checks what it is …"},
    "tr_mode_translate": {"de": "🌐 Übersetzen", "en": "🌐 Translate"},
    "tr_mode_explain": {"de": "💡 Kontext erklären", "en": "💡 Explain context"},
    "tr_mode_photo":   {"de": "📷 Nur Foto/GIF", "en": "📷 Only picture/GIF"},
    "tr_photo_only_status": {"de": "📷 Nur Foto/GIF – Übersetzung ist aus, auch bei Lens und Pin",
                             "en": "📷 Only picture/GIF – translation is off, also for Lens and Pin"},
    "tr_mode_answer":  {"de": "❓ Frage beantworten (sonst übersetzen)",
                        "en": "❓ Answer question (else translate)"},
    "tr_model":        {"de": "Modell",          "en": "Model"},
    "tr_model_other":  {"de": "Anderes Modell …", "en": "Other model …"},
    "tr_model_best_translate": {"de": "⭐ Am besten zum Übersetzen", "en": "⭐ Best for translation"},
    "tr_model_good_translate": {"de": "⭐ Gut zum Übersetzen (schnell)",
                                "en": "⭐ Good for translation (fast)"},
    "tr_llm_info":     {"de": "Nutzt das installierte Programm mit deinem Login – kein API-Key in "
                              "dieser App. Einmal auf „Anmelden“ klicken. Dauert ein paar "
                              "Sekunden. Klappt es nicht, übernimmt automatisch Lingva.",
                        "en": "Uses the installed program with your login – no API key in this app. "
                              "Click “Sign in” once. Takes a few seconds. "
                              "If it fails, Lingva takes over automatically."},
    "tr_llm_found":    {"de": "✔ {cmd} ist installiert", "en": "✔ {cmd} is installed"},
    "tr_llm_missing":  {"de": "✘ {cmd} nicht gefunden – installieren:  {hint}",
                        "en": "✘ {cmd} not found – install:  {hint}"},
    "tr_llm_install":  {"de": "Installieren",    "en": "Install"},
    "tr_llm_installing": {"de": "Installiere:  {cmd}  (kann 1–2 Minuten dauern) …",
                          "en": "Installing:  {cmd}  (may take 1–2 minutes) …"},
    "tr_llm_reinstall": {"de": "Neu installieren", "en": "Reinstall"},
    "tr_llm_broken":   {"de": "✘ {cmd} ist installiert, startet aber nicht (npm-Version unvollständig) "
                              "– auf „Neu installieren“ klicken",
                        "en": "✘ {cmd} is installed but doesn't start (incomplete npm version) "
                              "– click “Reinstall”"},
    "tr_llm_install_failed": {"de": "✘ Installieren fehlgeschlagen", "en": "✘ Install failed"},
    "tr_llm_login_btn": {"de": "Anmelden",       "en": "Sign in"},
    "tr_llm_logged_in": {"de": "✔ angemeldet – fertig eingerichtet", "en": "✔ signed in – ready"},
    "tr_llm_not_logged_in": {"de": "✘ noch nicht angemeldet – auf „Anmelden“ klicken",
                             "en": "✘ not signed in yet – click “Sign in”"},
    "tr_llm_login_unknown": {"de": "Anmeldung nicht erkennbar – falls es nicht geht: „Anmelden“ ({cmd})",
                             "en": "Can't tell if signed in – if it fails: “Sign in” ({cmd})"},
    "tr_llm_login_running": {"de": "Terminal ist offen: dort anmelden (öffnet den Browser). "
                                    "Danach das Terminal schließen – hier wird es automatisch erkannt.",
                             "en": "Terminal is open: sign in there (opens the browser). "
                                   "Then close the terminal – it is detected here automatically."},
    "tr_no_terminal":  {"de": "✘ Kein Terminal gefunden – selbst öffnen und  {cmd}  eingeben",
                        "en": "✘ No terminal found – open one and type  {cmd}"},
    "tr_press_enter":  {"de": "Fertig – Enter zum Schließen", "en": "Done – press Enter to close"},
    "tr_npm_missing":  {"de": "npm fehlt – der Knopf installiert es mit ({cmd})",
                        "en": "npm is missing – the button installs it too ({cmd})"},
    "tr_step_ocr":     {"de": "Liest Text im Foto …", "en": "Reading text in the photo …"},
    "tr_step_ocr_wait": {"de": "Liest Text im Foto … (Bild-Erkennung ist gerade noch bei einem "
                               "anderen Foto)",
                         "en": "Reading text in the photo … (image detection is still busy with "
                               "another photo)"},
    "tr_step_retry":   {"de": "{name} hängt – sende neu (Versuch {n}) …",
                        "en": "{name} is stuck – sending again (attempt {n}) …"},
    "tr_retry":        {"de": "Neu senden, wenn länger als", "en": "Send again if it takes longer than"},
    "tr_retry_hint":   {"de": "Hängt die KI, wird bis zu {n}× neu gefragt, danach übernimmt Lingva/Google. "
                              "Aus = warten (max. {max} s).",
                        "en": "If the AI is stuck it is asked again up to {n}×, then Lingva/Google "
                              "takes over. Off = wait (max. {max} s)."},
    "tr_copy_tip":     {"de": "Übersetzung kopieren", "en": "Copy translation"},
    "tr_copied":       {"de": "✔ Übersetzung kopiert", "en": "✔ Translation copied"},
    "history":         {"de": "Verlauf",          "en": "History"},
    "history_hint":    {"de": "Antippen zeigt erkannten Text + Übersetzung (ohne Bild).",
                        "en": "Tap to show recognised text + translation (without image)."},
    "history_clear":   {"de": "Verlauf leeren",   "en": "Clear history"},
    "history_popout":  {"de": "Verlauf in eigenem Fenster öffnen",
                        "en": "Open history in its own window"},
    "history_popped_out": {"de": "Der Verlauf ist in einem eigenen Fenster.",
                           "en": "The history is in its own window."},
    "history_showing": {"de": "🕘 Aus dem Verlauf: {time}  {service}",
                        "en": "🕘 From history: {time}  {service}"},
    "history_option":  {"de": "🕘 Verlauf auf der Main-Seite (Übersetzungen merken)",
                        "en": "🕘 History on the Main page (remember translations)"},
    "history_keep":    {"de": "Nur die letzten behalten:", "en": "Only keep the last:"},
    "history_keep_off": {"de": "Aus", "en": "Off"},
    "history_keep_hint": {"de": "Ältere Einträge werden automatisch gelöscht. Aus = bis zu 200 Einträge.",
                          "en": "Older entries are deleted automatically. Off = up to 200 entries."},
    "ocr_edit_hint":   {"de": "Text hier eintippen oder korrigieren …",
                        "en": "Type or correct the text here …"},
    "ocr_retranslate": {"de": "Korrigierten Text übersetzen", "en": "Translate corrected text"},
    "tr_refresh":      {"de": "Nochmal senden (neue Antwort holen)",
                        "en": "Send again (get a new answer)"},
    "tr_step_service": {"de": "Übersetzt mit {name} …", "en": "Translating with {name} …"},
    "tr_step_partial": {"de": "KI schreibt noch …", "en": "AI is still writing …"},
    "ui_log":          {"de": "App-Log",         "en": "App log"},
    "tr_fallback_once": {"de": "⚠ {failed} ging nicht – diesmal mit {used} übersetzt. {error}",
                         "en": "⚠ {failed} failed – translated with {used} this time. {error}"},
    "tr_no_answer":    {"de": "keine Antwort", "en": "no answer"},
    "tr_llm_custom_info": {"de": "Beliebiges Programm. {prompt} = fertige Übersetzungs-Anweisung "
                                 "mit Text. Außerdem: {text} {source} {target} {model}. Ohne {prompt}/{text} "
                                 "kommt der Prompt über stdin. Die Ausgabe ist die Übersetzung. "
                                 "Modell (auch auf der Main-Seite wählbar): ersetzt {model} bzw. "
                                 "das Modell nach „ollama run“.",
                           "en": "Any program. {prompt} = finished translation instruction incl. "
                                 "text. Also: {text} {source} {target} {model}. Without {prompt}/{text} the "
                                 "prompt goes to stdin. The output is the translation. "
                                 "Model (also selectable on the main page): replaces {model} or "
                                 "the model after “ollama run”."},
    "privacy_local":   {"de": "🔒 Läuft auf deinem PC – der erkannte Text verlässt ihn nicht.",
                        "en": "🔒 Runs on your PC – the recognised text never leaves it."},
    "privacy_cloud":   {"de": "☁ Der erkannte Text (nicht das Foto) wird zum Übersetzen an {service} "
                              "im Internet geschickt.",
                        "en": "☁ The recognised text (not the photo) is sent to {service} "
                              "on the internet for translation."},
    "privacy_custom":  {"de": "ℹ Hängt von deiner Einrichtung ab: lokal (z. B. Ollama, eigener Server) "
                              "oder im Internet. Verschickt wird nur der erkannte Text, nie das Foto.",
                        "en": "ℹ Depends on your setup: local (e.g. Ollama, your own server) or on the "
                              "internet. Only the recognised text is sent, never the photo."},
    "aspect_card":     {"de": "Seitenverhältnis", "en": "Aspect ratio"},
    "aspect_hint":     {"de": "Wie bei einer echten Kamera: Der Rahmen hält immer dieses Format – so "
                              "sehen geteilte Fotos sauberer aus. Er nutzt den Platz zwischen deinen Händen "
                              "so gut es geht und bleibt mittig.",
                        "en": "Like a real camera: the frame always keeps this format – shared photos look "
                              "cleaner. It uses as much of the space between your hands as it can and stays "
                              "centred."},
    "aspect_free":     {"de": "Frei",             "en": "Free"},
    "gif_card":        {"de": "GIF-Aufnahme",     "en": "GIF recording"},
    "gif_stab":        {"de": "Stabilisator", "en": "Stabilizer"},
    "gif_stab_off":    {"de": "Aus", "en": "Off"},
    "gif_stab_smooth": {"de": "Glätten (folgt dem Kopf weich)", "en": "Smooth (follows your head gently)"},
    "gif_stab_lock":   {"de": "Fest (Startposition)", "en": "Locked (start position)"},
    "gif_endless":     {"de": "Endlos-Modus: nach der Höchstlänge nahtlos das nächste GIF",
                        "en": "Endless mode: after the max. length, the next GIF follows seamlessly"},
    "gif_endless_hint": {"de": "Statt nach „Höchstens“ aufzuhören, zählt der Rahmen 3-2-1 herunter (blinkt gelb, "
                               "kurzes Vibrieren) und das nächste GIF schließt ohne Lücke an – für dich läuft es "
                               "einfach weiter, gespeichert wird in Stücken. Ende: Auslöser los (📌 Pin: nochmal "
                               "drücken) oder nach 5 min. Gilt auch fürs 🎥 Desktop-GIF (Dauer ♾).",
                         "en": "Instead of stopping after “At most”, the frame counts down 3-2-1 (blinks yellow, short "
                               "vibration) and the next GIF follows without a gap – for you it just keeps going, it's "
                               "saved in pieces. End: let go of the shutter (📌 Pin: press again) or after 5 min. "
                               "Also for the 🎥 desktop GIF (length ♾)."},
    "gif_video_split": {"de": "🎬 Video auch in Stücke teilen (aus = ein langes Video, bis 5 min)",
                        "en": "🎬 Split videos too (off = one long video, up to 5 min)"},
    "gif_pin_lock":    {"de": "Pin-Aufnahmen fest halten (Kopfdrehen/-neigen wird herausgerechnet)",
                        "en": "Keep Pin recordings locked (turning/tilting your head is cancelled out)"},
    "gif_crop":        {"de": "Schwarze Ränder automatisch wegschneiden (wenn der Rahmen bei 🎯 / 📌 aus dem Blickfeld rutscht)",
                        "en": "Cut off black edges automatically (when the frame slips out of view with 🎯 / 📌)"},
    "gif_stab_hint":   {"de": "Gegen Wackeln bei GIF und Video: Glätten nimmt das Zittern raus, Schwenks bleiben. "
                               "Fest rechnet die Kopfbewegung heraus – das Bild bleibt, wo die Aufnahme begann. "
                               "Läuft direkt bei der Aufnahme, kostet kaum Leistung.",
                        "en": "Against shaking in GIFs and videos: Smooth removes the jitter but keeps pans. "
                              "Locked cancels your head movement – the picture stays where the recording started. "
                              "Runs while recording and costs hardly any performance."},
    "gif_hint":        {"de": "Auslöser im Rahmen gedrückt halten → GIF. Der Rahmen blinkt rot/weiß, "
                              "solange aufgenommen wird; loslassen beendet die Aufnahme. Kurz drücken bleibt "
                              "ein normales Foto. Mit 📌 Pin: der Rahmen bleibt fest in der Welt stehen, "
                              "die Hände sind frei – Ende mit neuem Rahmen, nochmal Auslöser oder nach der Höchstlänge.",
                        "en": "Hold the shutter in the frame → GIF. The frame blinks red/white while "
                              "recording; let go to stop. A short press is still a normal photo. With 📌 Pin: "
                              "the frame stays fixed in the world and your hands are free – stop with a new "
                              "frame, the shutter again or at the max. length."},
    "gif_on":          {"de": "Auslöser halten = GIF aufnehmen", "en": "Hold shutter = record GIF"},
    "gif_max":         {"de": "Höchstens",        "en": "At most"},
    "desktop_shot_card": {"de": "Desktop-Screenshot per Taste", "en": "Desktop screenshot with a key"},
    "desktop_shot_hint": {"de": "Bereich des Desktops markieren, wie mit einem Snipping Tool (KDE Plasma).",
                          "en": "Mark an area of the desktop, like a snipping tool (KDE Plasma)."},
    "desktop_shot_info": {"de": "Tastenkürzel drücken, Bereich mit Maus oder WayVR-Laser markieren und mit Doppelklick "
                                "oder Enter bestätigen. Esc bricht ab. Das geht, solange die App offen ist. Beim "
                                "Einschalten fragt KDE nach der Erlaubnis. Die Bilder liegen im Foto-Ordner unter "
                                "desktop/ und werden nicht automatisch übersetzt.\n\n"
                                "Im Terminal: Fehlt ein Paket, öffnet der Haken unter Arch ein Terminal und installiert "
                                "es mit pacman. sudo fragt dort nach deinem Passwort. Auf anderen Systemen zeigt die "
                                "App nur den Befehl an.\n\nDie Befehle für dein System:\n{commands}",
                          "en": "Press the shortcut, mark an area with the mouse or the WayVR laser and confirm with a "
                                "double click or Enter. Esc cancels. This works while the app is open. KDE asks for "
                                "permission when you turn it on. Pictures go to desktop/ in the photo folder and are "
                                "not translated automatically.\n\n"
                                "In the terminal: If a package is missing, on Arch the box opens a terminal and installs "
                                "it with pacman. sudo asks for your password there. Other systems only get the "
                                "command shown.\n\nThe commands for your system:\n{commands}"},
    "desktop_shot_on":   {"de": "Bereich des Desktops per Tastenkürzel fotografieren",
                          "en": "Capture a desktop area with a shortcut"},
    "desktop_shot_key":  {"de": "Tastenkürzel: {shortcut}", "en": "Shortcut: {shortcut}"},
    "desktop_shot_change": {"de": "Tastenkürzel ändern", "en": "Change shortcut"},
    "desktop_shot_desc": {"de": "Desktop-Screenshot", "en": "Desktop screenshot"},
    "desktop_shot_saved": {"de": "✔ Gespeichert: {path}", "en": "✔ Saved: {path}"},
    "desktop_shot_cancelled": {"de": "KDE hat das Tastenkürzel nicht freigegeben.",
                               "en": "KDE did not allow the shortcut."},
    "desktop_shot_no_portal": {"de": "Das Tastenkürzel-Portal von KDE antwortet nicht (xdg-desktop-portal-kde).",
                               "en": "KDE's shortcut portal is not responding (xdg-desktop-portal-kde)."},
    "desktop_shot_old_portal": {"de": "Dein Plasma kann das hier noch nicht – ändere es in den "
                                      "Systemeinstellungen unter Kurzbefehle.",
                                "en": "Your Plasma can't do this from here yet – change it in System Settings "
                                      "under Shortcuts."},
    "desktop_shot_failed": {"de": "Screenshot fehlgeschlagen – siehe Log.", "en": "Screenshot failed – see the log."},
    "desktop_shot_install_again": {"de": "Nach der Installation den Haken nochmal setzen.",
                                   "en": "After the installation, tick the box again."},
    "desktop_shot_install_text": {"de": "Dafür fehlt noch: {packages}\n\nInstallieren mit:\n{commands}\n\n"
                                        "Danach den Haken nochmal setzen.",
                                  "en": "This still needs: {packages}\n\nInstall it with:\n{commands}\n\n"
                                        "Then tick the box again."},
    # 🎥 Desktop-GIF (Streamkamera) – core/stream_cam.py
    "stream_start":    {"de": "Desktop-GIF aufnehmen", "en": "Record desktop GIF"},
    "stream_title":    {"de": "Desktop-GIF (Streamkamera)", "en": "Desktop GIF (stream camera)"},
    "stream_go":       {"de": "Start", "en": "Start"},
    "stream_prepare":  {"de": "Fenster wählen …", "en": "Choosing window …"},
    "stream_saving":   {"de": "Speichert …", "en": "Saving …"},
    "stream_hint":     {"de": "Nimmt auf, was die Streamkamera bzw. das Spiel-Fenster zeigt. 3 s Countdown, "
                              "Hände frei für Gesten.",
                        "en": "Records what the stream camera / game window shows. 3 s countdown, "
                              "hands free for gestures."},
    "stream_limit":    {"de": "Dauer", "en": "Length"},
    "stream_timer":    {"de": "Timer", "en": "Timer"},
    "stream_opt_manual": {"de": "✋  Manuell (bis ⏹, höchstens 15 s)", "en": "✋  Manual (until ⏹, max. 15 s)"},
    "stream_opt_endless": {"de": "♾  Endlos (bis ⏹, in Stücken)", "en": "♾  Endless (until ⏹, in pieces)"},
    "stream_tip":      {"de": "🎥 Nimmt auf, was die Streamkamera bzw. das Spiel-Fenster zeigt – nach 3 s Countdown, "
                              "Rahmen-Geste ist so lange pausiert. ⏹ beendet früher.\n"
                              "Dauer: 5 / 10 / 15 s oder ✋ bis ⏹ (höchstens 15 s), mit Endlos-Modus auch ♾ (bis 5 min, in Stücken). "
                              "🎞 GIF / 🎬 VID gilt auch hier, "
                              "GIFs nutzen die Converter-Einstellungen.\n"
                              "Beim ersten Mal fragt dein Desktop, welches Fenster – danach merkt es sich die Wahl.",
                        "en": "🎥 Records what the stream camera / game window shows – after a 3 s countdown, the frame "
                              "gesture is paused meanwhile. ⏹ stops early.\n"
                              "Length: 5 / 10 / 15 s or ✋ until ⏹ (max. 15 s), with endless mode also ♾ (up to 5 min, in pieces). "
                              "🎞 GIF / 🎬 VID applies here too, "
                              "GIFs use the Converter settings.\n"
                              "The first time your desktop asks which window – after that it remembers."},
    "stream_pick_hint": {"de": "👀 Schau auf deinen Desktop: Im Auswahl-Fenster VRChat (das Spiel-Fenster) wählen – nicht "
                               "den ganzen Bildschirm, sonst sind Ränder und Taskleiste mit drin.",
                         "en": "👀 Look at your desktop: in the selection window pick VRChat (the game window) – not the "
                               "whole screen, or the edges and taskbar end up in it too."},
    "stream_no_app":   {"de": "Die ViewShot-App einmal öffnen – danach geht das Desktop-GIF auch ohne sie.",
                        "en": "Open the ViewShot app once – after that the desktop GIF works without it too."},
    "stream_look_desktop": {"de": "Desktop: VRChat wählen", "en": "Desktop: pick VRChat"},
    "stream_setup":    {"de": "Fenster-Setup", "en": "Window setup"},
    "stream_setup_tip": {"de": "🎥 Desktop-GIF einrichten: dein Desktop fragt einmal, welches Fenster aufgenommen wird – VRChat "
                               "wählen, nicht den ganzen Bildschirm. Danach kurzer Test (1 s, wird nicht gespeichert).",
                         "en": "🎥 Set up the desktop GIF: your desktop asks once which window to record – pick VRChat, not the "
                               "whole screen. Then a short test (1 s, not saved)."},
    "stream_setup_check": {"de": "Prüfe …", "en": "Checking …"},
    "stream_setup_done": {"de": "✔ Fenster-Setup fertig – das Fenster ist gemerkt", "en": "✔ Window setup done – the window is remembered"},
    "stream_setup_needed": {"de": "Kein Fenster gewählt – 🖥 Fenster-Setup auf der Main-Seite oder nochmal starten und VRChat wählen.",
                            "en": "No window picked – 🖥 window setup on the main page, or start again and pick VRChat."},
    "stream_rechoose": {"de": "Nächste Aufnahme fragt wieder, welches Fenster",
                        "en": "Next recording asks again which window"},
    "stream_forgot":   {"de": "✔ Nächste Aufnahme fragt nach dem Fenster", "en": "✔ Next recording asks for the window"},
    "stream_saved":    {"de": "✔ Gespeichert: {name}", "en": "✔ Saved: {name}"},
    "stream_saved_parts": {"de": "✔ {n} Stücke gespeichert ({name} …)", "en": "✔ {n} pieces saved ({name} …)"},
    "stream_missing":  {"de": "Fehlt noch: {packages}", "en": "Still missing: {packages}"},
    "stream_no_portal": {"de": "Das Bildschirm-Portal antwortet nicht (xdg-desktop-portal-… für deinen Desktop, PipeWire?).",
                         "en": "The screen portal doesn't answer (xdg-desktop-portal-… for your desktop, PipeWire?)."},
    "stream_failed":   {"de": "Aufnahme fehlgeschlagen: {error}", "en": "Recording failed: {error}"},
    "gif_note":        {"de": "Ist das an, wird ein Foto erst beim Loslassen gemacht (sonst sofort beim "
                              "Drücken). GIFs landen in der Galerie, werden aber nicht übersetzt.",
                        "en": "When on, a photo is taken when you let go (otherwise right when you press). "
                              "GIFs go to the gallery but aren't translated."},
    # 🗜 GIF komprimieren (Desktop-Galerie)
    "gif_compress":        {"de": "🗜  Komprimieren", "en": "🗜  Compress"},
    "gif_compress_backup": {"de": "🗜  Komprimieren + Backup", "en": "🗜  Compress + backup"},
    "gif_compress_title":  {"de": "GIF komprimieren", "en": "Compress GIF"},
    "gif_compress_question": {"de": "{name} ist {mb} MB groß.\n\nAuf unter 10 MB verkleinern, damit Discord es "
                                    "annimmt? Dafür werden weniger Bilder pro Sekunde und/oder ein kleineres Bild "
                                    "genommen – die Länge bleibt gleich.\n\nMit Backup bleibt das Original im "
                                    "Ordner „backup“ im Foto-Ordner (nicht in der Galerie).",
                              "en": "{name} is {mb} MB.\n\nShrink it below 10 MB so Discord accepts it? This uses "
                                    "fewer frames per second and/or a smaller picture – the length stays the same."
                                    "\n\nWith backup the original is kept in the “backup” folder inside the photo "
                                    "folder (not shown in the gallery)."},
    "gif_compressing":     {"de": "Komprimiere …", "en": "Compressing …"},
    "gif_compressed":      {"de": "✔ Komprimiert: {old} → {new} MB ({w}×{h}, {fps} Bilder/s)",
                            "en": "✔ Compressed: {old} → {new} MB ({w}×{h}, {fps} fps)"},
    "gif_backup_saved":    {"de": "Original im Ordner „backup“", "en": "original in the “backup” folder"},
    "gif_small_enough":    {"de": "✔ Schon unter 10 MB ({mb} MB) – Discord nimmt es so",
                            "en": "✔ Already below 10 MB ({mb} MB) – Discord takes it as it is"},
    "gif_compress_failed": {"de": "Komprimieren fehlgeschlagen", "en": "Compressing failed"},
    "gif_no_tool":         {"de": "Hintergrund-Dienst fehlt – einmal 🔧 Installieren / Neu bauen",
                            "en": "Background service missing – press 🔧 Install / Rebuild once"},
    "out_card":        {"de": "Ausgabe (OSC / Datei)", "en": "Output (OSC / file)"},
    "out_hint":        {"de": "Jede neue Übersetzung zusätzlich weitergeben – z. B. an ein Plugin in "
                              "OSC-DreamChatbox, das sie in die Chatbox schreibt. Beides geht einzeln oder "
                              "zusammen. Klappt auch, wenn nur der Hintergrund-Dienst läuft.",
                        "en": "Also pass on every new translation – e.g. to a plugin in OSC-DreamChatbox that "
                              "puts it into the chatbox. Use either one or both. Also works when only the "
                              "background service is running."},
    "out_osc":         {"de": "📡 Per OSC senden", "en": "📡 Send via OSC"},
    "out_osc_host":    {"de": "Adresse",          "en": "Host"},
    "out_osc_port":    {"de": "Port",             "en": "Port"},
    "out_osc_note":    {"de": "Nachricht {address} mit 3 Texten: Übersetzung, Originaltext, Quelle "
                              "(photo / lens). Nicht Port 9000 nehmen – der gehört VRChat.",
                        "en": "Message {address} with 3 strings: translation, original text, source "
                              "(photo / lens). Don't use port 9000 – that's VRChat's."},
    "out_file":        {"de": "📄 In Datei schreiben (JSON, immer nur die letzte Übersetzung)",
                        "en": "📄 Write to a file (JSON, always just the latest translation)"},
    "out_file_note":   {"de": "Gleiche Infos wie bei OSC: translation, original, source – dazu id (neu bei jeder "
                              "Übersetzung, auch bei gleichem Text) und time. Ein Plugin muss nur schauen, ob sich "
                              "die id geändert hat.",
                        "en": "Same info as OSC: translation, original, source – plus id (new for every translation, "
                              "even with the same text) and time. A plugin just checks whether the id changed."},
    "out_test":        {"de": "Test senden",      "en": "Send test"},
    "out_test_text":   {"de": "ViewShot-Test ✔",  "en": "ViewShot test ✔"},
    "out_test_ok":     {"de": "Gesendet",         "en": "Sent"},
    "out_test_off":    {"de": "Erst OSC oder Textdatei einschalten.",
                        "en": "Turn on OSC or the text file first."},
    "live_card":       {"de": "Lens (Live-Übersetzung)", "en": "Lens (live translation)"},
    "live_hint":       {"de": "Im Rahmen mit der Typ-Taste auf 🔁 Lens schalten, dann Auslöser: statt eines "
                              "Fotos wird der Bereich immer wieder fotografiert und übersetzt – z. B. für Welten "
                              "mit viel wechselndem Text. Ein blauer Rahmen zeigt ihn (bleibt vor deinem Kopf).",
                        "en": "In the frame, switch to 🔁 Lens with the type button, then press the shutter: "
                              "instead of a photo the area is photographed and translated again and again – "
                              "e.g. for worlds with lots of changing text. A blue frame shows it "
                              "(stays in front of your head)."},
    "live_every":      {"de": "Alle",             "en": "Every"},
    "live_seconds":    {"de": "{s} s",            "en": "{s} s"},
    "live_note":       {"de": "Beenden: neuen Rahmen aufziehen. Lens-Bilder landen nicht in der Galerie. "
                              "Gleicher Text wird nicht nochmal übersetzt. Am schnellsten mit LibreTranslate – "
                              "kurze Abstände + KI-Dienste = viele Anfragen.",
                        "en": "Stop: open a new frame. Lens pictures don't go to the gallery. Unchanged text "
                              "isn't translated again. Fastest with LibreTranslate – short intervals + AI "
                              "services = many requests."},
    "live_title":      {"de": "Lens",             "en": "Lens"},
    "live_status":     {"de": "Lens",             "en": "Lens"},
    "tr_m_llm_vision": {"de": "🖼 Lokales Bild-LLM (Ollama)", "en": "🖼 Local image LLM (Ollama)"},
    "tr_vision_info":  {"de": "Läuft auf deinem PC und bekommt das FOTO mit: liest schräge oder kleine "
                              "Schrift, bessert Fehler der Texterkennung aus und findet Text, den sie "
                              "übersehen hat. Braucht Ollama – NVIDIA: sudo pacman -S ollama-cuda · "
                              "AMD: ollama-rocm · dann systemctl enable --now ollama. Tipp: das Modell "
                              "teilt sich die Grafikkarte mit VR – kleine Modelle (3–7B) nehmen.",
                        "en": "Runs on your PC and gets the PHOTO too: reads tilted or small text, fixes "
                              "text recognition mistakes and finds text it missed. Needs Ollama – NVIDIA: "
                              "sudo pacman -S ollama-cuda · AMD: ollama-rocm · then systemctl enable --now "
                              "ollama. Tip: the model shares the graphics card with VR – use small models (3–7B)."},
    "tr_vision_install": {"de": "Ollama installieren", "en": "Install Ollama"},
    "tr_vision_installing": {"de": "⏳ Installation läuft im Terminal (Passwort dort eingeben) – danach 🔄 Prüfen",
                             "en": "⏳ Installing in the terminal (enter your password there) – then 🔄 Check"},
    "tr_vision_install_manual": {"de": "Kein Terminal gefunden – selbst ausführen: {cmd}",
                                 "en": "No terminal found – run it yourself: {cmd}"},
    "tr_vision_check": {"de": "Prüfen",           "en": "Check"},
    "tr_vision_pull":  {"de": "Modell laden",     "en": "Download model"},
    "tr_vision_ok":    {"de": "✔ Ollama läuft · {n} Bild-Modell(e): {models}",
                        "en": "✔ Ollama is running · {n} image model(s): {models}"},
    "tr_vision_no_model": {"de": "⚠ Ollama läuft, aber noch kein Bild-Modell – Modell wählen und "
                                 "📥 Modell laden",
                           "en": "⚠ Ollama is running but has no image model yet – pick one and "
                                 "📥 Download model"},
    "tr_vision_off":   {"de": "✘ Ollama nicht erreichbar ({url}) – installiert und gestartet? "
                              "systemctl enable --now ollama",
                        "en": "✘ Ollama not reachable ({url}) – installed and started? "
                              "systemctl enable --now ollama"},
    "tr_vision_pull_manual": {"de": "Kein Terminal/Ollama gefunden – selbst ausführen: ollama pull {model}",
                              "en": "No terminal/Ollama found – run it yourself: ollama pull {model}"},
    "tr_vision_keep":  {"de": "Grafikspeicher leeren nach", "en": "Free graphics memory after"},
    "vr_keep_group":   {"de": "KI-Grafikspeicher", "en": "AI graphics memory"},
    "tr_vision_keep_0": {"de": "Sofort (spart am meisten, lädt jedes Mal neu)",
                         "en": "Right away (saves the most, loads again every time)"},
    "tr_vision_keep_30s": {"de": "30 s (VR bekommt den Speicher schnell zurück)",
                           "en": "30 s (VR gets the memory back quickly)"},
    "tr_vision_keep_2m": {"de": "2 min", "en": "2 min"},
    "tr_vision_keep_5m": {"de": "5 min", "en": "5 min"},
    "tr_vision_keep_10m": {"de": "10 min", "en": "10 min"},
    "tr_vision_keep_30m": {"de": "30 min", "en": "30 min"},
    "tr_vision_keep_hint": {"de": "Nach der letzten Anfrage bleibt das Ollama-Modell so lange im Grafikspeicher – "
                                  "kürzer = VR bekommt den Speicher schneller zurück, länger = nächste Antwort schneller. "
                                  "Rechnen tut es nur, während es antwortet.",
                            "en": "After the last request the Ollama model stays in graphics memory this long – "
                                  "shorter = VR gets the memory back sooner, longer = next answer is faster. "
                                  "It only computes while answering."},
    "tr_vision_keep_forever1": {"de": "Nie (schnellste Antwort)", "en": "Never (fastest answer)"},
    "tr_vision_url":   {"de": "Adresse",          "en": "Address"},
    "panel_card":      {"de": "Übersetzungs-Panel in VR", "en": "Translation panel in VR"},
    "panel_hint":      {"de": "Ein Fenster in VR: oben das Foto mit Nummern ①②③ auf den Textzeilen, darunter "
                              "die Übersetzungen 1, 2, 3 – dazu Dienst, Aufgabe und Sprachen per Laser. "
                              "Zeig mit dem Controller drauf und drück den Trigger (einmal Layer neu bauen).",
                        "en": "A window in VR: the photo with numbers ①②③ on the text lines on top, the "
                              "translations 1, 2, 3 below – plus service, task and languages via laser. "
                              "Point at it with the controller and press the trigger (rebuild the layer once)."},
    "panel_on":        {"de": "🪟 Panel in VR anzeigen", "en": "🪟 Show panel in VR"},
    "panel_anchor":    {"de": "Hängt an",         "en": "Attached to"},
    "panel_anchor_left": {"de": "🤚 Linke Hand",   "en": "🤚 Left hand"},
    "panel_anchor_right": {"de": "✋ Rechte Hand", "en": "✋ Right hand"},
    "panel_anchor_head": {"de": "👤 Kopf (wandert mit)", "en": "👤 Head (follows you)"},
    "panel_anchor_world": {"de": "🌍 Welt (bleibt im Raum)", "en": "🌍 World (stays in the room)"},
    "panel_edit_mode": {"de": "✥ Bearbeiten (Position + Größe ändern)", "en": "✥ Edit (move + resize)"},
    "panel_edit_hint": {"de": "Im Bearbeiten-Modus hat das Panel einen gelben Rand: Laser drauf + Grip halten = "
                              "verschieben · Ecke unten rechts (leuchtet) + Trigger halten = Breite, Ecke oben links = Höhe. "
                              "Geht auch im Panel selbst (✥). Grip/Trigger kommen trotzdem im Spiel an.",
                        "en": "In edit mode the panel has a yellow border: laser on it + hold grip = move · laser "
                              "on the bottom right corner (lights up) + hold trigger = width, top left corner = height. Also works "
                              "inside the panel (✥). Grip/trigger still reach the game."},
    "panel_opacity":   {"de": "Deckkraft",        "en": "Opacity"},
    "panel_edit_help": {"de": "Panel und 🔘 Knopf je einzeln: Laser drauf + Grip = verschieben/drehen · "
                              "Ecke unten rechts + Trigger = Größe · Panel: Ecke oben links + Trigger = Höhe · ⟲ = zurücksetzen",
                        "en": "Panel and 🔘 button each on their own: laser on it + grip = move/rotate · "
                              "bottom right corner + trigger = size · panel: top left corner + trigger = height · ⟲ = reset"},
    "panel_settings":  {"de": "Einstellungen", "en": "Settings"},
    "vr_tab_shot":     {"de": "📸 Shot", "en": "📸 Shot"},
    "vr_tab_vr":       {"de": "🥽 VR", "en": "🥽 VR"},
    "vr_tab_tr":       {"de": "🌐 Übersetzung", "en": "🌐 Translation"},
    "vr_tr_services":  {"de": "Dienste", "en": "Services"},
    "vr_tr_languages": {"de": "Sprachen", "en": "Languages"},
    "vr_tr_route_noai": {"de": "Nur ✋ Manuell – Main ist keine KI", "en": "Only ✋ Manual – main is not an AI"},
    "vr_tr_auto_short": {"de": "Neue Fotos übersetzen", "en": "Translate new photos"},
    "vr_keep_short_0": {"de": "Sofort", "en": "Right away"},
    "vr_keep_short_forever1": {"de": "Nie", "en": "Never"},
    "tr_classify_short_rules": {"de": "⚡ Regeln", "en": "⚡ Rules"},
    "tr_classify_short_ai": {"de": "🧠 Main-KI", "en": "🧠 Main AI"},
    "vr_overlay_short": {"de": "🥽 Overlay", "en": "🥽 Overlay"},
    "vr_gallery_filter": {"de": "Filter", "en": "Filter"},
    "vr_gallery_cols": {"de": "Spalten", "en": "Columns"},
    "vr_gif_hold":     {"de": "Auslöser halten = GIF/VID", "en": "Hold shutter = GIF/VID"},
    "gif_stab_short_off": {"de": "Aus", "en": "Off"},
    "gif_stab_short_smooth": {"de": "Glätten", "en": "Smooth"},
    "gif_stab_short_lock": {"de": "Fest", "en": "Locked"},
    "hud_card":        {"de": "Aufnahme-Anzeige", "en": "Recording display"},
    "vr_hud_on":       {"de": "⏺ Anzeige im Blickfeld", "en": "⏺ Show in your view"},
    "hud_pos_top_right": {"de": "↗ Oben rechts", "en": "↗ Top right"},
    "hud_pos_bottom_right": {"de": "↘ Unten rechts", "en": "↘ Bottom right"},
    "hud_pos_bottom_left": {"de": "↙ Unten links", "en": "↙ Bottom left"},
    "hud_pos_top_center": {"de": "⬆ Oben Mitte", "en": "⬆ Top centre"},
    "vr_hud_edit":     {"de": "Position bearbeiten (Vorschau)", "en": "Edit position (preview)"},
    "vr_hud_hint":     {"de": "Zeigt beim GIF/Video und 🎥 Desktop-GIF, wie lange schon aufgenommen wird (♾: ▶▶ 3-2-1 "
                              "vor dem nächsten Stück). Bearbeiten an → Vorschau in VR, mit ◀ ▲ ▼ ▶ schieben, "
                              "⟲ = zurück auf die Ecke, dann ✔ ausschalten.",
                        "en": "Shows how long a GIF/video or 🎥 desktop GIF has been recording (♾: ▶▶ 3-2-1 before the "
                              "next piece). Edit on → preview in VR, move with ◀ ▲ ▼ ▶, ⟲ = back to the corner, "
                              "then switch ✔ off."},
    "vr_gif_endless":  {"de": "♾ Endlos-Modus", "en": "♾ Endless mode"},
    "vr_gif_endless_hint": {"de": "Nach „Höchstens“: 3-2-1, dann nahtlos das nächste GIF · bis 5 min",
                            "en": "After “At most”: 3-2-1, then the next GIF seamlessly · up to 5 min"},
    "vr_video_split":  {"de": "♾ 🎬 Video auch in Stücke teilen", "en": "♾ 🎬 Split videos too"},
    "vr_pin_lock":     {"de": "📌 Pin-Aufnahmen fest halten", "en": "📌 Keep Pin recordings locked"},
    "vr_gif_crop":     {"de": "✂ Schwarze Ränder wegschneiden", "en": "✂ Cut off black edges"},
    "vr_frame_value":  {"de": "{v} cm Abstand zu den Händen", "en": "{v} cm gap to your hands"},
    "vr_eye_value":    {"de": "👁 Links {inv} %  ·  Rechts {v} %", "en": "👁 Left {inv} %  ·  Right {v} %"},
    "vr_excluded_hint": {"de": "Antippen = entfernen · Hinzufügen geht in der Desktop-App",
                         "en": "Tap = remove · adding works in the desktop app"},
    "vr_excluded_empty": {"de": "Keine Ausnahmen", "en": "No exceptions"},
    "vr_panel_group":  {"de": "Panel", "en": "Panel"},
    "vr_lens_group":   {"de": "🔁 Lens", "en": "🔁 Lens"},
    "vr_live_value":   {"de": "Alle {v} s neu übersetzen", "en": "Translate again every {v} s"},
    "vr_delete_sure":  {"de": "Wirklich löschen?", "en": "Really delete?"},
    "month_1": {"de": "Januar", "en": "January"},
    "month_2": {"de": "Februar", "en": "February"},
    "month_3": {"de": "März", "en": "March"},
    "month_4": {"de": "April", "en": "April"},
    "month_5": {"de": "Mai", "en": "May"},
    "month_6": {"de": "Juni", "en": "June"},
    "month_7": {"de": "Juli", "en": "July"},
    "month_8": {"de": "August", "en": "August"},
    "month_9": {"de": "September", "en": "September"},
    "month_10": {"de": "Oktober", "en": "October"},
    "month_11": {"de": "November", "en": "November"},
    "month_12": {"de": "Dezember", "en": "December"},
    "gallery_folders": {"de": "Galerie-Ordner", "en": "Gallery folders"},
    "gallery_folders_hint": {"de": "Diese Ordner zeigt die Galerie (Desktop + VR). Übersetzt wird nur, was ViewShot fotografiert.",
                             "en": "The gallery (desktop + VR) shows these folders. Only photos taken by ViewShot are translated."},
    "gallery_subfolders": {"de": "Unterordner einbeziehen", "en": "Include subfolders"},
    "gallery_add_folder": {"de": "Ordner hinzufügen …", "en": "Add folder …"},
    "gallery_change_folder": {"de": "Ändern …", "en": "Change …"},
    "gallery_remove_folder": {"de": "Entfernen", "en": "Remove"},
    "gallery_main_folder": {"de": "Foto-Ordner (ViewShot)", "en": "Photo folder (ViewShot)"},
    "gallery_settings": {"de": "Galerie-Ordner einstellen", "en": "Gallery folder settings"},
    "upload_copy_link": {"de": "Hochladen + Link", "en": "Upload + link"},
    "vr_copied_image": {"de": "✔ Bild kopiert", "en": "✔ Image copied"},
    "vr_link_copied":  {"de": "✔ Link kopiert", "en": "✔ Link copied"},
    "vr_uploading":    {"de": "⏳ Wird hochgeladen …", "en": "⏳ Uploading …"},
    "vr_upload_failed": {"de": "✘ Hochladen fehlgeschlagen", "en": "✘ Upload failed"},
    "vr_shared_paste": {"de": "✔ Bild kopiert – im Programm Strg+V drücken", "en": "✔ Image copied – press Ctrl+V in the app"},
    "vr_shared":       {"de": "✔ Geöffnet", "en": "✔ Opened"},
    "vr_share_none":   {"de": "Kein Programm zum Teilen gefunden", "en": "No app to share with found"},
    "vr_info_folder":  {"de": "Ordner", "en": "Folder"},
    "vr_info_date":    {"de": "Datum", "en": "Date"},
    "vr_info_size":    {"de": "Größe", "en": "Size"},
    "vr_info_type":    {"de": "Typ", "en": "Type"},
    "vr_info_link":    {"de": "Link", "en": "Link"},
    "vr_page_translate": {"de": "Übersetzung", "en": "Translation"},
    "welcome_title":   {"de": "Willkommen bei LinuxVR-ViewShot", "en": "Welcome to LinuxVR-ViewShot"},
    "welcome_1":       {"de": "Diese App ist nur zum Einstellen und Installieren.\n\nNach der Installation kannst du "
                              "sie schließen und alles in VR machen – Fotos, Übersetzung, Galerie und Einstellungen "
                              "gibt es dort im 🪟 Panel.",
                        "en": "This app is only for setting things up and installing.\n\nAfter installing you can close "
                              "it and do everything in VR – photos, translation, gallery and settings are all in the "
                              "🪟 panel there."},
    "welcome_2":       {"de": "Damit in VR alles funktioniert, musst du gleich installieren (OpenXR-Layer + "
                              "Hintergrund-Dienst).",
                        "en": "To make everything work in VR you need to install now (OpenXR layer + background "
                              "service)."},
    "welcome_3":       {"de": "Bitte richte jetzt deine Übersetzer ein (Dienst, Sprachen, KI).\n\nMit OK geht's direkt "
                              "zu Optionen → Übersetzung.",
                        "en": "Please set up your translators now (service, languages, AI).\n\nOK takes you straight "
                              "to Options → Translation."},
    "welcome_next":    {"de": "Weiter", "en": "Next"},
    "welcome_install_now": {"de": "🔧  Jetzt installieren", "en": "🔧  Install now"},
    "welcome_later":   {"de": "Später", "en": "Later"},
    "ok":              {"de": "OK", "en": "OK"},
    "panel_button":    {"de": "🔘 Knopf zum Auf-/Zuklappen", "en": "🔘 Button to open/close"},
    "panel_button_short": {"de": "🔘 Knopf", "en": "🔘 Button"},
    "panel_button_hint": {"de": "Wie bei WayVR: ein Knopf am selben Anker wie das Panel (Standard: oben auf der Hand) – "
                                "Laser + Trigger klappt das Panel auf und zu. Im Bearbeiten-Modus Knopf und Panel einzeln "
                                "verschieben, drehen und vergrößern (z. B. neben das WayVR-Handgelenk-Menü).",
                          "en": "Like WayVR: a button on the same anchor as the panel (default: on top of the hand) – laser + "
                                "trigger opens and closes the panel. In edit mode move, rotate and resize button and panel "
                                "separately (e.g. next to the WayVR wrist menu)."},
    "panel_open_on_shot": {"de": "Beim Übersetzen öffnen (zugeklapptes Panel geht nach einem Foto auf)",
                           "en": "Open when translating (a closed panel opens after a photo)"},
    "panel_open_on_shot_short": {"de": "Nach Foto öffnen", "en": "Open after photo"},
    "panel_button_size": {"de": "Knopf-Größe", "en": "Button size"},
    "panel_button_color": {"de": "Knopf-Farbe", "en": "Button colour"},
    "panel_button_pick": {"de": "Farbe wählen …", "en": "Pick colour …"},
    "panel_size":      {"de": "Größe", "en": "Size"},
    "panel_size_later": {"de": "(erst möglich, wenn das Panel einmal in VR zu sehen war)",
                         "en": "(possible once the panel has been shown in VR)"},
    "panel_move":      {"de": "Verschieben (Grip)", "en": "Move (grip)"},
    "panel_anchor_short_left": {"de": "🤚 Links", "en": "🤚 Left"},
    "panel_anchor_short_right": {"de": "✋ Rechts", "en": "✋ Right"},
    "panel_anchor_short_head": {"de": "👤 Kopf", "en": "👤 Head"},
    "panel_anchor_short_world": {"de": "🌍 Welt", "en": "🌍 World"},
    "detect_short_auto": {"de": "🤖 Automatisch", "en": "🤖 Automatic"},
    "detect_short_manual": {"de": "✋ Manuell", "en": "✋ Manual"},
    "combo_short_left": {"de": "Links", "en": "Left"},
    "combo_short_right": {"de": "Rechts", "en": "Right"},
    "combo_short_both": {"de": "Beide", "en": "Both"},
    "panel_reset":     {"de": "Position zurücksetzen", "en": "Reset position"},
    "panel_edit":      {"de": "Bearbeiten",       "en": "Edit"},
    "panel_done":      {"de": "Fertig",           "en": "Done"},
    "daemon_card":     {"de": "Ohne App (Hintergrund-Dienst)", "en": "Without the app (background service)"},
    "daemon_hint":     {"de": "Übersetzen, 🪟 Panel und 🔁 Lens funktionieren auch, wenn diese App zu ist: ein "
                              "kleiner Dienst startet mit dem VR-Spiel und beendet sich danach. Ist die App offen, "
                              "macht sie alles selbst – Galerie und Verlauf zeigen, was der Dienst übersetzt hat.",
                        "en": "Translating, the 🪟 panel and 🔁 Lens also work while this app is closed: a small "
                              "service starts with the VR game and quits afterwards. While the app is open it does "
                              "everything itself – gallery and history show what the service translated."},
    "daemon_start":    {"de": "Starten", "en": "Start"},
    "daemon_off":      {"de": "Aus (nur mit offener App)", "en": "Off (only with the app open)"},
    "daemon_all":      {"de": "Bei jedem VR-Spiel", "en": "With every VR game"},
    "daemon_selected": {"de": "Nur bei ausgewählten Spielen", "en": "Only with selected games"},
    "daemon_games_hint": {"de": "Spiele, in denen der Layer zuletzt lief – oder Namen selbst eintragen "
                                "(Teilwort reicht, z. B. „vrchat“).",
                          "en": "Games the layer ran in recently – or type a name yourself "
                                "(part of the name is enough, e.g. “vrchat”)."},
    "daemon_game_placeholder": {"de": "Spielname, z. B. VRChat", "en": "Game name, e.g. VRChat"},
    "daemon_not_installed": {"de": "Dienst noch nicht eingerichtet – auf der Main-Seite einmal 🔧 Neu bauen.",
                             "en": "Service not set up yet – press 🔧 Rebuild on the main page once."},
    "daemon_off_status": {"de": "Aus – ohne offene App wird nichts übersetzt.",
                          "en": "Off – nothing is translated while the app is closed."},
    "daemon_ready":    {"de": "Eingerichtet – startet von selbst mit dem VR-Spiel (Log: ~/.local/state/"
                              "linuxvr-viewshot/daemon.log).",
                        "en": "Set up – starts by itself with the VR game (log: ~/.local/state/"
                              "linuxvr-viewshot/daemon.log)."},
    "overlay_card":    {"de": "🔁 Lens: Übersetzung über dem Original", "en": "🔁 Lens: translation over the original"},
    "overlay_hint":    {"de": "Nur bei 🔁 Lens: legt über jede erkannte Zeile ein graues Kästchen mit der "
                              "Übersetzung – fest in der Welt, genau über dem Originaltext. Fotos stehen im 🪟 Panel.",
                        "en": "🔁 Lens only: puts a grey box with the translation over every recognised line – "
                              "fixed in the world, right over the original text. Photos are shown in the 🪟 panel."},
    "overlay_on":      {"de": "🥽 Übersetzung über dem Text anzeigen", "en": "🥽 Show translation over the text"},
    "tr_favorites":    {"de": "Favoriten",        "en": "Favourites"},
    "tr_route":       {"de": "Modus", "en": "Mode"},
    "tr_route_auto":  {"de": "🤖 Automatisch", "en": "🤖 Automatic"},
    "tr_route_manual": {"de": "✋ Manuell", "en": "✋ Manual"},
    "tr_route_hint_auto": {"de": "Bei jedem Foto wird entschieden (siehe „Entscheidung“): normalen Text übersetzt die Main-KI "
                                 "(oder der Dienst bei „Übersetzen“), Erklärungen und Quiz gehen an die KI darunter. Aufgabe auf der Main-Seite / "
                                 "im VR-Panel umstellen gilt nur fürs aktuelle + nächste Foto.",
                           "en": "Decided for every photo (see “Decision”): the main AI translates normal text "
                                 "(or the service set for “Translate”), explanations and quizzes go to the AI below. Changing the task on the main "
                                 "page / in the VR panel only counts for the current + next photo."},
    "tr_classify":       {"de": "Entscheidung", "en": "Decision"},
    "tr_classify_rules": {"de": "⚡ Regeln (schnell, ohne KI)", "en": "⚡ Rules (fast, no AI)"},
    "tr_classify_ai":    {"de": "🧠 Main-KI (genauer, langsamer)", "en": "🧠 Main AI (more accurate, slower)"},
    "tr_classify_hint":  {"de": "⚡ Regeln: Quiz/Fragen werden an Fragezeichen, Antwort-Optionen (A) B) 1) 2)) und "
                                "Lücken (___) erkannt – kostet keine Leistung. „Kontext erklären“ dann nur von Hand. "
                                "🧠 Main-KI: fragt die KI bei jedem Foto (beim lokalen Bild-LLM ein ganzer Bild-Durchlauf mehr) – "
                                "was die Regeln sicher als Quiz erkennen, geht aber gleich an „Frage beantworten“.",
                          "en": "⚡ Rules: quizzes/questions are recognised by question marks, answer options (A) B) 1) 2)) "
                                "and blanks (___) – costs no performance. “Explain context” only by hand then. "
                                "🧠 Main AI: asks the AI for every photo (with the local image LLM one more full image pass) – "
                                "but what the rules clearly see as a quiz goes straight to “Answer question”."},
    "tr_route_hint_manual": {"de": "Du wählst die Aufgabe auf der Main-Seite / im VR-Panel – jede Aufgabe "
                                   "nimmt fest ihre KI. Nichts stellt sich von selbst um.",
                             "en": "You pick the task on the main page / in the VR panel – each task always "
                                   "uses its AI. Nothing switches by itself."},
    "tr_route_hint_noai": {"de": "✋ Manuell – ein Übersetzer wie LibreTranslate kann nicht entscheiden, was "
                                 "im Foto ist. Für Automatisch eine KI als Main wählen.",
                           "en": "✋ Manual – a translator like LibreTranslate can't decide what's in the "
                                 "photo. Pick an AI as main for automatic."},
    "tr_main":        {"de": "Main", "en": "Main"},
    "tr_group_plain": {"de": "Übersetzung", "en": "Translation"},
    "tr_group_ai":    {"de": "KI-Übersetzung", "en": "AI translation"},
    "tr_settings_for": {"de": "Einstellungen für", "en": "Settings for"},
    "main_page_card": {"de": "Main-Seite", "en": "Main page"},
    "tr_tasks_same":  {"de": "Wie Main", "en": "Same as main"},
    "tr_tasks_off":   {"de": "— aus (nur übersetzen)", "en": "— off (translate only)"},
    "tr_answer_not_ready": {"de": "Dieser Dienst ist noch nicht eingerichtet – bis dahin wird der normale "
                                  "Dienst genommen.",
                            "en": "This service is not set up yet – the normal service is used until then."},
    "tr_favorites_hint": {"de": "Nur angehakte Dienste stehen im Dropdown – auf der Main-Seite und hier unten bei Main / Übersetzen / Kontext / Frage. "
                                "Nichts angehakt = alle eingerichteten Dienste (wie bisher). "
                                "Nicht eingerichtete Favoriten erscheinen erst, wenn sie eingerichtet sind.",
                          "en": "Only ticked services appear in the dropdowns – on the Main page and below at Main / Translate / Context / Question. "
                                "Nothing ticked = all services that are set up (as before). "
                                "Favourites that aren't set up only appear once they are."},
    "tr_only_configured": {"de": "Auf der Main-Seite stehen nur Dienste, die eingerichtet sind "
                                 "(Key eingetragen / Programm installiert).",
                           "en": "The Main page only lists services that are set up "
                                 "(key entered / program installed)."},
    "tr_source":       {"de": "Übersetzen von",  "en": "Translate from"},
    "tr_target":       {"de": "Übersetzen nach", "en": "Translate to"},
    "tr_from":         {"de": "Von",             "en": "From"},
    "tr_to":           {"de": "Nach",            "en": "To"},
    "tr_via":          {"de": "Dienst",          "en": "Service"},
    "tr_libre_not_installed": {"de": "LibreTranslate ist nicht als Programm installiert "
                                     "(egal, wenn es in Docker läuft)",
                               "en": "LibreTranslate is not installed as a program "
                                     "(fine if it runs in Docker)"},
    "libre_checking":  {"de": "Suche LibreTranslate-Server …", "en": "Looking for a LibreTranslate server …"},
    "libre_running":   {"de": "✔ Server läuft: {url}", "en": "✔ Server is running: {url}"},
    "libre_running_other": {"de": "✔ Server läuft unter {url} (nicht unter der eingestellten Adresse)",
                            "en": "✔ Server is running at {url} (not at the configured address)"},
    "libre_not_running": {"de": "✘ Kein Server gefunden (eingestellte Adresse und Port 5000 geprüft)",
                          "en": "✘ No server found (checked the configured address and port 5000)"},
    "use_this":        {"de": "Übernehmen",      "en": "Use this"},
    "check_again":     {"de": "Prüfen",          "en": "Check"},
    "tr_auto":         {"de": "Neues Foto automatisch übersetzen",
                        "en": "Translate new photos automatically"},
    "api_key":         {"de": "API-Key",         "en": "API key"},
    "api_key_optional": {"de": "API-Key (optional)", "en": "API key (optional)"},
    "server":          {"de": "Server",          "en": "Server"},
    "tr_lingva_info":  {"de": "Anonymer Proxy für Google Translate – nichts einzurichten.",
                        "en": "Anonymous proxy for Google Translate – nothing to set up."},
    "tr_google_info":  {"de": "Ohne Key wird der freie Web-Zugang benutzt (kann gebremst werden). "
                              "Mit eigenem Google-Cloud-Key: offizielle API.",
                        "en": "Without a key the free web endpoint is used (may be rate-limited). "
                              "With your own Google Cloud key: official API."},
    "tr_libre_info":   {"de": "LibreTranslate musst du selbst installieren und starten, z. B.:\n"
                              "  pipx install libretranslate   (oder AUR: libretranslate)\n"
                              "  libretranslate --port 5000\n"
                              "oder per Docker:\n"
                              "  docker run -d -p 5000:5000 libretranslate/libretranslate\n"
                              "Läuft komplett offline auf deinem PC.",
                        "en": "You have to install and start LibreTranslate yourself, e.g.:\n"
                              "  pipx install libretranslate   (or AUR: libretranslate)\n"
                              "  libretranslate --port 5000\n"
                              "or with Docker:\n"
                              "  docker run -d -p 5000:5000 libretranslate/libretranslate\n"
                              "Runs completely offline on your PC."},
    "tr_libre_found":  {"de": "✔ LibreTranslate ist installiert", "en": "✔ LibreTranslate is installed"},
    "tr_libre_missing": {"de": "✘ LibreTranslate nicht gefunden", "en": "✘ LibreTranslate not found"},
    "tr_online_info":  {"de": "Öffentlicher LibreTranslate-Server – nichts zu installieren. "
                              "de.libretranslate.com ist die Vorlage (verlangt inzwischen einen Key); "
                              "unter „Custom server …“ kannst du jede eigene Adresse eintragen.",
                        "en": "Public LibreTranslate server – nothing to install. "
                              "de.libretranslate.com is the preset (now requires a key); "
                              "use “Custom server …” for any address of your own."},
    "tr_deepl_info":   {"de": "Beste Qualität. Kostenloser Key: deepl.com/pro-api (500.000 Zeichen/Monat).",
                        "en": "Best quality. Free key: deepl.com/pro-api (500,000 characters/month)."},
    "tr_custom_info":  {"de": "curl-Befehl, Programm oder .py-Datei. {text} {source} {target} "
                              "werden von der App ausgefüllt.",
                        "en": "curl command, program or .py file. {text} {source} {target} "
                              "are filled in by the app."},
    "tr_reset_example": {"de": "Vorlage einsetzen", "en": "Insert template"},
    "tr_test":         {"de": "Testen",          "en": "Test"},
    "tr_test_text":    {"de": "Hello, this is a test.", "en": "Hallo, das ist ein Test."},
    "tr_testing":      {"de": "Teste …",         "en": "Testing …"},
    "ocr_missing":     {"de": "Texterkennung fehlt – installieren mit:  {cmd}",
                        "en": "Text recognition missing – install with:  {cmd}"},
    "ocr_ok":          {"de": "✔ Texterkennung (RapidOCR) ist installiert",
                        "en": "✔ Text recognition (RapidOCR) is installed"},

    # Main – Übersetzung
    "translation":     {"de": "Übersetzung",     "en": "Translation"},
    "translate_btn":   {"de": "Übersetzen",      "en": "Translate"},
    "translating":     {"de": "Liest Text und übersetzt …", "en": "Reading text and translating …"},
    "no_text":         {"de": "Kein Text im Foto gefunden.", "en": "No text found in the photo."},
    "recognized":      {"de": "Erkannter Text",  "en": "Recognised text"},
    "tr_failed":       {"de": "✘ Übersetzen fehlgeschlagen", "en": "✘ Translation failed"},
    "tr_popout":       {"de": "Übersetzung in eigenem Fenster öffnen",
                        "en": "Open translation in its own window"},
    "tr_dock":         {"de": "Zurück ins Hauptfenster", "en": "Back into the main window"},
    "tr_popped_out":   {"de": "Die Übersetzung ist in einem eigenen Fenster.",
                        "en": "The translation is in its own window."},
    "qr_in_text":      {"de": "QR-Code",         "en": "QR code"},
    "qr_copied":       {"de": "✔ QR-Inhalt kopiert", "en": "✔ QR content copied"},

    # Paket installieren (z. B. npm für die KI-CLIs)
    "pkg_installing":  {"de": "Installiere …",   "en": "Installing …"},
    "pkg_password":    {"de": "Passwort-Fenster erscheint auf dem Desktop …",
                        "en": "Password window appears on the desktop …"},

    # Optionen
    "language":        {"de": "Sprache",         "en": "Language"},
    "theme":           {"de": "Design",          "en": "Theme"},
    "theme_dark":      {"de": "🌙  Dunkel",      "en": "🌙  Dark"},
    "theme_light":     {"de": "☀  Hell",         "en": "☀  Light"},
    "theme_system":    {"de": "💻  System",      "en": "💻  System"},
    "tour_btn": {"de": "Tour starten", "en": "Start tour"},
    "tour_btn_tip": {"de": "Zeigt dir Schritt für Schritt alle Bereiche der App.", "en": "Shows you every part of the app, step by step."},
    "tour_offer_title": {"de": "Kurze Tour durch die App?", "en": "Quick tour through the app?"},
    "tour_offer_text": {"de": "Soll ich dir einmal alle Bereiche von LinuxVR-ViewShot zeigen? Dauert etwa 2 Minuten.\n\nDu kannst die Tour jederzeit beenden und später unter Optionen → General → „🧭 Tour starten“ erneut öffnen.", "en": "Want me to show you every part of LinuxVR-ViewShot once? Takes about 2 minutes.\n\nYou can stop the tour any time and open it again later under Options → General → “🧭 Start tour”."},
    "tour_offer_yes": {"de": "🧭  Tour zeigen", "en": "🧭  Show the tour"},
    "tour_offer_no": {"de": "Nein, danke", "en": "No, thanks"},
    "tour_step_of": {"de": "SCHRITT {n} / {total}", "en": "STEP {n} / {total}"},
    "tour_next": {"de": "Weiter", "en": "Next"},
    "tour_back": {"de": "Zurück", "en": "Back"},
    "tour_finish": {"de": "Fertig ✓", "en": "Done ✓"},
    "tour_skip": {"de": "Tour beenden", "en": "End tour"},
    "tour_image_zoom": {"de": "Klick = groß anzeigen", "en": "Click = show large"},
    "tour_intro_title": {"de": "Willkommen bei LinuxVR-ViewShot 👋", "en": "Welcome to LinuxVR-ViewShot 👋"},
    "tour_intro_text": {"de": "Wähle zuerst deine Sprache – die ganze App wechselt sofort mit.\n\nViewShot macht Fotos, GIFs und Videos in VR mit einer Rahmen-Geste deiner Hände und übersetzt Text darauf. Diese App brauchst du vor allem zum Einrichten – danach geht fast alles direkt in VR. Das <b>goldene ⓘ</b> zeigt dir jeweils, wo der erklärte Bereich ist.", "en": "First pick your language – the whole app switches right away.\n\nViewShot takes photos, GIFs and videos in VR with a frame gesture of your hands and translates the text in them. You mostly need this app for setting things up – after that almost everything works right in VR. The <b>golden ⓘ</b> shows you where each part is."},
    "tour_status_title": {"de": "Installation & Status", "en": "Install & status"},
    "tour_status_text": {"de": "Hier installierst bzw. aktualisierst du den VR-Teil (OpenXR-Layer) und den Hintergrund-Dienst. Daneben: Foto-Ordner öffnen und das 🎥 Desktop-GIF einmal einrichten.\n\nEin <b>!</b> zeigt, wenn der Layer veraltet ist. Nach dem Installieren das VR-Spiel einmal neu starten.", "en": "This is where you install or update the VR part (OpenXR layer) and the background service. Next to it: open the photo folder and set up the 🎥 desktop GIF once.\n\nA <b>!</b> shows up when the layer is out of date. After installing, restart the VR game once."},
    "tour_howto_title": {"de": "So geht's in VR", "en": "How it works in VR"},
    "tour_howto_text": {"de": "Hier steht kurz, wie die Rahmen-Geste funktioniert: <b>Grip</b> an beiden Controllern halten – ein Rahmen erscheint – und mit dem <b>Trigger</b> auslösen.", "en": "This card explains the frame gesture in short: hold <b>grip</b> on both controllers – a frame shows up – and press the <b>trigger</b> to take the shot."},
    "tour_photo_title": {"de": "Letztes Foto & Übersetzung", "en": "Last photo & translation"},
    "tour_photo_text": {"de": "Hier siehst du das neueste Foto und seine Übersetzung. Dienst, Sprachen und Aufgabe (übersetzen, Kontext erklären, Frage beantworten oder 📷 nur Bild/GIF) stellst du direkt hier um – dasselbe geht auch im VR-Panel.", "en": "Here you see the newest photo and its translation. Service, languages and task (translate, explain context, answer a question or 📷 only picture/GIF) can be changed right here – the same works in the VR panel."},
    "tour_gallery_title": {"de": "Galerie", "en": "Gallery"},
    "tour_gallery_text": {"de": "Alle Fotos, GIFs und Videos. Oben filtern und die Kachelgröße ändern. Ein Klick öffnet ein Foto – dort kannst du kopieren, teilen, übersetzen oder mit <b>✂ Bearbeiten</b> in den Editor schicken.", "en": "All photos, GIFs and videos. Filter at the top and change the tile size. A click opens a photo – there you can copy, share, translate or send it to the editor with <b>✂ Edit</b>."},
    "tour_converter_title": {"de": "Converter", "en": "Converter"},
    "tour_converter_text": {"de": "Videos in Discord-taugliche GIFs umwandeln und große GIFs unter 10 MB komprimieren.", "en": "Turn videos into Discord-friendly GIFs and compress big GIFs below 10 MB."},
    "tour_editor_title": {"de": "Kürzen & Zusammenfügen", "en": "Trim & join"},
    "tour_editor_text": {"de": "Unten Clips mit <b>＋</b> hinzufügen, per Ziehen sortieren, anklicken und oben auf der Timeline kürzen. Ab 2 Clips wird alles zu einem GIF oder Video zusammengefügt.", "en": "Add clips at the bottom with <b>＋</b>, drag them into order, click one and trim it on the timeline above. With 2 or more clips everything is joined into one GIF or video."},
    "tour_meme_title": {"de": "Meme & Zuschneiden", "en": "Meme & crop"},
    "tour_meme_text": {"de": "Rand mit Text, Text und Bilder direkt aufs GIF, drehen und zuschneiden. Das <b>⚙</b> neben jedem Text stellt Farbe, Umrandung und weichen Schatten ein.", "en": "Border with text, text and images right on the GIF, rotate and crop. The <b>⚙</b> next to every text sets color, outline and soft glow."},
    "tour_general_title": {"de": "Optionen → General", "en": "Options → General"},
    "tour_general_text": {"de": "Sprache, Design (Dunkel / Hell / System), Ordner und Aufräumen. Hier startest du diese Tour auch jederzeit neu: <b>🧭 Tour starten</b>.", "en": "Language, design (dark / light / system), folders and clean-up. You can also start this tour again any time here: <b>🧭 Start tour</b>."},
    "tour_shot_title": {"de": "Optionen → Shot", "en": "Options → Shot"},
    "tour_shot_text": {"de": "GIF-/Video-Aufnahme (Stabilisator, ♾ Endlos), Aufnahme-Anzeige, Knöpfe & Geste, Seitenverhältnis, Rahmengröße, welches Auge fürs Foto zählt, Ausnahmen und Desktop-Screenshot.", "en": "GIF/video recording (stabilizer, ♾ endless), recording display, buttons & gesture, aspect ratio, frame size, which eye the photo is taken from, exceptions and desktop screenshot."},
    "tour_vr_title": {"de": "Optionen → VR", "en": "Options → VR"},
    "tour_vr_text": {"de": "Das VR-Panel (Größe, wo es hängt, 🔘 Knopf), 🔁 Lens und 🥽 Übersetzung direkt über dem Originaltext.", "en": "The VR panel (size, where it hangs, 🔘 button), 🔁 Lens and 🥽 translation right over the original text."},
    "tour_vr_panel_title": {"de": "Das Panel in VR", "en": "The panel in VR"},
    "tour_vr_panel_text": {"de": "Im Spiel hast du ein eigenes Panel mit <b>🌐 Übersetzung</b>, <b>🖼 Galerie</b> und <b>⚙ Einstellungen</b>. Das meiste klappt auch, wenn diese App zu ist – dann übernimmt der Hintergrund-Dienst.", "en": "In the game you have your own panel with <b>🌐 Translation</b>, <b>🖼 Gallery</b> and <b>⚙ Settings</b>. Most things also work when this app is closed – then the background service takes over."},
    "tour_translation_title": {"de": "Optionen → Übersetzung", "en": "Options → Translation"},
    "tour_translation_text": {"de": "Zum Schluss das Wichtigste: richte hier deine Übersetzer ein – Online-Dienste oder lokal über Ollama, für jede Aufgabe mit eigenem Modell.\n\nDanach kannst du die App schließen und alles in VR machen. Viel Spaß! 🎉", "en": "Last and most important: set up your translators here – online services or local with Ollama, each task with its own model.\n\nAfter that you can close the app and do everything in VR. Have fun! 🎉"},
    "folders":         {"de": "Ordner & Dateien", "en": "Folders & files"},
    "photo_folder":    {"de": "Foto-Ordner",     "en": "Photo folder"},
    "log_file":        {"de": "Layer-Log",       "en": "Layer log"},
    "open":            {"de": "Öffnen",          "en": "Open"},
    "about":           {"de": "Über",            "en": "About"},
    # 🔄 Converter / Compression (ui/pages/converter_page.py)
    "conv_title": {"de": "🔄  Converter / Compression", "en": "🔄  Converter / Compression"},
    "conv_video_card": {"de": "🎬  Video → GIF", "en": "🎬  Video → GIF"},
    "conv_pick_video": {"de": "📁  Video wählen …", "en": "📁  Choose video …"},
    "conv_none": {"de": "Noch kein Video gewählt", "en": "No video chosen yet"},
    "conv_fps": {"de": "Bilder/s", "en": "Frames/s"},
    "conv_side": {"de": "Größe (längste Seite)", "en": "Size (longest side)"},
    "conv_max": {"de": "Höchstens (ab Anfang)", "en": "At most (from the start)"},
    "conv_shrink": {"de": "Danach komprimieren auf (Discord ohne Nitro: 10 MB):", "en": "Then compress to (Discord without Nitro: 10 MB):"},
    "conv_start": {"de": "🔄  In GIF umwandeln", "en": "🔄  Convert to GIF"},
    "conv_busy": {"de": "⏳  Wandle um …", "en": "⏳  Converting …"},
    "conv_done": {"de": '✔ Fertig: {name} ({mb} MB) – liegt in der Galerie', "en": "✔ Done: {name} ({mb} MB) – it's in the gallery"},
    "conv_failed": {"de": "Umwandeln fehlgeschlagen", "en": "Converting failed"},
    "conv_no_ffmpeg": {"de": "ffmpeg fehlt – installieren mit:  sudo pacman -S ffmpeg", "en": "ffmpeg is missing – install it with:  sudo pacman -S ffmpeg"},
    "conv_video_files": {"de": "Videos", "en": "Videos"},
    "conv_gif_card": {"de": "🗜  GIF komprimieren", "en": "🗜  Compress GIF"},
    "conv_pick_gifs": {"de": "📁  GIFs wählen …", "en": "📁  Choose GIFs …"},
    "conv_no_gifs": {"de": "Noch keine GIFs gewählt", "en": "No GIFs chosen yet"},
    "conv_gifs_chosen": {"de": "{n} GIF(s) gewählt", "en": "{n} GIF(s) chosen"},
    "conv_target": {"de": "Zielgröße", "en": "Target size"},
    "conv_backup": {"de": "Original vorher nach backup/ kopieren", "en": "Copy the original to backup/ first"},
    "conv_compress_start": {"de": "🗜  Komprimieren", "en": "🗜  Compress"},
    "conv_compress_busy": {"de": "⏳  Komprimiere {i}/{n} …", "en": "⏳  Compressing {i}/{n} …"},
    "conv_compress_done": {"de": "✔ {n} GIF(s) fertig: {old} → {new} MB", "en": "✔ {n} GIF(s) done: {old} → {new} MB"},
    "conv_already_small": {"de": "{n} war(en) schon klein genug", "en": "{n} already small enough"},
    "conv_hint": {"de": "Fertige GIFs landen in gif_vid/convert/ und erscheinen gleich in der Galerie.", "en": "Finished GIFs go to gif_vid/convert/ and show up in the gallery right away."},
    # 🗂 Foto-Ordner sortieren (ui/sort_dialog.py)
    "sort_title": {"de": "🗂  Foto-Ordner sortieren", "en": "🗂  Sort photo folder"},
    "sort_question": {"de": "Neu in dieser Version: Der Ordner LinuxVR-ViewShot bekommt Unterordner.\n\n"
                            "📷  Fotos → picture/\n🎞  GIFs und Videos → gif_vid/\n🔄  Converter → gif_vid/convert/\n\n"
                            "Gerade liegen {n} Dateien lose im Ordner. Soll ich sie einsortieren? Die Galerie zeigt "
                            "alles wie gewohnt, Tags und Übersetzungen bleiben erhalten.\n\n"
                            "Später geht es auch unter Optionen → Allgemein → Ordner & Dateien.",
                      "en": "New in this version: the LinuxVR-ViewShot folder gets subfolders.\n\n"
                            "📷  Photos → picture/\n🎞  GIFs and videos → gif_vid/\n🔄  Converter → gif_vid/convert/\n\n"
                            "Right now {n} files are lying loose in the folder. Should I sort them? The gallery shows "
                            "everything as usual, tags and translations are kept.\n\n"
                            "You can also do it later in Options → General → Folders & files."},
    "sort_now": {"de": "🗂  Jetzt sortieren", "en": "🗂  Sort now"},
    "sort_later": {"de": "Später", "en": "Later"},
    "sort_done": {"de": "✔ Sortiert: {p} Fotos → picture/, {g} GIFs/Videos → gif_vid/",
                  "en": "✔ Sorted: {p} photos → picture/, {g} GIFs/videos → gif_vid/"},
    "sort_skipped": {"de": "{n} Datei(en) blieben liegen (gleicher Name schon im Unterordner).",
                     "en": "{n} file(s) stayed where they were (same name already in the subfolder)."},
    "sort_nothing": {"de": "Nichts zu sortieren – alles liegt schon in picture/ und gif_vid/.",
                     "en": "Nothing to sort – everything is already in picture/ and gif_vid/."},
    "sort_btn": {"de": "🗂  Bilder sortieren", "en": "🗂  Sort pictures"},
    "sort_hint": {"de": "Lose Dateien im Foto-Ordner einsortieren: Fotos → picture/, GIFs/Videos → gif_vid/.",
                  "en": "Sort loose files in the photo folder: photos → picture/, GIFs/videos → gif_vid/."},
    "conv_gif_files": {"de": "GIFs", "en": "GIFs"},
    # ✂ Editor (ui/pages/editor_page.py, core/editor.py)
    "edit_title": {"de": "✂  Editor", "en": "✂  Editor"},
    "edit_trim_card": {"de": "✂  Kürzen & Zusammenfügen", "en": "✂  Trim & join"},
    "edit_clips_hint": {"de": "Unten die Clips: ＋ fügt GIFs/Videos hinzu, ziehen (oder ◀ ▶) ändert die Reihenfolge, "
                                "ein Klick zeigt den Clip oben zum Kürzen. Ab 2 Clips wird alles zu einem zusammengefügt "
                                "(GIF höchstens {gif} s, Video höchstens {video} min, ohne Ton).",
                        "en": "Clips below: ＋ adds GIFs/videos, drag (or ◀ ▶) to change the order, click a clip to trim "
                              "it above. With 2 or more clips everything is joined into one (GIF up to {gif} s, "
                              "video up to {video} min, no sound)."},
    "edit_add_video": {"de": "＋  Video", "en": "＋  Video"},
    "edit_join_start": {"de": "🔗  Zusammenfügen und speichern", "en": "🔗  Join and save"},
    "edit_pick": {"de": "📁  GIF / Video wählen …", "en": "📁  Choose GIF / video …"},
    "edit_none": {"de": "Noch nichts gewählt – oder in der Galerie „✂ Bearbeiten“", "en": "Nothing chosen yet – or “✂ Edit” in the gallery"},
    "edit_files": {"de": "GIFs und Videos", "en": "GIFs and videos"},
    "edit_start": {"de": "Anfang", "en": "Start"},
    "edit_end": {"de": "Ende", "en": "End"},
    "edit_shrink": {"de": "GIF danach komprimieren auf {mb} MB", "en": "Then compress the GIF to {mb} MB"},
    "edit_trim_start": {"de": "✂  Kürzen", "en": "✂  Trim"},
    "edit_busy": {"de": "⏳  Arbeite …", "en": "⏳  Working …"},
    "edit_failed": {"de": "Fehlgeschlagen", "en": "Failed"},
    "edit_merge_card": {"de": "🔗  Zusammenfügen", "en": "🔗  Join"},
    "edit_merge_hint": {"de": "Mehrere GIFs/Videos hintereinander zu einem machen. Größe kommt vom ersten Stück, "
                              "Ton fällt weg. GIF höchstens {gif} s, Video höchstens {video} min – für Längeres "
                              "ist ein richtiges Schnittprogramm besser.",
                        "en": "Put several GIFs/videos one after another into one. The size comes from the first "
                              "piece, sound is dropped. GIF at most {gif} s, video at most {video} min – for longer "
                              "things a real video editor is better."},
    "edit_add": {"de": "Datei …", "en": "File …"},
    "edit_from_gallery": {"de": "🖼  Aus der Galerie …", "en": "🖼  From the gallery …"},
    "edit_gallery_short": {"de": "Galerie …", "en": "Gallery …"},
    "pick_media_title": {"de": "GIF / Video aus der Galerie", "en": "GIF / video from the gallery"},
    "pick_media_hint": {"de": "Klick auf ein GIF oder Video wählt es aus.", "en": "Click a GIF or video to choose it."},
    "pick_media_hint_multi": {"de": "Nacheinander anklicken – die Nummer ist die Reihenfolge. Nochmal klicken nimmt es raus.",
                              "en": "Click them one after another – the number is the order. Click again to remove."},
    "pick_take": {"de": "✔  Übernehmen ({n})", "en": "✔  Use ({n})"},
    "edit_remove": {"de": "Entfernen", "en": "Remove"},
    "edit_output": {"de": "Speichern als", "en": "Save as"},
    "edit_out_gif": {"de": "GIF (bis {s} s)", "en": "GIF (up to {s} s)"},
    "edit_out_video": {"de": "Video (bis {m} min)", "en": "Video (up to {m} min)"},
    "edit_total": {"de": "Gesamt: {s} / {max} s", "en": "Total: {s} / {max} s"},
    "edit_too_long": {"de": "Zusammen zu lang – höchstens {max} s. Stücke entfernen oder vorher kürzen.",
                      "en": "Too long together – at most {max} s. Remove pieces or trim them first."},
    "edit_merge_start": {"de": "🔗  Zusammenfügen", "en": "🔗  Join"},
    "pick_filter_all": {"de": "Alle", "en": "All"},
    "pick_filter_pics": {"de": "🖼  Bilder", "en": "🖼  Pictures"},
    "pick_filter_gifs": {"de": "🎞  GIFs", "en": "🎞  GIFs"},
    "edit_meme_play": {"de": "▶  Abspielen", "en": "▶  Play"},
    "edit_meme_stop": {"de": "⏸  Stopp", "en": "⏸  Stop"},
    "edit_meme_pick": {"de": "📁  Bild / GIF / Video wählen …", "en": "📁  Choose picture / GIF / video …"},
    "edit_meme_files": {"de": "Bilder, GIFs und Videos", "en": "Pictures, GIFs and videos"},
    "edit_crop": {"de": "✂  Ränder abschneiden:", "en": "✂  Crop edges:"},
    "edit_crop_top": {"de": "↑ Oben", "en": "↑ Top"},
    "edit_crop_bottom": {"de": "↓ Unten", "en": "↓ Bottom"},
    "edit_crop_left": {"de": "← Links", "en": "← Left"},
    "edit_crop_right": {"de": "→ Rechts", "en": "→ Right"},
    "edit_crop_reset": {"de": "↺  Zurücksetzen", "en": "↺  Reset"},
    "edit_crop_mode": {"de": "✂  Zuschneiden", "en": "✂  Crop"},
    "edit_rotate_left": {"de": "90° nach links drehen", "en": "Rotate 90° left"},
    "edit_rotate_right": {"de": "90° nach rechts drehen (z. B. fürs Handy-Hochformat)", "en": "Rotate 90° right (e.g. for phone portrait)"},
    "edit_crop_apply": {"de": "✔  Zuschneiden", "en": "✔  Crop"},
    "edit_crop_cancel": {"de": "✕  Abbrechen", "en": "✕  Cancel"},
    "edit_crop_hint": {"de": "Ecken und Kanten ziehen – drinnen anfassen verschiebt den Rahmen. Dunkel = fällt weg.",
                       "en": "Drag the corners and edges – grab inside to move the frame. Dark = gets cut off."},
    "edit_meme_card": {"de": "🖼  Meme & Zuschneiden", "en": "🖼  Meme & crop"},
    "edit_meme_hint": {"de": "Rand mit Text oder Text und Bilder direkt aufs GIF/Video – bleibt über die ganze Länge. ✂ Zuschneiden z. B. für einen Nametag oben. "
                             "Mit der Maus verschieben · Mausrad = größer/kleiner · Doppelklick = Text ändern · Entf = löschen.",
                       "en": "A border with text, or text and images right on the GIF/video – stays for the whole length. ✂ Crop e.g. for a nametag at the top. "
                             "Drag with the mouse · wheel = bigger/smaller · double-click = edit text · Del = remove."},
    "edit_meme_none": {"de": "Noch nichts gewählt", "en": "Nothing chosen yet"},
    "edit_meme_bar": {"de": "Rand", "en": "Border"},
    "edit_meme_bar_none": {"de": "Kein Rand", "en": "No border"},
    "edit_meme_bar_top": {"de": "Oben", "en": "Top"},
    "edit_meme_bar_bottom": {"de": "Unten", "en": "Bottom"},
    "edit_meme_bar_both": {"de": "Oben + unten", "en": "Top + bottom"},
    "edit_meme_white": {"de": "⬜  Weiß", "en": "⬜  White"},
    "edit_meme_black": {"de": "⬛  Schwarz", "en": "⬛  Black"},
    "edit_meme_size": {"de": "Schriftgröße", "en": "Text size"},
    "edit_meme_top_text": {"de": "Text oben", "en": "Top text"},
    "edit_meme_size_tip": {"de": "Textgröße in % der Bildbreite – 3 = klein, 40 = riesig",
                           "en": "Text size in % of the picture width – 3 = small, 40 = huge"},
    "edit_meme_bottom_text": {"de": "Text unten", "en": "Bottom text"},
    "edit_meme_font": {"de": "Schrift", "en": "Font"},
    # "edit_meme_no_impact": {"de": "Impact ist nicht installiert (z. B. Paket ttf-ms-fonts) – oder einfach eine andere fette Schrift wählen.",
    #                         "en": "Impact isn't installed (e.g. package ttf-ms-fonts) – or just pick another bold font."},
    "edit_meme_no_impact": {"de": "Impact ist nicht installiert (Paket ttf-ms-fonts) – ⬇ Weitere Schriften holt Anton, das sieht fast genauso aus.",
                            "en": "Impact isn't installed (package ttf-ms-fonts) – ⬇ More fonts gets Anton, which looks almost the same."},
    "edit_meme_style": {"de": "Stil", "en": "Style"},
    "edit_meme_get_fonts": {"de": "⬇  Weitere Schriften", "en": "⬇  More fonts"},
    "edit_meme_get_fonts_tip": {"de": "Freie Meme-Schriften von Google Fonts in deinen Benutzer-Ordner laden (ohne sudo): {names}",
                                "en": "Download free meme fonts from Google Fonts into your user folder (no sudo): {names}"},
    "edit_meme_fonts_busy": {"de": "⏳  Lade Schriften …", "en": "⏳  Downloading fonts …"},
    "edit_meme_fonts_done": {"de": "✔ Installiert: {names}", "en": "✔ Installed: {names}"},
    "edit_meme_text_ph": {"de": "Text fürs Bild – erscheint sofort, dann mit der Maus hinziehen …",
                          "en": "Text for the picture – shows up right away, then drag it with the mouse …"},
    "edit_meme_new_text": {"de": "➕  Neuer Text", "en": "➕  New text"},
    "edit_meme_place": {"de": "Position", "en": "Position"},
    "edit_meme_place_hint": {"de": "Setzt den gewählten Text / das gewählte Bild an diese Stelle im Bild – oder frei mit der Maus ziehen.",
                             "en": "Puts the chosen text / image at that spot in the picture – or drag it freely with the mouse."},
    "edit_meme_add_text": {"de": "➕  Text aufs Bild", "en": "➕  Text on the picture"},
    "edit_meme_add_image": {"de": "➕  Bild …", "en": "➕  Image …"},
    "edit_meme_images": {"de": "Bilder", "en": "Images"},
    "edit_meme_color": {"de": "🎨  Farbe", "en": "🎨  Color"},
    "edit_meme_outline": {"de": "Umrandung", "en": "Outline"},
    "edit_meme_style_tip": {"de": "Text-Einstellungen: Farbe, Umrandung, Entfernen",
                            "en": "Text settings: color, outline, remove"},
    "edit_meme_auto": {"de": "Auto", "en": "Auto"},
    "edit_meme_edge_color": {"de": "⬛  Randfarbe", "en": "⬛  Outline color"},
    "edit_meme_edge_color_tip": {"de": "Farbe der Umrandung – auch halb durchsichtig möglich",
                                 "en": "Color of the outline – can be see-through too"},
    "edit_meme_edge_width": {"de": "Dicke", "en": "Width"},
    "edit_meme_edge_width_tip": {"de": "Wie dick die Umrandung ist – in % der Textgröße, 0 = keine harte Kante",
                                 "en": "How thick the outline is – in % of the text size, 0 = no hard edge"},
    "edit_meme_edge_soft": {"de": "Weich", "en": "Soft"},
    "edit_meme_edge_soft_tip": {"de": "Weicher Schatten um den Text – in % der Textgröße, 0 = aus",
                                "en": "Soft glow around the text – in % of the text size, 0 = off"},
    "edit_meme_edit_text": {"de": "Text ändern", "en": "Edit text"},
    "edit_meme_bad_image": {"de": "Bild lässt sich nicht laden", "en": "Can't load the image"},
    "edit_meme_start": {"de": "🖼  Meme speichern", "en": "🖼  Save meme"},
    "edit_hint": {"de": "Ergebnisse landen in gif_vid/convert/ und erscheinen gleich in der Galerie – das Original bleibt.",
                  "en": "Results go to gif_vid/convert/ and show up in the gallery right away – the original stays."},
    "gallery_edit": {"de": "✂  Bearbeiten", "en": "✂  Edit"},
}

# Französisch steht in einer eigenen Datei (leichter zu prüfen) → hier einsortieren
from core.i18n_fr import FR  # noqa: E402

for _key, _text in FR.items():
    if _key in TEXTS:
        TEXTS[_key]["fr"] = _text

LANGUAGES = ("de", "en", "fr")
_lang = "de"


def set_language(lang: str) -> None:
    global _lang
    _lang = lang if lang in LANGUAGES else "de"


def month_title(year: int, month: int) -> str:
    """Monats-Trenner in der Galerie: „2026 Oktober“."""
    return f"{year} {tr(f'month_{month}')}"


def tr(key: str, **kwargs) -> str:
    """Text in der aktuellen Sprache. Fehlt ein Schlüssel, wird er selbst angezeigt."""
    entry = TEXTS.get(key, {})
    text = entry.get(_lang) or entry.get("en") or key  # fehlt Französisch → Englisch
    return text.format(**kwargs) if kwargs else text
