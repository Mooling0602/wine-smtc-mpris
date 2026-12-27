#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}
daemon=${WINE_SMTC_MPRIS_DAEMON:-"$project_dir/target/release/wine-smtc-mpris"}
runtime_dir=${XDG_RUNTIME_DIR:-${TMPDIR:-/tmp}}
state_dir="$runtime_dir/wine-smtc-mpris"
log=$state_dir/daemon.log
wine_command=${WINE:-wine}
wine_preload=${WINE_SMTC_MPRIS_WINE_PRELOAD:-}
unset WINE_SMTC_MPRIS_WINE_PRELOAD
bridge_host=127.0.0.1
bridge_port=38765

usage() {
  cat <<'EOF'
Usage: launch.sh <Windows program.exe> [arguments...]

Starts the bridge daemon when needed and launches one Windows media
application with per-process Wine DLL overrides. Use wine-smtc-mpris run
instead of calling this script directly.
EOF
}

die() {
  printf '%s\n' "$*" >&2
  exit 1
}

case ${1:-} in
  -h|--help)
    usage
    exit 0
    ;;
  "")
    usage >&2
    exit 64
    ;;
esac

command -v "$wine_command" >/dev/null 2>&1 ||
  die "Wine binary not found: $wine_command (set WINE to override)"
command -v nc >/dev/null 2>&1 ||
  die 'nc (netcat with -z support) is required to talk to the bridge daemon'
[ -x "$daemon" ] ||
  die "bridge daemon not built: $daemon (run ./scripts/wine-smtc-mpris build)"

mkdir -p "$state_dir"

bridge_ready() {
  nc -z -w 1 "$bridge_host" "$bridge_port" >/dev/null 2>&1
}

if ! bridge_ready; then
  printf 'starting bridge daemon: %s\n' "$log" >&2
  nohup "$daemon" >>"$log" 2>&1 &
  daemon_pid=$!
  for _ in {1..50}; do
    bridge_ready && break
    kill -0 "$daemon_pid" 2>/dev/null || break
    sleep 0.1
  done
  bridge_ready ||
    printf 'warning: bridge daemon did not become ready; see %s\n' "$log" >&2
fi

clear_mpris_state() {
  printf '%s\n' '{"type":"clear","player":"WineSMTC"}' |
    nc -w 1 "$bridge_host" "$bridge_port" >/dev/null 2>&1 || true
}

trap clear_mpris_state EXIT

overrides="${WINEDLLOVERRIDES:+${WINEDLLOVERRIDES};}windows.media.mediacontrol=n,b;windows.media.playback.mediaplayer=n,b;windows.storage=n,b"
wine_env=("WINEPREFIX=$prefix" "WINEDLLOVERRIDES=$overrides")
# Keep app-specific native libraries out of the daemon and netcat.
if [[ -n $wine_preload ]]; then
  wine_env+=("LD_PRELOAD=$wine_preload${LD_PRELOAD:+:$LD_PRELOAD}")
fi
env "${wine_env[@]}" "$wine_command" "$@"
