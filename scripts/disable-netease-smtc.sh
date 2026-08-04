#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
wine=${WINE:-wine}
command -v "$wine" >/dev/null

WINEPREFIX="$prefix" "$wine" reg delete \
  'HKCU\Software\Wine\AppDefaults\cloudmusic.exe' /v Version /f >/dev/null || true

printf '%s\n' 'Removed the cloudmusic.exe-specific Wine version override.'
