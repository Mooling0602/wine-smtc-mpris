#!/usr/bin/env bash
set -euo pipefail

project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$project_dir"

rustup target add x86_64-pc-windows-gnu
rustup target add i686-pc-windows-gnullvm
# Build the native daemon against musl so the shipped ELF interpreter never
# points into the Nix store. A dynamically linked daemon breaks with ENOENT
# after NixOS updates garbage-collect the glibc store path it was built
# against, silently killing the whole bridge.
rustup target add x86_64-unknown-linux-musl
cargo build --release --package wine-smtc-mpris-daemon --target x86_64-unknown-linux-musl
# Replace via unlink so a running daemon (ETXTBSY) does not break the build.
rm -f target/release/wine-smtc-mpris
cp --preserve=mode,timestamps \
  target/x86_64-unknown-linux-musl/release/wine-smtc-mpris \
  target/release/wine-smtc-mpris

pthreads=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingwW64.windows.pthreads)
mcfgthreads=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingwW64.windows.mcfgthreads)
mingw32=$(nix build --no-link --print-out-paths nixpkgs#pkgsCross.mingw32.windows.mingw_w64)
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

nix shell nixpkgs#zig --command \
  env CARGO_TARGET_I686_PC_WINDOWS_GNULLVM_LINKER="$project_dir/scripts/lib/zig-i686-linker" \
  RUSTFLAGS="-Lnative=$mingw32/lib" \
  cargo build --release --package wine-smtc-mpris-dll --package wine-smtc-standard-probe --target i686-pc-windows-gnullvm

nix shell nixpkgs#zig --command \
  zig cc -target x86-windows-gnu -shared -municode -o \
  target/i686-pc-windows-gnullvm/release/windows.media.playback.mediaplayer.dll \
  mediaplayer/mediaplayer_shim.c
