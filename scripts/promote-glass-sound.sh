#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

source="art/sounds/sources/freesound/christmas/ornament/glass-hit-martinimeniscus.ogg"
destination="assets/sounds/glass"
expected="282db0a7368e76ceb5ec1213eb5c2598d0a10285d0a3ba10deb1498faebdade2"
echo "$expected  $source" | sha256sum --check --quiet
mkdir -p "$destination"
cp "$source" "$destination/"
echo "$expected  $destination/$(basename "$source")" | sha256sum --check --quiet
echo "Promoted $destination/$(basename "$source")"
