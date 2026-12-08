#!/usr/bin/env python3
"""
LinuxVR-ViewShot – Desktop-UI

Start:  python3 starter.py  (setzt den Prozessnamen)
   oder python3 main.py / ./start.sh
"""

import logging
import sys

from PyQt6.QtGui import QIcon
from PyQt6.QtWidgets import QApplication

from core import paths
from ui import nowheel
from ui.mainwindow import MainWindow


def setup_log():
    """ui.log: was die App wann macht (Texterkennung, Übersetzung) – für Fehlersuche."""
    try:
        paths.UI_LOG.parent.mkdir(parents=True, exist_ok=True)
        logging.basicConfig(filename=paths.UI_LOG, filemode="w", level=logging.INFO,
                            format="%(asctime)s %(threadName)s %(message)s")
    except OSError:
        pass


def run_stream_helper():
    """🎥 main.py --stream-rec [--setup]: Desktop-GIF ohne Fenster (startet der Hintergrund-Dienst,
    wenn die App zu ist). Hält KEIN app.lock – der Dienst malt das VR-Panel weiter."""
    try:
        paths.UI_LOG.parent.mkdir(parents=True, exist_ok=True)
        logging.basicConfig(filename=paths.UI_LOG.with_name("stream.log"), filemode="w", level=logging.INFO,
                            format="%(asctime)s %(threadName)s %(message)s")
    except OSError:
        pass
    from core import config, i18n, stream_cam
    i18n.set_language(config.load()["language"])
    sys.exit(stream_cam.run_helper(setup="--setup" in sys.argv))


def run_app():
    if "--stream-rec" in sys.argv:
        run_stream_helper()
    setup_log()
    # App offen → der Hintergrund-Dienst (viewshot-daemon) wartet, die App macht alles selbst
    from core import daemon, stream_cam
    daemon.hold_app_lock()
    stream_cam.write_app_command()  # 🎥 so startet der Dienst den Helfer, wenn die App zu ist
    app = QApplication(sys.argv)
    app.setApplicationName("LinuxVR-ViewShot")
    # Taskleiste: Wayland ordnet das Fenster über diese ID der .desktop-Datei zu
    # (Icon + Name), unter X11 hilft zusätzlich das Fenster-Icon
    app.setDesktopFileName(paths.DESKTOP_ID)
    app.setWindowIcon(QIcon(str(paths.APP_ICON)))
    # Mausrad über Dropdowns/Slidern scrollt die Seite statt den Wert zu ändern
    # (1:1 aus OSC-DreamChatbox, siehe ui/nowheel.py)
    nowheel.install(app)
    window = MainWindow()
    window.show()
    sys.exit(app.exec())


if __name__ == "__main__":
    run_app()
