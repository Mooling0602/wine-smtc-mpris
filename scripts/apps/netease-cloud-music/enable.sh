#!/usr/bin/env bash
set -euo pipefail

prefix=${WINEPREFIX:-"$HOME/.wine"}
wine=${WINE:-wine}
clear_cef_cache=false
profile=${NETEASE_CEF_PROFILE:-"$prefix/drive_c/users/${USER:-$(id -un)}/AppData/Local/NetEase/CloudMusic/webapp91x64"}

usage() {
  cat <<'EOF'
Usage: enable.sh [--clear-cef-cache]

Makes Wine report Windows 10 to cloudmusic.exe only. Use --clear-cef-cache
after stopping NetEase if its SMTC preference does not take effect after a
restart. Only CEF Cache, Code Cache, and GPUCache directories are renamed.
EOF
}

while (("$#")); do
  case $1 in
    --clear-cef-cache)
      clear_cef_cache=true
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      printf 'Unknown option: %s\n' "$1" >&2
      usage >&2
      exit 2
      ;;
  esac
  shift
done

command -v "$wine" >/dev/null 2>&1 ||
  { printf 'Wine binary not found: %s\n' "$wine" >&2; exit 1; }

WINEPREFIX="$prefix" "$wine" reg add \
  'HKCU\Software\Wine\AppDefaults\cloudmusic.exe' \
  /v Version /t REG_SZ /d win10 /f >/dev/null

if [ "$clear_cef_cache" = true ]; then
  if [ ! -d "$profile" ]; then
    printf 'CEF profile not found, skipping cache clear: %s\n' "$profile" >&2
  else
    timestamp=$(date +%Y%m%d%H%M%S)
    cleared=false
    for cache_name in 'Cache' 'Code Cache' 'GPUCache'; do
      source_path="$profile/$cache_name"
      if [ -e "$source_path" ]; then
        mv "$source_path" "$profile/$cache_name.wine-smtc-mpris-backup-$timestamp"
        cleared=true
      fi
    done
    if [ "$cleared" = true ]; then
      printf 'Renamed CEF caches under %s\n' "$profile"
    else
      printf 'No CEF cache directories found under %s\n' "$profile"
    fi
  fi
fi

printf 'Configured cloudmusic.exe to report Windows 10 to Wine.\n'
