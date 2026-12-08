"""
core/editor.py – ✂ Editor: GIFs und Videos kürzen und zusammenfügen (Seite „Editor“).

✂ Kürzen: Anfang und/oder Ende wegschneiden → <Name>_cut.gif / .mp4
🔗 Zusammenfügen: mehrere GIFs/Videos hintereinander → Merge_<Datum>.gif / .mp4
   Größe und Bilder/s kommen vom ersten Stück, die anderen werden passend skaliert
   (schwarze Ränder, wenn das Seitenverhältnis anders ist). Ton fällt dabei weg.
   Grenzen: GIF höchstens GIF_MAX_S, Video höchstens VIDEO_MAX_S – für Längeres
   ist ein richtiges Schnittprogramm besser.

ffmpeg/ffprobe machen die Arbeit. Ergebnisse landen wie beim Converter in
gif_vid/convert/ → erscheinen gleich in der Galerie. GIFs auf Wunsch 🗜 danach.
Alles hier BLOCKIERT → nur im Hintergrund-Thread aufrufen (außer duration/frame_png).
"""

import json
import os
import shutil
import subprocess
from datetime import datetime
from pathlib import Path

from core import convert, gifshrink, paths

GIF_MAX_S = 60          # 🔗 längstes zusammengefügtes GIF
VIDEO_MAX_S = 300       # 🔗 längstes zusammengefügtes Video (5 min)
VIDEO_MAX_SIDE = 1920   # 🔗 Video: längste Seite höchstens
VIDEO_FPS = 30          # 🔗 Video: Bilder pro Sekunde
MIN_LEN_S = 0.2         # ✂ kürzer geht nicht
TIMEOUT_S = 900
EXTS = (".gif", *convert.VIDEO_EXTS)
PALETTE = ("split[a][b];[a]palettegen=stats_mode=diff[p];"
           "[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle")


class TooLong(Exception):
    """🔗 Zusammen länger als erlaubt: (Gesamt, Grenze) in Sekunden."""


def ffprobe() -> str | None:
    return shutil.which("ffprobe")


def is_gif(path: Path) -> bool:
    return Path(path).suffix.lower() == ".gif"


def probe(path: Path) -> dict:
    """{"duration", "w", "h", "fps"} – Fehler → RuntimeError."""
    tool = ffprobe()
    if tool is None:
        raise RuntimeError("ffmpeg")
    run = subprocess.run([tool, "-v", "error", "-select_streams", "v:0",
                          "-show_entries", "stream=width,height,avg_frame_rate:format=duration",
                          "-of", "json", str(path)], capture_output=True, text=True, timeout=30)
    if run.returncode != 0:
        raise RuntimeError((run.stderr or "ffprobe").strip().splitlines()[-1])
    data = json.loads(run.stdout or "{}")
    stream = (data.get("streams") or [{}])[0]
    num, _, den = str(stream.get("avg_frame_rate", "0/1")).partition("/")
    try:
        fps = float(num) / float(den or 1)
    except (ValueError, ZeroDivisionError):
        fps = 0.0
    return {"duration": float(data.get("format", {}).get("duration") or 0),
            "w": int(stream.get("width") or 0), "h": int(stream.get("height") or 0), "fps": fps}


def duration(path: Path) -> float:
    return probe(path)["duration"]


def frame_png(path: Path, t: float, out: Path) -> bool:
    """Ein Bild bei Sekunde t als PNG (Vorschau für Anfang/Ende)."""
    tool = convert.ffmpeg()
    if tool is None:
        return False
    run = subprocess.run([tool, "-hide_banner", "-loglevel", "error", "-y", "-ss", f"{max(t, 0):.3f}",
                          "-i", str(path), "-frames:v", "1", "-vf", "scale='min(480,iw)':-2", str(out)],
                         capture_output=True, timeout=30)
    return run.returncode == 0 and out.is_file()


def trim_command(tool: str, src: Path, start: float, end: float, out: Path) -> list[str]:
    length = f"{end - start:.3f}"
    cmd = [tool, "-hide_banner", "-loglevel", "error", "-y", "-ss", f"{start:.3f}"]
    if is_gif(src):
        return cmd + ["-t", length, "-i", str(src), "-filter_complex", PALETTE,
                      "-loop", "0", "-f", "gif", str(out)]
    return cmd + ["-i", str(src), "-t", length, "-c:v", "libx264", "-preset", "veryfast", "-crf", "20",
                  "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart",
                  "-f", "mp4", str(out)]


def fit(w: int, h: int, side: int) -> tuple[int, int]:
    """Längste Seite höchstens side, gerade Zahlen (für H.264)."""
    scale = min(1.0, side / max(w, h, 1))
    return max(2, int(w * scale) // 2 * 2), max(2, int(h * scale) // 2 * 2)


def merge_command(tool: str, srcs: list[Path], out: Path, as_gif: bool, size: tuple[int, int], fps: float) -> list[str]:
    w, h = size
    cmd = [tool, "-hide_banner", "-loglevel", "error", "-y"]
    for src in srcs:
        cmd += ["-i", str(src)]
    parts = [f"[{i}:v]scale={w}:{h}:force_original_aspect_ratio=decrease,"
             f"pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps={fps:g},format=yuv420p[v{i}]"
             for i in range(len(srcs))]
    chain = ";".join(parts) + ";" + "".join(f"[v{i}]" for i in range(len(srcs))) + f"concat=n={len(srcs)}:v=1:a=0"
    if as_gif:
        return cmd + ["-filter_complex", chain + "[v];[v]" + PALETTE, "-loop", "0", "-f", "gif", str(out)]
    return cmd + ["-filter_complex", chain + "[v]", "-map", "[v]", "-c:v", "libx264", "-preset", "veryfast",
                  "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-f", "mp4", str(out)]


def limit_s(as_gif: bool) -> int:
    return GIF_MAX_S if as_gif else VIDEO_MAX_S


def run_ffmpeg(cmd: list[str], out: Path, tmp: Path) -> None:
    try:
        run = subprocess.run(cmd, capture_output=True, text=True, timeout=TIMEOUT_S)
        if run.returncode != 0 or not tmp.is_file() or tmp.stat().st_size == 0:
            lines = (run.stderr or "").strip().splitlines()
            raise RuntimeError(lines[-1] if lines else f"ffmpeg: Code {run.returncode}")
        os.replace(tmp, out)
    finally:
        tmp.unlink(missing_ok=True)


def finish(out: Path, shrink_mb: int | None) -> dict:
    shrunk = False
    if shrink_mb and is_gif(out) and out.stat().st_size > convert.target_bytes(shrink_mb):
        gifshrink.compress(out, keep_backup=False, target=convert.target_bytes(shrink_mb))
        shrunk = True
    paths.forget_scan()
    return {"path": str(out), "size": out.stat().st_size, "shrunk": shrunk}


def trim(src: Path, start: float, end: float, shrink_mb: int | None = None) -> dict:
    """✂ Nur der Teil von start bis end (Sekunden) bleibt. → {"path", "size", "shrunk"}"""
    tool = convert.ffmpeg()
    if tool is None:
        raise RuntimeError("ffmpeg")
    if end - start < MIN_LEN_S:
        raise ValueError("zu kurz")
    folder = paths.convert_dir()
    folder.mkdir(parents=True, exist_ok=True)
    out = convert.free_name(folder, f"{src.stem}_cut", src.suffix.lower())
    tmp = out.with_name(f".{out.name}.part")
    run_ffmpeg(trim_command(tool, src, start, end, tmp), out, tmp)
    return finish(out, shrink_mb)


def merge(srcs: list[Path], as_gif: bool, gif_fps: int, gif_side: int, shrink_mb: int | None = None) -> dict:
    """🔗 Hintereinander zu einem GIF / Video. Zu lang → TooLong(Gesamt, Grenze)."""
    tool = convert.ffmpeg()
    if tool is None:
        raise RuntimeError("ffmpeg")
    infos = [probe(src) for src in srcs]
    total = sum(i["duration"] for i in infos)
    if total > limit_s(as_gif) + 0.05:
        raise TooLong(total, limit_s(as_gif))
    first = infos[0]
    if as_gif:
        size, fps = fit(first["w"], first["h"], gif_side), gif_fps
    else:
        size, fps = fit(first["w"], first["h"], VIDEO_MAX_SIDE), VIDEO_FPS
    folder = paths.convert_dir()
    folder.mkdir(parents=True, exist_ok=True)
    stem = "Merge_" + datetime.now().strftime("%Y-%m-%d_%H-%M-%S")
    out = convert.free_name(folder, stem, ".gif" if as_gif else ".mp4")
    tmp = out.with_name(f".{out.name}.part")
    run_ffmpeg(merge_command(tool, srcs, tmp, as_gif, size, fps), out, tmp)
    return finish(out, shrink_mb)
