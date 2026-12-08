"""
core/vr_settings.py – Was auf der ⚙ Einstellungs-Seite im VR-Panel steht.

Gilt für BEIDE Panels: ui/vr_panel.py (App offen) und den Rust-Dienst
(daemon/src/panel.rs) – der bekommt diese Liste über daemon/contract.json
(python3 scripts/make_daemon_contract.py).

Zwei Tabs (📸 Shot | 🥽 VR), darin einklappbare Gruppen – gleiche Reihenfolge wie
in Optionen → Shot / VR der Desktop-App. Neue Einstellung = eine Zeile hier.

Einträge (alle Werte aus layer.json):
    toggle   key, label                        ✔ / ✕ an/aus
    choice   key, label, options, cols         Knöpfe nebeneinander (cols = pro Zeile)
    slider   key, label, min, max, step, unit  Leiste; fmt = eigener Text mit {v} / {inv}
             key "@button_cm" = 🔘 Knopf-Größe (button_pose.json, nicht layer.json)
    size     –                                 Panel-Größe je Seite (Übersetzung/Galerie/⚙)
    actions  actions [[name, label]]           ✥ Verschieben, ⟲ Position
    nudge    keys [x, y], step, max            ◀ ▲ ▼ ▶ ⟲ – zwei Zahlen in layer.json schieben (⏺ Anzeige)
    colors   key                               🔘 Farben zum Antippen
    list     key, hint, empty                  Liste, antippen = entfernen
    hint     hint                              grauer Erklärtext
    pick     key, label                        [Wert ▸] öffnet die Auswahl-Liste im Panel;
                                               bei KIs mit Modell daneben [Modell ▸]
Texte in options: "=1:1" = genau so anzeigen, sonst i18n-Schlüssel.

store "ui" = Wert steht in ui.json (Optionen → Übersetzung), nicht in layer.json.
when  "auto" = nur zeigen, wenn der Modus 🤖 Automatisch gilt (Main ist eine KI).
noai  i18n-Schlüssel: statt der Knöpfe dieser Hinweis, wenn Main keine KI ist.
"""

from core import layer_config, vision


def _toggle(key: str, label: str) -> dict:
    return {"type": "toggle", "key": key, "label": label}


def _choice(key: str, label: str | None, options: list, cols: int = 0) -> dict:
    return {"type": "choice", "key": key, "label": label, "options": [list(o) for o in options], "cols": cols}


def _slider(key: str, label: str | None, lo: int, hi: int, step: int = 1, unit: str = "", fmt: str = "") -> dict:
    return {"type": "slider", "key": key, "label": label, "min": lo, "max": hi, "step": step,
            "unit": unit, "fmt": fmt}


def _ui(item: dict, **extra) -> dict:
    """Eintrag, dessen Wert in ui.json steht (🌐 Übersetzung)."""
    return dict(item, store="ui", **extra)


def _pick(key: str, label: str) -> dict:
    return {"type": "pick", "key": key, "label": label, "store": "ui"}


def _group(gid: str, icon: str, title: str, items: list) -> dict:
    return {"id": gid, "icon": icon, "title": title, "items": items}


COMBOS = [(c, "combo_short_" + c) for c in layer_config.COMBOS]

# 💾 Kurze Texte für VR (die langen aus Optionen → Übersetzung passen nicht auf die Knöpfe)
KEEP_SHORT = {"0": "vr_keep_short_0", "30s": "=30 s", "-1": "vr_keep_short_forever1"}

TABS = [
    {"id": "shot", "label": "vr_tab_shot", "groups": [
        _group("gif", "🎞", "gif_card", [
            _toggle("gif_hold", "vr_gif_hold"),
            _slider("gif_max_s", "gif_max", 1, 15, 1, " s"),
            _toggle("gif_endless", "vr_gif_endless"),
            {"type": "hint", "hint": "vr_gif_endless_hint"},
            _toggle("video_split", "vr_video_split"),
            _choice("gif_stabilize", "gif_stab", [(m, "gif_stab_short_" + m) for m in layer_config.STABILIZE]),
            _toggle("pin_lock", "vr_pin_lock"),
            _toggle("gif_crop", "vr_gif_crop"),
        ]),
        # ⏺ Aufnahme-Anzeige im Blickfeld (malt der Layer: layer/src/hud.rs)
        _group("hud", "⏺", "hud_card", [
            _toggle("hud", "vr_hud_on"),
            _choice("hud_pos", None, [(p, "hud_pos_" + p) for p in layer_config.HUD_POSITIONS], cols=2),
            _toggle("hud_edit", "vr_hud_edit"),
            {"type": "nudge", "keys": ["hud_dx", "hud_dy"], "step": layer_config.HUD_STEP_CM,
             "max": layer_config.HUD_MAX_CM},
            {"type": "hint", "hint": "vr_hud_hint"},
        ]),
        _group("buttons", "🎮", "buttons_title", [
            _choice("gesture_mode", "gesture_mode", [(m, "gesture_short_" + m) for m in layer_config.GESTURE_MODES]),
            _choice("detect_mode", "detect_mode", [("auto", "detect_short_auto"), ("manual", "detect_short_manual")]),
            _choice("shutter", "shutter", COMBOS),
            _choice("mode_button", "mode_button", COMBOS),
        ]),
        _group("icon", "🔣", "icon_position", [
            _choice("icon_position", None, [(p, p) for p in ("top_left", "top_right", "bottom_left", "bottom_right")],
                    cols=2),
        ]),
        _group("aspect", "📐", "aspect_card", [
            _choice("aspect", None, [("free", "aspect_free"), ("1:1", "=1:1"), ("16:9", "=16:9")]),
        ]),
        _group("frame", "🔲", "frame_size", [_slider("frame_inset_cm", None, 0, 15, 1, fmt="vr_frame_value")]),
        _group("eye", "👁", "eye", [_slider("eye_mix", None, 0, 100, 5, fmt="vr_eye_value")]),
        _group("excluded", "🚫", "excluded", [
            {"type": "list", "key": "excluded_apps", "hint": "vr_excluded_hint", "empty": "vr_excluded_empty"},
        ]),
    ]},
    {"id": "vr", "label": "vr_tab_vr", "groups": [
        _group("panel", "🪟", "vr_panel_group", [
            {"type": "size"},
            _slider("panel_opacity", "panel_opacity", 30, 100, 10, " %"),
            _choice("panel_anchor", "panel_anchor", [(a, "panel_anchor_short_" + a)
                                                     for a in ("left", "right", "head", "world")]),
            {"type": "actions", "actions": [["move", "panel_move"], ["reset", "panel_reset"]]},
        ]),
        _group("button", "", "panel_button", [
            _toggle("panel_button", "panel_button_short"),
            _toggle("panel_open_on_shot", "panel_open_on_shot_short"),
            _slider("@button_cm", "panel_button_size", 2, 20, 1, " cm"),
            {"type": "colors", "key": "panel_button_color"},
        ]),
        _group("lens", "", "vr_lens_group", [_slider("live_interval_s", None, 1, 10, 1, fmt="vr_live_value")]),
        _group("overlay", "", "overlay_card", [_toggle("overlay", "overlay_on")]),
    ]},
    # 🌐 Übersetzung – gleiche Reihenfolge wie Optionen → Übersetzung → Übersetzungsdienst
    {"id": "tr", "label": "vr_tab_tr", "groups": [
        _group("tr_mode", "🤖", "tr_route", [
            _ui(_choice("tr_route", None, [("auto", "tr_route_auto"), ("manual", "tr_route_manual")]),
                noai="vr_tr_route_noai"),
            _ui(_choice("tr_classify", "tr_classify", [("rules", "tr_classify_short_rules"),
                                                       ("ai", "tr_classify_short_ai")]), when="auto"),
            _ui(_toggle("tr_auto", "tr_auto")),
        ]),
        _group("tr_services", "🧩", "vr_tr_services", [
            _pick("tr_method", "tr_main"),
            _pick("tr_translate_method", "tr_mode_translate"),
            _pick("tr_explain_method", "tr_mode_explain"),
            _pick("tr_answer_method", "tr_mode_answer"),
        ]),
        _group("tr_lang", "🗣", "vr_tr_languages", [
            _pick("tr_source", "tr_source"),
            _pick("tr_target", "tr_target"),
        ]),
        # 💾 Lokales Bild-LLM (Ollama): wie lange das Modell nach der letzten Anfrage im Grafikspeicher bleibt
        _group("tr_keep", "💾", "vr_keep_group", [
            _ui(_choice("tr_vision_keep_alive", "tr_vision_keep", [(v, KEEP_SHORT.get(v, "tr_vision_keep_" + v))
                                                       for v in vision.KEEP_ALIVE], cols=4)),
            {"type": "hint", "hint": "tr_vision_keep_hint"},
        ]),
    ]},
]

# 🧩 Auswahl-Listen für Dienste je Aufgabe (Schlüssel in ui.json) → ihre Aufgabe
TASK_PICKS = ("tr_translate_method", "tr_explain_method", "tr_answer_method")
TASK_MODES = {"tr_translate_method": "translate", "tr_explain_method": "explain", "tr_answer_method": "answer"}

# Seiten, deren Größe man unter 🪟 einstellen kann (wie vr_panel.PAGES)
SIZE_PAGES = [("translate", "vr_page_translate"), ("gallery", "nav_gallery"), ("settings", "panel_settings")]


def layer_keys() -> list[str]:
    """Alle layer.json-Schlüssel, die die Seite liest (für den Vertrag mit dem Dienst)."""
    keys = []
    for tab in TABS:
        for group in tab["groups"]:
            for item in group["items"]:
                if item.get("store") == "ui":
                    continue  # steht in ui.json
                for key in [item.get("key", ""), *item.get("keys", [])]:  # nudge: zwei Schlüssel
                    if key and not key.startswith("@") and key not in keys:
                        keys.append(key)
    return keys


def text_keys() -> list[str]:
    """Alle i18n-Schlüssel der Seite (für den Vertrag mit dem Dienst)."""
    keys = ["panel_settings", "panel_size", "panel_size_later", "tr_tasks_same", "tr_tasks_off", "tr_model",
            "vr_tr_auto_short"] + [k for _, k in SIZE_PAGES]
    for tab in TABS:
        keys.append(tab["label"])
        for group in tab["groups"]:
            keys.append(group["title"])
            for item in group["items"]:
                for k in ("label", "fmt", "hint", "empty", "noai"):
                    if item.get(k):
                        keys.append(item[k])
                for _, label in item.get("options", []):
                    if not label.startswith("="):
                        keys.append(label)
                for _, label in item.get("actions", []):
                    keys.append(label)
    return list(dict.fromkeys(keys))


def find(key: str) -> dict | None:
    for tab in TABS:
        for group in tab["groups"]:
            for item in group["items"]:
                if item.get("key") == key:
                    return item
    return None


def snap(item: dict, value: float) -> int:
    """Schieber-Wert auf Schrittweite + Grenzen bringen."""
    lo, hi, step = item["min"], item["max"], max(1, item["step"])
    v = lo + round((value - lo) / step) * step
    return int(max(lo, min(hi, v)))


# ------------------------------------------------------------ 🌐 Übersetzung (Werte in ui.json)
def model_method(cfg: dict, key: str) -> str:
    """KI hinter einer 🧩-Auswahl (Main / Übersetzen / Kontext / Frage), bei der man das Modell
    wählen kann – "" = keine (kein KI-Dienst, „Wie Main“ oder eigener Befehl ohne Modell)."""
    from core import llm_translator as L
    if key == "tr_method":
        method = cfg.get("tr_method", "")
    elif key in TASK_PICKS:
        method = cfg.get(key) or ""
    else:
        return ""
    if method not in L.MODEL_KEYS or (method == L.METHOD_LLM_CUSTOM and not L.custom_has_model(cfg)):
        return ""
    return method


def task_empty_text(cfg: dict, key: str) -> str:
    """Text für "" bei 🧩 Übersetzen / Kontext / Frage – wie in Optionen → Übersetzung."""
    from core import llm_translator as L
    from core.i18n import tr
    main_ai = L.is_llm(cfg.get("tr_method", "")) or key == L.TRANSLATE_KEY
    return tr("tr_tasks_same") if main_ai else tr("tr_tasks_off")


def model_value(cfg: dict, key: str) -> str:
    """Modell einer 🧩-Auswahl: Main = das der KI, Aufgabe = ihr eigenes (sonst das der KI)."""
    from core import llm_translator as L
    method = model_method(cfg, key)
    if not method:
        return ""
    if key in TASK_MODES:
        return L.task_model_of(cfg, TASK_MODES[key], method)
    return L.model_of(method, cfg)


def model_setting(cfg: dict, key: str) -> str:
    """ui.json-Schlüssel, in den das Modell einer 🧩-Auswahl kommt."""
    from core import llm_translator as L
    if key in TASK_MODES:
        return L.TASK_MODEL_KEYS[TASK_MODES[key]]  # eigenes Modell der Aufgabe
    return L.MODEL_KEYS[model_method(cfg, key)]


def pick_text(cfg: dict, key: str) -> str:
    """Was auf dem Knopf einer 🧩-Auswahl steht (Dienst bzw. Modell „@model:<Auswahl>“)."""
    from core import llm_translator as L
    from core.i18n import tr
    if key.startswith("@model:"):
        return model_value(cfg, key[7:]) or "–"
    value = cfg.get(key) or ""
    if key in TASK_PICKS and not value:
        return task_empty_text(cfg, key)
    return tr("tr_m_" + value) if value else "–"


def pick_items(cfg: dict, key: str) -> list[tuple]:
    """Auswahl-Liste im VR-Panel: [(Wert, Text, gewählt)] – Wert None = Überschrift.
    🧩 Übersetzen: alle eingerichteten Dienste · Kontext / Frage: nur KIs · „@model:<Auswahl>“: Modelle.
    Wie die Dropdowns in Optionen → Übersetzung (⭐ Favoriten gelten auch hier)."""
    from core import llm_translator as L
    from core import translation, vision
    from core.i18n import tr
    if key.startswith("@model:"):
        method = model_method(cfg, key[7:])
        current = model_value(cfg, key[7:])
        models = L.models_for(method)  # Bild-LLM: installierte Ollama-Modelle zuerst
        if current and current not in models:
            models.append(current)
        items = []
        for m in models:
            badge = vision.badge_key(m)
            items.append((m, m + (f"   {tr(badge)}" if badge else ""), m == current))
        return items
    current = cfg.get(key) or ""
    items = [("", task_empty_text(cfg, key), not current)]
    methods = translation.favorites_only(cfg, translation.configured_methods(cfg), keep=(current,))
    if current and current not in methods:
        methods.append(current)
    if key == L.TRANSLATE_KEY:
        for title, group in translation.method_groups(methods):
            if group:
                items.append((None, tr(title), False))
                items += [(m, tr("tr_m_" + m), m == current) for m in group]
    else:
        items += [(m, tr("tr_m_" + m), m == current) for m in methods if L.is_llm(m)]
    return items
