#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
wine=${WINE:-wine}

usage() {
  cat <<'EOF'
Usage: disable.sh

Removes the cloudmusic.exe-specific Wine version override created by
enable.sh. Safe to run more than once.
EOF
}

case ${1:-} in
  -h|--help)
    usage
    exit 0
    ;;
  "")
    ;;
  *)
    printf 'Unknown argument: %s\n' "$1" >&2
    exit 64
    ;;
esac

command -v "$wine" >/dev/null 2>&1 ||
  { printf 'Wine binary not found: %s\n' "$wine" >&2; exit 1; }

WINEPREFIX="$prefix" "$wine" reg delete \
  'HKCU\Software\Wine\AppDefaults\cloudmusic.exe' /v Version /f >/dev/null 2>&1 || true

printf 'Removed the cloudmusic.exe-specific Wine version override.\n'
