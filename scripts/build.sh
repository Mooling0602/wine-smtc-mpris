#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$project_dir"

usage() {
  cat <<'EOF'
Usage: build.sh

Builds the native daemon, both Wine DLL architectures, the MediaPlayer C shim,
the NetEase X11 helper, and the WinRT probes. Requires Nix and Rust.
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

# Fail with a clear message instead of a bare "rustup: command not found".
ensure_rust_target() {
  local target=$1

  if [ -d "$(rustc --print sysroot)/lib/rustlib/$target" ]; then
    return 0
  fi
  if command -v rustup >/dev/null 2>&1; then
    rustup target add "$target"
    return 0
  fi

  printf 'error: Rust target %s is not installed.\n' "$target" >&2
  printf 'Install rustup and run: rustup target add %s\n' "$target" >&2
  exit 1
}

ensure_rust_target x86_64-unknown-linux-musl
ensure_rust_target x86_64-pc-windows-gnu
ensure_rust_target i686-pc-windows-gnullvm

# Build the daemon against musl so its ELF interpreter never points into the
# Nix store. A dynamically linked daemon breaks with ENOENT after NixOS
# garbage-collects the glibc path it was built against.
cargo build --locked --release -p wine-smtc-mpris-daemon --target x86_64-unknown-linux-musl
rm -f target/release/wine-smtc-mpris
install -m 0755 \
  target/x86_64-unknown-linux-musl/release/wine-smtc-mpris \
  target/release/wine-smtc-mpris

# Use Xlib headers only. The helper uses the Xlib already loaded by Wine.
netease_helper=target/release/netease-x11-maximize.so
x11_headers=$(nix build --no-link --print-out-paths nixpkgs#libx11.dev)
x11_proto=$(nix build --no-link --print-out-paths nixpkgs#xorgproto)
nix shell nixpkgs#stdenv.cc --command \
  cc -O2 -Wall -Wextra -fPIC -shared \
  -isystem "$x11_headers/include" -isystem "$x11_proto/include" \
  -o "$netease_helper" scripts/apps/netease-cloud-music/x11_maximize.c -ldl -pthread

pthreads=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingwW64.windows.pthreads)
mcfgthreads=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingwW64.windows.mcfgthreads)
mingw32=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingw32.windows.mingw_w64)
mingw32_gcc=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingw32.buildPackages.gcc.cc)

# Zig does not link the MinGW unwinder for i686-pc-windows-gnullvm, so Rust's
# std references __Unwind_* without a provider. Link the GCC runtime explicitly.
mingw32_gcc_eh=$(printf '%s\n' "$mingw32_gcc" | while IFS= read -r path; do
  find "$path" -name libgcc_eh.a -print -quit
done)
if [ -z "$mingw32_gcc_eh" ]; then
  printf 'error: could not find libgcc_eh.a in %s\n' "$mingw32_gcc" >&2
  exit 1
fi
mingw32_gcc_lib=$(dirname "$mingw32_gcc_eh")

nix shell nixpkgs#pkgsCross.mingwW64.stdenv.cc --command \
  env \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  RUSTFLAGS="-Lnative=$pthreads/lib" \
  cargo build --locked --release \
    -p wine-smtc-mpris-dll -p wine-smtc-standard-probe --target x86_64-pc-windows-gnu

nix shell nixpkgs#pkgsCross.mingwW64.stdenv.cc --command \
  x86_64-w64-mingw32-gcc -O2 -Wall -shared -municode -L"$mcfgthreads/lib" -o \
  target/x86_64-pc-windows-gnu/release/windows.media.playback.mediaplayer.dll \
  dll/mediaplayer_shim.c

nix shell nixpkgs#pkgsCross.mingwW64.stdenv.cc --command \
  x86_64-w64-mingw32-gcc -O2 -Wall -municode -L"$mcfgthreads/lib" -o \
  target/winrt_utils_probe.exe scripts/apps/netease-cloud-music/winrt_utils_probe.c

nix shell nixpkgs#zig --command \
  env CARGO_TARGET_I686_PC_WINDOWS_GNULLVM_LINKER="$project_dir/scripts/lib/zig-i686-linker" \
  RUSTFLAGS="-Lnative=$mingw32/lib -Lnative=$mingw32_gcc_lib -l gcc_eh" \
  cargo build --locked --release \
    -p wine-smtc-mpris-dll -p wine-smtc-standard-probe --target i686-pc-windows-gnullvm

nix shell nixpkgs#zig --command \
  zig cc -target x86-windows-gnu -O2 -Wall -shared -municode -o \
  target/i686-pc-windows-gnullvm/release/windows.media.playback.mediaplayer.dll \
  dll/mediaplayer_shim.c

printf 'built daemon:      %s\n' "$project_dir/target/release/wine-smtc-mpris"
printf 'built X11 helper:  %s\n' "$project_dir/$netease_helper"
printf 'built x64 DLLs:    %s\n' "$project_dir/target/x86_64-pc-windows-gnu/release"
printf 'built x86 DLLs:    %s\n' "$project_dir/target/i686-pc-windows-gnullvm/release"
