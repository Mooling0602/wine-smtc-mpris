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

This is an ABI-focused prototype, not a general replacement for Wine's media
stack. It supports 64-bit Wine applications only.

## Status

Implemented in the bridge:

- track title, artist, and album artist;
- playing, paused, and stopped state;
- play, pause, previous, next, and stop commands.

Verified so far:

- NetEase's `WinRTUtilsSMTCCreate` completes with `S_OK` under Wine 11;
- both replacement DLLs load through process-scoped Wine overrides;
- native MPRIS metadata and playback-state updates work with a local bridge
  client.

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
`target/winrt_utils_probe.exe`, an ABI probe for NetEase's SMTC wrapper. The
script uses the local Rust toolchain plus Nix's MinGW packages.

## Install and Run

```bash
./scripts/install.sh
./scripts/netease-cloud-music-wine
```

`install.sh` saves each original 64-bit DLL beside its replacement with the
suffix `.wine-smtc-mpris-builtin`. The launcher starts the native daemon when
necessary and scopes both native DLL overrides to NetEase Cloud Music; it
preserves other entries in `WINEDLLOVERRIDES`, including `winealsa.drv=d`.

To roll back, stop NetEase Cloud Music and run:

```bash
./scripts/uninstall.sh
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
