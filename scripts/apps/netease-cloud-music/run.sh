#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}

usage() {
  cat <<'EOF'
Usage: run.sh [NetEase Cloud Music arguments...]

Launches NetEase Cloud Music through the Wine SMTC MPRIS bridge. Set
NETEASE_CLOUD_MUSIC_EXE to use a non-default executable path.
EOF
}

case ${1:-} in
  -h|--help)
    usage
    exit 0
    ;;
esac

if [ -n "${NETEASE_CLOUD_MUSIC_EXE:-}" ]; then
  player=$NETEASE_CLOUD_MUSIC_EXE
else
  player=
  for candidate in \
    "$prefix/drive_c/Program Files/NetEase/CloudMusic/cloudmusic.exe" \
    "$prefix/drive_c/Program Files (x86)/NetEase/CloudMusic/cloudmusic.exe"; do
    if [ -f "$candidate" ]; then
      player=$candidate
      break
    fi
  done
fi

if [ -z "${player:-}" ] || [ ! -f "$player" ]; then
  printf 'NetEase Cloud Music was not found under %s.\n' "$prefix" >&2
  printf 'Set NETEASE_CLOUD_MUSIC_EXE to the full executable path.\n' >&2
  exit 1
fi

exec "$project_dir/scripts/launch.sh" "$player" "$@"
