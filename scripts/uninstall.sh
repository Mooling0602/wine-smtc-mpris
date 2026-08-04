#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
system32="$prefix/drive_c/windows/system32"
wine_command=${WINE:-wine}
timeline_key='HKLM\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Media.SystemMediaTransportControlsTimelineProperties'

for dll in windows.media.mediacontrol.dll windows.media.playback.mediaplayer.dll windows.storage.dll; do
  target="$system32/$dll"
  backup="$target.wine-smtc-mpris-builtin"
  test -f "$backup"
  install -m 0644 "$backup" "$target"
  printf 'Restored %s from %s\n' "$target" "$backup"
done

if "$wine_command" reg query "$timeline_key" /v WineSmtcMprisManaged >/dev/null 2>&1; then
  "$wine_command" reg delete "$timeline_key" /f >/dev/null
  printf 'Removed compatibility registration %s\n' "$timeline_key"
fi
