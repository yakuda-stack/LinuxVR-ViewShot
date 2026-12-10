"""
core/fonts.py – ⬇ Meme-Schriften per Klick installieren (🖼 Meme im ✂ Editor).

Freie Schriften von Google Fonts (OFL / Apache) landen in ~/.local/share/fonts/linuxvr-viewshot/ – ohne sudo,
auf jeder Distro. Danach `fc-cache`, damit auch andere Programme sie sehen. Impact selbst ist von Microsoft und
nicht frei – Anton sieht fast genauso aus.

Alles hier BLOCKIERT (Download) → nur im Hintergrund-Thread aufrufen (außer missing / installed_files).
"""

import os
import shutil
import subprocess
import urllib.request
from pathlib import Path

BASE = "https://github.com/google/fonts/raw/main/"
# (Name, Pfad bei Google Fonts, Dateiname)
FONTS = [
    ("Anton", "ofl/anton/Anton-Regular.ttf", "Anton-Regular.ttf"),               # wie Impact
    ("Bebas Neue", "ofl/bebasneue/BebasNeue-Regular.ttf", "BebasNeue-Regular.ttf"),
    ("Oswald", "ofl/oswald/Oswald%5Bwght%5D.ttf", "Oswald-Variable.ttf"),
    ("Bangers", "ofl/bangers/Bangers-Regular.ttf", "Bangers-Regular.ttf"),
    ("Comic Neue", "ofl/comicneue/ComicNeue-Bold.ttf", "ComicNeue-Bold.ttf"),
    ("Permanent Marker", "apache/permanentmarker/PermanentMarker-Regular.ttf", "PermanentMarker-Regular.ttf"),
]
TIMEOUT_S = 30


def font_dir() -> Path:
    """$XDG_DATA_HOME/fonts/linuxvr-viewshot (meist ~/.local/share/fonts/…) – da sucht fontconfig auf jeder Distro."""
    base = os.environ.get("XDG_DATA_HOME") or str(Path.home() / ".local" / "share")
    return Path(base) / "fonts" / "linuxvr-viewshot"


def installed_files() -> list[Path]:
    return [font_dir() / name for _, _, name in FONTS if (font_dir() / name).is_file()]


def missing() -> list[tuple[str, str, str]]:
    return [f for f in FONTS if not (font_dir() / f[2]).is_file()]


def download(url: str, out: Path) -> None:
    tmp = out.with_name(f".{out.name}.part")
    try:
        with urllib.request.urlopen(url, timeout=TIMEOUT_S) as resp, open(tmp, "wb") as fh:
            shutil.copyfileobj(resp, fh)
        if tmp.stat().st_size < 1000:
            raise RuntimeError(f"{out.name}: Download kaputt")
        tmp.replace(out)
    finally:
        tmp.unlink(missing_ok=True)


def install() -> list[Path]:
    """Fehlende Schriften laden. → alle installierten Dateien (zum Laden in Qt). Fehler → RuntimeError."""
    folder = font_dir()
    folder.mkdir(parents=True, exist_ok=True)
    errors = []
    for name, path, file in missing():
        try:
            download(BASE + path, folder / file)
        except Exception as e:  # noqa: BLE001 – kein Netz / Seite weg
            errors.append(f"{name}: {e}")
    if shutil.which("fc-cache"):
        subprocess.run(["fc-cache", "-f", str(folder)], capture_output=True, timeout=60)
    if errors and not installed_files():
        raise RuntimeError("; ".join(errors))
    return installed_files()
