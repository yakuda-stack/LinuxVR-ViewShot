"""
core/stream_cam.py – 🎥 Desktop-GIF: aufnehmen, was die Streamkamera (das Spiel-Fenster) zeigt.

Knopf im 🌐 Seitenpanel (VR) und auf der Main-Seite. Ablauf:
  Portal (ScreenCast) → 3 s Countdown → Aufnahme → GIF oder Video (Knopf 🎞 GIF / 🎬 VID)

Bild-Quelle: das ScreenCast-Portal von KDE. Beim ersten Mal fragt KDE, welches Fenster
(z. B. VRChat mit Streamkamera) – danach merkt es sich die Wahl (restore_token in
~/.config/linuxvr-viewshot/stream_token). Das Portal gibt einen PipeWire-Strom, den
gst-launch (pipewiresrc) liest und als y4m an ffmpeg weiterreicht → MP4.
GIF: danach mit den Converter-Einstellungen (core/convert.py), auf Wunsch 🗜 unter 10 MB.

Dauer (ui.json „stream_limit“): 5 / 10 / 15 s Timer (⏹ beendet früher) oder 0 = ✋ bis ⏹,
höchstens MANUAL_MAX_S. ♾ (-1, nur mit Endlos-Modus in layer.json „gif_endless“): bis ⏹ oder
5 min, danach in Stücke à „Höchstens“ (gif_max_s) geschnitten – lückenlos, weil am Stück
aufgenommen wird. Im Knopf vor jedem Wechsel ⏭ 3-2-1. 🎬 Video: geteilt oder am Stück („video_split“). Während Countdown + Aufnahme ist die Rahmen-Geste pausiert
(layer.json „stream_rec“) – Handgesten im GIF lösen so keinen Rahmen aus.

Das VR-Overlay ist im Spiel-Fenster nicht zu sehen → das Panel landet nicht im GIF.

⏺ Aufnahme-Anzeige in VR: der Stand steht in ~/.config/linuxvr-viewshot/stream_status.json,
der Layer malt daraus „● 0:04 / 0:10“ (layer/src/hud.rs).

Ohne offene App: Der Hintergrund-Dienst startet  main.py --stream-rec  (run_helper unten) –
gleiche Aufnahme, Stand als JSON-Zeilen auf stdout, „stop“ auf stdin = ⏹. Wie er die App
startet, steht in app_command.json (schreibt die App bei jedem Start, write_app_command).

🖥 Fenster-Setup (Knopf auf der Main-Seite): fragt einmal nach dem Fenster und nimmt zum Prüfen
SETUP_S auf (wird gleich verworfen). Ohne gemerktes Fenster zeigen Knopf/Panel beim Start
„Schau auf deinen Desktop – VRChat wählen“ (nicht den ganzen Bildschirm: sonst Ränder/Taskleiste).
"""

import json
import logging
import os
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from datetime import datetime
from pathlib import Path

from PyQt6 import sip
from PyQt6.QtCore import QObject, pyqtSignal

from core import config, convert, desktop_shot, layer_config, paths
from core.i18n import tr

ENDLESS = -1               # ♾ bis ⏹ (nur mit Endlos-Modus), in Stücke geschnitten
LIMITS = (5, 10, 15, 0, ENDLESS)  # Auswahl: Timer in Sekunden, 0 = ✋ manuell, -1 = ♾
DEFAULT_LIMIT = 10
MANUAL_MAX_S = 15          # ✋ manuell: spätestens dann ist Schluss
COUNTDOWN_S = 3
MIN_PART_S = 1.0           # ♾ kürzeres letztes Stück wird weggelassen
SETUP_S = 1                # 🖥 Fenster-Setup: so kurz zum Prüfen aufnehmen (wird verworfen)
FPS = 30                   # Aufnahme (das GIF bekommt danach die Converter-fps)
MAX_W = 1920               # breiter wird das Video nicht
PORTAL_TIMEOUT_S = 120     # so lange darf man sich im KDE-Dialog Zeit lassen
TOKEN_FILE = paths.CONFIG_DIR / "stream_token"
STATUS_FILE = paths.CONFIG_DIR / "stream_status.json"   # ⏺ für die Anzeige in VR (Layer)
COMMAND_FILE = paths.LOG_FILE.parent / "app_command.json"  # wie der Dienst den Helfer startet
NAME_PREFIX = "Stream_"

SCREENCAST_IFACE = "org.freedesktop.portal.ScreenCast"
SOURCE_MONITOR, SOURCE_WINDOW = 1, 2
CURSOR_HIDDEN = 1
PERSIST_UNTIL_REVOKED = 2
PERSIST_VERSION = 4        # restore_token / persist_mode gibt es ab dieser Portal-Version

IDLE, PREPARE, COUNTDOWN, RECORDING, SAVING = "idle", "prepare", "countdown", "rec", "save"


def endless_on() -> bool:
    """♾ Endlos-Modus an (Optionen → Shot → GIF-Aufnahme, auch in VR)?"""
    return bool(layer_config.load().get("gif_endless"))


def limits() -> tuple:
    """Auswahl für Dauer – ♾ nur mit Endlos-Modus."""
    return LIMITS if endless_on() else tuple(v for v in LIMITS if v != ENDLESS)


def limit_of(cfg: dict) -> int:
    value = cfg.get("stream_limit", DEFAULT_LIMIT)
    return value if value in limits() else DEFAULT_LIMIT


def limit_label(value: int) -> str:
    return {0: "✋", ENDLESS: "♾"}.get(value, f"{value} s")


def segment_s() -> int:
    """♾ Länge eines Stücks = „Höchstens“ der GIF-Aufnahme (1–15 s)."""
    return max(1, min(15, int(layer_config.load().get("gif_max_s", 15))))


def missing_packages() -> list[str]:
    """Pakete (Arch-Namen), die für die Aufnahme noch fehlen."""
    packages = []
    if not desktop_shot.load_jeepney():
        packages.append("python-jeepney")
    if shutil.which("gst-launch-1.0") is None:
        packages.append("gstreamer")
    elif not has_pipewiresrc():
        packages.append("gst-plugin-pipewire")
    if shutil.which("ffmpeg") is None:
        packages.append("ffmpeg")
    return packages


def has_pipewiresrc() -> bool:
    inspect = shutil.which("gst-inspect-1.0")
    if inspect is None:
        return True  # nicht prüfbar → gst-launch meldet es später selbst
    try:
        return subprocess.run([inspect, "pipewiresrc"], stdout=subprocess.DEVNULL,
                              stderr=subprocess.DEVNULL, timeout=10).returncode == 0
    except (OSError, subprocess.SubprocessError):
        return True


def load_token() -> str:
    try:
        return TOKEN_FILE.read_text(encoding="utf-8").strip()
    except OSError:
        return ""


def save_token(token: str) -> None:
    try:
        TOKEN_FILE.parent.mkdir(parents=True, exist_ok=True)
        TOKEN_FILE.write_text(token + "\n", encoding="utf-8")
    except OSError:
        pass


def forget_window() -> None:
    """Nächste Aufnahme fragt wieder, welches Fenster."""
    TOKEN_FILE.unlink(missing_ok=True)


def has_window() -> bool:
    """🖥 Fenster-Setup schon gemacht (Fenster gemerkt)?"""
    return bool(load_token())


def write_status(state: str, seconds: int, limit: int, seg: int) -> None:
    """⏺ Stand fürs VR-Overlay (Layer liest ihn ≈ 5× pro Sekunde). Fehler egal."""
    data = {"state": state, "seconds": seconds, "limit": limit, "seg": seg, "max": layer_config.ENDLESS_MAX_S}
    try:
        STATUS_FILE.parent.mkdir(parents=True, exist_ok=True)
        tmp = STATUS_FILE.with_suffix(".tmp")
        tmp.write_text(json.dumps(data), encoding="utf-8")
        tmp.replace(STATUS_FILE)
    except OSError:
        pass


def app_command() -> list[str]:
    """So startet man diese App von außen (AppImage / Paket / Quellordner)."""
    appimage = os.environ.get("APPIMAGE")
    if appimage:
        return [appimage]
    return [sys.executable, str(Path(__file__).resolve().parent.parent / "main.py")]


def write_app_command() -> None:
    """Beim App-Start: der Hintergrund-Dienst weiß dann, wie er den 🎥 Helfer startet."""
    try:
        COMMAND_FILE.parent.mkdir(parents=True, exist_ok=True)
        COMMAND_FILE.write_text(json.dumps({"cmd": app_command()}), encoding="utf-8")
    except OSError:
        pass


def out_name(now: datetime | None = None) -> str:
    return NAME_PREFIX + (now or datetime.now()).strftime("%Y-%m-%d_%H-%M-%S")


def gst_command(fd: int, node: int) -> list[str]:
    return ["gst-launch-1.0", "-q", "-e",
            "pipewiresrc", f"fd={fd}", f"path={node}", "do-timestamp=true", "keepalive-time=1000",
            "!", "videoconvert", "!", "videorate",
            "!", f"video/x-raw,format=I420,framerate={FPS}/1",
            "!", "y4menc", "!", "fdsink", "fd=1"]


def ffmpeg_command(out: Path, seg: int = 0) -> list[str]:
    """seg > 0 (♾): Schlüsselbild genau alle seg Sekunden → später ohne Neukodieren schneidbar."""
    scale = f"scale='2*trunc(min({MAX_W},iw)/2)':-2"
    keys = ["-force_key_frames", f"expr:gte(t,n_forced*{seg})"] if seg else []
    return ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
            "-f", "yuv4mpegpipe", "-i", "-",
            "-vf", scale, "-c:v", "libx264", "-preset", "veryfast", "-crf", "23", *keys,
            "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out)]


def split_command(src: Path, seg: int, pattern: Path) -> list[str]:
    """♾ Video an den Schlüsselbildern in Stücke à seg Sekunden schneiden (ohne Neukodieren)."""
    return ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(src),
            "-map", "0", "-c", "copy", "-f", "segment", "-segment_time", str(seg),
            "-segment_time_delta", "0.05",  # Schlüsselbild bei genau 10,000 s nicht knapp verpassen
            "-reset_timestamps", "1", str(pattern)]


def split_video(src: Path, seg: int, recorded: float) -> list[Path]:
    """♾ → Stücke src.stem_01.mp4, _02 … im selben Ordner. Ein zu kurzer Rest fällt weg."""
    pattern = src.with_name(f"{src.stem}_%02d.mp4")
    run = subprocess.run(split_command(src, seg, pattern), capture_output=True, text=True, timeout=600)
    parts = sorted(src.parent.glob(f"{src.stem}_[0-9][0-9].mp4"))
    if run.returncode != 0 or not parts:
        lines = (run.stderr or "").strip().splitlines()
        raise RuntimeError(lines[-1] if lines else f"ffmpeg: Code {run.returncode}")
    if len(parts) > 1 and recorded % seg < MIN_PART_S:
        parts.pop().unlink(missing_ok=True)
    return parts


class Cancelled(Exception):
    """⏹ gedrückt, bevor die Aufnahme lief – oder im KDE-Dialog abgebrochen."""


class ScreenCast:
    """Eine ScreenCast-Sitzung beim Portal. Bleibt offen, solange aufgenommen wird
    (Sitzung zu = PipeWire-Strom weg)."""

    def __init__(self, stop: threading.Event):
        self.stop = stop
        self.conn = None
        self.session = ""
        self.fd = -1
        self.node = 0

    def open(self) -> None:
        ds = desktop_shot
        if not ds.load_jeepney():
            raise desktop_shot.PortalError("jeepney fehlt")
        self.conn = ds.open_dbus_connection(bus="SESSION", enable_fds=True)
        self.register_app()
        rule = ds.MatchRule(type="signal", interface=ds.REQUEST_IFACE, member="Response")
        self.conn.send_and_get_reply(ds.message_bus.AddMatch(rule))
        version = self.portal_version()
        _, results = self.request("CreateSession", "a{sv}", lambda opts: (
            dict(opts, session_handle_token=("s", "viewshot_stream_" + secrets.token_hex(4))),))
        self.session = results.get("session_handle", ("s", ""))[1]
        if not self.session:
            raise desktop_shot.PortalError("keine Sitzung bekommen")
        select = {"types": ("u", SOURCE_MONITOR | SOURCE_WINDOW), "multiple": ("b", False),
                  "cursor_mode": ("u", CURSOR_HIDDEN)}
        if version >= PERSIST_VERSION:
            select["persist_mode"] = ("u", PERSIST_UNTIL_REVOKED)
            token = load_token()
            if token:
                select["restore_token"] = ("s", token)
        self.request("SelectSources", "oa{sv}", lambda opts: (self.session, dict(opts, **select)))
        _, results = self.request("Start", "osa{sv}", lambda opts: (self.session, "", opts))
        streams = results.get("streams", ("a(ua{sv})", []))[1]
        if not streams:
            raise Cancelled("kein Fenster gewählt")
        self.node = int(streams[0][0])
        token = results.get("restore_token", ("s", ""))[1]
        if token:
            save_token(token)
        address = ds.DBusAddress(ds.PORTAL_PATH, ds.PORTAL_NAME, SCREENCAST_IFACE)
        reply = self.conn.send_and_get_reply(
            ds.new_method_call(address, "OpenPipeWireRemote", "oa{sv}", (self.session, {})))
        if reply.header.message_type == ds.MessageType.error:
            raise desktop_shot.PortalError(f"OpenPipeWireRemote: {reply.body}")
        self.fd = reply.body[0].to_raw_fd()

    def register_app(self) -> None:
        ds = desktop_shot
        address = ds.DBusAddress(ds.PORTAL_PATH, ds.PORTAL_NAME, ds.REGISTRY_IFACE)
        reply = self.conn.send_and_get_reply(
            ds.new_method_call(address, "Register", "sa{sv}", (paths.DESKTOP_ID, {})))
        if reply.header.message_type == ds.MessageType.error:
            logging.info("Portal: Registry nicht verfügbar: %s", reply.body)

    def portal_version(self) -> int:
        ds = desktop_shot
        address = ds.DBusAddress(ds.PORTAL_PATH, ds.PORTAL_NAME, "org.freedesktop.DBus.Properties")
        reply = self.conn.send_and_get_reply(
            ds.new_method_call(address, "Get", "ss", (SCREENCAST_IFACE, "version")))
        if reply.header.message_type == ds.MessageType.error:
            raise desktop_shot.PortalError(str(reply.body))
        return int(reply.body[0][1])

    def request(self, method: str, signature: str, body) -> tuple[int, dict]:
        """Portal-Aufruf mit Request-Objekt: wartet auf dessen Response-Signal.
        Der Filter steht schon vor dem Aufruf → keine Antwort geht verloren."""
        ds = desktop_shot
        token = "viewshot_" + secrets.token_hex(8)
        address = ds.DBusAddress(ds.PORTAL_PATH, ds.PORTAL_NAME, SCREENCAST_IFACE)
        call = ds.new_method_call(address, method, signature, body({"handle_token": ("s", token)}))
        rule = ds.MatchRule(type="signal", interface=ds.REQUEST_IFACE, member="Response")
        with self.conn.filter(rule, bufsize=16) as queue:
            reply = self.conn.send_and_get_reply(call)
            if reply.header.message_type == ds.MessageType.error:
                raise desktop_shot.PortalError(f"{method}: {reply.body}")
            path = reply.body[0]
            deadline = time.monotonic() + PORTAL_TIMEOUT_S
            while time.monotonic() < deadline:
                if self.stop.is_set():
                    raise Cancelled("abgebrochen")
                try:
                    msg = self.conn.recv_until_filtered(queue, timeout=0.25)
                except TimeoutError:
                    continue
                if msg.header.fields.get(ds.HeaderFields.path) != path:
                    continue
                code, results = msg.body
                if code != 0:
                    raise Cancelled(f"{method}: Antwort {code}")
                return code, results
        raise Cancelled(f"{method}: keine Antwort")

    def close(self) -> None:
        ds = desktop_shot
        if self.fd >= 0:
            try:
                os.close(self.fd)
            except OSError:
                pass
            self.fd = -1
        if self.conn is None:
            return
        try:
            if self.session:
                address = ds.DBusAddress(self.session, ds.PORTAL_NAME, ds.SESSION_IFACE)
                self.conn.send(ds.new_method_call(address, "Close"))
        except OSError:
            pass
        self.conn.close()
        self.conn = None


class StreamRecorder(QObject):
    """🎥 Eine Aufnahme zur Zeit. Gibt es nur einmal (recorder()) – überlebt den
    Neuaufbau beim Sprachwechsel. Alle Signale kommen aus dem Hintergrund-Thread."""

    changed = pyqtSignal()    # state / seconds / message neu
    saved = pyqtSignal(str)   # fertige Datei (Pfad)

    def __init__(self, parent=None):
        super().__init__(parent)
        self.state = IDLE
        self.seconds = 0      # Countdown: noch übrig · Aufnahme: schon aufgenommen
        self.limit = DEFAULT_LIMIT
        self.seg = 0          # ♾ Länge eines Stücks (0 = kein ♾)
        self.recorded = 0.0   # wie lange wirklich aufgenommen wurde (Sekunden)
        self.message = ""     # letzte Meldung (✔ gespeichert / Fehler)
        self.setup = False    # 🖥 Fenster-Setup läuft (nur Fenster wählen + kurz prüfen)
        self._stop = threading.Event()
        self._thread = None
        layer_config.update("stream_rec", False)  # nach Absturz: Rahmen-Geste wieder an

    @property
    def busy(self) -> bool:
        return self.state != IDLE

    def toggle(self) -> None:
        """Knopf: starten oder ⏹ (beendet Timer früher / bricht Countdown ab)."""
        if self.busy:
            self._stop.set()
        else:
            self.start()

    def stop(self) -> None:
        """App wird beendet: laufende Aufnahme abbrechen."""
        self._stop.set()

    def start(self, setup: bool = False) -> None:
        """Aufnahme starten – setup=True: 🖥 Fenster-Setup (Fenster neu wählen, kurz prüfen, nichts speichern)."""
        if self.busy:
            return
        missing = missing_packages()
        if missing:
            self._set(IDLE, message=tr("stream_missing", packages=", ".join(missing)))
            return
        self.setup = setup
        if setup:
            forget_window()
            self.limit, self.seg = SETUP_S, 0
        else:
            self.limit = limit_of(config.load())
            self.seg = segment_s() if self.limit == ENDLESS else 0
        self._stop = threading.Event()
        # noch kein Fenster gemerkt → KDE fragt gleich auf dem Desktop
        self._set(PREPARE, message="" if has_window() else tr("stream_pick_hint"))
        self._thread = threading.Thread(target=self._run, args=(self._stop,), daemon=True)
        self._thread.start()

    def label(self, short: bool = False) -> str:
        """Text für den Knopf (Desktop; short = VR-Seitenpanel, dort steht der Name darüber)."""
        if self.state == PREPARE:
            return "👀  " + tr("stream_look_desktop") if self.message else "⏳  " + tr("stream_prepare")
        if self.setup and self.state == RECORDING:
            return "⏳  " + tr("stream_setup_check")
        if self.state == COUNTDOWN:
            return f"⏹  {self.seconds} …"
        if self.state == RECORDING:
            if self.seg:
                left = self.seg - self.seconds % self.seg
                soon = left <= COUNTDOWN_S and self.seconds + left < layer_config.ENDLESS_MAX_S
                return f"🔴  {self.seconds} s ♾" + (f"  ⏭ {left}" if soon else "") + "  ⏹"
            total = self.limit or MANUAL_MAX_S
            return f"🔴  {self.seconds} / {total} s  ⏹"
        if self.state == SAVING:
            return "⏳  " + tr("stream_saving")
        return "🎥  " + tr("stream_go" if short else "stream_start")

    def _set(self, state: str, seconds: int = 0, message: str | None = None) -> None:
        self.state = state
        self.seconds = seconds
        if message is not None:
            self.message = message
        if not self.setup:  # der kurze Test beim KDE-Setup braucht keine Anzeige
            write_status(state, seconds, self.limit, self.seg)
        self.changed.emit()

    def _run(self, stop: threading.Event) -> None:  # Hintergrund
        cast = ScreenCast(stop)
        tmp_dir = Path(tempfile.mkdtemp(prefix="viewshot-stream-"))
        try:
            cast.open()
            if self.setup:
                self._record(cast, tmp_dir / "setup.mp4", stop)
                self._set(IDLE, message=tr("stream_setup_done"))
                return
            layer_config.update("stream_rec", True)  # 🖐 Rahmen-Geste pausieren
            for left in range(COUNTDOWN_S, 0, -1):
                self._set(COUNTDOWN, left)
                if stop.wait(1.0):
                    raise Cancelled("Countdown abgebrochen")
            video = tmp_dir / (out_name() + ".mp4")
            self._record(cast, video, stop)
            cast.close()
            layer_config.update("stream_rec", False)
            self._set(SAVING)
            saved = self._save(video)
            text = (tr("stream_saved", name=saved[0].name) if len(saved) == 1
                    else tr("stream_saved_parts", n=len(saved), name=saved[0].name))
            self._set(IDLE, message=text)
            self.saved.emit(str(saved[-1]))
        except Cancelled as e:
            logging.info("Desktop-GIF: %s", e)
            self._set(IDLE, message="" if has_window() else tr("stream_setup_needed"))
        except desktop_shot.PortalError as e:
            logging.warning("Desktop-GIF: %s", e)
            self._set(IDLE, message=tr("stream_no_portal"))
        except Exception as e:  # noqa: BLE001 – Aufnahme darf die App nie mitreißen
            logging.exception("Desktop-GIF fehlgeschlagen")
            self._set(IDLE, message=tr("stream_failed", error=str(e)[:120]))
        finally:
            cast.close()
            layer_config.update("stream_rec", False)
            shutil.rmtree(tmp_dir, ignore_errors=True)

    def _record(self, cast: ScreenCast, video: Path, stop: threading.Event) -> None:
        """gst-launch (PipeWire → y4m) | ffmpeg (→ MP4). Ende: ⏹, Timer oder Höchstlänge."""
        total = {0: MANUAL_MAX_S, ENDLESS: layer_config.ENDLESS_MAX_S}.get(self.limit, self.limit)
        gst = subprocess.Popen(gst_command(cast.fd, cast.node), stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, pass_fds=(cast.fd,))
        ff = subprocess.Popen(ffmpeg_command(video, self.seg), stdin=gst.stdout,
                              stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        gst.stdout.close()  # gehört jetzt ffmpeg
        started = time.monotonic()
        try:
            while True:
                elapsed = time.monotonic() - started
                self._set(RECORDING, int(elapsed))
                if elapsed >= total or gst.poll() is not None or ff.poll() is not None:
                    break
                if stop.wait(0.25):
                    break
            self.recorded = time.monotonic() - started
            if gst.poll() is None:
                gst.send_signal(signal.SIGINT)  # -e: sauberes Ende (EOS) → ffmpeg schließt die Datei
            gst.wait(timeout=10)
            ff.wait(timeout=60)
        finally:
            for proc in (gst, ff):
                if proc.poll() is None:
                    proc.kill()
                    proc.wait()
        if ff.returncode != 0 or not video.is_file() or video.stat().st_size == 0:
            err = (ff.stderr.read() or gst.stderr.read() or b"").decode("utf-8", "replace").strip()
            lines = err.splitlines()
            raise RuntimeError(lines[-1] if lines else f"ffmpeg: Code {ff.returncode}")

    def _save(self, video: Path) -> list[Path]:
        """🎬 VID: MP4 nach gif_vid/ · 🎞 GIF: mit den Converter-Einstellungen umwandeln.
        ♾: erst in Stücke schneiden (🎬 nur, wenn „video_split“ an ist). → gespeicherte Dateien"""
        folder = paths.gif_vid_dir()
        folder.mkdir(parents=True, exist_ok=True)
        video_mode = layer_config.rec_video()
        split = self.seg and (not video_mode or layer_config.load().get("video_split", True))
        parts = split_video(video, self.seg, self.recorded) if split else [video]
        saved = []
        if video_mode:
            for part in parts:
                target = convert.free_name(folder, part.stem, ".mp4")
                shutil.move(str(part), target)
                saved.append(target)
            paths.forget_scan()
            return saved
        cfg = config.load()
        shrink = cfg.get("conv_target_mb", 10) if cfg.get("conv_shrink", True) else None
        for part in parts:
            result = convert.video_to_gif(part, int(cfg.get("conv_fps", 12)), int(cfg.get("conv_side", 480)),
                                          0, shrink_mb=shrink, folder=folder)
            saved.append(Path(result["path"]))
        return saved


def run_helper(setup: bool = False) -> int:
    """🎥 Ohne Fenster aufnehmen (der Hintergrund-Dienst startet das, wenn die App zu ist).
    stdout: je Änderung eine JSON-Zeile {"state", "label", "message", "busy"} · stdin „stop“ = ⏹."""
    rec = recorder()
    last = None

    def report():
        nonlocal last
        line = json.dumps({"state": rec.state, "label": rec.label(short=True), "message": rec.message,
                           "busy": rec.busy}, ensure_ascii=False)
        if line != last:
            last = line
            print(line, flush=True)

    def read_stdin():
        for text in sys.stdin:
            if text.strip() == "stop":
                rec.stop()

    threading.Thread(target=read_stdin, daemon=True).start()
    rec.start(setup=setup)
    report()
    while rec.busy:
        time.sleep(0.2)
        report()
    report()
    return 0


_recorder = None


def recorder() -> StreamRecorder:
    """Die eine Aufnahme der App. Ohne Eltern-Objekt – hängt so an keinem Fenster und
    überlebt den Neuaufbau beim Sprachwechsel."""
    global _recorder
    if _recorder is None or sip.isdeleted(_recorder):
        _recorder = StreamRecorder()
    return _recorder
