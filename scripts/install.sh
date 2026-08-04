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
source_storage=${WINE_SMTC_MPRIS_STORAGE_DLL:-"$source_dll"}
target_storage="$prefix/drive_c/windows/system32/windows.storage.dll"
backup_storage="$target_storage.wine-smtc-mpris-builtin"
wine_command=${WINE:-wine}
timeline_key='HKLM\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Media.SystemMediaTransportControlsTimelineProperties'

test -f "$source_dll"
test -f "$target_dll"
test -f "$source_mediaplayer"
test -f "$target_mediaplayer"
test -f "$source_storage"
test -f "$target_storage"

if [ ! -e "$backup_dll" ]; then
  cp --preserve=mode,timestamps "$target_dll" "$backup_dll"
fi

install -m 0644 "$source_dll" "$target_dll"
if [ ! -e "$backup_mediaplayer" ]; then
  cp --preserve=mode,timestamps "$target_mediaplayer" "$backup_mediaplayer"
fi

install -m 0644 "$source_mediaplayer" "$target_mediaplayer"
if [ ! -e "$backup_storage" ]; then
  cp --preserve=mode,timestamps "$target_storage" "$backup_storage"
fi
install -m 0644 "$source_storage" "$target_storage"

# Wine registers the SMTC class but not its standard timeline-properties
# class. Register the latter only when Wine has no implementation for it.
if ! "$wine_command" reg query "$timeline_key" /v DllPath >/dev/null 2>&1; then
  "$wine_command" reg add "$timeline_key" /v DllPath /t REG_SZ \
    /d 'C:\windows\system32\windows.media.mediacontrol.dll' /f >/dev/null
  "$wine_command" reg add "$timeline_key" /v WineSmtcMprisManaged /t REG_SZ /d 1 /f >/dev/null
fi

printf 'Installed %s\nBackup: %s\nInstalled %s\nBackup: %s\nInstalled %s\nBackup: %s\n' \
  "$target_dll" "$backup_dll" "$target_mediaplayer" "$backup_mediaplayer" \
  "$target_storage" "$backup_storage"
