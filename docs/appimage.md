# AppImage bauen / Building the AppImage

## 🇩🇪 Deutsch

```
sudo pacman -S --needed zig cargo-zigbuild
bash scripts/build_appimage.sh
```

**Warum zig?** `cargo build` bindet die Programme an die glibc des eigenen Systems. Auf CachyOS ist das 2.43, damit startete die AppImage 1.2.9 z. B. auf Ubuntu 24.04 (glibc 2.39) nicht. `cargo zigbuild` baut auf demselben Rechner gegen eine ältere glibc, ohne Container.

- `GLIBC="2.35"` im Skript legt die älteste glibc fest (Ubuntu 22.04, Mint 21, Debian 12 und neuer).
- Nach dem Bauen prüft das Skript App, Dienst und Layer. Braucht eine Datei eine neuere glibc, bricht es ab.
- Die fertigen Dateien liegen in `target/x86_64-unknown-linux-gnu/release/`. AUR und `install.sh` nutzen weiter `target/release/`.
- `VS_NATIVE=1` baut wie früher ohne zig, nur zum schnellen Testen auf dem eigenen Rechner. Nicht veröffentlichen.

## 🇬🇧 English

```
sudo pacman -S --needed zig cargo-zigbuild
bash scripts/build_appimage.sh
```

**Why zig?** `cargo build` ties the programs to the glibc of your own system. On CachyOS that is 2.43, so the 1.2.9 AppImage did not start on Ubuntu 24.04 (glibc 2.39), for example. `cargo zigbuild` builds against an older glibc on the same computer, without a container.

- `GLIBC="2.35"` in the script sets the oldest glibc (Ubuntu 22.04, Mint 21, Debian 12 and newer).
- After building, the script checks the app, the service and the layer. If a file needs a newer glibc, it stops.
- The finished files are in `target/x86_64-unknown-linux-gnu/release/`. AUR and `install.sh` still use `target/release/`.
- `VS_NATIVE=1` builds without zig as before, only for quick tests on your own computer. Do not publish.
