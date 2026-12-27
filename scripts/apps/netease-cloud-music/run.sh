#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}

usage() {
  cat <<'EOF'
Usage: run.sh [NetEase Cloud Music arguments...]

Launches NetEase Cloud Music through the Wine SMTC MPRIS bridge. Set
NETEASE_CLOUD_MUSIC_EXE to use a non-default executable path.
Set NETEASE_X11_MAXIMIZE_FIX=0 to disable the XWayland maximize workaround.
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

unset WINE_SMTC_MPRIS_WINE_PRELOAD
if [[ -n ${DISPLAY:-} && -n ${WAYLAND_DISPLAY:-} && ${NETEASE_X11_MAXIMIZE_FIX:-1} != 0 ]]; then
  helper=$project_dir/target/release/netease-x11-maximize.so
  if [[ ! -f $helper || ! -r $helper ]]; then
    printf 'NetEase X11 helper not built; run ./scripts/wine-smtc-mpris build to enable the maximize fix.\n' >&2
  elif [[ $helper == *[[:space:]:]* ]]; then
    printf 'NetEase X11 helper skipped: LD_PRELOAD paths cannot contain whitespace or colons.\n' >&2
  else
    export WINE_SMTC_MPRIS_WINE_PRELOAD=$helper
  fi
fi

exec "$project_dir/scripts/launch.sh" "$player" "$@"
