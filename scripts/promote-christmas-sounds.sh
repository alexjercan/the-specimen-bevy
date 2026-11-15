#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

destination="assets/sounds/christmas"
generated="art/sounds/generated/candidates/christmas"
mkdir -p "$destination"
for pair in "hand-bell/small-bell-ding:bell-ding" "music-box/silent-night-detuned:silent-night"; do
  ffmpeg -nostdin -loglevel error -y -i "$generated/${pair%%:*}.wav" \
    -map_metadata -1 -fflags +bitexact -flags:a +bitexact \
    -c:a libvorbis -q:a 5 "$destination/${pair##*:}.ogg"
done
sha256sum "$destination"/*.ogg
