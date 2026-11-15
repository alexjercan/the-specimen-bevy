#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

out="art/visuals/generated/christmas"
PYTHONHASHSEED=0 blender --background --factory-startup --python-exit-code 1 \
  --python scripts/generate_christmas.py -- --root . --out "$out"
