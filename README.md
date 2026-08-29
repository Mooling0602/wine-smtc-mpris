# Wine SMTC MPRIS Bridge

[English](README.md) | [简体中文](README.zh-CN.md)

`wine-smtc-mpris` is an experimental compatibility layer that makes Windows
media applications running under Wine appear as MPRIS players in Linux
desktops. It forwards Windows SMTC events through localhost TCP to a native
MPRIS daemon, without requiring changes to Wine or Wine's unmerged AF_UNIX
support.

The initial target is NetEase Cloud Music 3.1 installed in `~/.wine`.
NetEase's `winrt_utils.dll` also uses
`Windows.Media.Playback.MediaPlayer`, whose `IMediaPlayer3` implementation is
absent from Wine 11. This project installs native replacement DLLs into both
Wine architecture directories (`system32` for 64-bit processes and `syswow64`
for 32-bit processes):

- `windows.media.mediacontrol.dll`: SMTC metadata and media-key bridge.
- `windows.media.playback.mediaplayer.dll`: a small `MediaPlayer` shim that
  supplies the `SystemMediaTransportControls` and command-manager calls made
  by NetEase's wrapper.
- `windows.storage.dll`: `StorageFile` and `RandomAccessStreamReference`
  shims for thumbnail sources, including file-backed artwork and HTTPS artwork
  URLs.

This is an ABI-focused prototype, not a general replacement for Wine's media
stack. It has a 64-bit NetEase validation path and a 32-bit build path for
applications such as QQ Music; each application still needs end-to-end
verification against the SMTC interfaces it calls.

## Requirements

- A Wine prefix containing the Windows player. The default prefix is `~/.wine`.
- Wine 11 or a compatible Wine build. The current validation uses Wine 11.
- A native Rust toolchain and Nix. `build` uses Nix to provide MinGW and Zig.
  The native daemon is statically linked against musl so its ELF interpreter
  never points into the Nix store, which would break after a NixOS update
  garbage-collects the glibc path it was built against.
- `nc` for the local bridge connection. QQ Music cleanup additionally uses
  `xdotool` and `xprop`; the QQ entry point supplies them through a temporary
  Nix shell when they are not already on `PATH`.

## Install

Clone the project, build the daemon and Wine DLLs, then install them into the
Wine prefix that contains the player:

```bash
git clone https://github.com/Mooling0602/wine-smtc-mpris.git
cd wine-smtc-mpris
./scripts/wine-smtc-mpris build
./scripts/wine-smtc-mpris install
```

For a non-default prefix, set `WINEPREFIX` on the install and launch commands:

```bash
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris install
```

Do not start a supported player with plain `wine`. Always use one of the
entries below so the DLL overrides and bridge daemon are configured for that
process.

## Supported Applications

| Application | One-time setup | Launch |
| --- | --- | --- |
| NetEase Cloud Music | `./scripts/wine-smtc-mpris netease enable` | `./scripts/wine-smtc-mpris netease run` |
| QQ Music | None | `./scripts/wine-smtc-mpris qqmusic run` |
| KuGou Music | None | `./scripts/wine-smtc-mpris kugou run` |
| Other SMTC players | None | `./scripts/wine-smtc-mpris run '/path/to/player.exe'` |

For NetEase, also enable its SMTC setting in the application before launching.
For QQ Music, the dedicated entry point automatically closes the detached black
X11 dialog seen on Niri and Hyprland; it does not stop `QQMusic.exe` or
`qqmusicagent.exe`.

## Status

Implemented in the bridge:

- track title, artist, album artist, and album title;
- album artwork: file-backed thumbnails are cached in the native runtime
  directory and published as `mpris:artUrl`; HTTP(S) thumbnail URLs are
  published directly;
- playing, paused, and stopped state;
- play, pause, previous, next, and stop commands;
- MPRIS `Seek` and `SetPosition` requests, forwarded as the SMTC
  `PlaybackPositionChangeRequested` event when the Windows application
  registers that event;
- an MPRIS track ID and seek capability for applications with a position
  change handler;
- immediate state clearing when the launcher process exits, plus a five-second
  bridge-heartbeat watchdog for crashes or forced termination.
- the standard `SystemMediaTransportControls::GetForCurrentView` activation
  path, `ISystemMediaTransportControlsInterop::GetForWindow`, and
  `SystemMediaTransportControlsTimelineProperties` construction.

Verified so far:

- NetEase's `WinRTUtilsSMTCCreate` completes with `S_OK` under Wine 11;
- both replacement DLLs load through process-scoped Wine overrides;
- native MPRIS metadata and playback-state updates work with a local bridge
  client.
- real NetEase Cloud Music 3.1 title, artist, and paused-state updates reach
  MPRIS with the original resource bundle after enabling the
  application-specific Windows 10 compatibility setting;
- NetEase remains running for more than two minutes after publishing SMTC
  metadata. This fixes the former `IMusicDisplayProperties2` null-pointer
  crash during `SetAlbumTitle`.
- the PE32 standard activation probe succeeds under Wine 11, including
  `GetForCurrentView`, `GetForWindow`, and timeline construction;
- QQ Music's 32-bit `SMTCFeature.dll` publishes its real title, artist,
  album, playback state, duration, and position through MPRIS. This also
  removes the missing timeline runtime class that previously reset its SMTC
  settings switch.

Not implemented yet:

- the remaining MediaPlayer and SMTC extension interfaces;
- complete end-to-end metadata and media-key validation during a real NetEase
  playback session.

## Command Reference

| Command | Purpose |
| --- | --- |
| `build` | Build the native daemon, 64-bit DLLs, 32-bit DLLs, and validation probes. |
| `install` | Copy bridge DLLs into the selected Wine prefix and add missing timeline registrations. |
| `run <exe> [args...]` | Launch one Windows media application through the bridge. |
| `uninstall` | Restore the original Wine DLLs and remove only this project's registry registrations. |
| `netease enable` | Enable the NetEase-only Windows 10 compatibility override. |
| `netease disable` | Remove the NetEase-only compatibility override. |
| `netease run [args...]` | Launch NetEase Cloud Music through the generic runner. |
| `qqmusic run [args...]` | Launch QQ Music through the bridge and close its detached black X11 dialog. |
| `kugou run [args...]` | Launch KuGou Music through its installation-root launcher and the bridge. |

The command entry point should be preferred for interactive use and new
automation.

## Script Layout

- `scripts/wine-smtc-mpris` is the unified command entry point.
- `scripts/build.sh`, `scripts/install.sh`, `scripts/uninstall.sh`, and
  `scripts/wine-smtc-mpris-wine` are the core build, management, and generic
  Wine-runner scripts.
- `scripts/apps/` contains third-party application support, organized by
  application. It currently holds the NetEase Cloud Music, QQ Music, and Kugou
  Music helpers.
- `scripts/lib/` contains dependency-support helpers used internally by the
  scripts, including `zig-i686-linker` and `close_black_shadow_x11_dialog`.

## Runtime Model

`run` is the only runtime entry point. It starts the daemon automatically if it
is not already listening, scopes the SMTC-related Wine overrides to the child
process, and sends a clear request when that process returns. A DLL heartbeat
also clears stale MPRIS metadata five seconds after a Wine process crashes or
is forcibly terminated.

The daemon publishes `org.mpris.MediaPlayer2.WineSMTC`. It is intentionally a
single-player bridge: run one Wine media application at a time. Launching a
second bridged application replaces the media state of the first one.

`run` preserves existing `WINEDLLOVERRIDES` entries, including values such as
`winealsa.drv=d`. It accepts the normal `WINEPREFIX` and `WINE` environment
variables, so a non-default prefix is used consistently for installation,
configuration, and launch:

```bash
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris install
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris run '/path/to/player.exe'
```

## NetEase Cloud Music Details

NetEase needs one additional, application-specific setup step because its
native player skips SMTC on older Wine-reported Windows versions. Run this once
after installation:

```bash
./scripts/wine-smtc-mpris netease enable
./scripts/wine-smtc-mpris netease run
```

`netease enable` only writes `Version=win10` under
`HKCU\\Software\\Wine\\AppDefaults\\cloudmusic.exe`; it does not modify the
application resource bundle. Enable NetEase's own SMTC setting before launch.

If that setting was previously ignored, stop NetEase first and use:

```bash
./scripts/wine-smtc-mpris netease enable --clear-cef-cache
```

This renames only the CEF `Cache`, `Code Cache`, and `GPUCache` directories to
timestamped backups. It leaves cookies, IndexedDB, local settings, and
playlists untouched.

## QQ Music Details

Use the QQ Music entry point instead of the generic runner:

```bash
./scripts/wine-smtc-mpris qqmusic run
```

Metadata, playback state, media keys, and timeline updates depend on what the
application publishes through SMTC. MPRIS seeking is available only when the
application registers `PlaybackPositionChangeRequested`; otherwise the bridge
advertises `CanSeek=false`. The currently tested QQ Music build publishes
metadata and position but does not register that event, so it cannot accept
MPRIS seek requests.

QQ Music creates its thumbnail with an HTTPS `RandomAccessStreamReference`.
The bridge publishes that address as `mpris:artUrl`; it does not download the
image through Wine. File-backed thumbnails from applications such as NetEase
are read by the DLL, capped at 4 MiB, validated as common image formats, and
then cached by the native daemon.

On Niri and Hyprland, QQ Music can create an unnamed, screen-sized X11 dialog
that is transient for its normal titled window. With xwayland-satellite, that
dialog can be composited into a different floating X11 client and block pointer
input. It is not `qqmusicagent.exe`, so this project never stops that process.

The QQ Music entry point keeps Wine's normal managed windows, then waits two
seconds before sending only the detached dialog an X11 `WM_DELETE_WINDOW`
request. It matches the window by all of these properties before and after the
delay: QQ Music class, empty title, dialog type, a titled transient parent, and
dimensions at least half the X11 screen. It does not kill `QQMusic.exe`,
manipulate Niri windows, use Wine's Wayland driver, or enable a Wine virtual
desktop. Set `QQ_MUSIC_OVERLAY_CLOSE_DELAY` to adjust the delay (default: `2`).

The cleanup needs `xdotool` and `xprop`. On Nix systems the entry point starts
a temporary shell with `nixpkgs#xdotool` and `nixpkgs#xprop` when they are not
already on `PATH`; on other distributions, install the corresponding packages.
Set `QQ_MUSIC_OVERLAY_CLOSE_TIMEOUT` to the number of seconds to wait for the
dialog (default: `12`). Set `QQ_MUSIC_EXE` to use a non-default executable path.

### Detached X11 Dialogs

`scripts/lib/close_black_shadow_x11_dialog` is reusable for Wine applications
that create the same detached X11 dialog. It requires the application's X11
class and waits for an empty-titled dialog with a titled transient parent before
closing it:

```bash
./scripts/lib/close_black_shadow_x11_dialog --class 'release_20141_x64.exe'
```

The Kugou installer wrapper uses that class by default:

```bash
./scripts/apps/kugou-music/close-installer-dialog
```

Set `KUGOU_INSTALLER_X11_CLASS` if a different installer executable supplies
the X11 class. The generic `--timeout` and `--delay` options default to `12`
and `2` seconds, respectively.

### KuGou Music

Use the dedicated entry point after installing KuGou Music:

```bash
./scripts/wine-smtc-mpris kugou run
```

The installer places the complete runtime, including `dsp.dll`, under a
versioned child directory. The top-level `KuGou.exe` is the required launcher:
it resolves that active version directory before loading the runtime. Do not
run the versioned `KuGou.exe` directly, because it appends the version once
more and cannot find `kugou.dll`. Set `KUGOU_MUSIC_ROOT` for a non-default
installation root, or `KUGOU_MUSIC_EXE` for a different root launcher path.
The entry point also uses KuGou's bundled `msvcp140_2.dll`, which supplies an
export missing from Wine's builtin runtime.

## Other Applications

Use the generic runner for other Windows players that use Windows SMTC:

```bash
./scripts/wine-smtc-mpris run '/path/to/player.exe'
```

## Inspect and Roll Back

While a bridged player is running, inspect its metadata with:

```bash
gdbus call --session \
  --dest org.mpris.MediaPlayer2.WineSMTC \
  --object-path /org/mpris/MediaPlayer2 \
  --method org.freedesktop.DBus.Properties.Get \
  org.mpris.MediaPlayer2.Player Metadata
```

Stop every bridged Windows application before uninstalling. For a NetEase
installation, remove its compatibility override first:

```bash
./scripts/wine-smtc-mpris netease disable
./scripts/wine-smtc-mpris uninstall
```

## Developer Validation

`build` uses the local Rust toolchain plus Nix's MinGW and Zig packages. It
produces the native daemon at `target/release/wine-smtc-mpris` (copied from the
statically linked musl build under `target/x86_64-unknown-linux-musl/release/`;
static linking keeps the daemon executable even after NixOS store garbage
collection), Wine DLLs under the architecture-specific target directories, and
the standard WinRT probes.
The probes can be launched through the generic runner after a build:

```bash
./scripts/wine-smtc-mpris run target/x86_64-pc-windows-gnu/release/wine-smtc-standard-probe.exe
./scripts/wine-smtc-mpris run target/i686-pc-windows-gnullvm/release/wine-smtc-standard-probe.exe
```

The generated bindings in `dll/src/bindings.rs` are derived from the MIT
licensed [`theli-ua/wine-mpris`](https://github.com/theli-ua/wine-mpris)
project. See `NOTICE`.
