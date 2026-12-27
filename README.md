# Wine SMTC MPRIS Bridge

[English](README.md) | [简体中文](README.zh-CN.md)

`wine-smtc-mpris` exposes Windows media applications running under Wine as
MPRIS players on Linux desktops. It replaces the small set of WinRT media
classes that Wine does not implement, forwards state over a loopback socket to
a native daemon, and publishes `org.mpris.MediaPlayer2.WineSMTC`.

Wine itself is not modified and AF_UNIX support is not required.

## Architecture

~~~
Windows player (Wine process)
  windows.media.mediacontrol.dll          SMTC metadata, buttons, timeline
  windows.media.playback.mediaplayer.dll  MediaPlayer / command-manager shim
  windows.storage.dll                     StorageFile / stream-reference shim
             |
             |  newline-delimited JSON on 127.0.0.1:38765
             v
  wine-smtc-mpris daemon (native, musl)
             |
             v
  org.mpris.MediaPlayer2.WineSMTC
~~~

The DLLs are loaded only for the process started through the project launcher,
so other Wine applications in the same prefix are unaffected.

## Requirements

- A 64-bit Wine prefix containing the Windows player. The default is `~/.wine`.
- Wine 11 or a compatible build. Current validation uses Wine 11.
- Rust with `rustup`, so the `x86_64-unknown-linux-musl`,
  `x86_64-pc-windows-gnu`, and `i686-pc-windows-gnullvm` targets can be added.
- Nix with flakes, used to provide MinGW, Zig, and mcfgthreads for the Windows
  builds and probes, plus a native C compiler and X11 headers for the NetEase helper.
- `nc` (netcat with `-z`) at runtime.
- Optional: `xdotool` and `xprop` for the QQ Music detached-dialog cleanup.

The daemon is linked statically against musl. A glibc-linked binary would stop
working after a NixOS update garbage-collects the store path it was built
against.

## Build

~~~bash
git clone https://github.com/Mooling0602/wine-smtc-mpris.git
cd wine-smtc-mpris
./scripts/wine-smtc-mpris build
~~~

`build` adds missing Rust targets through `rustup`, builds the daemon, both DLL
architectures, the C MediaPlayer shim, and the WinRT probes. If `rustup` is not
available it prints the exact targets to install instead of failing with a
command-not-found error.

## Install

~~~bash
./scripts/wine-smtc-mpris install
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris install
~~~

The installer copies three files into `system32` and `syswow64`:

| Installed name | Source |
| --- | --- |
| `windows.media.mediacontrol.dll` | Rust SMTC shim |
| `windows.media.playback.mediaplayer.dll` | `dll/mediaplayer_shim.c` |
| `windows.storage.dll` | the same Rust shim, exported under the storage DLL name |

The Rust crate implements the `StorageFile` and `RandomAccessStreamReference`
activation factories, so the installer copies it a second time as
`windows.storage.dll`. Every replaced Wine DLL is backed up as
`<name>.wine-smtc-mpris-builtin`; existing backups are never overwritten.

The installer also registers
`Windows.Media.SystemMediaTransportControlsTimelineProperties` only when Wine
has not registered it. A `WineSmtcMprisManaged` value marks registrations owned
by this project.

Installation is idempotent: running it again replaces the same files and keeps
the original backups. `uninstall` restores those backups, removes the backups
it consumed, and deletes only registrations marked as managed by this project.
Running either command twice is safe.

## Run

Do not start a supported player with plain `wine`. Use one of the entries
below so the DLL overrides and the bridge daemon are scoped to that process.

| Application | One-time setup | Launch |
| --- | --- | --- |
| NetEase Cloud Music | `./scripts/wine-smtc-mpris netease enable` | `./scripts/wine-smtc-mpris netease run` |
| QQ Music | none | `./scripts/wine-smtc-mpris qqmusic run` |
| Other SMTC players | none | `./scripts/wine-smtc-mpris run '/path/to/player.exe'` |

`run` starts the daemon when port `38765` is not listening, waits for it to
become ready, and sends a `clear` request when the Wine process exits. The DLL
also sends a heartbeat every second; the daemon clears stale metadata five
seconds after heartbeats stop, which covers crashes and forced termination.

## Status

Implemented:

- title, artist, album artist, album title, and track number;
- album artwork: file-backed thumbnails are read by the DLL, capped at 4 MiB,
  validated as common image formats, cached by the daemon, and published as
  `mpris:artUrl`; HTTP(S) thumbnail URLs are published directly;
- playing, paused, and stopped state;
- play, pause, stop, previous, and next commands;
- MPRIS `Seek` and `SetPosition`, forwarded as SMTC
  `PlaybackPositionChangeRequested` when the application registers that event;
- the standard `SystemMediaTransportControls::GetForCurrentView`,
  `ISystemMediaTransportControlsInterop::GetForWindow`, and
  `SystemMediaTransportControlsTimelineProperties` activation paths;
- MPRIS capability flags (`CanPlay`, `CanPause`, `CanGoNext`,
  `CanGoPrevious`, `CanSeek`) updated from the Windows application.

Validated:

- NetEase Cloud Music 3.1 under Wine 11 publishes title, artist, and paused
  state with its original resource bundle after enabling the application's
  Windows 10 compatibility override;
- NetEase remains running for more than two minutes after publishing metadata,
  which covers the former `IMusicDisplayProperties2::SetAlbumTitle` crash;
- the PE32 standard activation probe passes under Wine 11, including
  `GetForCurrentView`, `GetForWindow`, and timeline construction;
- QQ Music's 32-bit `SMTCFeature.dll` publishes title, artist, album, playback
  state, duration, and position through MPRIS.

Not implemented:

- the remaining MediaPlayer and SMTC extension interfaces;
- full end-to-end metadata and media-key validation for every NetEase playback
  session.

## Commands

| Command | Purpose |
| --- | --- |
| `build` | Build the daemon, DLLs, C shim, and probes. |
| `install` | Install DLLs into the selected prefix and register the timeline class. |
| `run <exe> [args...]` | Launch one Windows application through the bridge. |
| `uninstall` | Restore Wine DLLs and remove only managed registrations. |
| `netease enable [--clear-cef-cache]` | Make `cloudmusic.exe` report Windows 10. |
| `netease disable` | Remove that override. |
| `netease run [args...]` | Launch NetEase Cloud Music through the bridge. |
| `qqmusic run [args...]` | Launch QQ Music and close its detached black X11 dialog. |

## Repository Layout

~~~
protocol/                 Shared JSON wire types and constants
daemon/                   Native MPRIS daemon
  src/main.rs             Startup and listener
  src/player.rs           MPRIS state, capabilities, stale watchdog
  src/server.rs           Bridge connections and command fan-out
  src/artwork.rs          Artwork validation and on-disk cache
dll/                      Wine replacement DLLs
  src/lib.rs              DllGetActivationFactory
  src/factory.rs          Activation factories
  src/controls.rs         SystemMediaTransportControls
  src/standard.rs         GetForCurrentView shim
  src/timeline.rs         TimelineProperties runtime class
  src/storage.rs          StorageFile and stream-reference shims
  src/bridge.rs           Socket client and state publisher
  mediaplayer_shim.c      C MediaPlayer / command-manager shim
probe/                    Standard activation probe
scripts/
  wine-smtc-mpris         Unified command entry point
  build.sh                Build driver
  install.sh              DLL installation
  uninstall.sh            DLL restoration
  launch.sh               Daemon startup and Wine launcher
  apps/                   Application-specific support
  lib/                    Reusable script helpers
~~~

## Bridge Protocol

The daemon listens on `127.0.0.1:38765`. Every connection carries one JSON
object per line; the `player` field identifies the bridge instance.

DLL to daemon:

~~~json
{"type":"update","player":"WineSMTC","state":{"title":"Song","artist":"Artist","playback_status":"Playing","is_enabled":true,"can_play":true}}
{"type":"heartbeat","player":"WineSMTC"}
{"type":"clear","player":"WineSMTC"}
{"type":"subscribe","player":"WineSMTC"}
~~~

Daemon to DLL:

~~~json
{"type":"command","command":"Next"}
{"type":"seek","position_us":42000000}
~~~

The types live in `protocol/`, which both halves depend on, so the Windows and
Linux sides cannot drift apart silently.

## Inspect and Roll Back

While a bridged player is running:

~~~bash
gdbus call --session \
  --dest org.mpris.MediaPlayer2.WineSMTC \
  --object-path /org/mpris/MediaPlayer2 \
  --method org.freedesktop.DBus.Properties.Get \
  org.mpris.MediaPlayer2.Player Metadata
~~~

Stop every bridged Windows application before uninstalling. For a NetEase
installation, remove its compatibility override first:

~~~bash
./scripts/wine-smtc-mpris netease disable
./scripts/wine-smtc-mpris uninstall
~~~

## NetEase Cloud Music

NetEase skips SMTC when Wine reports an older Windows version. `netease enable`
writes `Version=win10` only under
`HKCU\Software\Wine\AppDefaults\cloudmusic.exe`; it does not modify the
application's resource bundle. Enable NetEase's own SMTC setting before launch.

If that setting was previously ignored, stop NetEase and use:

~~~bash
./scripts/wine-smtc-mpris netease enable --clear-cef-cache
~~~

Only the CEF `Cache`, `Code Cache`, and `GPUCache` directories are renamed to
timestamped backups. Cookies, IndexedDB, local settings, and playlists are not
touched. Set `NETEASE_CEF_PROFILE` if the CEF profile is in a non-default
location, and `NETEASE_CLOUD_MUSIC_EXE` for a non-default executable.

### Maximizing the window on XWayland

Use the compositor’s maximize shortcut instead of the player’s maximize button. When both `DISPLAY` and `WAYLAND_DISPLAY` are set, `netease run` preloads a helper that lets Wine use the window size assigned by the compositor. It filters the two maximize flags only in local Xlib replies for `cloudmusic.exe`. No compositor rules or additional X server are needed.

`./scripts/wine-smtc-mpris build` builds `target/release/netease-x11-maximize.so` for a 64-bit Linux Wine loader (including WoW64). The launcher skips the helper if the checkout path contains whitespace or colons. Set `NETEASE_X11_MAXIMIZE_FIX=0` to disable it, for example with a separate 32-bit Wine loader.

## QQ Music

~~~bash
./scripts/wine-smtc-mpris qqmusic run
~~~

Metadata, playback state, media keys, and timeline updates depend on what the
application publishes through SMTC. MPRIS seeking works only when the
application registers `PlaybackPositionChangeRequested`; the tested QQ Music
build publishes metadata and position but does not register that event, so it
advertises `CanSeek=false`.

QQ Music provides its thumbnail through an HTTPS
`RandomAccessStreamReference`; the bridge publishes that address directly.

On Niri and Hyprland, QQ Music can create an unnamed, screen-sized X11 dialog
that is transient for its normal titled window. With xwayland-satellite it can
be composited into another floating X11 client and block pointer input. The
entry point waits two seconds, then closes only a window that still matches the
QQ Music class, an empty title, dialog type, a titled transient parent, and
dimensions of at least half the X11 screen. It does not stop `QQMusic.exe` or
`qqmusicagent.exe`.

Set `QQ_MUSIC_ROOT` for a non-default installation root, `QQ_MUSIC_EXE` for an
explicit launcher path, `QQ_MUSIC_OVERLAY_CLOSE_DELAY` for the delay (default
`2`), or `QQ_MUSIC_OVERLAY_CLOSE_TIMEOUT` for the wait (default `12`).

The reusable helper is also available for other Wine applications:

~~~bash
./scripts/lib/close_black_shadow_x11_dialog --class 'release_20141_x64.exe'
~~~

## Troubleshooting

- **No MPRIS player appears.** Confirm the daemon is listening with
  `nc -z 127.0.0.1 38765`; inspect
  `$XDG_RUNTIME_DIR/wine-smtc-mpris/daemon.log`. Launch the application through
  `wine-smtc-mpris run`, not plain `wine`.
- **The player is visible but never updates.** Make sure the installer ran for
  the same `WINEPREFIX` used at launch, and that the application actually
  enables SMTC.
- **Artwork is missing.** File-backed thumbnails must be smaller than 4 MiB and
  in JPEG, PNG, GIF, BMP, or WebP format. HTTP(S) artwork is not downloaded by
  Wine.
- **NetEase's SMTC switch does not stick.** Stop NetEase, then rerun
  `netease enable --clear-cef-cache`.
- **QQ Music leaves a black overlay.** Install `xdotool` and `xprop`, or let the
  entry point start them through Nix. Set `QQ_MUSIC_OVERLAY_CLOSE_TIMEOUT` to
  wait longer.

## Development

~~~bash
cargo fmt --all -- --check
cargo test -p wine-smtc-mpris-protocol -p wine-smtc-mpris-daemon
cargo check -p wine-smtc-mpris-dll
bash -n scripts/*.sh scripts/apps/*/*.sh
~~~

The DLL crate type-checks on Linux as well; the full Windows build still needs
the MinGW/Zig toolchains from the build script. After a full build, the probes
can be launched through the bridge:

~~~bash
./scripts/wine-smtc-mpris run target/x86_64-pc-windows-gnu/release/wine-smtc-standard-probe.exe
./scripts/wine-smtc-mpris run target/i686-pc-windows-gnullvm/release/wine-smtc-standard-probe.exe
~~~

The NetEase probe is built as `target/winrt_utils_probe.exe` from
`scripts/apps/netease-cloud-music/winrt_utils_probe.c`.

The generated WinRT bindings in `dll/src/bindings.rs` are derived from the MIT
licensed [theli-ua/wine-mpris](https://github.com/theli-ua/wine-mpris)
project at the commit recorded in `NOTICE`.

## License

MIT. The generated bindings retain the upstream MIT notice; see `NOTICE`.
