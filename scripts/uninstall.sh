#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
wine_command=${WINE:-wine}
dlls=(
  windows.media.mediacontrol.dll
  windows.media.playback.mediaplayer.dll
  windows.storage.dll
)

usage() {
  cat <<'EOF'
Usage: uninstall.sh

Restores the original Wine DLLs saved by install.sh and removes only the
registry entries this project created. Safe to run more than once.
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
    usage >&2
    exit 64
    ;;
esac

if [ ! -d "$prefix/drive_c/windows/system32" ]; then
  printf 'not a Wine prefix, nothing to uninstall: %s\n' "$prefix"
  exit 0
fi

wine_reg() {
  WINEPREFIX="$prefix" "$wine_command" reg "$@"
}

uninstall_arch() {
  local label=$1
  local windows_dir=$2
  local timeline_key=$3
  local restored=0 dll target backup

  if [ ! -d "$windows_dir" ]; then
    printf '[%s] missing %s; skipping\n' "$label" "$windows_dir"
    return 0
  fi

  for dll in "${dlls[@]}"; do
    target="$windows_dir/$dll"
    backup="$target.wine-smtc-mpris-builtin"
    if [ -f "$backup" ]; then
      install -m 0644 "$backup" "$target"
      rm -f "$backup"
      printf '[%s] restored %s\n' "$label" "$target"
      restored=1
    elif [ -f "$target" ]; then
      printf '[%s] no backup for %s; leaving the file untouched\n' "$label" "$target"
    fi
  done

  if command -v "$wine_command" >/dev/null 2>&1 &&
    wine_reg query "$timeline_key" /v WineSmtcMprisManaged >/dev/null 2>&1; then
    wine_reg delete "$timeline_key" /f >/dev/null
    printf '[%s] removed %s\n' "$label" "$timeline_key"
  fi

  if [ "$restored" -eq 0 ]; then
    printf '[%s] nothing to restore\n' "$label"
  fi
}

uninstall_arch \
  x64 \
  "$prefix/drive_c/windows/system32" \
  'HKLM\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Media.SystemMediaTransportControlsTimelineProperties'

uninstall_arch \
  x86 \
  "$prefix/drive_c/windows/syswow64" \
  'HKLM\Software\Wow6432Node\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Media.SystemMediaTransportControlsTimelineProperties'

printf 'bridge uninstalled from: %s\n' "$prefix"
