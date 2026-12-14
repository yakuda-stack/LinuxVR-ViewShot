#!/usr/bin/env bash
# LinuxVR-ViewShot – Texterkennung ohne Python / text recognition without Python
#
#   bash scripts/fetch_ocr.sh <ordner/folder>              Modelle + onnxruntime
#   bash scripts/fetch_ocr.sh <ordner/folder> --models-only nur die Modelle
#
# Legt ab / puts:
#   <ordner>/ocr-models/*.onnx          PP-OCRv6 (dieselben Modelle wie RapidOCR 3.10)
#   <ordner>/libonnxruntime.so.<ver>    onnxruntime von GitHub (Microsoft)
# Die Rust-Texterkennung (daemon/src/ocr.rs find_models / find_onnxruntime) findet beides
# in ~/.local/lib/linuxvr-viewshot, /usr/share/linuxvr-viewshot und in der AppImage.
# Schon vorhandene Dateien mit passender Prüfsumme werden nicht neu geladen.
set -euo pipefail

DEST="${1:-}"
[[ -n "$DEST" ]] || { echo "Verwendung / usage: $0 <ordner/folder> [--models-only]" >&2; exit 2; }
MODELS_ONLY=0
[[ "${2:-}" == "--models-only" ]] && MODELS_ONLY=1

BASE="https://www.modelscope.cn/models/RapidAI/RapidOCR/resolve/v3.10.0/onnx"
MODELS=(
    "PP-OCRv6/det/PP-OCRv6_det_small.onnx 090f04abcd9d9a7498bc4ebf677e4cb9bdce1fe4197ddb7e529f1ef44e1ff94f"
    "PP-OCRv4/cls/ch_ppocr_mobile_v2.0_cls_mobile.onnx e47acedf663230f8863ff1ab0e64dd2d82b838fceb5957146dab185a89d6215c"
    "PP-OCRv6/rec/PP-OCRv6_rec_small.onnx 6f327246b50388f3c176ae304bd95767ea6dc0c9ae92153ef8cbe210b3c14884"
)
ORT_VERSION="1.22.0"
ORT_URL="https://github.com/microsoft/onnxruntime/releases/download/v${ORT_VERSION}/onnxruntime-linux-x64-${ORT_VERSION}.tgz"
ORT_SHA="8344d55f93d5bc5021ce342db50f62079daf39aaafb5d311a451846228be49b3"

fetch() {
    if command -v curl >/dev/null; then
        curl -fsSL --retry 2 -o "$2" "$1"
    else
        wget -q -O "$2" "$1"
    fi
}

sha_ok() {
    [[ -s "$1" ]] && [[ "$(sha256sum "$1" | cut -d' ' -f1)" == "$2" ]]
}

mkdir -p "$DEST/ocr-models"
for entry in "${MODELS[@]}"; do
    path="${entry% *}"
    sum="${entry#* }"
    file="$DEST/ocr-models/$(basename "$path")"
    if sha_ok "$file" "$sum"; then
        echo "✔ $(basename "$file")"
        continue
    fi
    fetch "$BASE/$path" "$file.part" || { rm -f "$file.part"; echo "✘ Download: $path" >&2; exit 1; }
    sha_ok "$file.part" "$sum" || { rm -f "$file.part"; echo "✘ Prüfsumme / checksum: $path" >&2; exit 1; }
    mv -f "$file.part" "$file"
    echo "✔ $(basename "$file")"
done

[[ "$MODELS_ONLY" == 1 ]] && exit 0

LIB="$DEST/libonnxruntime.so.${ORT_VERSION}"
if [[ -s "$LIB" ]]; then
    echo "✔ $(basename "$LIB")"
    exit 0
fi
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fetch "$ORT_URL" "$TMP/ort.tgz" || { echo "✘ Download: $ORT_URL" >&2; exit 1; }
sha_ok "$TMP/ort.tgz" "$ORT_SHA" || { echo "✘ Prüfsumme / checksum: onnxruntime" >&2; exit 1; }
tar -xzf "$TMP/ort.tgz" -C "$TMP" "onnxruntime-linux-x64-${ORT_VERSION}/lib/libonnxruntime.so.${ORT_VERSION}"
install -m 755 "$TMP/onnxruntime-linux-x64-${ORT_VERSION}/lib/libonnxruntime.so.${ORT_VERSION}" "$LIB"
echo "✔ $(basename "$LIB")"
