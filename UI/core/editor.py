"""
core/editor.py – ✂ Editor: GIFs und Videos kürzen und zusammenfügen (Seite „Editor“).

✂ Kürzen: Anfang und/oder Ende wegschneiden → <Name>_cut.gif / .mp4
🔗 Zusammenfügen: mehrere GIFs/Videos hintereinander → Merge_<Datum>.gif / .mp4
🖼 Meme: Rand oben/unten, Text und Bilder drauf → <Name>_meme.gif / .mp4
   ✂ Ränder abschneiden (z. B. ein Nametag oben) geht in derselben Karte – nur zugeschnitten → <Name>_crop
   Text, Rand und Bilder malt die Seite (ui/pages/editor_meme.py) als durchsichtiges PNG in
   Ausgabegröße – ffmpeg macht das GIF höher (Rand) und legt das PNG über jedes Bild.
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
# MIN_LEN_S = 0.2         # ✂ kürzer geht nicht
MIN_LEN_S = 0.1         # ✂ kürzer geht nicht (auch kurze GIFs fein kürzen)
TRIM_DECIMALS = 2       # ✂ Anfang/Ende auf 0,01 s genau
MEME_GIF_SIDE = 640     # 🖼 Meme-GIF: längste Seite des Bildes höchstens (ohne Rand)
ROTATE_FILTERS = {90: "transpose=1,", 180: "transpose=1,transpose=1,", 270: "transpose=2,"}  # 🖼 ⟳ im Uhrzeigersinn
DEFAULTS = {
    "meme_font": "Impact",   # 🖼 Meme: Schrift (Impact, wenn installiert – sonst eine fette System-Schrift)
    "meme_font_style": "",   # Stil der Schrift (Regular, Bold, …) – leer = Bold, wenn es ihn gibt
    "meme_bar": "top",       # Rand: "none", "top", "bottom", "both"
    "meme_bar_color": "white",  # Rand weiß (schwarze Schrift) oder "black" (weiße Schrift)
    "meme_bar_size": 9,      # Schrift im Rand: % der Bildbreite (bis v1.1.9 für oben + unten zusammen)
    "meme_top_size": 9,      # Größe Text oben im Rand: % der Bildbreite
    "meme_bottom_size": 9,   # Größe Text unten im Rand
    "meme_text_size": 10,    # Größe für neuen Text aufs Bild
}
TIMEOUT_S = 900
EXTS = (".gif", *convert.VIDEO_EXTS)
STILL_EXTS = (".png", ".jpg", ".jpeg", ".webp")   # 🖼 Meme geht auch auf ein Foto → <Name>_meme.png
MEME_EXTS = (*EXTS, *STILL_EXTS)
PREVIEW_FPS = 12        # ▶ Vorschau eines Videos: so viele Bilder/s
PREVIEW_MAX_S = 15      # ▶ … und höchstens so lang
STRIP_COUNT = 12        # 🎞 ✂ Timeline: so viele Bildchen nebeneinander
STRIP_H = 60            # … so hoch (Pixel)
STRIP_PLAY_FRAMES = 300 # ✂ ▶ Vorschau eines Videos: höchstens so viele Bilder
PALETTE = ("split[a][b];[a]palettegen=stats_mode=diff[p];"
           "[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle")


class TooLong(Exception):
    """🔗 Zusammen länger als erlaubt: (Gesamt, Grenze) in Sekunden."""


def ffprobe() -> str | None:
    return shutil.which("ffprobe")


def is_gif(path: Path) -> bool:
    return Path(path).suffix.lower() == ".gif"


def is_still(path: Path) -> bool:
    """Foto (kein GIF / Video)."""
    return Path(path).suffix.lower() in STILL_EXTS


def rotation(stream: dict) -> int:
    """Gedreht gespeichert (Handy-Video im Hochformat)? Grad aus dem rotate-Tag oder den Side-Data."""
    values = [stream.get("tags", {}).get("rotate")]
    values += [side.get("rotation") for side in stream.get("side_data_list") or []]
    for value in values:
        try:
            return int(float(value)) % 360
        except (TypeError, ValueError):
            continue
    return 0


def probe(path: Path) -> dict:
    """{"duration", "w", "h", "fps"} – Fehler → RuntimeError. w/h so, wie ffmpeg die Bilder liefert
    (gedrehte Videos: Breite und Höhe getauscht – ffmpeg dreht beim Lesen automatisch)."""
    tool = ffprobe()
    if tool is None:
        raise RuntimeError("ffmpeg")
    # run = subprocess.run([tool, "-v", "error", "-select_streams", "v:0",
    #                       "-show_entries", "stream=width,height,avg_frame_rate:format=duration",
    #                       "-of", "json", str(path)], capture_output=True, text=True, timeout=30)
    run = subprocess.run([tool, "-v", "error", "-select_streams", "v:0", "-show_streams",
                          "-show_entries", "format=duration", "-of", "json", str(path)],
                         capture_output=True, text=True, timeout=30)
    if run.returncode != 0:
        raise RuntimeError((run.stderr or "ffprobe").strip().splitlines()[-1])
    data = json.loads(run.stdout or "{}")
    stream = (data.get("streams") or [{}])[0]
    num, _, den = str(stream.get("avg_frame_rate", "0/1")).partition("/")
    try:
        fps = float(num) / float(den or 1)
    except (ValueError, ZeroDivisionError):
        fps = 0.0
    try:
        length = float(data.get("format", {}).get("duration") or 0)
    except ValueError:
        length = 0.0  # Fotos: "N/A"
    w, h = int(stream.get("width") or 0), int(stream.get("height") or 0)
    if rotation(stream) in (90, 270):
        w, h = h, w
    # return {"duration": length,
    #         "w": int(stream.get("width") or 0), "h": int(stream.get("height") or 0), "fps": fps}
    return {"duration": length, "w": w, "h": h, "fps": fps}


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


# def merge_command(tool: str, srcs: list[Path], out: Path, as_gif: bool, size: tuple[int, int], fps: float) -> list[str]:
def merge_command(tool: str, srcs: list[Path], out: Path, as_gif: bool, size: tuple[int, int], fps: float,
                  cuts: list[tuple[float, float]] | None = None) -> list[str]:
    w, h = size
    cmd = [tool, "-hide_banner", "-loglevel", "error", "-y"]
    # for src in srcs:
    #     cmd += ["-i", str(src)]
    for i, src in enumerate(srcs):
        if cuts is not None:
            start, end = cuts[i]
            cmd += ["-ss", f"{start:.3f}", "-t", f"{end - start:.3f}"]
        cmd += ["-i", str(src)]
    parts = [f"[{i}:v]scale={w}:{h}:force_original_aspect_ratio=decrease,"
             f"pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,fps={fps:g},format=yuv420p[v{i}]"
             for i in range(len(srcs))]
    chain = ";".join(parts) + ";" + "".join(f"[v{i}]" for i in range(len(srcs))) + f"concat=n={len(srcs)}:v=1:a=0"
    if as_gif:
        return cmd + ["-filter_complex", chain + "[v];[v]" + PALETTE, "-loop", "0", "-f", "gif", str(out)]
    return cmd + ["-filter_complex", chain + "[v]", "-map", "[v]", "-c:v", "libx264", "-preset", "veryfast",
                  "-crf", "20", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-f", "mp4", str(out)]


def meme_size(w: int, h: int, as_gif: bool) -> tuple[int, int]:
    """🖼 Größe des Bildes im Meme (ohne Rand): GIF höchstens MEME_GIF_SIDE, Video/Foto höchstens VIDEO_MAX_SIDE."""
    return fit(w, h, MEME_GIF_SIDE if as_gif else VIDEO_MAX_SIDE)


def meme_command(tool: str, src: Path, overlay: Path, out: Path, size: tuple[int, int], top: int,
                 total_h: int, crop: tuple[int, int, int, int] | None = None, rotate: int = 0) -> list[str]:
    """🖼 Erst ⟳ drehen (rotate = 90/180/270 Grad im Uhrzeigersinn), dann ✂ zuschneiden (crop = x, y, Breite, Höhe
    im gedrehten Bild), auf size skalieren, Platz für den Rand (top oben, Rest unten) und das PNG drüberlegen."""
    w, h = size
    turn = ROTATE_FILTERS.get(rotate % 360, "")
    cut = f"crop={crop[2]}:{crop[3]}:{crop[0]}:{crop[1]}," if crop else ""
    # chain = (f"[0:v]{cut}scale={w}:{h}:flags=lanczos,setsar=1,pad={w}:{total_h}:0:{top}:color=black[b];"
    chain = (f"[0:v]{turn}{cut}scale={w}:{h}:flags=lanczos,setsar=1,pad={w}:{total_h}:0:{top}:color=black[b];"
             f"[b][1:v]overlay=0:0:format=auto")
    cmd = [tool, "-hide_banner", "-loglevel", "error", "-y", "-i", str(src), "-i", str(overlay)]
    if is_gif(src):
        return cmd + ["-filter_complex", chain + "," + PALETTE, "-loop", "0", "-f", "gif", str(out)]
    if is_still(src):
        return cmd + ["-filter_complex", chain, "-frames:v", "1", "-update", "1", "-f", "image2", "-c:v", "png",
                      str(out)]
    return cmd + ["-filter_complex", chain + ",format=yuv420p[v]", "-map", "[v]", "-map", "0:a?",
                  "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p",
                  "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", "-f", "mp4", str(out)]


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


# def merge(srcs: list[Path], as_gif: bool, gif_fps: int, gif_side: int, shrink_mb: int | None = None) -> dict:
def merge(srcs: list[Path], as_gif: bool, gif_fps: int, gif_side: int, shrink_mb: int | None = None,
          cuts: list[tuple[float, float]] | None = None) -> dict:
    """🔗 Hintereinander zu einem GIF / Video. Zu lang → TooLong(Gesamt, Grenze)."""
    tool = convert.ffmpeg()
    if tool is None:
        raise RuntimeError("ffmpeg")
    infos = [probe(src) for src in srcs]
    # total = sum(i["duration"] for i in infos)
    if cuts is not None:
        total = sum(end - start for start, end in cuts)
    else:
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
    # run_ffmpeg(merge_command(tool, srcs, tmp, as_gif, size, fps), out, tmp)
    run_ffmpeg(merge_command(tool, srcs, tmp, as_gif, size, fps, cuts), out, tmp)
    return finish(out, shrink_mb)


def meme(src: Path, overlay: Path, size: tuple[int, int], top: int, total_h: int,
         shrink_mb: int | None = None, crop: tuple[int, int, int, int] | None = None, suffix: str = "_meme",
         rotate: int = 0) -> dict:
    """🖼 Meme speichern: overlay ist das PNG (total_h hoch) mit Rand, Text und Bildern, crop = ✂ (x, y, Breite, Höhe)
    im Original. suffix = Namensendung (_meme, nur zugeschnitten _crop). → {"path", "size", "shrunk"}"""
    tool = convert.ffmpeg()
    if tool is None:
        raise RuntimeError("ffmpeg")
    folder = paths.convert_dir()
    folder.mkdir(parents=True, exist_ok=True)
    # out = convert.free_name(folder, f"{src.stem}_meme", ".gif" if is_gif(src) else ".mp4")
    out = convert.free_name(folder, f"{src.stem}{suffix}", ".gif" if is_gif(src) else ".png" if is_still(src) else ".mp4")
    tmp = out.with_name(f".{out.name}.part")
    run_ffmpeg(meme_command(tool, src, overlay, tmp, size, top, total_h, crop, rotate), out, tmp)
    return finish(out, shrink_mb)


def preview_gif(src: Path, out: Path, size: tuple[int, int], fps: float = PREVIEW_FPS,
                max_s: float = PREVIEW_MAX_S) -> bool:
    """▶ Video als kleines GIF für die Vorschau (fps Bilder/s, höchstens max_s Sekunden)."""
    tool = convert.ffmpeg()
    if tool is None:
        return False
    w, h = size
    run = subprocess.run([tool, "-hide_banner", "-loglevel", "error", "-y", "-t", f"{max_s:g}", "-i", str(src),
                          "-filter_complex", f"fps={fps:g},scale={w}:{h}," + PALETTE, "-loop", "0",
                          "-f", "gif", str(out)], capture_output=True, timeout=TIMEOUT_S)
    return run.returncode == 0 and out.is_file()


def trim_preview_fps(length: float) -> float:
    """✂ ▶ Vorschau eines Videos: so viele Bilder/s, dass es höchstens STRIP_PLAY_FRAMES werden (min. 2/s)."""
    return max(2.0, min(float(PREVIEW_FPS), STRIP_PLAY_FRAMES / max(length, 0.1)))


def filmstrip_command(tool: str, src: Path, out: Path, length: float, count: int = STRIP_COUNT,
                      height: int = STRIP_H) -> list[str]:
    """🎞 count kleine Bilder gleichmäßig über die Länge, nebeneinander in einem PNG (Timeline beim ✂ Kürzen)."""
    rate = count / max(length, 0.1)
    return [tool, "-hide_banner", "-loglevel", "error", "-y", "-i", str(src),
            "-vf", f"fps={rate:.5f},scale=-2:{height},tile={count}x1", "-frames:v", "1", str(out)]


def filmstrip(src: Path, out: Path, length: float) -> bool:
    tool = convert.ffmpeg()
    if tool is None:
        return False
    run = subprocess.run(filmstrip_command(tool, src, out, length), capture_output=True, timeout=120)
    return run.returncode == 0 and out.is_file()
