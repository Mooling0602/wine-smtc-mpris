#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
prefix=${WINEPREFIX:-"$HOME/.wine"}
wine_command=${WINE:-wine}

dlls=(
  windows.media.mediacontrol.dll
  windows.media.playback.mediaplayer.dll
  windows.storage.dll
)

usage() {
  cat <<'EOF'
Usage: install.sh

Copies the bridge DLLs into the selected Wine prefix and registers the
missing SystemMediaTransportControlsTimelineProperties runtime class.
Set WINEPREFIX to select a non-default prefix.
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
    ;;
  *)
    printf 'Unknown argument: %s\n' "$1" >&2
    usage >&2
    exit 64
    ;;
esac

[ -d "$prefix/drive_c/windows/system32" ] ||
  die "not a Wine prefix (missing drive_c/windows/system32): $prefix"
[ -d "$prefix/drive_c/windows/syswow64" ] ||
  die "64-bit Wine prefix with WoW64 support is required: $prefix"
if ! command -v "$wine_command" >/dev/null 2>&1; then
  die "Wine binary not found: $wine_command (set WINE to override)"
fi

wine_reg() {
  WINEPREFIX="$prefix" "$wine_command" reg "$@"
}

install_arch() {
  local label=$1
  local windows_dir=$2
  local source_control=$3
  local source_mediaplayer=$4
  local source_storage=$5
  local timeline_key=$6
  local sources=("$source_control" "$source_mediaplayer" "$source_storage")
  local index source target backup

  for index in "${!dlls[@]}"; do
    source=${sources[$index]}
    [ -f "$source" ] || die "missing build output for ${dlls[$index]}: $source (run build first)"

    target="$windows_dir/${dlls[$index]}"
    [ -f "$target" ] || die "missing Wine DLL to replace: $target"
    backup="$target.wine-smtc-mpris-builtin"
    if [ ! -e "$backup" ]; then
      cp --preserve=mode,timestamps "$target" "$backup"
    fi
    install -m 0644 "$source" "$target"
    printf '[%s] installed %s\n' "$label" "$target"
  done

  # Wine registers SMTC itself but not its standard timeline-properties class.
  if ! wine_reg query "$timeline_key" /v DllPath >/dev/null 2>&1; then
    wine_reg add "$timeline_key" /v DllPath /t REG_SZ \
      /d 'C:\windows\system32\windows.media.mediacontrol.dll' /f >/dev/null
    wine_reg add "$timeline_key" /v WineSmtcMprisManaged /t REG_SZ /d 1 /f >/dev/null
    printf '[%s] registered %s\n' "$label" "$timeline_key"
  else
    printf '[%s] timeline class already registered\n' "$label"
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

printf 'bridge installed into: %s\n' "$prefix"
printf 'start a player with:   %s/scripts/wine-smtc-mpris netease run\n' "$project_dir"
