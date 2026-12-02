#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
if [[ "$#" -eq 0 ]]; then
  echo "usage: scripts/test-environment.sh COMMAND [ARG...]" >&2
  exit 2
fi
exec env -u WAYLAND_DISPLAY -u DISPLAY \
  ALSA_CONFIG_PATH="$root/scripts/test-audio.conf" \
  PULSE_SERVER="unix:/nonexistent-specimen-test-pulse" \
  PULSE_CLIENTCONFIG=/dev/null \
  VK_ICD_FILENAMES="${VK_ICD_FILENAMES:-${BEVY_SOFTWARE_VK_ICD:-}}" \
  xvfb-run -a "$@"
