"""Schnelle Tests für die UI-Logik (ohne Fenster). Start: python3 -m pytest -q"""
import re
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent


# ---------------------------------------------------------------- Texte
def test_every_text_has_de_and_en():
    from core.i18n import TEXTS
    missing = [k for k, v in TEXTS.items() if not (v.get("de") and v.get("en"))]
    assert not missing, f"ohne de/en: {missing}"


def test_used_text_keys_exist():
    """Jeder tr("…")-Schlüssel im Code steht auch in i18n.py."""
    from core.i18n import TEXTS
    used = set()
    for py in (ROOT / "UI").rglob("*.py"):
        # nur ganze Schlüssel – tr("combo_" + c) wird erst zur Laufzeit zusammengesetzt
        used |= set(re.findall(r'\btr\("([a-z0-9_]+)"\s*[,)]', py.read_text(encoding="utf-8")))
    assert not used - set(TEXTS), f"fehlen in i18n.py: {sorted(used - set(TEXTS))}"


# ------------------------------------------------------ Namensschilder
@pytest.mark.parametrize("lines, expected", [
    (["dkw_cat", "Mýstico_o", "Minoric", "he/him", "lease to Drop"], False),
    (["xX_Fox_Xx", "she / they", "Trusted User", "[NOVA] Club Nova", "Mystic Fox"], False),
    (["Please do not touch", "the artwork"], True),
    (["このワールドへようこそ", "ルールを守ってください"], True),
    (["さくら", "猫丸"], False),
])
def test_nameplates_are_not_text(lines, expected):
    from core.tags import has_real_text
    assert has_real_text(lines) is expected


# --------------------------------------------------------- layer.json
def test_shutter_and_mode_button_never_equal(tmp_path, monkeypatch):
    from core import layer_config
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    cfg = layer_config.update("shutter", "left")   # Standard-Typ-Taste ist links
    assert cfg["shutter"] == "left" and cfg["mode_button"] != "left"
    cfg = layer_config.update("mode_button", "left")
    assert cfg["mode_button"] == "left" and cfg["shutter"] != "left"


def _rust_value(src: str):
    """Rust-Standardwert aus config.rs → Python-Wert wie in layer.json.
    7.0 → 7.0 · vec!["wayvr".into()] → ["wayvr"] · IconPosition::BottomLeft → "bottom_left" """
    src = src.strip()
    if src in ("true", "false"):
        return src == "true"
    if src.startswith("vec!["):
        return re.findall(r'"([^"]*)"', src)
    text = re.fullmatch(r'"([^"]*)"(?:\.into\(\)|\.to_string\(\))?', src)
    if text:  # "#5b8dc9".into() → "#5b8dc9"
        return text.group(1)
    if re.fullmatch(r"-?\d+(\.\d+)?", src):
        return float(src)
    enum = re.fullmatch(r"(?:\w+::)+(\w+)", src)  # auch crate::panel::Anchor::Left
    if enum:  # CamelCase → snake_case (wie serde rename_all)
        return re.sub(r"(?<!^)(?=[A-Z])", "_", enum.group(1)).lower()
    raise AssertionError(f"unbekannter Rust-Wert: {src}")


def test_layer_defaults_match_rust():
    """layer_config.py und layer/src/config.rs müssen dieselben Namen + Standardwerte haben –
    sonst liest der Layer eine Einstellung nicht oder startet mit einem anderen Wert."""
    from core import layer_config
    rs = (ROOT / "layer/src/config.rs").read_text(encoding="utf-8")
    body = re.search(r"impl Default for LayerConfig \{.*?Self \{(.*?)\n\s*\}", rs, re.S).group(1)
    rust = {k: _rust_value(v) for k, v in re.findall(r"^\s*(\w+):\s*(.+?),\s*$", body, re.M)}
    struct = re.search(r"pub struct LayerConfig \{(.*?)\n\}", rs, re.S).group(1)
    fields = re.findall(r"pub (\w+):", struct)
    # Zahlen als float vergleichen (Python 7 == Rust 7.0)
    python = {k: float(v) if isinstance(v, (int, float)) and not isinstance(v, bool) else v
              for k, v in layer_config.DEFAULTS.items()}
    assert sorted(fields) == sorted(rust), "impl Default in config.rs vergisst ein Feld"
    assert python == rust


def test_layer_choices_match_rust_enums():
    """Auswahl-Listen in Python = Varianten der Rust-Enums."""
    from core import layer_config
    rs = (ROOT / "layer/src/config.rs").read_text(encoding="utf-8")

    def variants(name):
        body = re.search(rf"pub enum {name} \{{(.*?)\}}", rs, re.S).group(1)
        return tuple(_rust_value("X::" + v) for v in re.findall(r"(\w+),", body))

    assert variants("Combo") == layer_config.COMBOS
    assert variants("DaemonMode") == layer_config.DAEMON_MODES
    assert set(variants("IconPosition")) == set(layer_config.ICON_POSITIONS)


# ----------------------------------------------------------- Version
def test_version_everywhere_the_same():
    from core.version import VERSION
    for crate in ("layer", "daemon"):
        cargo = (ROOT / crate / "Cargo.toml").read_text(encoding="utf-8")
        assert re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.M).group(1) == VERSION, crate
    pkgbuild = (ROOT / "packaging/aur/PKGBUILD").read_text(encoding="utf-8")
    assert re.search(r"^pkgver=(\S+)", pkgbuild, re.M).group(1) == VERSION.replace("-", "_")


# ------------------------------------------------------ KI-Übersetzer
def test_llm_custom_command_placeholders():
    from core import llm_translator as L
    cfg = {"tr_llm_custom_cmd": "tool --to {target} {prompt}"}
    argv, stdin = L.build_command(L.METHOD_LLM_CUSTOM, cfg, "PROMPT", "t", "", "de")
    assert argv == ["tool", "--to", "de", "PROMPT"] and stdin is None
    cfg = {"tr_llm_custom_cmd": "ollama run llama3.2"}
    argv, stdin = L.build_command(L.METHOD_LLM_CUSTOM, cfg, "PROMPT", "t", "", "de")
    assert stdin == "PROMPT"  # ohne {prompt} → über stdin


def test_llm_custom_model_choice():
    """Modell-Auswahl beim eigenen Befehl: ersetzt {model} bzw. das Modell nach „ollama run“."""
    from core import llm_translator as L
    cfg = {"tr_llm_custom_cmd": "ollama run llama3.2 {prompt}"}
    assert L.custom_has_model(cfg) and L.model_of(L.METHOD_LLM_CUSTOM, cfg) == "llama3.2"
    cfg["tr_llm_custom_model"] = "qwen3:8b"
    argv, _ = L.build_command(L.METHOD_LLM_CUSTOM, cfg, "P", "t", "", "de")
    assert argv == ["ollama", "run", "qwen3:8b", "P"]
    cfg = {"tr_llm_custom_cmd": "tool -m {model} {prompt}", "tr_llm_custom_model": "x1"}
    argv, _ = L.build_command(L.METHOD_LLM_CUSTOM, cfg, "P", "t", "", "de")
    assert argv == ["tool", "-m", "x1", "P"]
    cfg = {"tr_llm_custom_cmd": "tool {prompt}", "tr_llm_custom_model": "x1"}
    assert not L.custom_has_model(cfg) and L.model_of(L.METHOD_LLM_CUSTOM, cfg) == ""


def test_llm_grok_command():
    from core import llm_translator as L
    argv, stdin = L.build_command(L.METHOD_GROK, {}, "P", "t", "", "de")
    assert argv == ["grok", "-p", "P", "--output-format", "plain", "--no-auto-update", "-m", "grok-4.7"]
    assert stdin is None and L.manual_install_command(L.METHOD_GROK) == L.GROK_INSTALLER


def test_llm_claude_model_flag():
    from core import llm_translator as L
    argv, _ = L.build_command(L.METHOD_CLAUDE, {"tr_llm_claude_model": "opus"}, "P", "t", "", "de")
    assert argv == ["claude", "-p", "P", "--model", "opus"]


def test_main_dropdown_only_configured(monkeypatch):
    from core import llm_translator as L, translation
    from core.config import DEFAULTS
    monkeypatch.setattr(L, "installed", lambda m: False)
    monkeypatch.setattr(translation.T, "libretranslate_installed", lambda: False)
    cfg = dict(DEFAULTS)
    assert translation.configured_methods(cfg) == ["lingva", "google"]
    cfg["tr_deepl_key"] = "abc"
    assert "deepl" in translation.configured_methods(cfg)
    cfg["tr_method"] = "llm_gemini"  # gewählt = immer dabei
    assert "llm_gemini" in translation.configured_methods(cfg)


def test_main_dropdown_favorites(monkeypatch):
    from core import llm_translator as L, translation
    from core.config import DEFAULTS
    monkeypatch.setattr(L, "installed", lambda m: False)
    monkeypatch.setattr(translation.T, "libretranslate_installed", lambda: False)
    cfg = dict(DEFAULTS, tr_deepl_key="abc")
    assert translation.menu_methods(cfg) == ["lingva", "google", "deepl"]  # nichts favorisiert
    cfg["tr_favorites"] = ["deepl"]
    assert translation.menu_methods(cfg) == ["lingva", "deepl"]  # lingva = gerade gewählt
    cfg["tr_method"] = "deepl"
    assert translation.menu_methods(cfg) == ["deepl"]
    cfg["tr_favorites"] = ["llm_gemini"]  # Favorit nicht eingerichtet → wie bisher
    assert translation.menu_methods(cfg) == ["lingva", "google", "deepl"]


# ------------------------------------------------------ Paket per Knopf
@pytest.mark.parametrize("os_release, expected", [
    ('ID=arch\n', "sudo pacman -S wl-clipboard"),
    ('ID=cachyos\nID_LIKE="arch"\n', "sudo pacman -S wl-clipboard"),
    ('ID=fedora\n', "sudo dnf install wl-clipboard"),
    ('ID=nobara\nID_LIKE="rhel centos fedora"\n', "sudo dnf install wl-clipboard"),
    ('ID=ubuntu\nID_LIKE=debian\n', "sudo apt install wl-clipboard"),
    ('ID="opensuse-tumbleweed"\nID_LIKE="opensuse suse"\n', "sudo zypper install wl-clipboard"),
])
def test_manual_install_command(os_release, expected):
    from core import pkginstall
    assert pkginstall.manual_command("wl-clipboard", os_release) == expected


def test_install_command_uses_pkexec(monkeypatch):
    from core import pkginstall
    monkeypatch.setattr(pkginstall.shutil, "which", lambda b: f"/usr/bin/{b}")
    monkeypatch.setattr(pkginstall.Path, "exists", lambda self: False)
    cmd = pkginstall.install_command("wl-clipboard", "ID=fedora\n")
    assert cmd == ["pkexec", "/usr/bin/dnf", "install", "-y", "wl-clipboard"]


def test_fallback_reports_used_service(monkeypatch):
    from core import translation
    from core.config import DEFAULTS
    tried = []

    def fake_try(method, text, cfg, progress=None, image=None):
        tried.append(method)
        return (None, "kaputt") if method == "llm_claude" else ("Hallo", "")

    monkeypatch.setattr(translation, "_try", fake_try)
    cfg = dict(DEFAULTS, tr_method="llm_claude")
    assert translation.translate_text_used("Hello", cfg) == ("Hallo", "lingva")
    assert tried == ["llm_claude", "lingva"]


def test_gemini_json_answer():
    from core import llm_translator as L
    out = 'Loaded cached credentials.\n{"response": "Hallo Welt", "stats": {}}'
    assert L._gemini_response(out) == "Hallo Welt"
    assert L._gemini_response("nur Text") == "nur Text"


def test_codex_prompt_via_stdin(tmp_path, monkeypatch):
    """Falsches codex: schreibt stdin in die --output-last-message-Datei."""
    from core import llm_translator as L
    fake = tmp_path / "codex"
    fake.write_text('#!/bin/sh\nwhile [ "$1" != "--output-last-message" ]; do shift; done\n'
                    'cat > "$2"\necho "progress noise"\n')
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:/usr/bin:/bin")
    argv, stdin = L.build_command(L.METHOD_CHATGPT, {"tr_llm_chatgpt_model": "gpt-5.6-luna"},
                                  "P", "t", "", "de")
    assert argv[-1] == "-" and stdin == "P" and "gpt-5.6-luna" in argv
    out = L.translate(L.METHOD_CHATGPT, {"tr_llm_chatgpt_model": "gpt-5.6-luna"}, "Hi", "", "de")
    assert "Translate the following text into German" in out and "progress" not in out


def test_terminal_command(monkeypatch):
    from core import terminal
    monkeypatch.setattr(terminal.shutil, "which", lambda n: "/usr/bin/konsole" if n == "konsole" else None)
    cmd = terminal.command(["/home/x/.local/bin/claude"], "Enter")
    assert cmd[:4] == ["konsole", "-e", "bash", "-c"] and cmd[4].startswith("/home/x/.local/bin/claude;")


def test_logged_in_detects_credentials(tmp_path, monkeypatch):
    from core import llm_translator as L
    monkeypatch.setattr(L.Path, "home", lambda: tmp_path)
    monkeypatch.delenv("GEMINI_API_KEY", raising=False)
    assert L.logged_in(L.METHOD_GEMINI) is False
    (tmp_path / ".gemini").mkdir()
    (tmp_path / ".gemini" / "oauth_creds.json").write_text("{}")
    assert L.logged_in(L.METHOD_GEMINI) is True


def test_broken_npm_claude_is_detected(tmp_path, monkeypatch):
    """npm-Claude ohne Programm-Datei ("native binary not installed") → Neu installieren."""
    from core import llm_translator as L
    pkg = tmp_path / "lib" / "node_modules" / "@anthropic-ai" / "claude-code"
    pkg.mkdir(parents=True)
    shim = pkg / "cli.sh"
    shim.write_text("#!/bin/sh\necho 'Error: claude native binary not installed.' >&2\nexit 1\n")
    shim.chmod(0o755)
    (tmp_path / "bin").mkdir()
    (tmp_path / "bin" / "claude").symlink_to(shim)
    monkeypatch.setattr(L, "NPM_PREFIX", tmp_path)
    monkeypatch.setenv("PATH", "/usr/bin:/bin")
    assert L.installed(L.METHOD_CLAUDE) and L.broken(L.METHOD_CLAUDE)
    monkeypatch.setattr(L.shutil, "which", lambda n: f"/usr/bin/{n}")
    steps = [s() for s in L.install_steps(L.METHOD_CLAUDE)]
    assert steps[0][1] == "uninstall" and steps[-1] == ["bash", "-c", L.CLAUDE_INSTALLER]


def test_ai_task_changes_prompt_and_cache_key():
    from core import llm_translator as L, translation
    from core.config import DEFAULTS
    answer = L.make_prompt("Q?", "", "de", L.MODE_ANSWER)
    assert "EXACTLY as" in answer and "<<<\nQ?\n>>>" in answer
    assert "Explain" in L.make_prompt("x", "", "de", L.MODE_EXPLAIN)
    cfg = dict(DEFAULTS, tr_method="llm_claude")
    plain = translation._key(cfg)
    assert translation._key(dict(cfg, tr_llm_mode="answer")) != plain
    # bei Lingva spielt die Aufgabe keine Rolle
    assert translation._key(dict(cfg, tr_method="lingva", tr_llm_mode="answer")) == \
        translation._key(dict(cfg, tr_method="lingva"))


def test_ocr_translation_has_priority_over_background(monkeypatch):
    """Beim Start erkennt der Hintergrund alle Fotos – die Übersetzung darf
    trotzdem nicht bis zum Ende warten müssen."""
    import threading
    import time
    from core import ocr

    class SlowEngine:
        def __call__(self, path):
            time.sleep(0.05)
            return type("R", (), {"txts": [path]})()

    monkeypatch.setattr(ocr, "_engine", SlowEngine())
    stop = threading.Event()

    def background():
        while not stop.is_set():
            ocr.read_text("bg")

    workers = [threading.Thread(target=background, daemon=True) for _ in range(2)]
    for w in workers:
        w.start()
    time.sleep(0.2)
    start = time.monotonic()
    assert ocr.read_text("main", priority=True) == "main"
    waited = time.monotonic() - start
    stop.set()
    for w in workers:
        w.join(timeout=2)
    assert waited < 0.5  # höchstens das laufende Foto abwarten


def test_gemini_api_key_login_is_detected(tmp_path, monkeypatch):
    from core import llm_translator as L
    monkeypatch.setattr(L.Path, "home", lambda: tmp_path)
    for var in ("GEMINI_API_KEY", "GOOGLE_API_KEY"):
        monkeypatch.delenv(var, raising=False)
    (tmp_path / ".gemini").mkdir()
    (tmp_path / ".gemini" / "settings.json").write_text(
        '{"security": {"auth": {"selectedType": "gemini-api-key"}}}')
    assert L.logged_in(L.METHOD_GEMINI) is True


def test_gemini_runs_in_trusted_mode(tmp_path, monkeypatch):
    """Ohne GEMINI_CLI_TRUST_WORKSPACE bricht Gemini mit Fehler 55 ab."""
    from core import llm_translator as L
    fake = tmp_path / "gemini"
    fake.write_text('#!/bin/sh\n[ "$GEMINI_CLI_TRUST_WORKSPACE" = true ] || '
                    '{ printf "\\033[31mnot trusted\\033[0m" >&2; exit 55; }\n'
                    'echo \'{"response": "Hallo"}\'\n')
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:/usr/bin:/bin")
    assert L.translate(L.METHOD_GEMINI, {}, "Hello", "", "de") == "Hallo"


def test_llm_timeout_names_rate_limit(tmp_path, monkeypatch):
    from core import llm_translator as L
    fake = tmp_path / "gemini"
    fake.write_text('#!/bin/sh\necho "Attempt 1 failed with status 429" >&2\nsleep 5\n')
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:/usr/bin:/bin")
    monkeypatch.setattr(L, "RETRIES", 1)
    tries = []
    cfg = {"tr_llm_gemini_retry": True, "tr_llm_gemini_retry_s": 1}
    with pytest.raises(L.LLMError, match="Anfrage-Limit"):
        L.translate(L.METHOD_GEMINI, cfg, "Hello", "", "de", on_retry=tries.append)
    assert tries == [2]  # einmal neu gesendet


def test_llm_retry_second_attempt_wins(tmp_path, monkeypatch):
    """Erster Versuch hängt, zweiter antwortet sofort → Antwort vom zweiten."""
    from core import llm_translator as L
    flag = tmp_path / "second"
    fake = tmp_path / "gemini"
    fake.write_text("#!/bin/sh\n"
                    f"if [ -e {flag} ]; then echo '{{\"response\": \"Hallo\"}}'; "
                    f"else touch {flag}; sleep 5; fi\n")
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:/usr/bin:/bin")
    cfg = {"tr_llm_gemini_retry": True, "tr_llm_gemini_retry_s": 1}
    assert L.translate(L.METHOD_GEMINI, cfg, "Hello", "", "de") == "Hallo"
    # Claude: Standard aus
    assert L.retry_settings(L.METHOD_CLAUDE, {})[0] is False


def test_history_add_and_limit(tmp_path, monkeypatch):
    from core import history
    monkeypatch.setattr(history, "HISTORY_FILE", tmp_path / "history.json")
    monkeypatch.setattr(history, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(history, "MAX_ENTRIES", 3)
    assert history.add("a.png", "Hi", "Hallo", "lingva")
    assert history.add("a.png", "Hi", "Hallo", "lingva") is None  # doppelt → nichts
    for i in range(5):
        history.add(f"{i}.png", "x", f"t{i}", "google")
    entries = history.load()
    assert len(entries) == 3 and entries[0]["tr"] == "t4"  # neueste zuerst
    history.add("x.png", "a", "b", "g")
    history.add("y.png", "c", "d", "g")
    assert history.add("x.png", "a", "b", "g") is None  # schon drin (nicht nur ganz oben)
    history.clear()
    assert history.load() == []


def test_corrected_ocr_replaces_old_translations(tmp_path, monkeypatch):
    from core import translation
    monkeypatch.setattr(translation, "CACHE_FILE", tmp_path / "translations.json")
    monkeypatch.setattr(translation, "CONFIG_DIR", tmp_path)
    photo = tmp_path / "p.png"
    translation.set_ocr(photo, "Helo wrld")
    assert translation.ocr_text(photo) == "Helo wrld"
    translation.set_ocr(photo, "Hello world")
    assert translation.ocr_text(photo) == "Hello world"


def test_privacy_note_for_every_service():
    """Jeder Dienst hat einen ☁/🔒-Hinweis; lokales LibreTranslate verschickt nichts."""
    from core import translation
    for m in translation.METHODS:
        text = translation.privacy_text(m)
        assert text and not text.startswith("privacy_") and "{" not in text, m
    assert translation.privacy("libre") == "local"
    assert translation.privacy("llm_chatgpt") == "cloud"


# ------------------------------------------------ KI-Antwort live (Stream)
@pytest.mark.parametrize("method, script, expected", [
    ("llm_claude",
     'echo \'{"type":"system","subtype":"init"}\'\n'
     'echo \'{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Hal"}}}\'\n'
     'sleep 0.3\n'
     'echo \'{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"lo Welt"}}}\'\n'
     'echo \'{"type":"result","subtype":"success","is_error":false,"result":"Hallo Welt"}\'\n',
     "Hallo Welt"),
    ("llm_gemini",
     'echo "Loaded cached credentials."\n'
     'echo \'{"type":"init","session_id":"x"}\'\n'
     'echo \'{"type":"message","role":"user","content":"prompt"}\'\n'
     'echo \'{"type":"message","role":"assistant","content":"Hal","delta":true}\'\n'
     'sleep 0.3\n'
     'echo \'{"type":"message","role":"assistant","content":"lo Welt","delta":true}\'\n'
     'echo \'{"type":"result","status":"success"}\'\n',
     "Hallo Welt"),
    ("llm_custom", 'printf "Hal"; sleep 0.3; printf "lo Welt"\n', "Hallo Welt"),
])
def test_llm_streams_partial_answer(tmp_path, monkeypatch, method, script, expected):
    """Falsche KI-Programme schreiben die Antwort in Häppchen → on_partial sieht Zwischenstände,
    das Endergebnis ist die ganze Antwort."""
    from core import llm_translator as L
    name = {"llm_claude": "claude", "llm_gemini": "gemini", "llm_custom": "fakellm"}[method]
    fake = tmp_path / name
    fake.write_text("#!/bin/sh\n" + script)
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:/usr/bin:/bin")
    monkeypatch.setattr(L._Stream, "EVERY", 0)
    seen = []
    cfg = {"tr_llm_custom_cmd": "fakellm {prompt}"}
    assert L.translate(method, cfg, "Hello", "", "de", on_partial=seen.append) == expected
    assert "Hal" in seen and seen[-1] == expected


def test_llm_stream_error_is_reported(tmp_path, monkeypatch):
    from core import llm_translator as L
    fake = tmp_path / "gemini"
    fake.write_text('#!/bin/sh\necho \'{"type":"result","status":"error","error":{"message":"Quota exceeded"}}\'\nexit 1\n')
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:/usr/bin:/bin")
    with pytest.raises(L.LLMError, match="Quota exceeded"):
        L.translate(L.METHOD_GEMINI, {}, "Hello", "", "de", on_partial=lambda s: None)


def test_llm_stream_flags():
    from core import llm_translator as L
    argv, _ = L.build_command(L.METHOD_CLAUDE, {}, "P", "t", "", "de", stream=True)
    assert "stream-json" in argv and "--include-partial-messages" in argv
    argv, _ = L.build_command(L.METHOD_GEMINI, {}, "P", "t", "", "de", stream=True)
    assert argv[argv.index("--output-format") + 1] == "stream-json"
    argv, stdin = L.build_command(L.METHOD_CHATGPT, {}, "P", "t", "", "de", stream=True)
    assert "--json" in argv and argv[-1] == "-" and stdin == "P"
    # ohne Stream wie bisher
    assert "stream-json" not in L.build_command(L.METHOD_CLAUDE, {}, "P", "t", "", "de")[0]


# --------------------------------------------------- VR-Overlay (Bild)
def test_ocr_lines_get_bounding_boxes():
    from core import ocr
    lines = ocr.to_lines(["Hallo", " ", "Welt"],
                         [[[10, 5], [50, 6], [50, 20], [10, 19]], [[0, 0]] * 4, [[3, 30], [40, 30], [41, 45], [2, 44]]])
    assert lines == [{"text": "Hallo", "box": [10, 5, 50, 20]}, {"text": "Welt", "box": [2, 30, 41, 45]}]
    assert ocr.to_lines(["x"], None) == [{"text": "x", "box": None}]


def test_overlay_pairs_lines_or_one_block():
    from core import overlay
    lines = [{"text": "a", "box": [0, 0, 10, 5]}, {"text": "b", "box": [0, 10, 20, 15]}]
    assert overlay.pair_lines(lines, "A\nB") == [([0, 0, 10, 5], "A"), ([0, 10, 20, 15], "B")]
    assert overlay.pair_lines(lines, "nur eine Zeile") is None       # → ein großes Kästchen
    assert overlay.union_box(lines, (100, 50)) == [0, 0, 20, 15]
    assert overlay.union_box([{"text": "x", "box": None}], (100, 50)) == [0, 0, 100, 50]


def test_overlay_image_is_transparent_with_boxes(tmp_path, monkeypatch):
    from PyQt6.QtGui import QGuiApplication, QImage
    app = QGuiApplication.instance() or QGuiApplication([])  # noqa: F841 – Schrift braucht eine App
    from core import overlay
    monkeypatch.setattr(overlay, "overlay_file", lambda: tmp_path / "overlay" / "overlay.png")
    lines = [{"text": "Welcome", "box": [20, 20, 300, 60]}]
    path = overlay.write("ViewShot_1.png", (2000, 400), lines, "Willkommen")
    img = QImage(str(path))
    assert (img.width(), img.height()) == (1024, 205)              # verkleinert, Seitenverhältnis bleibt
    assert img.text("ViewShot-For") == "ViewShot_1.png"
    assert img.pixelColor(1000, 200).alpha() == 0                   # außerhalb: durchsichtig
    assert img.pixelColor(12, 20).alpha() > 150                     # im Kästchen: grau
    assert not (tmp_path / "overlay" / ".overlay.png.part").exists()


# ------------------------------------------- 🖼 lokales Bild-LLM (Ollama)
@pytest.fixture
def fake_ollama():
    """Mini-Ollama auf einem freien Port: /api/version, /api/tags, /api/show, /api/generate."""
    import json
    import threading
    from http.server import BaseHTTPRequestHandler, HTTPServer

    seen = {}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def _json(self, data, code=200):
            body = json.dumps(data).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            if self.path == "/api/version":
                self._json({"version": "0.99"})
            elif self.path == "/api/tags":
                self._json({"models": [{"name": "qwen2.5vl:7b"}, {"name": "llama3.2:3b"}]})

        def do_POST(self):
            req = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            if self.path == "/api/show":
                caps = ["completion", "vision"] if "vl" in req["model"] else ["completion"]
                return self._json({"capabilities": caps})
            seen.update(req)
            seen.setdefault("all", []).append(req)
            if not req.get("stream", True):  # Schritt 1 bei „Frage beantworten“: JA/NEIN
                return self._json({"response": seen.get("verdict", "NO"), "done": True})
            if req["model"] == "fehlt":
                return self._json({"error": "model 'fehlt' not found"}, 404)
            self.send_response(200)
            self.send_header("Content-Type", "application/x-ndjson")
            self.end_headers()
            for part in ["1) Willkommen", " im Hotel\n2) Bitte nicht", " anfassen"]:
                self.wfile.write((json.dumps({"response": part, "done": False}) + "\n").encode())
                self.wfile.flush()
            self.wfile.write((json.dumps({"response": "", "done": True}) + "\n").encode())

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    yield f"http://127.0.0.1:{server.server_port}", seen
    server.shutdown()


def test_vision_lists_only_image_models(fake_ollama):
    from core import vision
    url, _ = fake_ollama
    assert vision.running(url)
    assert vision.vision_models(url) == ["qwen2.5vl:7b"]
    assert vision.model_list(url)[0] == "qwen2.5vl:7b"
    assert not vision.running("http://127.0.0.1:9")  # nichts da → False, kein Hängen


def test_vision_translates_line_by_line_with_photo(fake_ollama, tmp_path):
    from PyQt6.QtGui import QColor, QImage
    from core import llm_translator as L
    url, seen = fake_ollama
    photo = tmp_path / "p.png"
    img = QImage(40, 20, QImage.Format.Format_RGB32)
    img.fill(QColor("white"))
    img.save(str(photo))
    cfg = {"tr_vision_url": url, "tr_llm_vision_model": "qwen2.5vl:7b"}
    parts = []
    out = L.translate(L.METHOD_VISION, cfg, "Welcome to the hotel\nPlease do not touch", "", "de",
                      on_partial=parts.append, image=photo)
    assert out == "Willkommen im Hotel\nBitte nicht anfassen"      # Nummern entfernt
    assert parts and parts[-1] == out
    assert seen["images"] and seen["stream"] is True and seen["keep_alive"] == "2m"
    assert "1) Welcome to the hotel" in seen["prompt"] and "EXACTLY 2 lines" in seen["prompt"]


def test_translategemma_only_translates_with_its_own_prompt(fake_ollama):
    from core import llm_translator as L
    from core import vision
    url, seen = fake_ollama
    assert "translategemma:4b" in vision.SUGGESTED and "translategemma:12b" in vision.SUGGESTED
    cfg = {"tr_vision_url": url, "tr_llm_vision_model": "translategemma:12b",
           "tr_llm_mode": L.MODE_ANSWER}
    out = L.translate(L.METHOD_VISION, cfg, "Welcome to the hotel\nPlease do not touch", "en", "de")
    assert out == "Willkommen im Hotel\nBitte nicht anfassen"
    assert len(seen["all"]) == 1                                   # keine Quiz-Frage vorher
    assert "system" not in seen["all"][0]
    p = seen["prompt"]
    assert p.startswith("You are a professional English (en) to German (de) translator.")
    assert p.endswith("into German:\n\n\nWelcome to the hotel\nPlease do not touch")
    assert vision.classify({"tr_llm_vision_model": "translategemma:4b"}, "x") == L.MODE_TRANSLATE
    assert "translator into German (de)." in vision.translategemma_prompt("x", "auto", "de")
    assert vision.badge_key("translategemma:12b") == "tr_model_best_translate"
    assert vision.badge_key("translategemma:4b-it-q8_0") == "tr_model_good_translate"
    assert vision.badge_key("qwen2.5vl:7b") == ""


def test_vision_errors_are_readable(fake_ollama):
    from core import llm_translator as L
    url, _ = fake_ollama
    with pytest.raises(L.LLMError, match="fehlt"):
        L.translate(L.METHOD_VISION, {"tr_vision_url": url, "tr_llm_vision_model": "fehlt"}, "x", "", "de")
    with pytest.raises(L.LLMError, match="nicht erreichbar"):
        L.translate(L.METHOD_VISION, {"tr_vision_url": "http://127.0.0.1:9"}, "x", "", "de")


def test_vision_reads_text_ocr_missed(tmp_path, monkeypatch):
    """OCR findet nichts → nur das Bild-LLM darf ran (liest selbst); NO_TEXT → kein Text."""
    from core import translation
    from core.config import DEFAULTS
    monkeypatch.setattr(translation, "CACHE_FILE", tmp_path / "cache.json")
    monkeypatch.setattr(translation, "ocr_text", lambda photo, priority=False: "")
    calls = []

    def fake_try(method, text, cfg, progress=None, image=None):
        calls.append((method, text, image))
        return ("Ausgang", "") if method == "llm_vision" else (None, "nein")

    monkeypatch.setattr(translation, "_try", fake_try)
    photo = tmp_path / "x.png"
    cfg = dict(DEFAULTS, tr_method="llm_vision")
    assert translation.translate_photo(photo, cfg) == ("", "Ausgang", "llm_vision")
    assert calls == [("llm_vision", "", photo)]          # Lingva/Google ohne Text gar nicht erst
    # anderer Dienst ohne Text → wie bisher: nichts
    assert translation.translate_photo(photo, dict(DEFAULTS, tr_method="lingva")) == ("", "", "lingva")
    from core import vision
    assert vision.clean_answer("NO_TEXT", "translate") == ""


@pytest.mark.parametrize("cards, expected", [
    ({"card0": "0x1002"}, "amd"),                       # z. B. RX 9070 XT
    ({"card0": "0x1002", "card1": "0x10de"}, "nvidia"),  # AMD-Onboard + NVIDIA → NVIDIA
    ({"card0": "0x8086"}, ""),                          # nur Intel
    ({}, ""),
])
def test_gpu_vendor(tmp_path, cards, expected):
    from core import vision
    for card, vendor in cards.items():
        (tmp_path / card / "device").mkdir(parents=True)
        (tmp_path / card / "device" / "vendor").write_text(vendor + "\n")
    assert vision.gpu_vendor(tmp_path) == expected


@pytest.mark.parametrize("os_release, vendor, expected", [
    ('ID=cachyos\nID_LIKE="arch"\n', "amd", "sudo pacman -S --needed ollama-rocm && sudo systemctl enable --now ollama"),
    ("ID=arch\n", "nvidia", "sudo pacman -S --needed ollama-cuda && sudo systemctl enable --now ollama"),
    ("ID=arch\n", "", "sudo pacman -S --needed ollama && sudo systemctl enable --now ollama"),
    ("ID=fedora\n", "amd", "curl -fsSL https://ollama.com/install.sh | sh"),
])
def test_ollama_install_script(os_release, vendor, expected):
    from core import vision
    assert vision.install_script(os_release, vendor) == expected


def test_vision_answer_prompt_uses_numbers():
    """Quiz-Prompt fürs Bild-LLM: nummerierte Zeilen, Antwort mit Nummer, Zielsprache."""
    from core import llm_translator as L, translation, vision
    from core.config import DEFAULTS
    p = vision.build_prompt("覆水○○\n元に返らず\n盆に返らず", "", "de", L.MODE_ANSWER, True)
    assert "1) 覆水○○" in p and "3) 盆に返らず" in p and "➜ <number>)" in p and "German" in p
    assert "YES or NO" in vision.classify_prompt("x", True)
    assert "ALWAYS write your reply in German" in vision.system_prompt("de")
    assert vision.clean_answer("YES\n➜ 3) 盆に返らず (…)", "answer") == "➜ 3) 盆に返らず (…)"
    # eigene Cache-Version → alte (falsche) Antworten werden neu gefragt
    key = translation._key(dict(DEFAULTS, tr_method="llm_vision", tr_llm_mode=L.MODE_ANSWER))
    assert "#answer4" in key
    assert p.index("💡") < p.index("➜ <number>)")  # erst nachdenken, dann Nummer


@pytest.mark.parametrize("verdict, used, mode", [("TEXT", "llm_vision", "translate"),
                                                  ("QUIZ", "llm_claude", "answer"),
                                                  ("EXPLAIN", "llm_gemini", "explain")])
def test_auto_main_ai_hands_tasks_to_their_service(fake_ollama, monkeypatch, verdict, used, mode):
    """🤖 Auto: Bild-LLM (Haupt) entscheidet je Foto – übersetzt selbst, Quiz → Claude, Kontext → Gemini.
    Der Haupt-Dienst bleibt dabei, wie er ist."""
    from core import llm_translator as L, translation
    from core.config import DEFAULTS
    url, seen = fake_ollama
    seen["verdict"] = verdict
    asked = {}
    real_try = translation._try

    def fake_try(method, text, cfg, progress=lambda *a: None, image=None):
        if method != L.METHOD_VISION:
            asked.update(method=method, model=L.model_of(method, cfg), mode=cfg["tr_llm_mode"])
            return "cloud", ""
        return real_try(method, text, cfg, progress, image)

    monkeypatch.setattr(translation, "_try", fake_try)
    monkeypatch.setattr(translation, "is_configured", lambda m, cfg: True)
    cfg = dict(DEFAULTS, tr_method="llm_vision", tr_vision_url=url, tr_llm_mode=L.MODE_AUTO,
               tr_classify="ai",  # 🧠 Main-KI entscheidet (Standard wäre ⚡ Regeln)
               tr_answer_method="llm_claude", tr_llm_claude_model="opus",
               tr_explain_method="llm_gemini", tr_target="de")
    # kein Quiz für die ⚡ Regeln – sonst ginge es ohne KI-Frage gleich an „Frage beantworten“
    out, method = translation.translate_text_used("Hallo Welt\nSchild\nText", cfg)
    assert method == used and cfg["tr_method"] == "llm_vision"
    first = seen["all"][0]
    assert first["stream"] is False and "QUIZ, EXPLAIN or TEXT" in first["prompt"]
    if used == "llm_vision":  # normaler Text → Bild-LLM übersetzt selbst (keine 2. Ja/Nein-Frage)
        assert not asked and "EXACTLY 3 lines" in seen["all"][-1]["prompt"] and len(seen["all"]) == 2
    else:
        assert out == "cloud" and asked["method"] == used and asked["mode"] == mode
    if used == "llm_claude":
        assert asked["model"] == "opus"  # Modell = das bei Claude eingestellte
    key = translation._key(cfg)
    assert "#auto" in key and "answer=llm_claude@opus" in key and "explain=llm_gemini" in key


def test_auto_hand_choice_counts_for_this_and_next_photo():
    """🤖 Auto, Aufgabe von Hand umgestellt → aktuelles + nächstes Foto, dann wieder Auto.
    Ohne KI als Main gibt es nur Manuell."""
    from core import translation
    from core.config import DEFAULTS
    cfg = dict(DEFAULTS, tr_method="llm_vision", tr_route="auto", tr_llm_mode="translate",
               tr_auto_once="explain", tr_auto_once_photo="a.png", tr_auto_once_next="")
    mode = lambda name: translation.photo_task_cfg(cfg, name)[0]["tr_llm_mode"]  # noqa: E731
    assert mode("a.png") == "explain" and mode("b.png") == "explain"  # dieses + nächstes
    assert mode("a.png") == "explain"                                 # zurückblättern: gilt noch
    assert mode("c.png") == "auto" and cfg["tr_auto_once"] == ""      # danach wieder Auto
    manual = dict(cfg, tr_route="manual", tr_llm_mode="answer")
    assert translation.task_cfg(manual)["tr_llm_mode"] == "answer"
    libre = dict(cfg, tr_method="libre", tr_llm_mode="auto")          # alter Wert → übersetzen
    assert translation.route_mode(libre) == "manual"
    assert translation.task_cfg(libre)["tr_llm_mode"] == "translate"


def test_switching_to_manual_starts_with_translate():
    """Main → LibreTranslate (= ✋ Manuell) oder Modus → Manuell: Aufgabe „Übersetzen“,
    sonst hinge z. B. „Kontext“ von früher dran und Claude würde gefragt."""
    from core import translation
    from core.config import DEFAULTS
    cfg = dict(DEFAULTS, tr_method="llm_vision", tr_route="auto", tr_llm_mode="explain")
    translation.set_main(cfg, "libre")
    assert cfg["tr_llm_mode"] == "translate" and cfg["tr_route"] == "auto"  # Wunsch bleibt gemerkt
    cfg = dict(DEFAULTS, tr_method="llm_vision", tr_route="auto", tr_llm_mode="answer")
    translation.set_route(cfg, "manual")
    assert cfg["tr_llm_mode"] == "translate"
    cfg["tr_llm_mode"] = "answer"  # in Manuell selbst gewählt → Main-Wechsel ändert nichts
    translation.set_main(cfg, "libre")
    assert cfg["tr_llm_mode"] == "answer"


def test_last_ai_is_remembered_per_photo(tmp_path, monkeypatch):
    """„Letzte KI“: wer die gespeicherte Antwort geschrieben hat (auch beim Zurückblättern)."""
    from core import translation
    from core.config import DEFAULTS
    monkeypatch.setattr(translation, "CACHE_FILE", tmp_path / "translations.json")
    monkeypatch.setattr(translation, "ocr_text", lambda photo, priority=False: "Q?\nA\nB")

    def fake(text, cfg, log, progress, image=None, info=None):
        info.update(method="llm_claude", task="answer")
        return "➜ 2) A", "llm_claude"

    monkeypatch.setattr(translation, "translate_text_used", fake)
    cfg = dict(DEFAULTS, tr_method="llm_vision", tr_route="auto", tr_llm_mode="auto",
               tr_answer_method="llm_claude")
    photo = tmp_path / "a.png"
    translation.translate_photo(photo, cfg)
    assert translation.last_ai(photo, cfg) == ("llm_claude", "answer")
    assert translation.last_ai(tmp_path / "b.png", cfg) is None


def test_manual_task_uses_fixed_service(monkeypatch):
    """Aufgabe von Hand: fester Dienst je Aufgabe – auch wenn der Haupt-Dienst LibreTranslate ist."""
    from core import llm_translator as L, translation
    from core.config import DEFAULTS
    monkeypatch.setattr(translation, "is_configured", lambda m, cfg: True)
    cfg = dict(DEFAULTS, tr_method="libre", tr_answer_method="llm_claude", tr_target="de")
    assert translation.route(dict(cfg, tr_llm_mode="answer"), "x")["tr_method"] == "llm_claude"
    r = translation.route(dict(cfg, tr_llm_mode="explain"), "x")  # kein Kontext-Dienst → übersetzen
    assert (r["tr_method"], r["tr_llm_mode"]) == ("libre", "translate")
    assert L.has_tasks(cfg) and not L.has_tasks(dict(cfg, tr_answer_method=""))
    # Auto ohne KI als Haupt-Dienst: einfache Regel
    auto = dict(cfg, tr_llm_mode="auto")
    assert translation.route(auto, "Welches Tier?\nHund\nKatze")["tr_method"] == "llm_claude"
    assert translation.route(auto, "Willkommen\nim Hotel")["tr_method"] == "libre"
    assert "#answer4=llm_claude@" in translation._key(dict(cfg, tr_llm_mode="answer"))


def test_cloud_answer_prompt_is_numbered():
    from core import llm_translator as L
    p = L.make_prompt("Welche Farbe?\nRot\nBlau", "", "de", L.MODE_ANSWER)
    assert "1) Welche Farbe?\n2) Rot\n3) Blau" in p and "option number" in p


# ------------------------------------------------ 🪟 VR-Panel
def test_panel_numbers_match_photo_lines():
    from ui import vr_panel
    lines = [{"text": "Dog", "box": [0, 0, 5, 5]}, {"text": "Eagle", "box": [0, 9, 5, 14]}]
    assert vr_panel.numbered(lines, "Hund\nAdler") == "①  Hund\n②  Adler"
    assert vr_panel.numbered(lines, "➜ Eagle (Adler)") == "➜ Eagle (Adler)"  # KI-Antwort: so lassen
    assert vr_panel.number(25) == "(26)"


def test_panel_click_from_vr_presses_button(tmp_path, monkeypatch):
    """Klick wie vom Layer (u/v per UDP) → echter Klick auf den Knopf im unsichtbaren Fenster."""
    import os
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import layer_config
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    from ui import vr_panel
    monkeypatch.setattr(vr_panel, "sizes_file", lambda: tmp_path / "panel_sizes.json")
    from ui.mainwindow import MainWindow
    w = MainWindow()
    pw = w.main_page.vr_panel
    pw.refresh(force=True)
    from PyQt6.QtWidgets import QPushButton
    from core.i18n import tr

    def tap(widget):  # Klick wie vom Layer (u/v)
        c = widget.mapTo(pw, widget.rect().center())
        pw.click(c.x() / pw.width(), c.y() / pw.height())
        pw.refresh(force=True)

    def find(text):  # Knopf auf der ⚙ Seite (wird bei jedem Zeichnen neu gebaut)
        return next(b for b in pw.findChildren(QPushButton) if b.isVisible() and text in b.text())

    tap(pw.nav_tabs["settings"])                       # Tab ⚙ unten → Einstellungs-Seite
    assert pw.mode == "settings" and pw.stack.currentIndex() == vr_panel.PAGE_SETTINGS
    assert pw.nav.isVisible() and pw.width() == vr_panel.WIDE
    tap(find(tr("vr_tab_vr")))                         # Überschrift 🥽 VR → klappt auf, 📸 Shot klappt zu (Akkordeon)
    assert pw.set_folded == {"shot", "tr"}
    tap(find(tr("vr_panel_group")))                    # Kategorie 🪟 Panel → Untermenü rechts
    assert pw.set_open == "panel"
    tap(find(tr("panel_move")))
    assert layer_config.load()["panel_edit"] is True
    tap(find(tr("vr_tab_shot")))                       # zurück zu 📸 Shot
    tap(find(tr("buttons_title").replace("&", "&&")))  # Kategorie Erkennung & Tasten (&& = echtes &)
    shutter_left = [b for b in pw.findChildren(QPushButton)
                    if b.isVisible() and b.text() == tr("combo_short_left")][0]  # erste Zeile = Auslöser
    tap(shutter_left)                                  # Auslöser links → Typ-Taste weicht aus
    fresh = layer_config.load()
    assert fresh["shutter"] == "left" and fresh["mode_button"] != "left"
    tap(find(tr("excluded")))                          # 🚫 Ausnahmen: antippen = entfernen
    tap(find("✕  wayvr"))
    assert layer_config.load()["excluded_apps"] == []
    tap(find(tr("eye")))                               # 👁 Leiste ganz rechts = 100
    bar = [w for w in pw.findChildren(vr_panel.ClickBar) if w.isVisible()][0]
    c = bar.mapTo(pw, bar.rect().center())
    pw.click((c.x() + bar.width() / 2 - 2) / pw.width(), c.y() / pw.height())
    assert layer_config.load()["eye_mix"] == 100
    # Desktop-Optionen ziehen nach – und überschreiben die VR-Änderung nicht mehr
    from PyQt6.QtWidgets import QListWidget, QSlider
    opts = w.options_page
    eye = [sl for sl in opts.findChildren(QSlider) if sl.maximum() == 100 and sl.singleStep() == 5][0]
    assert eye.value() == 100
    assert opts.findChildren(QListWidget)[0].count() == 0      # wayvr in VR entfernt
    frame = [sl for sl in opts.findChildren(QSlider) if sl.maximum() == 15 and sl.minimum() == 0][0]
    frame.setValue(3)
    fresh = layer_config.load()
    assert fresh["frame_inset_cm"] == 3 and fresh["eye_mix"] == 100 and fresh["excluded_apps"] == []
    assert (tmp_path / "panel" / "panel.png").exists()
    os.environ.pop("VIEWSHOT_OUTPUT_DIR", None)


def test_task_model_own_model_per_task():
    """🧩 Main und Übersetzen mit derselben KI, aber eigenem Modell (4B / 12B) – Main bleibt."""
    from core import config, translation
    from core import llm_translator as L
    cfg = dict(config.DEFAULTS, tr_method=L.METHOD_VISION, tr_llm_vision_model="translategemma:4b",
               tr_translate_method=L.METHOD_VISION, tr_translate_model="translategemma:12b",
               tr_llm_mode=L.MODE_TRANSLATE)
    out = translation.route(cfg, "Hallo")
    assert out["tr_llm_vision_model"] == "translategemma:12b"
    assert cfg["tr_llm_vision_model"] == "translategemma:4b"  # Main unverändert
    assert translation._key(cfg) != translation._key(dict(cfg, tr_translate_model=""))
    # ohne eigenes Modell: Schlüssel wie früher
    assert translation._key(dict(cfg, tr_translate_model="")) == \
        translation._key(dict(cfg, tr_translate_method="", tr_translate_model=""))
    # anderer Dienst bei Übersetzen → das Aufgaben-Modell gilt nicht für Main
    assert L.task_model(dict(cfg, tr_translate_method="deepl"), "translate", L.METHOD_VISION) == ""
    assert L.task_model_of(cfg, "translate", L.METHOD_VISION) == "translategemma:12b"
    # „Letzte KI“ zeigt das Modell, das wirklich übersetzt hat – nicht das von Main
    assert L.task_model_of(cfg, "explain", L.METHOD_VISION) == "translategemma:4b"


def test_options_task_model_does_not_change_main():
    """Optionen: Main = Ollama translategemma:4b, Übersetzen = Ollama translategemma:12b –
    das Modell bei Übersetzen ändert Main nicht mehr mit."""
    from PyQt6.QtWidgets import QApplication, QGridLayout
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import llm_translator as L
    from ui.mainwindow import MainWindow
    w = MainWindow()
    o = w.options_page
    w.cfg.update(tr_method=L.METHOD_VISION, tr_llm_vision_model="translategemma:4b", tr_translate_model="")
    combo, mode, _key = o.task_combos[0]
    assert mode == L.MODE_TRANSLATE
    combo.setCurrentIndex(combo.findData(L.METHOD_VISION))
    grid = next(g for g in combo.parentWidget().findChildren(QGridLayout) if g.indexOf(combo) >= 0)
    row, _c, _rs, _cs = grid.getItemPosition(grid.indexOf(combo))
    model = grid.itemAtPosition(row, 2).widget()
    i = model.findData("translategemma:12b")
    model.setCurrentIndex(i)
    model.activated.emit(i)
    o.sync_translation()
    assert w.cfg["tr_translate_model"] == "translategemma:12b"
    assert w.cfg["tr_llm_vision_model"] == "translategemma:4b"
    assert model.currentData() == "translategemma:12b" and o.main_model.currentData() == "translategemma:4b"


def test_panel_translation_settings_in_vr(tmp_path, monkeypatch):
    """🌐 Übersetzung in VR: Seitenpanel ⚡ Regeln / 🧠 Main-KI + neue Fotos übersetzen,
    ⚙ → 🌐 Übersetzung: Modus, Dienst je Aufgabe, Modell – Optionen ziehen nach."""
    import os
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication, QPushButton
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config, layer_config, translation
    from core import llm_translator as L
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    from ui import vr_panel
    monkeypatch.setattr(vr_panel, "sizes_file", lambda: tmp_path / "panel_sizes.json")
    from ui.mainwindow import MainWindow
    w = MainWindow()
    w.cfg.update(tr_method=L.METHOD_CLAUDE, tr_route="auto", tr_classify="rules", tr_auto=True,
                 tr_translate_method="")
    pw = w.main_page.vr_panel
    pw.refresh(force=True)
    from core.i18n import tr

    def tap(widget):
        c = widget.mapTo(pw, widget.rect().center())
        pw.click(c.x() / pw.width(), c.y() / pw.height())
        pw.refresh(force=True)

    def find(text):
        return next(b for b in pw.findChildren(QPushButton) if b.isVisible() and text in b.text())

    # Seitenpanel: Entscheidung + neue Fotos übersetzen
    assert pw.fold_btns["side_decide"].isVisible() and not pw.classify_row.isVisible()
    tap(pw.fold_btns["side_decide"])
    assert pw.classify_row.isVisible() and pw.fold_btns["side_decide"].arrow.text() == "▾"
    assert pw.gesture_row.isVisible() and not pw.stream_btn.isVisible()
    tap(pw.fold_btns["side_gesture"])
    tap(pw.fold_btns["side_stream"])
    assert not pw.gesture_row.isVisible() and pw.stream_btn.isVisible() and pw.stream_limit_btn.isVisible()
    tap(pw.fold_btns["side_gesture"])
    tap(pw.fold_btns["side_stream"])
    assert pw.gesture_row.isVisible() and not pw.stream_btn.isVisible()
    tap(pw.classify_btns["ai"])
    assert w.cfg["tr_classify"] == "ai" and config.load()["tr_classify"] == "ai"
    assert not pw.auto_btn.isVisible()
    pw.set_ui("tr_auto", False)
    assert w.cfg["tr_auto"] is False
    opts = w.options_page
    assert opts.classify_combo.currentData() == "ai" and not opts.tr_auto_check.isChecked()

    # ⚙ → 🌐 Übersetzung → 🧩 Dienste → Übersetzen: Lingva
    tap(pw.nav_tabs["settings"])
    tap(find(tr("vr_tab_tr")))                         # Überschrift 🌐 Übersetzung aufklappen (Akkordeon)
    tap(find(tr("vr_tr_services")))
    assert pw.set_open == "tr_services"
    tap(find(tr("tr_tasks_same")))                     # 🌐 Übersetzen: „Wie Main ▸“
    assert pw.stack.currentIndex() == vr_panel.PAGE_PICK and pw.choosing == "tr_translate_method"
    row = pw.pick_values.index(translation.T.METHOD_LINGVA)
    pw.picked(pw.pick_list.item(row))
    assert w.cfg["tr_translate_method"] == "lingva" and pw.stack.currentIndex() == vr_panel.PAGE_SETTINGS
    pw.refresh(force=True)
    # Modell der Main-KI umstellen
    tap(find(L.model_of(L.METHOD_CLAUDE, w.cfg) + "  ▸"))
    assert pw.choosing == "@model:tr_method"
    pw.picked(pw.pick_list.item(pw.pick_values.index("haiku")))
    assert w.cfg["tr_llm_claude_model"] == "haiku"
    # 🧩 gleiche KI, anderes Modell: Übersetzen bekommt sein eigenes – Main bleibt
    w.cfg["tr_translate_method"] = L.METHOD_CLAUDE
    pw.refresh(force=True)
    tap(find(tr("vr_tr_services")))
    pw.choose("@model:tr_translate_method")
    pw.picked(pw.pick_list.item(pw.pick_values.index("opus")))
    assert w.cfg["tr_translate_model"] == "opus" and w.cfg["tr_llm_claude_model"] == "haiku"
    # 💾 Grafikspeicher: Sofort freigeben – Optionen ziehen nach
    tap(find(tr("vr_keep_group")))
    tap(find(tr("vr_keep_short_0")))
    assert w.cfg["tr_vision_keep_alive"] == "0" and opts.keep_combo.currentData() == "0"
    # 🤖 Modus → ✋ Manuell: „Entscheidung“ verschwindet
    pw.refresh(force=True)
    tap(find(tr("tr_route")))
    tap(find(tr("tr_route_manual")))
    assert w.cfg["tr_route"] == "manual"
    assert not any(b.isVisible() and b.text() == tr("tr_classify_short_ai") for b in pw.findChildren(QPushButton))
    pw.choose("stream_limit")
    assert pw.choosing == "stream_limit" and pw.stack.currentIndex() == vr_panel.PAGE_PICK
    assert 5 in pw.pick_values and 0 in pw.pick_values
    pw.picked(pw.pick_list.item(pw.pick_values.index(5)))
    assert w.cfg["stream_limit"] == 5 and pw.choosing is None
    os.environ.pop("VIEWSHOT_OUTPUT_DIR", None)


def test_panel_gallery_nav_months_and_photo_view(tmp_path, monkeypatch):
    """Tabs unten wechseln Übersetzung ↔ Galerie (je eigene Größe) · Monats-Trenner ·
    weiterer Ordner mit Unterordnern · Kachel → Foto groß · 🗑 zweimal · 📋 · 🌐."""
    import json
    import os
    import time
    photos = tmp_path / "photos"
    photos.mkdir()
    vrc = tmp_path / "VRChat" / "2026-06"
    vrc.mkdir(parents=True)
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(photos))
    from PyQt6.QtGui import QColor, QImage
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841

    def make(path, when):
        img = QImage(64, 48, QImage.Format.Format_RGB32)
        img.fill(QColor(90, 90, 160))
        img.save(str(path))
        os.utime(path, (when, when))

    october = time.mktime((2026, 10, 1, 12, 0, 0, 0, 0, -1))
    june = time.mktime((2026, 6, 10, 12, 0, 0, 0, 0, -1))
    for i in range(6):
        make(photos / f"ViewShot_{i:02d}.png", october + i)
    for i in range(15):
        make(vrc / f"VRChat_{i:02d}.png", june + i)
    from core import clipboard, layer_config, paths
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    from ui import vr_panel as V
    monkeypatch.setattr(V, "pose_file", lambda: tmp_path / "panel_pose.json")
    monkeypatch.setattr(V, "sizes_file", lambda: tmp_path / "panel_sizes.json")
    (tmp_path / "panel_pose.json").write_text(json.dumps({"anchor": "left", "width": 0.32}))
    from ui.pages import gallery_page
    trashed, copied = [], []
    monkeypatch.setattr(gallery_page, "move_to_trash", lambda p: (trashed.append(p.name), p.unlink(), True)[2])
    monkeypatch.setattr(clipboard, "set_image", lambda p: copied.append(p.name))
    from ui.mainwindow import MainWindow
    win = MainWindow()
    win.cfg["gallery_folders"] = [{"path": str(vrc.parent), "subfolders": True}]
    paths.forget_scan()
    pw = win.main_page.vr_panel
    pw.mode = "translate"
    pw.stack.setCurrentIndex(V.PAGE_MAIN)
    pw.refresh(force=True)

    def tap(widget):  # Klick wie vom Layer (u/v)
        c = widget.mapTo(pw, widget.rect().center())
        pw.click(c.x() / pw.width(), c.y() / pw.height())

    def thumbs():
        items = [pw.gal_grid.itemAt(i).widget() for i in range(pw.gal_grid.count())]
        return [w for w in items if w is not None and w.objectName() == "thumb"]

    assert pw.nav.isVisible()
    tap(pw.nav_tabs["gallery"])                                      # Tab 🖼 → Galerie, größer
    assert pw.mode == "gallery" and pw.stack.currentIndex() == V.PAGE_GALLERY
    assert json.loads((tmp_path / "panel_pose.json").read_text())["width"] == 0.32  # einheitlich: Größe bleibt
    assert len(paths.gallery_photos(win.cfg)) == 21                  # Foto-Ordner + VRChat/2026-06
    first = [v for k, v in pw.gal_pages_cache[0] if k == "month"]
    assert first[0] == "2026 " + ("Oktober" if V.tr("month_10") == "Oktober" else "October")
    assert len(pw.gal_pages_cache) == 2 and pw.gal_down.isVisible() and pw.gal_side.isVisible()
    tap(pw.gal_down)
    assert pw.gal_page == 1 and pw.gal_pages_cache[1][0][0] == "month"  # neuer Monat-Trenner oben
    tap(pw.gal_up)
    pw.refresh(force=True)
    small = thumbs()[0].width()
    tap(pw.gal_cols_btns["3"])                                       # Spalten 3 → größere Kacheln
    pw.refresh(force=True)
    assert layer_config.load()["gallery_cols"] == "3" and thumbs()[0].width() > small
    tap(pw.gal_filter_btns["text"])
    pw.refresh(force=True)
    assert pw.gal_filter == "text"
    tap(pw.gal_filter_btns[""])
    pw.refresh(force=True)
    fold = next(b for b in pw.gal_side.findChildren(V.QPushButton) if b.text() == "›")
    tap(fold)                                                        # Seitenpanel einklappen
    pw.refresh(force=True)
    assert pw.gal_strip.isVisible() and not pw.gal_side.isVisible()
    tap(pw.gal_strip)
    pw.refresh(force=True)
    assert pw.gal_side.isVisible()
    tap(thumbs()[0])                                                 # neuestes Foto
    assert pw.gal_open.name == "ViewShot_05.png" and not pw.nav.isVisible()
    tap(pw.single_copy)
    assert copied == ["ViewShot_05.png"]
    tap(pw.single_delete)                                            # 1× = nachfragen
    assert pw.gal_confirm and trashed == []
    tap(pw.single_delete)                                            # 2× = in den Papierkorb
    assert trashed == ["ViewShot_05.png"] and pw.gal_open.name == "ViewShot_04.png"
    tap(pw.single_info_btn)
    assert pw.stack.currentIndex() == V.PAGE_INFO
    pw.back_to_single()
    pw.refresh(force=True)                                           # wie nach einem echten Klick
    tap(pw.single_translate)                                         # 🌐 → Übersetzung, kleiner
    assert pw.mode == "translate" and pw.stack.currentIndex() == V.PAGE_MAIN
    assert json.loads((tmp_path / "panel_pose.json").read_text())["width"] == 0.32
    assert pw.page.chosen.name == "ViewShot_04.png"
    make(photos / "ViewShot_99.png", october + 999)                  # neues Foto in VR → wieder das neueste
    pw.page.refresh()
    assert pw.page.chosen is None
    os.environ.pop("VIEWSHOT_OUTPUT_DIR", None)


def test_gallery_folders_scan(tmp_path, monkeypatch):
    """Unterordner nur, wenn eingeschaltet · Hilfsordner (panel/ …) nie · doppelte Ordner einmal."""
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path / "p"))
    from core import paths
    (tmp_path / "p" / "panel").mkdir(parents=True)
    (tmp_path / "p" / "sub").mkdir()
    for f in ("p/a.png", "p/panel/panel.png", "p/sub/b.jpg", "x/c.png", "x/d/e.PNG", "x/.hidden/f.png", "x/n.txt"):
        (tmp_path / f).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / f).write_bytes(b"x")
    cfg = {"gallery_main_subfolders": False,
           "gallery_folders": [{"path": str(tmp_path / "x"), "subfolders": False},
                               {"path": str(tmp_path / "x"), "subfolders": True}]}
    names = lambda: sorted(p.name for p in paths.gallery_photos(cfg, fresh=True))  # noqa: E731
    assert names() == ["a.png", "c.png"]
    cfg["gallery_main_subfolders"] = True
    cfg["gallery_folders"][0]["subfolders"] = True
    assert names() == ["a.png", "b.jpg", "c.png", "e.PNG"]


def test_panel_side_folds(tmp_path, monkeypatch):
    """🌐 Seitenpanel rechts: › klappt ein (nur „Einstellungen“ senkrecht), antippen klappt auf –
    Breite des Panels bleibt, das Foto links wird breiter."""
    import os
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import layer_config
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    from ui import vr_panel as V
    monkeypatch.setattr(V, "sizes_file", lambda: tmp_path / "panel_sizes.json")
    from ui.mainwindow import MainWindow
    w = MainWindow()
    pw = w.main_page.vr_panel
    pw.mode = "translate"
    pw.stack.setCurrentIndex(V.PAGE_MAIN)
    pw.refresh(force=True)

    def tap(widget):
        c = widget.mapTo(pw, widget.rect().center())
        pw.click(c.x() / pw.width(), c.y() / pw.height())
        pw.refresh(force=True)

    assert pw.width() == V.WIDE and pw.side.isVisible() and not pw.strip.isVisible()
    open_w = pw.content_w(V.PAGE_MAIN)
    fold = next(b for b in pw.side.findChildren(V.QPushButton) if b.text() == "›")
    tap(fold)
    assert layer_config.load()["panel_side_closed"] is True
    assert pw.strip.isVisible() and not pw.side.isVisible() and pw.width() == V.WIDE
    assert pw.content_w(V.PAGE_MAIN) > open_w
    tap(pw.strip)
    assert layer_config.load()["panel_side_closed"] is False and pw.side.isVisible()
    tap(pw.gesture_btns["auto"])                        # 🔫 Auto direkt im Seitenpanel
    assert layer_config.load()["gesture_mode"] == "auto"
    tap(pw.overlay_btn)
    assert layer_config.load()["overlay"] is True
    pw.render()
    h_photo = pw.height()
    tap(pw.pic_btn)                                     # 🖼 ▲ → Foto weg
    assert layer_config.load()["panel_hide_photo"] is True and not pw.photo.isVisible()
    pw.render()
    assert pw.height() == h_photo, "feste Größe: ohne Foto bleibt das Panel gleich hoch"
    assert pw.result_box.height() > V.RESULT_MAX_H + V.PHOTO_MAX_H     # Übersetzung bekommt die ganze Fläche
    pw.go_page("settings")
    pw.refresh(force=True)
    pw.fold_tab("vr")  # Akkordeon: VR auf → Shot zu
    pw.refresh(force=True)
    texts = [b.text() for b in pw.findChildren(V.QPushButton) if b.isVisible()]
    assert not any(V.tr("eye") in t for t in texts) and any(V.tr("vr_panel_group") in t for t in texts)
    if os.environ.get("PANEL_SHOT"):
        pw.render().save(os.environ["PANEL_SHOT"])
    os.environ.pop("VIEWSHOT_OUTPUT_DIR", None)


def test_panel_long_text_pages():
    """Lange Übersetzung → Seiten (▼ / ▲), leere Zeile am Seitenanfang fällt weg."""
    from ui import vr_panel
    assert vr_panel.paginate(["a", "b", "", "c", "d"], 2) == ["a\nb", "c\nd"]
    assert vr_panel.paginate([], 3) == [""]


def test_panel_size_scales_pose(tmp_path, monkeypatch):
    import json
    from ui import vr_panel
    monkeypatch.setattr(vr_panel, "pose_file", lambda: tmp_path / "panel_pose.json")
    assert vr_panel.set_width_cm(40) is False                      # Layer hat noch keine Datei
    (tmp_path / "panel_pose.json").write_text(json.dumps({"width": 0.4, "height": 0.2}))
    assert vr_panel.set_width_cm(80) and vr_panel.width_cm() == 80
    assert abs(json.loads((tmp_path / "panel_pose.json").read_text())["height"] - 0.4) < 1e-9  # gleiches Verhältnis


def test_build_progress_percent():
    from ui.pages.main_install import build_progress
    percent, text = build_progress("   Compiling a\n\r    Building [===>  ] 50/200: ort\r   Compiling b\n")
    assert percent == 25 and "Building" not in text and "Compiling b" in text


def test_panel_answer_number_matches_photo_badge():
    from ui import vr_panel
    assert vr_panel.numbered([], "➜ 4) 盆に返らず (…)\nGrund") == "➜ ④ 盆に返らず (…)\nGrund"


def test_panel_fixed_height_from_vr(tmp_path, monkeypatch):
    import json
    from ui import vr_panel
    monkeypatch.setattr(vr_panel, "pose_file", lambda: tmp_path / "panel_pose.json")
    assert vr_panel.fixed_height_px() == vr_panel.PANEL_H           # keine Datei → feste Standard-Höhe
    (tmp_path / "panel_pose.json").write_text(json.dumps({"width": 0.4}))
    assert vr_panel.fixed_height_px() == vr_panel.PANEL_H           # Höhe nicht gezogen
    (tmp_path / "panel_pose.json").write_text(json.dumps({"width": 0.4, "height": 0.3}))
    assert vr_panel.fixed_height_px("gallery") == 750               # 1000 × 0.3 / 0.4
    assert vr_panel.fixed_height_px("translate") == 750             # 🌐 breiter: 1000 × 0.3 / 0.4


# ------------------------------------------------------ ⚙ Hintergrund-Dienst
def test_daemon_contract_is_up_to_date():
    """daemon/contract.json (Texte, Standardwerte, Cache-Schlüssel, Prompts) = App.
    Der Rust-Dienst baut die Texte ein und prüft Schlüssel + Prompts dagegen (cargo test).
    Schlägt das fehl: python3 scripts/make_daemon_contract.py"""
    import importlib.util
    spec = importlib.util.spec_from_file_location("contract", ROOT / "scripts/make_daemon_contract.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    on_disk = (ROOT / "daemon/contract.json").read_text(encoding="utf-8")
    assert on_disk == mod.render(mod.build()), "python3 scripts/make_daemon_contract.py ausführen"


def test_daemon_recent_games_and_lock(tmp_path, monkeypatch):
    from core import daemon, paths
    log = tmp_path / "layer.log"
    log.write_text("x Instanz erstellt für App: VRChat\n"
                   "x Instanz erstellt für App: wineopenxr test instance\n"
                   "x Instanz erstellt für App: Beat Saber\n"
                   "x Instanz erstellt für App: VRChat\n", encoding="utf-8")
    monkeypatch.setattr(paths, "LOG_FILE", log)
    assert daemon.recent_apps() == ["VRChat", "Beat Saber"]
    # App-Sperre: solange gehalten, bekommt sie niemand sonst (so erkennt der Dienst die App)
    import fcntl
    monkeypatch.setattr(daemon, "LOCK_FILE", tmp_path / "app.lock")
    monkeypatch.setattr(daemon, "_lock_fd", None)
    daemon.hold_app_lock()
    with open(tmp_path / "app.lock", "a") as other:
        with pytest.raises(OSError):
            fcntl.flock(other, fcntl.LOCK_EX | fcntl.LOCK_NB)
    daemon._lock_fd.close()


def test_daemon_units_start_on_layer_hello():
    """systemd startet den Dienst beim ersten Paket des Layers (gleicher Port wie im Layer)."""
    from core import daemon
    rs = (ROOT / "layer/src/lib.rs").read_text(encoding="utf-8")
    assert f"const DAEMON_PORT: u16 = {daemon.PORT};" in rs
    assert f"ListenDatagram=127.0.0.1:{daemon.PORT}" in daemon.SOCKET_UNIT
    assert str(daemon.BINARY) in daemon.SERVICE_UNIT
    app = (ROOT / "daemon/src/app.rs").read_text(encoding="utf-8")
    assert f"pub const CONTROL_PORT: u16 = {daemon.PORT};" in app


def test_welcome_on_first_start(tmp_path, monkeypatch):
    """👋 1 Info → 2 Jetzt installieren (nur wenn nötig) → 3 OK → Optionen → Übersetzung; nur einmal."""
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config
    monkeypatch.setattr(config, "CONFIG_FILE", tmp_path / "ui.json")
    from ui import welcome
    from ui.mainwindow import MainWindow
    win = MainWindow()
    shown, installs = [], []
    monkeypatch.setattr(win.main_page, "run_install", lambda: installs.append(1))
    monkeypatch.setattr(welcome, "needs_install", lambda: True)
    monkeypatch.setattr(welcome, "ask", lambda _w, _t, text, buttons: (shown.append((text, buttons)), 0)[1])
    from ui import tour
    monkeypatch.setattr(tour, "ask", lambda _w: False)
    welcome.run(win)
    assert [b for _t, b in shown] == [[welcome.tr("welcome_next")],
                                      [welcome.tr("welcome_install_now"), welcome.tr("welcome_later")],
                                      [welcome.tr("ok")]]
    assert installs == [1]
    assert win.pages.currentIndex() == win.page_order.index(win.options_page)
    assert win.options_page.current_tab == welcome.TRANSLATION_TAB
    assert config.load()["welcome_done"] is True
    # schon installiert → Schritt 2 fällt weg; „Später“ installiert nichts
    shown.clear()
    monkeypatch.setattr(welcome, "needs_install", lambda: False)
    welcome.run(win)
    assert len(shown) == 2 and installs == [1]
    started = []
    monkeypatch.setattr(tour, "ask", lambda _w: True)
    monkeypatch.setattr(tour, "start", lambda w: started.append(w))
    shown.clear()
    welcome.run(win)
    assert started == [win] and len(shown) == 1


# ------------------------------------------------- 📤 Ausgabe (OSC / Datei)
def test_osc_message():
    """Gleiche Bytes wie daemon/src/output.rs::same_bytes_as_python."""
    from core import output
    assert output.osc_message("/a", "äb") == b"/a\0\0,s\0\0\xc3\xa4b\0"
    msg = output.osc_message(output.OSC_ADDRESS, "Hallo", "", "photo")
    assert len(msg) % 4 == 0 and b",sss\0\0\0\0" in msg


def test_output_publish_osc_and_file(tmp_path):
    import socket
    from core import output
    rx = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    rx.bind(("127.0.0.1", 0))
    rx.settimeout(2)
    target = tmp_path / "sub" / "tr.json"
    cfg = dict(output.DEFAULTS, out_osc=True, out_osc_port=rx.getsockname()[1],
               out_file=True, out_file_path=str(target))
    assert output.publish(cfg, "  Hallo Welt ", "Hello world", "lens") == ""
    data = rx.recv(4096)
    assert data.startswith(b"/viewshot/translation\0\0\0,sss\0") and b"Hallo Welt\0" in data and b"lens" in data
    import json
    entry = json.loads(target.read_text(encoding="utf-8"))
    assert (entry["translation"], entry["original"], entry["source"]) == ("Hallo Welt", "Hello world", "lens")
    first = entry["id"]
    import time
    time.sleep(0.01)
    output.publish(cfg, "Hallo Welt", "Hello world", "lens")  # gleicher Text → neue id
    rx.recv(4096)
    assert json.loads(target.read_text(encoding="utf-8"))["id"] > first
    # aus = nichts passiert, leerer Text = nichts passiert
    assert output.publish(dict(output.DEFAULTS), "x") == ""
    assert output.publish(cfg, "   ") == ""
    rx.close()


def test_output_defaults_in_config():
    from core import config, output
    for key, value in output.DEFAULTS.items():
        assert config.DEFAULTS[key] == value


def test_aspect_choices_match_rust():
    from core import layer_config
    rs = (ROOT / "layer/src/config.rs").read_text(encoding="utf-8")
    body = re.search(r"pub enum Aspect \{(.*?)\n\}", rs, re.S).group(1)
    assert tuple(re.findall(r'rename = "([^"]+)"', body)) == layer_config.ASPECTS


def test_translate_task_own_service():
    """🌐 Übersetzen mit eigenem Dienst (Main bleibt die entscheidende KI)."""
    from core import llm_translator as L, translation
    cfg = dict(translation.DEFAULTS, tr_method="llm_vision", tr_translate_method="lingva",
               tr_llm_mode="translate")
    assert translation.route(cfg, "Hallo")["tr_method"] == "lingva"
    assert translation.route(cfg, "")["tr_method"] == "llm_vision"  # ohne Text liest nur das Bild-LLM
    assert "lingva" in L.planned_methods(cfg)
    assert translation._key(cfg) == "llm_vision@qwen2.5vl:7b#translate=lingva|auto|de"
    cfg["tr_translate_method"] = "deepl"  # kein Key → Main übersetzt
    assert translation.route(cfg, "Hallo")["tr_method"] == "llm_vision"
    cfg = dict(translation.DEFAULTS, tr_method="lingva")  # nichts eingestellt → Schlüssel wie bisher
    assert translation._key(cfg) == "lingva|auto|de"


# Gleiche Beispiele wie daemon/src/tr/rules.rs (same_scores_as_app)
TASK_RULE_CASES = [
    ("Welches Tier?\nHund\nKatze", 4),
    ("Willkommen\nim Hotel", 0),
    ("Hello? Is anyone there?\nI heard something.\nLet's go.", 2),
    ("Capital of France?\nA) Paris\nB) Rome\nC) Berlin", 5),
    ("The sky is ___.", 3),
    ("Rules:\n1. No running\n2. No food\n3. Have fun", 2),
    ("Where is the exit?\nFollow the signs", 0),
    ("問題：日本の首都は？\nA. 東京\nB. 大阪", 6),
    ("これは何ですか？\nりんご\nみかん\nぶどう", 4),
    ("花より○○\nお茶\n桜\n団子\n談合", 4),        # ○○ = Lücke → Frage beantworten
    ("花よりOO\nお茶\n桜\n団子\n談合", 3),        # so liest es die OCR oft
    ("Hello OO\nfoo\nbar", 0),
    ("○ 正解\n× 不正解\nおわり", 1),
]


def test_task_rules():
    """⚡ Regeln ohne KI: Punkte für Quiz / Frage (gleich wie im Rust-Dienst)."""
    from core import task_rules
    for text, score in TASK_RULE_CASES:
        assert task_rules.quiz_score(text) == score, text
    assert task_rules.looks_like_quiz("Capital of France?\nA) Paris\nB) Rome")
    assert not task_rules.looks_like_quiz("Rules:\n1. No running\n2. No food")


def test_classify_uses_rules_by_default(monkeypatch):
    """🤖 Automatisch: Standard = ⚡ Regeln, die KI wird NICHT gefragt; 🧠 Main-KI nur, wenn gewählt."""
    from core import llm_translator as L, translation, vision
    from core.config import DEFAULTS
    asked = []
    monkeypatch.setattr(translation, "is_configured", lambda m, cfg: True)
    monkeypatch.setattr(vision, "classify", lambda cfg, text, image=None: asked.append(text) or L.MODE_EXPLAIN)
    cfg = dict(DEFAULTS, tr_method="llm_vision", tr_llm_mode="auto")
    assert DEFAULTS["tr_classify"] == "rules"
    assert translation.classify(cfg, "Welches Tier?\nHund\nKatze") == L.MODE_ANSWER
    assert translation.classify(cfg, "Willkommen\nim Hotel") == L.MODE_TRANSLATE
    assert asked == []  # keine KI gefragt
    assert translation.classify(dict(cfg, tr_classify="ai"), "Hallo") == L.MODE_EXPLAIN
    assert asked == ["Hallo"]
    # 🧠 Main-KI: sehen die Regeln ein Quiz (花より○○), gilt das – die KI wird gar nicht erst gefragt
    assert translation.classify(dict(cfg, tr_classify="ai"), "花より○○\nお茶\n桜\n団子\n談合") == L.MODE_ANSWER
    assert asked == ["Hallo"]



# ------------------------------------------------------ 📷 Nur Foto/GIF
def test_photo_only_stays_on_and_stops_translating(tmp_path, monkeypatch):
    """Wählbar auch ohne KI · bleibt an, auch über neue Fotos · nichts wird übersetzt."""
    import os
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import layer_config, translation
    from core import llm_translator as llm
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    from ui.mainwindow import MainWindow
    w = MainWindow()
    page = w.main_page
    page.cfg.update(tr_method="llm_vision", tr_route="auto", tr_auto_once="")
    page.sync_model()
    combo = page.mode_combo
    combo.setCurrentIndex(combo.findData(llm.MODE_PHOTO))
    assert layer_config.photo_only()
    assert not page.translate_btn.isEnabled()
    assert page.tr_status.text()
    for name in ("a.png", "b.png", "c.png"):  # 🤖 Auto springt nicht zurück
        translation.photo_task_cfg(page.cfg, name)
        page.sync_model()
        assert combo.currentData() == llm.MODE_PHOTO
    calls = []
    monkeypatch.setattr(translation, "translate_photo", lambda *a, **k: calls.append(a))
    page.last_photo = tmp_path / "a.png"
    page.start_translation(force=True)
    assert page.translating is None and not calls
    page.last_photo = None
    combo.setCurrentIndex(combo.findData(""))  # 🤖 Auto – nur von Hand zurück
    assert not layer_config.photo_only()
    assert page.translate_btn.isEnabled()
    page.cfg.update(tr_method="lingva")
    page.sync_model()
    assert [combo.itemData(i) for i in range(combo.count())] == [llm.MODE_TRANSLATE, llm.MODE_PHOTO]
    os.environ.pop("VIEWSHOT_OUTPUT_DIR", None)


# ------------------------------------------------- 🖥 Desktop-Screenshot
def test_desktop_shot_saves_into_gallery_folder(tmp_path, monkeypatch):
    from core import desktop_shot, paths
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    fake = bin_dir / "spectacle"
    fake.write_text('#!/bin/sh\nwhile [ "$1" != "--output" ]; do shift; done\ntouch "$2"\n')
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", str(bin_dir), prepend=":")
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    monkeypatch.setattr(paths, "photo_dir", lambda: tmp_path)
    path = desktop_shot.shot_path()
    assert desktop_shot.take(path)
    assert path.is_file() and path.parent == tmp_path / "desktop"
    assert (tmp_path / "desktop", False) in paths.gallery_folders({})
    assert path not in paths.list_photos()  # kein „neuestes Foto“ → wird nicht übersetzt


def test_desktop_shot_cancelled_selection_is_no_error(tmp_path, monkeypatch):
    from core import desktop_shot
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    fake = bin_dir / "spectacle"
    fake.write_text("#!/bin/sh\nexit 1\n")
    fake.chmod(0o755)
    monkeypatch.setenv("PATH", str(bin_dir), prepend=":")
    assert not desktop_shot.take(tmp_path / "desktop" / "a.png")


@pytest.mark.parametrize("arch, terminal_ok, opened, popup", [
    (True, True, ["sudo", "pacman", "-S", "python-jeepney"], False),
    (True, False, ["sudo", "pacman", "-S", "python-jeepney"], True),   # kein Terminal gefunden
    (False, True, None, True),
])
def test_desktop_shot_box_helps_installing(tmp_path, monkeypatch, arch, terminal_ok, opened, popup):
    from PyQt6.QtWidgets import QApplication, QMessageBox
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config, desktop_shot, layer_config, pkginstall, terminal
    from ui.pages import options_page
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    monkeypatch.setattr(config, "CONFIG_FILE", tmp_path / "ui.json")
    monkeypatch.setattr(config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(desktop_shot, "missing_packages", lambda: ["python-jeepney"])
    monkeypatch.setattr(pkginstall, "is_arch", lambda: arch)
    calls, shown = [], []
    monkeypatch.setattr(terminal, "run", lambda argv, _text="": calls.append(argv) or terminal_ok)
    monkeypatch.setattr(QMessageBox, "exec", lambda box: shown.append(box.text()))
    page = options_page.OptionsPage(config.load(), desktop_shot.DesktopShot())
    assert page.desktop_shot_box.isEnabled() and not page.desktop_shot_box.isChecked()
    page.desktop_shot_box.click()
    assert not page.desktop_shot_box.isChecked() and not page.cfg["desktop_shot"]
    assert (calls[0] if calls else None) == opened
    assert bool(shown) == popup
    if shown:
        assert "python-jeepney" in shown[0]


def test_desktop_shot_info_names_terminal_commands(monkeypatch, tmp_path):
    from PyQt6.QtWidgets import QApplication, QMessageBox
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config, desktop_shot, layer_config
    from ui.pages import options_page
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    shown = []
    monkeypatch.setattr(QMessageBox, "exec", lambda box: shown.append(box.text()))
    page = options_page.OptionsPage(config.load(), desktop_shot.DesktopShot())
    page.desktop_shot_info_btn.click()
    assert "python-jeepney" in shown[0] or "python3-jeepney" in shown[0]
    assert "spectacle" in shown[0]


def test_is_arch_and_package_names():
    from core import pkginstall
    assert pkginstall.is_arch('ID=cachyos\nID_LIKE="arch"')
    assert not pkginstall.is_arch('ID=fedora')
    assert pkginstall.manual_command("python-jeepney", "ID=arch") == "sudo pacman -S python-jeepney"
    assert pkginstall.manual_command("python-jeepney", "ID=debian") == "sudo apt install python3-jeepney"
    assert pkginstall.manual_command("spectacle", "ID=ubuntu") == "sudo apt install kde-spectacle"


def test_desktop_shot_reads_trigger():
    from core import desktop_shot
    info = {"trigger_description": ("s", "Alt+Y")}
    assert desktop_shot.trigger_of([(desktop_shot.SHORTCUT_ID, info)]) == "Alt+Y"
    assert desktop_shot.trigger_of([("anderes", info)]) is None


# ------------------------------------------------------ ⬆ Version & Layer
def test_update_version_compare():
    from core import app_update
    assert app_update.is_newer("1.0.10", "1.0.9")
    assert app_update.is_newer("1.1", "1.0.9")
    assert not app_update.is_newer("1.0.7", "1.0.7")
    assert not app_update.is_newer("1.0.6", "1.0.7")
    assert not app_update.is_newer("", "1.0.7")


def test_main_page_shows_version_update_and_layer_hint(tmp_path, monkeypatch):
    import os
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication, QLabel
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import layer_config, layer_install, paths
    from core.version import VERSION
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    monkeypatch.setattr(layer_install, "outdated", lambda: True)
    monkeypatch.setattr(layer_install, "installed_version", lambda: "0.0.1")
    monkeypatch.setattr(paths, "copies_layer", lambda: False)
    from ui.mainwindow import MainWindow
    w = MainWindow()
    page = w.main_page
    page.refresh()
    assert not page.layer_hint.isHidden() and "v0.0.1" in page.layer_hint.text()
    assert any(label.text() == f"v{VERSION}" for label in page.findChildren(QLabel))
    assert page.update_btn.isHidden()
    w.updates.latest = "9.9.9"
    w.updates.found.emit("9.9.9")
    assert not page.update_btn.isHidden() and "9.9.9" in page.update_btn.toolTip()
    os.environ.pop("VIEWSHOT_OUTPUT_DIR", None)


def test_gif_goes_to_clipboard_as_file_only(tmp_path):
    from PyQt6.QtGui import QImage
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import clipboard
    gif = tmp_path / "a b.gif"
    image = QImage(4, 4, QImage.Format.Format_RGB32)
    assert image.save(str(gif.with_suffix(".png")))
    gif.write_bytes(b"GIF89a")
    clipboard.set_image(gif)
    mime = QApplication.clipboard().mimeData()
    assert not mime.hasImage()
    assert [u.toLocalFile() for u in mime.urls()] == [str(gif)]
    clipboard.set_image(gif.with_suffix(".png"))
    assert QApplication.clipboard().mimeData().hasImage()


# ------------------------------------------------- 🔄 Converter
def test_convert_command_and_target():
    from core import convert
    cmd = convert.command("ffmpeg", Path("/v/a.mp4"), Path("/o/.a.gif.part"), 12, 480, 15)
    assert cmd[cmd.index("-t") + 1] == "15" and cmd.index("-t") < cmd.index("-i")
    vf = cmd[cmd.index("-vf") + 1]
    assert vf.startswith("fps=12,") and "min(480,iw)" in vf and "paletteuse" in vf
    assert "-t" not in convert.command("ffmpeg", Path("a"), Path("b"), 10, 320, 0)
    assert convert.target_bytes(10) == 9_500_000


def test_convert_free_name(tmp_path):
    from core import convert
    assert convert.free_name(tmp_path, "clip", ".gif") == tmp_path / "clip.gif"
    (tmp_path / "clip.gif").write_bytes(b"x")
    assert convert.free_name(tmp_path, "clip", ".gif") == tmp_path / "clip_1.gif"


def test_video_preview_path():
    from core import paths
    assert paths.is_video("/x/ViewShot_1.mp4") and not paths.is_video("/x/a.gif")
    assert paths.preview_of("/x/ViewShot_1.mp4") == Path("/x/.ViewShot_1.mp4.png")
    assert paths.preview_of("/x/a.png") == Path("/x/a.png")


def test_rec_video_toggle():
    from core import layer_config
    assert layer_config.rec_video() is False
    assert layer_config.toggle_rec_video() is True and layer_config.rec_video() is True
    assert layer_config.rec_label(True).endswith("VID") and layer_config.rec_label(False).endswith("GIF")
    layer_config.update("rec_video", False)


def test_gallery_filter_gif_vid(tmp_path, monkeypatch):
    from core import tags
    monkeypatch.setattr(tags, "TAGS_FILE", tmp_path / "tags.json")
    photos = [tmp_path / n for n in ("a.png", "b.gif", "c.mp4", "d.png")]
    tags.set_tags(photos[0], ["text"], manual=True)
    assert tags.filter_photos(photos, None) == photos
    assert tags.filter_photos(photos, "gif_vid") == photos[1:3]
    assert tags.filter_photos(photos, "text") == photos[:1]
    assert tags.tags_of(photos[2]) == ["gif_vid"] and tags.tags_of(photos[3]) == []


def test_sort_folder_moves_into_subfolders(tmp_path, monkeypatch):
    """🗂 Fotos → picture/, GIFs/Videos (+ Vorschaubild) → gif_vid/, Rest bleibt."""
    import os
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from core import paths, sort_folder
    for name in ("ViewShot_1.png", "a.jpg", "ViewShot_2.gif", "ViewShot_3.mp4", ".ViewShot_3.mp4.png",
                 ".ViewShot_4.gif.part", "notes.txt"):
        (tmp_path / name).write_bytes(b"x")
    (tmp_path / "live").mkdir()
    os.utime(tmp_path / "ViewShot_1.png", (1000, 1000))
    (tmp_path / "picture").mkdir()
    (tmp_path / "picture" / "a.jpg").write_bytes(b"old")  # gleicher Name → bleibt liegen
    res = sort_folder.sort_now()
    assert res == {"pictures": 1, "gif_vid": 2, "skipped": 1}
    assert (tmp_path / "picture" / "ViewShot_1.png").stat().st_mtime == 1000
    assert (tmp_path / "gif_vid" / "ViewShot_3.mp4").exists()
    assert (tmp_path / "gif_vid" / ".ViewShot_3.mp4.png").exists()
    assert sorted(p.name for p in tmp_path.iterdir() if p.is_file()) == [".ViewShot_4.gif.part", "a.jpg", "notes.txt"]
    assert (tmp_path / "gif_vid" / "convert").is_dir()
    # Galerie findet alles, nichts doppelt – auch mit „Unterordner“ an
    found = paths.gallery_photos({"gallery_main_subfolders": True}, fresh=True)
    assert sorted(p.name for p in found) == ["ViewShot_1.png", "ViewShot_2.gif", "ViewShot_3.mp4", "a.jpg", "a.jpg"]
    assert [p.name for p in paths.list_photos()] == ["ViewShot_1.png"]
    assert sort_folder.pending() == [(tmp_path / "a.jpg", tmp_path / "picture" / "a.jpg")]


def test_is_ollama_for_last_ai():
    """„Letzte KI“ zeigt bei Ollama auch „Ollama“ (Bild-LLM und eigener Befehl „ollama run …“)."""
    from core import llm_translator as L
    assert L.is_ollama(L.METHOD_VISION, {})
    assert L.is_ollama(L.METHOD_LLM_CUSTOM, {"tr_llm_custom_cmd": "ollama run llama3.2 {prompt}"})
    assert not L.is_ollama(L.METHOD_LLM_CUSTOM, {"tr_llm_custom_cmd": "mein-tool {prompt}"})
    assert not L.is_ollama(L.METHOD_CHATGPT, {})


# ------------------------------------------------------ 🎥 Desktop-GIF · ✂ Editor
def test_stream_limits_and_endless(monkeypatch):
    """♾ nur mit Endlos-Modus · Stücke = „Höchstens“ · Schlüsselbilder fürs Schneiden."""
    from core import layer_config, stream_cam
    monkeypatch.setattr(layer_config, "load", lambda: dict(layer_config.DEFAULTS, gif_max_s=10))
    assert stream_cam.ENDLESS not in stream_cam.limits()
    assert stream_cam.limit_of({"stream_limit": stream_cam.ENDLESS}) == stream_cam.DEFAULT_LIMIT
    monkeypatch.setattr(layer_config, "load", lambda: dict(layer_config.DEFAULTS, gif_max_s=10, gif_endless=True))
    assert stream_cam.limit_of({"stream_limit": stream_cam.ENDLESS}) == stream_cam.ENDLESS
    assert stream_cam.segment_s() == 10
    assert "expr:gte(t,n_forced*10)" in stream_cam.ffmpeg_command(Path("x.mp4"), 10)
    assert "-force_key_frames" not in stream_cam.ffmpeg_command(Path("x.mp4"))
    assert [stream_cam.limit_label(v) for v in stream_cam.LIMITS] == ["5 s", "10 s", "15 s", "✋", "♾"]


def test_editor_commands_and_limits():
    from core import editor
    gif = editor.trim_command("ffmpeg", Path("a.gif"), 1.0, 3.5, Path("o.part"))
    assert gif[gif.index("-t") + 1] == "2.500" and gif[-3:] == ["-f", "gif", "o.part"]
    vid = editor.trim_command("ffmpeg", Path("a.mp4"), 2.0, 5.0, Path("o.part"))
    assert vid.index("-ss") < vid.index("-i") < vid.index("-t") and "libx264" in vid
    merge = editor.merge_command("ffmpeg", [Path("a.gif"), Path("b.mp4")], Path("o"), True, (320, 240), 12)
    assert "concat=n=2:v=1:a=0" in merge[merge.index("-filter_complex") + 1]
    assert editor.fit(1281, 721, 1920) == (1280, 720) and editor.fit(3840, 2160, 1920) == (1920, 1080)
    assert editor.limit_s(True) == 60 and editor.limit_s(False) == 300
    meme = editor.meme_command("ffmpeg", Path("a.gif"), Path("o.png"), Path("o"), (320, 240), 40, 320)
    chain = meme[meme.index("-filter_complex") + 1]
    assert "pad=320:320:0:40" in chain and "overlay=0:0" in chain and meme[-3:] == ["-f", "gif", "o"]
    vid = editor.meme_command("ffmpeg", Path("a.mp4"), Path("o.png"), Path("o"), (320, 240), 0, 280)
    assert "0:a?" in vid and "libx264" in vid
    assert editor.meme_size(1920, 1080, True) == (640, 360) and editor.meme_size(1920, 1080, False) == (1920, 1080)
    still = editor.meme_command("ffmpeg", Path("a.png"), Path("o.png"), Path("o"), (320, 240), 0, 240)
    assert still[-4:] == ["image2", "-c:v", "png", "o"] and "-frames:v" in still and "0:a?" not in still
    assert "-update" in still                                # neuere ffmpeg: ein Einzelbild ohne %d-Muster
    assert editor.rotation({"tags": {"rotate": "90"}}) == 90 and editor.rotation({"side_data_list": [{"rotation": -90}]}) == 270
    assert editor.rotation({"tags": {"rotate": "x"}}) == 0 and editor.rotation({}) == 0
    cut = editor.meme_command("ffmpeg", Path("a.gif"), Path("o.png"), Path("o"), (320, 140), 0, 140, (0, 40, 320, 140))
    assert "[0:v]crop=320:140:0:40,scale=320:140" in cut[cut.index("-filter_complex") + 1]
    assert editor.is_still(Path("x.JPG")) and not editor.is_still(Path("x.gif")) and ".webp" in editor.MEME_EXTS


def test_meme_fonts_download_and_style(tmp_path, monkeypatch):
    """⬇ Weitere Schriften: landen im Benutzer-Ordner (ohne sudo) · Stil-Dropdown zeigt die Stile der Schrift."""
    from core import fonts
    monkeypatch.setenv("XDG_DATA_HOME", str(tmp_path / "data"))
    assert fonts.font_dir() == tmp_path / "data" / "fonts" / "linuxvr-viewshot"
    monkeypatch.setattr(fonts, "font_dir", lambda: tmp_path / "fonts")
    got = []
    monkeypatch.setattr(fonts, "download", lambda url, out: (got.append(url), out.write_bytes(b"x" * 2000)))
    files = fonts.install()
    assert len(files) == len(fonts.FONTS) and all(u.startswith(fonts.BASE) for u in got)
    assert fonts.missing() == [] and fonts.install() == files and len(got) == len(fonts.FONTS)  # nur einmal laden
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config
    from ui.pages.editor_page import EditorPage
    monkeypatch.setattr(config, "save", lambda cfg: None)
    card = EditorPage(dict(config.DEFAULTS)).meme
    family = card.font_combo.currentFont().family()
    from PyQt6.QtGui import QFontDatabase
    assert [card.style_combo.itemData(i) for i in range(card.style_combo.count())] == QFontDatabase.styles(family)
    if "Bold" in QFontDatabase.styles(family):
        assert card.style_combo.currentData() == "Bold" and card.base_font(40).bold()


def test_editor_meme_card_saves_gif(tmp_path, monkeypatch):
    """🖼 Meme: Rand oben + Text + Bild → GIF wird um den Rand höher, Texte/Bilder lassen sich verschieben/löschen."""
    import shutil
    import subprocess
    import pytest
    if shutil.which("ffmpeg") is None or shutil.which("ffprobe") is None:
        pytest.skip("ffmpeg fehlt")
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtCore import QPointF, QRectF
    from PyQt6.QtGui import QColor, QImage
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config, editor, paths
    from ui.pages import editor_meme
    from ui.pages.editor_page import EditorPage
    from core.i18n import tr
    monkeypatch.setattr(config, "save", lambda cfg: None)
    src = tmp_path / "clip.gif"
    subprocess.run(["ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc=size=320x180:rate=10:duration=1",
                    str(src)], check=True)
    sticker = tmp_path / "star.png"
    img = QImage(40, 40, QImage.Format.Format_ARGB32)
    img.fill(QColor("gold"))
    img.save(str(sticker))
    page = EditorPage(dict(config.DEFAULTS))
    card = page.meme
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("top"))
    card.open_file(src)
    assert card.size == (320, 180) and card.top_h > 0 and card.top_edit.isVisible() is not None
    card.top_edit.setText("ok bro meow meow")
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("none"))
    card.text_edit.setText("Headpats")                 # erscheint sofort, ohne Knopf
    assert len(card.free) == 1 and isinstance(card.free[0], editor_meme.MemeText)
    card.text_edit.setText("Headpats :3")              # ändert denselben Text
    assert len(card.free) == 1 and card.free[0].text == "Headpats :3"
    card.place(0, 2)                                    # ↗ oben rechts
    box = card.free[0].sceneBoundingRect()
    assert abs(box.right() - 320 * (1 - editor_meme.PLACE_MARGIN)) < 1 and abs(box.top() - 320 * editor_meme.PLACE_MARGIN) < 1
    card.new_text()
    card.text_edit.setText("zwei")
    assert len(card.free) == 2 and card.current is card.free[1]
    card.scene.clearSelection()
    card.free[0].setSelected(True)                      # angeklickt → Feld zeigt ihn
    assert card.text_edit.text() == "Headpats :3" and card.current is card.free[0]
    card.free[0].setSelected(False)
    card.free[1].setSelected(True)
    card.remove_selected()
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("top"))
    assert len(card.free) == 1
    before = card.free[0].font.pixelSize()
    card.resize_item(card.free[0], 2.0)
    assert card.free[0].font.pixelSize() == before * 2
    assert card.add_image_file(sticker) and len(card.free) == 2
    card.remove_selected()
    assert len(card.free) == 1
    assert card.add_image_file(sticker)
    top = card.top_h
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("both"))
    assert card.top_h == top and card.bottom_h > 0
    overlay = card.render_overlay()
    over = QImage(str(overlay))
    assert (over.width(), over.height()) == (320, card.top_h + 180 + card.bottom_h)
    assert over.pixelColor(2, 2).alpha() == 255 and over.pixelColor(160, card.top_h + 5).alpha() == 0
    res = editor.meme(src, overlay, card.size, card.top_h, over.height())
    out = Path(res["path"])
    assert out.name == "clip_meme.gif" and out.parent == paths.convert_dir()
    info = editor.probe(out)
    assert (info["w"], info["h"]) == (320, over.height())
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("none"))
    for item in list(card.free):
        item.setSelected(True)
    card.remove_selected()
    card.enter_crop()                                      # ✂ Modus: ganzes Original, Rahmen mit 8 Pins
    frame = card.crop_frame
    assert frame is not None and card.crop_ok.isVisibleTo(card.card) and not card.start_btn.isEnabled()
    assert (frame.w, frame.h) == (320, 180) and len(frame.pins()) == 8
    assert frame.hit(QPointF(160, 0)) == "t" and frame.hit(QPointF(320, 180)) == "br" and frame.hit(QPointF(100, 90)) == "move"
    frame.move_pin("t", frame.rect, 0, 40)                 # obere Kante runter – Nametag oben weg
    card.finish_crop(False)                                # ✕ Abbrechen → nichts passiert
    assert not card.is_cropped() and card.size == (320, 180)
    card.enter_crop()
    card.crop_frame.move_pin("t", card.crop_frame.rect, 0, 40)
    card.crop_frame.move_pin("l", card.crop_frame.rect, -50, 0)  # bleibt im Bild
    assert card.crop_frame.rect.left() == 0
    card.finish_crop(True)                                 # ✔ Zuschneiden
    assert card.crop_box() == (0, 40, 320, 140) and card.size == (320, 140) and card.crop_frame is None
    assert card.crop_reset.isVisibleTo(card.card)
    from PyQt6.QtCore import QPointF  # noqa: F401
    from PyQt6.QtGui import QPixmap
    shown = card.cropped(QPixmap(640, 360))                # Vorschau zeigt gleich den Rest
    assert (shown.width(), shown.height()) == (320, 140)
    res = editor.meme(src, card.render_overlay(), card.size, card.top_h, 140, crop=card.crop_box(), suffix="_crop")
    assert Path(res["path"]).name == "clip_crop.gif" and editor.probe(Path(res["path"]))["h"] == 140
    card.enter_crop()
    card.reset_crop()                                      # ↺ im Modus: Rahmen wieder aufs ganze Bild
    assert card.crop_frame.rect == QRectF(0, 0, 320, 180)
    card.finish_crop(True)
    assert card.size == (320, 180) and not card.is_cropped()
    assert not card.font_combo.isEditable()               # Schrift: anklicken = Liste, nicht eintippen
    card.toggle_play()                                     # ▶ GIF läuft in der Vorschau
    assert card.movie is not None and card.play_btn.text() == tr("edit_meme_stop")
    card.toggle_play()
    assert card.movie is None
    photo = tmp_path / "shot.png"
    QImage(200, 100, QImage.Format.Format_RGB32).save(str(photo))
    card.open_file(photo)                                  # 🖼 Meme auch auf ein Foto
    assert card.size == (200, 100) and not card.play_btn.isEnabled()
    res = editor.meme(photo, card.render_overlay(), card.size, card.top_h, card.top_h + 100 + card.bottom_h)
    assert Path(res["path"]).name == "shot_meme.png"
    assert QImage(res["path"]).height() == card.top_h + 100 + card.bottom_h


def test_photo_picker_filters(tmp_path):
    """Galerie-Auswahl: Alle · 🖼 Bilder (alles außer GIFs) · 🎞 GIFs."""
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from ui.photo_picker import PhotoPicker
    files = [tmp_path / n for n in ("a.gif", "b.mp4", "c.png")]
    dialog = PhotoPicker(None, files, title="pick_media_title", hint="pick_media_hint")
    shown = lambda: [dialog.grid.item(i).text() for i in range(dialog.grid.count()) if not dialog.grid.item(i).isHidden()]  # noqa: E731
    dialog.set_filter("gifs")
    assert shown() == ["a"] and dialog.filter_btns["gifs"].isChecked()
    dialog.set_filter("pics")
    assert shown() == ["b", "c"]
    dialog.set_filter("all")
    assert len(shown()) == 3
    assert PhotoPicker(None, files[:1]).filter_btns == {}  # nur GIFs → keine Knöpfe


def test_hud_settings_and_stream_status(tmp_path, monkeypatch):
    """⏺ Einstellungen im Vertrag (auch ◀ ▲ ▼ ▶) · 🎥 Stand für die Anzeige · Startbefehl für den Dienst."""
    import json
    from core import layer_config, stream_cam, vr_settings
    keys = vr_settings.layer_keys()
    assert {"hud", "hud_pos", "hud_dx", "hud_dy", "hud_edit"} <= set(keys)
    assert layer_config.DEFAULTS["hud"] is True and layer_config.DEFAULTS["hud_pos"] == "top_right"
    monkeypatch.setattr(stream_cam, "STATUS_FILE", tmp_path / "stream_status.json")
    stream_cam.write_status("rec", 4, 10, 0)
    data = json.loads((tmp_path / "stream_status.json").read_text())
    assert data == {"state": "rec", "seconds": 4, "limit": 10, "seg": 0, "max": layer_config.ENDLESS_MAX_S}
    monkeypatch.setattr(stream_cam, "COMMAND_FILE", tmp_path / "app_command.json")
    monkeypatch.delenv("APPIMAGE", raising=False)
    stream_cam.write_app_command()
    cmd = json.loads((tmp_path / "app_command.json").read_text())["cmd"]
    assert cmd[-1].endswith("main.py")
    monkeypatch.setenv("APPIMAGE", "/x/ViewShot.AppImage")
    assert stream_cam.app_command() == ["/x/ViewShot.AppImage"]


def test_panel_settings_scroll_columns(tmp_path, monkeypatch):
    """⚙ Spalten scrollen für sich: ▲ ▼ blättern, Klick auf die Leiste springt, Panel behält die feste Höhe."""
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import layer_config
    monkeypatch.setattr(layer_config, "CONFIG_DIR", tmp_path)
    monkeypatch.setattr(layer_config, "LAYER_FILE", tmp_path / "layer.json")
    from ui import vr_panel as V
    monkeypatch.setattr(V, "sizes_file", lambda: tmp_path / "panel_sizes.json")
    monkeypatch.setattr(V, "pose_file", lambda: tmp_path / "panel_pose.json")
    from ui.mainwindow import MainWindow
    # pw = MainWindow().main_page.vr_panel
    w = MainWindow()  # Fenster festhalten – sonst räumt Python es mitten im Test weg (Panel-Teile gelöscht)
    pw = w.main_page.vr_panel
    pw.go_page("settings")
    pw.refresh(force=True)
    assert pw.height() == V.PANEL_H
    left = pw.set_scroll_l
    pw.fold_tab("vr")
    pw.fold_tab("tr")
    pw.refresh(force=True)
    pw.set_open = "tr_services"
    pw.set_scroll_r.offset = 0.0
    pw.fold_tab("shot")
    pw.refresh(force=True)
    right = pw.set_scroll_r
    pw.set_open = "gif"
    from PyQt6.QtWidgets import QLabel
    filler = QLabel("x")
    filler.setFixedHeight(1500)
    right.body.addWidget(filler)  # länger als die Fläche → muss scrollen
    filler.show()
    pw.refresh(force=True)
    assert right.max > 0 and right.up.isEnabled() and pw.height() == V.PANEL_H
    right.down.click()
    assert right.offset == min(right.max, V.SCROLL_STEP)
    right.track.mousePressEvent(type("E", (), {"position": lambda self: type("P", (), {"y": lambda s: 1e9})()})())
    assert right.offset == right.max
    pw.toggle_group("hud")
    assert right.offset == 0.0
    assert left.max >= 0


def test_editor_trim_timeline_and_play(tmp_path, monkeypatch):
    """✂ Kürzen: 🎞 Filmstreifen, Griffe ziehen = Zahlen, daneben klicken = Stelle zeigen, ▶ nur den Teil in Schleife."""
    import shutil
    import subprocess
    import pytest
    if shutil.which("ffmpeg") is None or shutil.which("ffprobe") is None:
        pytest.skip("ffmpeg fehlt")
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtGui import QImage
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config, editor
    from core.i18n import tr
    from ui.pages.editor_page import EditorPage
    from ui.pages.editor_timeline import load_frames
    monkeypatch.setattr(config, "save", lambda cfg: None)
    cmd = editor.filmstrip_command("ffmpeg", Path("a.gif"), Path("s.png"), 6.0)
    assert "fps=2.00000,scale=-2:60,tile=12x1" in cmd and cmd[-3:] == ["-frames:v", "1", "s.png"]
    assert editor.trim_preview_fps(2) == 12 and editor.trim_preview_fps(300) == 2
    src = tmp_path / "clip.gif"
    subprocess.run(["ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc=size=320x180:rate=10:duration=3",
                    str(src)], check=True)
    strip = tmp_path / "strip.png"
    assert editor.filmstrip(src, strip, 3.0) and QImage(str(strip)).height() == editor.STRIP_H
    frames = load_frames(str(src))
    assert 25 <= len(frames) <= 31 and frames[0][1] == 0 and abs(frames[10][1] - 1.0) < 0.05
    assert len(load_frames(str(src), max_frames=10)) <= 10                      # zu viele → jedes n-te
    page = EditorPage(dict(config.DEFAULTS))
    page.open_file(src)
    tl = page.timeline
    assert tl.length == 3.0 and (tl.start, tl.end) == (0.0, 3.0)
    page.timeline_moved("start", 1.04)                                          # Griff gezogen → Zahl (0,01 s genau)
    page.timeline_moved("end", 2.456)
    assert page.start_spin.value() == 1.04 and page.end_spin.value() == 2.46 and (tl.start, tl.end) == (1.04, 2.46)
    assert page.start_spin.singleStep() == 0.1                                  # 10 fps → Pfeil = ein Bild
    from ui.pages.editor_page import frame_step
    assert frame_step(30) == 0.03 and frame_step(10) == 0.1 and frame_step(0) == 0.1 and frame_step(200) == 0.01
    page.timeline_moved("end", 1.0)                                             # Mindestlänge bleibt
    assert page.end_spin.value() - page.start_spin.value() >= editor.MIN_LEN_S - 1e-9
    page.timeline_moved("end", 2.5)
    page.timeline_moved("start", 1.0)
    assert tl.handle_at(tl.x_of(1.0) - 5) == "start" and tl.handle_at(tl.x_of(2.5) + 5) == "end"
    assert tl.handle_at(tl.x_of(1.8)) is None
    page.timeline_scrubbed(0.5)
    assert page.scrub_t == 0.5 and tl.playhead == 0.5
    page.file_ticket += 0
    page.on_frames(frames, page.file_ticket)                                    # ▶ läuft ab Anfang
    assert page.playing and page.trim_play.text() == tr("edit_meme_stop")
    assert abs(page.frames[page.frame_i][1] - 1.0) < 0.05
    seen = []
    for _ in range(40):
        page.next_frame()
        seen.append(page.frames[page.frame_i][1])
    assert min(seen) >= 1.0 - 0.05 and max(seen) < 2.5                          # nur der gewählte Teil, in Schleife
    page.toggle_trim_play()
    assert not page.playing and tl.playhead is None


def test_editor_meme_rotate(tmp_path, monkeypatch):
    """🖼 ⟲ ⟳ 90°: Vorschau und Ergebnis hochkant, Zuschnitt fängt neu an, Name _rot."""
    import shutil
    import subprocess
    import pytest
    if shutil.which("ffmpeg") is None or shutil.which("ffprobe") is None:
        pytest.skip("ffmpeg fehlt")
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtGui import QPixmap
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config, editor
    from ui.pages.editor_page import EditorPage
    monkeypatch.setattr(config, "save", lambda cfg: None)
    cmd = editor.meme_command("ffmpeg", Path("a.gif"), Path("o.png"), Path("o"), (180, 320), 0, 320, None, 90)
    assert "[0:v]transpose=1,scale=180:320" in cmd[cmd.index("-filter_complex") + 1]
    assert editor.ROTATE_FILTERS[270] == "transpose=2,"
    src = tmp_path / "clip.gif"
    subprocess.run(["ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc=size=320x180:rate=10:duration=1",
                    str(src)], check=True)
    card = EditorPage(dict(config.DEFAULTS)).meme
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("none"))
    card.open_file(src)
    card.crop_px["top"] = 20
    card.rotate(90)                                         # ⟳ hochkant
    assert card.rot == 90 and card.src_size == (180, 320) and card.size == (180, 320) and not card.is_cropped()
    shown = card.cropped(QPixmap(320, 180))
    assert (shown.width(), shown.height()) == (180, 320)
    card.start()
    for _ in range(200):
        app.processEvents()
        if card.start_btn.isEnabled():
            break
        __import__("time").sleep(0.05)
    out = tmp_path / "gif_vid" / "convert" / "clip_rot.gif"
    found = list(tmp_path.rglob("clip_rot.gif"))
    assert found, card.status.text()
    info = editor.probe(found[0])
    assert (info["w"], info["h"]) == (180, 320)
    card.rotate(-90)
    card.rotate(-90)                                        # ⟲ zweimal = 270°
    assert card.rot == 270 and card.size == (180, 320)
    card.rotate(-90)
    assert card.rot == 180 and card.size == (320, 180)
    del out


def test_editor_meme_text_sizes(tmp_path, monkeypatch):
    """🖼 Größe neben jedem Text: oben / unten getrennt, Text fürs Bild auch (Mausrad hält das Feld aktuell)."""
    monkeypatch.setenv("VIEWSHOT_OUTPUT_DIR", str(tmp_path))
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])  # noqa: F841
    from core import config
    from ui.pages.editor_page import EditorPage
    monkeypatch.setattr(config, "save", lambda cfg: None)
    card = EditorPage(dict(config.DEFAULTS)).meme
    card.size = (400, 300)
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("both"))
    card.top_edit.setText("oben")
    card.bottom_edit.setText("unten")
    top, bottom = card.top_h, card.bottom_h
    card.top_size.setValue(30)                                   # oben riesig
    assert card.top_h > top and card.bottom_h == bottom
    assert card.bar_texts["top"].font.pixelSize() == 120 and card.bar_texts["bottom"].font.pixelSize() == 36
    card.bottom_size.setValue(4)                                 # unten klein
    assert card.bar_texts["bottom"].font.pixelSize() == 16
    card.text_size.setValue(20)
    card.text_edit.setText("Headpats")                           # neuer Text in 20 %
    item = card.current
    assert item.font.pixelSize() == 80
    card.text_size.setValue(5)                                   # ändert den aktuellen Text
    assert item.font.pixelSize() == 20
    card.resize_item(item, 2.0)                                  # Mausrad → Feld zieht mit
    assert card.text_size.value() == 10
    assert card.top_size.isVisible() is not None
    card.bar_combo.setCurrentIndex(card.bar_combo.findData("none"))
    assert card.top_size.isHidden() and card.bottom_size.isHidden()


def test_editor_join_cuts():
    from core import editor
    cmd = editor.merge_command("ffmpeg", [Path("a.gif"), Path("b.mp4")], Path("o"), False, (320, 240), 30,
                               [(0.5, 2.0), (0.0, 3.0)])
    assert cmd[5:11] == ["-ss", "0.500", "-t", "1.500", "-i", "a.gif"]
    assert cmd[11:17] == ["-ss", "0.000", "-t", "3.000", "-i", "b.mp4"]
    plain = editor.merge_command("ffmpeg", [Path("a.gif")], Path("o"), True, (320, 240), 12)
    assert "-ss" not in plain


def test_tour_steps_have_texts():
    from core import i18n
    from core.tour_steps import STEPS
    ids = [s["id"] for s in STEPS]
    assert len(ids) == len(set(ids)) and STEPS[0]["action"] == "language"
    for lang in i18n.LANGUAGES:
        i18n.set_language(lang)
        for sid in ids:
            for part in ("title", "text"):
                key = f"tour_{sid}_{part}"
                assert i18n.tr(key) != key
    i18n.set_language("de")
