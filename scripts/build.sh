#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$project_dir"

rustup target add x86_64-pc-windows-gnu
cargo build --release --package wine-smtc-mpris-daemon

pthreads=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingwW64.windows.pthreads)
mcfgthreads=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingwW64.windows.mcfgthreads)
nix shell nixpkgs#pkgsCross.mingwW64.stdenv.cc --command \
  env \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  RUSTFLAGS="-Lnative=$pthreads/lib" \
  cargo build --release --package wine-smtc-mpris-dll --package wine-smtc-standard-probe --target x86_64-pc-windows-gnu

nix shell nixpkgs#pkgsCross.mingwW64.stdenv.cc --command \
  x86_64-w64-mingw32-gcc -shared -municode -L"$mcfgthreads/lib" -o \
  target/x86_64-pc-windows-gnu/release/windows.media.playback.mediaplayer.dll \
  mediaplayer/mediaplayer_shim.c

nix shell nixpkgs#pkgsCross.mingwW64.stdenv.cc --command \
  x86_64-w64-mingw32-gcc -municode -L"$mcfgthreads/lib" -o target/winrt_utils_probe.exe tests/winrt_utils_probe.c
