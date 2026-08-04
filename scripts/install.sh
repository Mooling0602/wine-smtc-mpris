#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}
wine_command=${WINE:-wine}

install_arch() {
  local label=$1
  local windows_dir=$2
  local source_dll=$3
  local source_mediaplayer=$4
  local source_storage=$5
  local timeline_key=$6
  local dlls=(
    'windows.media.mediacontrol.dll'
    'windows.media.playback.mediaplayer.dll'
    'windows.storage.dll'
  )
  local sources=("$source_dll" "$source_mediaplayer" "$source_storage")
  local index target backup

  for index in "${!dlls[@]}"; do
    target="$windows_dir/${dlls[$index]}"
    backup="$target.wine-smtc-mpris-builtin"
    test -f "${sources[$index]}"
    test -f "$target"
    if [ ! -e "$backup" ]; then
      cp --preserve=mode,timestamps "$target" "$backup"
    fi
    install -m 0644 "${sources[$index]}" "$target"
    printf '[%s] Installed %s\n[%s] Backup: %s\n' "$label" "$target" "$label" "$backup"
  done

  # Wine registers SMTC itself but not its standard timeline-properties class.
  if ! "$wine_command" reg query "$timeline_key" /v DllPath >/dev/null 2>&1; then
    "$wine_command" reg add "$timeline_key" /v DllPath /t REG_SZ \
      /d 'C:\windows\system32\windows.media.mediacontrol.dll' /f >/dev/null
    "$wine_command" reg add "$timeline_key" /v WineSmtcMprisManaged /t REG_SZ /d 1 /f >/dev/null
  fi
}

install_arch \
  x64 \
  "$prefix/drive_c/windows/system32" \
  "${WINE_SMTC_MPRIS_DLL:-"$project_dir/target/x86_64-pc-windows-gnu/release/windows_media_mediacontrol.dll"}" \
  "${WINE_SMTC_MPRIS_MEDIAPLAYER_DLL:-"$project_dir/target/x86_64-pc-windows-gnu/release/windows.media.playback.mediaplayer.dll"}" \
  "${WINE_SMTC_MPRIS_STORAGE_DLL:-"${WINE_SMTC_MPRIS_DLL:-"$project_dir/target/x86_64-pc-windows-gnu/release/windows_media_mediacontrol.dll"}"}" \
  'HKLM\Software\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Media.SystemMediaTransportControlsTimelineProperties'

install_arch \
  x86 \
  "$prefix/drive_c/windows/syswow64" \
  "${WINE_SMTC_MPRIS_DLL_X86:-"$project_dir/target/i686-pc-windows-gnullvm/release/windows_media_mediacontrol.dll"}" \
  "${WINE_SMTC_MPRIS_MEDIAPLAYER_DLL_X86:-"$project_dir/target/i686-pc-windows-gnullvm/release/windows.media.playback.mediaplayer.dll"}" \
  "${WINE_SMTC_MPRIS_STORAGE_DLL_X86:-"${WINE_SMTC_MPRIS_DLL_X86:-"$project_dir/target/i686-pc-windows-gnullvm/release/windows_media_mediacontrol.dll"}"}" \
  'HKLM\Software\Wow6432Node\Microsoft\WindowsRuntime\ActivatableClassId\Windows.Media.SystemMediaTransportControlsTimelineProperties'
