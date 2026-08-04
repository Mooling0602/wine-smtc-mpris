#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
system32="$prefix/drive_c/windows/system32"

for dll in windows.media.mediacontrol.dll windows.media.playback.mediaplayer.dll; do
  target="$system32/$dll"
  backup="$target.wine-smtc-mpris-builtin"
  test -f "$backup"
  install -m 0644 "$backup" "$target"
  printf 'Restored %s from %s\n' "$target" "$backup"
done
