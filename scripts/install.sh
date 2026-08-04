#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}
source_dll=${WINE_SMTC_MPRIS_DLL:-"$project_dir/target/x86_64-pc-windows-gnu/release/windows_media_mediacontrol.dll"}
target_dll="$prefix/drive_c/windows/system32/windows.media.mediacontrol.dll"
backup_dll="$target_dll.wine-smtc-mpris-builtin"
source_mediaplayer=${WINE_SMTC_MPRIS_MEDIAPLAYER_DLL:-"$project_dir/target/x86_64-pc-windows-gnu/release/windows.media.playback.mediaplayer.dll"}
target_mediaplayer="$prefix/drive_c/windows/system32/windows.media.playback.mediaplayer.dll"
backup_mediaplayer="$target_mediaplayer.wine-smtc-mpris-builtin"

test -f "$source_dll"
test -f "$target_dll"
test -f "$source_mediaplayer"
test -f "$target_mediaplayer"

if [ ! -e "$backup_dll" ]; then
  cp --preserve=mode,timestamps "$target_dll" "$backup_dll"
fi

install -m 0644 "$source_dll" "$target_dll"
if [ ! -e "$backup_mediaplayer" ]; then
  cp --preserve=mode,timestamps "$target_mediaplayer" "$backup_mediaplayer"
fi

install -m 0644 "$source_mediaplayer" "$target_mediaplayer"
printf 'Installed %s\nBackup: %s\nInstalled %s\nBackup: %s\n' \
  "$target_dll" "$backup_dll" "$target_mediaplayer" "$backup_mediaplayer"
