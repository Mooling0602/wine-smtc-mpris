#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}
player_root=${QQ_MUSIC_ROOT:-"$prefix/drive_c/Program Files (x86)/Tencent/QQMusic"}
wine_command=${WINE:-wine}

usage() {
  cat <<'EOF'
Usage: run.sh [QQ Music arguments...]

Starts QQ Music through the Wine SMTC MPRIS bridge and closes the detached
black X11 dialog seen with XWayland. Set QQ_MUSIC_ROOT for a non-default
installation root, or QQ_MUSIC_EXE for an explicit launcher path.
EOF
}

case ${1:-} in
  -h|--help)
    usage
    exit 0
    ;;
esac

# Newer QQ Music updates remove the top-level QQMusic.exe and keep only a
# versioned child directory. Prefer the explicit override, then the top-level
# launcher, then the newest versioned directory.
player=
if [ -n "${QQ_MUSIC_EXE:-}" ]; then
  player=$QQ_MUSIC_EXE
else
  if [ -f "$player_root/QQMusic.exe" ]; then
    player="$player_root/QQMusic.exe"
  else
    latest=$(
      find "$player_root" -mindepth 1 -maxdepth 1 -type d -name 'QQMusic*' 2>/dev/null |
        sort -V | tail -1
    )
    if [ -n "$latest" ] && [ -f "$latest/QQMusic.exe" ]; then
      player="$latest/QQMusic.exe"
    fi
  fi
fi

if [ -z "$player" ] || [ ! -f "$player" ]; then
  printf 'QQ Music was not found under %s.\n' "$player_root" >&2
  printf 'Set QQ_MUSIC_ROOT or QQ_MUSIC_EXE to the installed location.\n' >&2
  exit 1
fi

# Clear the experimental per-application override used by older versions of
# this launcher. Wine's standard managed window mode preserves resizing and
# compositor shadows.
for value in Managed Decorated; do
  WINEPREFIX="$prefix" "$wine_command" reg delete \
    'HKCU\Software\Wine\AppDefaults\qqmusic.exe\X11 Driver' \
    /v "$value" /f >/dev/null 2>&1 || true
done

"$project_dir/scripts/launch.sh" "$player" "$@" &
runner_pid=$!

cleanup_pid=
if command -v xdotool >/dev/null 2>&1 && command -v xprop >/dev/null 2>&1; then
  "$script_dir/close-black-dialog" &
  cleanup_pid=$!
elif command -v nix >/dev/null 2>&1; then
  nix shell nixpkgs#xdotool nixpkgs#xprop --command \
    "$script_dir/close-black-dialog" &
  cleanup_pid=$!
else
  printf '%s\n' \
    'QQ Music black-dialog cleanup requires xdotool and xprop; install them and relaunch QQ Music.' \
    >&2
fi

runner_status=0
wait "$runner_pid" || runner_status=$?

if [ -n "$cleanup_pid" ]; then
  kill "$cleanup_pid" >/dev/null 2>&1 || true
  wait "$cleanup_pid" >/dev/null 2>&1 || true
fi

exit "$runner_status"
