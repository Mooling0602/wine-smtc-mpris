#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
wine=${WINE:-wine}
clear_cef_cache=false

usage() {
  cat <<'EOF'
Usage: enable-netease-smtc.sh [--clear-cef-cache]

Makes Wine report Windows 10 to cloudmusic.exe only. Use --clear-cef-cache
after stopping NetEase if the application's SMTC preference does not take
effect after a restart.
EOF
}

while (($#)); do
  case $1 in
    --clear-cef-cache) clear_cef_cache=true ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown option: %s\n' "$1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

command -v "$wine" >/dev/null

WINEPREFIX="$prefix" "$wine" reg add \
  'HKCU\Software\Wine\AppDefaults\cloudmusic.exe' \
  /v Version /t REG_SZ /d win10 /f >/dev/null

if "$clear_cef_cache"; then
  profile="$prefix/drive_c/users/${USER}/AppData/Local/NetEase/CloudMusic/webapp91x64"
  timestamp=$(date +%Y%m%d%H%M%S)
  for cache_name in 'Cache' 'Code Cache' 'GPUCache'; do
    source_path="$profile/$cache_name"
    if [ -e "$source_path" ]; then
      mv "$source_path" "$profile/$cache_name.wine-smtc-mpris-backup-$timestamp"
    fi
  done
fi

printf '%s\n' 'Configured cloudmusic.exe to report Windows 10 to Wine.'
