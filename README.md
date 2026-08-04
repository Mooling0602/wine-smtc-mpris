# Wine SMTC MPRIS Bridge

`wine-smtc-mpris` is an experimental compatibility layer that makes Windows
media applications running under Wine appear as MPRIS players in Linux
desktops. It forwards Windows SMTC events through localhost TCP to a native
MPRIS daemon, without requiring changes to Wine or Wine's unmerged AF_UNIX
support.

The initial target is the 64-bit Windows edition of NetEase Cloud Music 3.1,
installed in `~/.wine`. NetEase's `winrt_utils.dll` also uses
`Windows.Media.Playback.MediaPlayer`, whose `IMediaPlayer3` implementation is
absent from Wine 11. This project installs two native replacement DLLs within
one Wine prefix:

- `windows.media.mediacontrol.dll`: SMTC metadata and media-key bridge.
- `windows.media.playback.mediaplayer.dll`: a small `MediaPlayer` shim that
  supplies the `SystemMediaTransportControls` and command-manager calls made
  by NetEase's wrapper.
- `windows.storage.dll`: a compatibility placeholder for the thumbnail path
  used by NetEase. It prevents the application from failing while album-art
  forwarding remains unimplemented.

This is an ABI-focused prototype, not a general replacement for Wine's media
stack. It supports 64-bit Wine applications only.

## Status

Implemented in the bridge:

- track title, artist, album artist, and album title;
- playing, paused, and stopped state;
- play, pause, previous, next, and stop commands.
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

Not implemented yet:

- album artwork;
- elapsed/duration timeline and seeking;
- the remaining MediaPlayer and SMTC extension interfaces;
- complete end-to-end metadata and media-key validation during a real NetEase
  playback session.

## Build

```bash
./scripts/build.sh
```

This builds `target/release/wine-smtc-mpris` for Linux and
two Wine DLLs in `target/x86_64-pc-windows-gnu/release/`. It also builds
`target/winrt_utils_probe.exe` and
`target/x86_64-pc-windows-gnu/release/wine-smtc-standard-probe.exe` for
testing NetEase's wrapper and the standard WinRT activation paths. The script
uses the local Rust toolchain plus Nix's MinGW packages.

## Install and Run

```bash
./scripts/install.sh
./scripts/enable-netease-smtc.sh
./scripts/netease-cloud-music-wine
```

`install.sh` saves each original 64-bit DLL beside its replacement with the
suffix `.wine-smtc-mpris-builtin`. The launcher starts the native daemon when
necessary and scopes both native DLL overrides to NetEase Cloud Music; it
preserves other entries in `WINEDLLOVERRIDES`, including `winealsa.drv=d`.

To roll back, stop NetEase Cloud Music and run:

```bash
./scripts/disable-netease-smtc.sh
./scripts/uninstall.sh
```

`enable-netease-smtc.sh` leaves NetEase's resource bundle unchanged. It writes
`Version=win10` only under `HKCU\\Software\\Wine\\AppDefaults\\cloudmusic.exe`.
NetEase's native player otherwise skips SMTC before it attempts to load
`winrt_utils.dll` on prefixes that report an older Windows version. Enable the
client's own SMTC setting in NetEase before launching it through the supplied
launcher.

Use `--clear-cef-cache` only while NetEase is stopped. It renames the CEF
`Cache`, `Code Cache`, and `GPUCache` directories with a timestamped backup
suffix; it does not remove cookies, IndexedDB, local settings, or playlists.

## Other applications

After installation, start another 64-bit Windows program through the generic
launcher:

```bash
./scripts/wine-smtc-mpris-wine '/path/to/application.exe' [arguments...]
```

It starts the native bridge when needed and limits the SMTC, MediaPlayer, and
Storage overrides to that process. The program must use the Windows SMTC API;
programs that expose playback only through another media framework will not
produce MPRIS information.

The installer adds one Wine runtime-class registration for
`SystemMediaTransportControlsTimelineProperties` when Wine does not already
provide it. The uninstaller removes only registrations marked as managed by
this project.

To check the three standard activation paths independently of a music player:

```bash
./scripts/wine-smtc-mpris-wine target/x86_64-pc-windows-gnu/release/wine-smtc-standard-probe.exe
```

## Verification

After beginning playback in NetEase Cloud Music, inspect the MPRIS endpoint:

```bash
gdbus call --session \
  --dest org.mpris.MediaPlayer2.netease_cloud_music_wine \
  --object-path /org/mpris/MediaPlayer2 \
  --method org.freedesktop.DBus.Properties.Get \
  org.mpris.MediaPlayer2.Player Metadata
```

The generated bindings in `dll/src/bindings.rs` are derived from the MIT
licensed [`theli-ua/wine-mpris`](https://github.com/theli-ua/wine-mpris)
project. See `NOTICE`.
