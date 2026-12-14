#!/usr/bin/env bash
DIR="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"
for bin in "$DIR/target/release/linuxvr-viewshot" "$DIR/target/debug/linuxvr-viewshot"; do
    if [[ -x "$bin" ]]; then
        cd "$DIR" && exec "$bin" "$@"
    fi
done
# exec "$DIR/UI/start.sh" "$@"
echo "LinuxVR-ViewShot: App noch nicht gebaut / app not built yet:" >&2
echo "  cd \"$DIR\" && cargo build --release -p linuxvr-viewshot-app" >&2
# echo "  (alte Python-Oberfläche / legacy Python UI: $DIR/UI/start.sh)" >&2
exit 1
