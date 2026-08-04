#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
wine_command=${WINE:-wine}

uninstall_arch() {
  local label=$1
  local windows_dir=$2
  local timeline_key=$3
  local dll target backup

  for dll in windows.media.mediacontrol.dll windows.media.playback.mediaplayer.dll windows.storage.dll; do
    target="$windows_dir/$dll"
    backup="$target.wine-smtc-mpris-builtin"
    if [ -f "$backup" ]; then
      install -m 0644 "$backup" "$target"
      printf '[%s] Restored %s from %s\n' "$label" "$target" "$backup"
    fi
  done

  if "$wine_command" reg query "$timeline_key" /v WineSmtcMprisManaged >/dev/null 2>&1; then
    "$wine_command" reg delete "$timeline_key" /f >/dev/null
    printf '[%s] Removed compatibility registration %s\n' "$label" "$timeline_key"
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
