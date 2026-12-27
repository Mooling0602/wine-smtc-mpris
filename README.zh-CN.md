# Wine SMTC MPRIS Bridge

[English](README.md) | [简体中文](README.zh-CN.md)

`wine-smtc-mpris` 把运行在 Wine 中的 Windows 媒体应用暴露为 Linux 桌面上的
MPRIS 播放器。它只替换 Wine 尚未实现的一小部分 WinRT 媒体类，通过本地回环
套接字把状态转发给原生守护进程，并发布
`org.mpris.MediaPlayer2.WineSMTC`。

不修改 Wine 源码，也不依赖 Wine 尚未合并的 AF_UNIX 支持。

## 架构

~~~
Windows 播放器（Wine 进程）
  windows.media.mediacontrol.dll          SMTC 元数据、按键、时间线
  windows.media.playback.mediaplayer.dll  MediaPlayer / 命令管理器 shim
  windows.storage.dll                     StorageFile / 流引用 shim
             |
             |  127.0.0.1:38765 上的逐行 JSON
             v
  wine-smtc-mpris 守护进程（原生，musl）
             |
             v
  org.mpris.MediaPlayer2.WineSMTC
~~~

DLL 只对通过本项目启动器拉起的进程生效，同一 prefix 中的其他 Wine 应用不受影响。

## 前提条件

- 包含 Windows 播放器的 64 位 Wine prefix，默认是 `~/.wine`。
- Wine 11 或兼容版本；当前验证环境为 Wine 11。
- 带 `rustup` 的 Rust 工具链，以便添加
  `x86_64-unknown-linux-musl`、`x86_64-pc-windows-gnu` 和
  `i686-pc-windows-gnullvm` 目标。
- 启用 flakes 的 Nix，用于提供 MinGW、Zig 和 mcfgthreads 来构建 Windows
  DLL 与探针，并为网易云兼容库提供原生 C 编译器和 X11 头文件。
- 运行时的 `nc`（支持 `-z` 的 netcat）。
- 可选：QQ 音乐分离对话框清理需要 `xdotool` 和 `xprop`。

守护进程以 musl 静态链接。若动态链接 glibc，NixOS 更新并垃圾回收构建时使用的
store 路径后，守护进程会因解释器不存在而无法启动。

## 构建

~~~bash
git clone https://github.com/Mooling0602/wine-smtc-mpris.git
cd wine-smtc-mpris
./scripts/wine-smtc-mpris build
~~~

`build` 会通过 `rustup` 添加缺失的 Rust 目标，构建守护进程、两种架构的
DLL、C 实现的 MediaPlayer shim 以及 WinRT 探针。若没有 `rustup`，脚本会直接
打印需要安装的目标，而不是以一条 command-not-found 结束。

## 安装

~~~bash
./scripts/wine-smtc-mpris install
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris install
~~~

安装器会向 `system32` 和 `syswow64` 各复制三个文件：

| 安装名 | 来源 |
| --- | --- |
| `windows.media.mediacontrol.dll` | Rust SMTC shim |
| `windows.media.playback.mediaplayer.dll` | `dll/mediaplayer_shim.c` |
| `windows.storage.dll` | 同一份 Rust shim，以存储 DLL 名称导出 |

Rust crate 同时实现了 `StorageFile` 和 `RandomAccessStreamReference`
激活工厂，因此安装器会把它再复制一份为 `windows.storage.dll`。每个被替换的
Wine DLL 都会备份为 `<name>.wine-smtc-mpris-builtin`，已存在的备份不会被
覆盖。

只有当 Wine 尚未注册
`Windows.Media.SystemMediaTransportControlsTimelineProperties` 时，安装器才会
补充注册；`WineSmtcMprisManaged` 值用于标记由本项目创建的注册项。

安装是幂等的：重复执行只会覆盖相同文件并保留原始备份。`uninstall` 会恢复
这些备份、删除已消费的备份，并只删除标记为本项目管理的注册项。两个命令都可以
重复执行。

## 运行

不要用普通 `wine` 启动已支持的播放器。请使用下面的入口，使 DLL override
和桥接守护进程只作用于对应进程。

| 应用 | 一次性设置 | 启动命令 |
| --- | --- | --- |
| 网易云音乐 | `./scripts/wine-smtc-mpris netease enable` | `./scripts/wine-smtc-mpris netease run` |
| QQ 音乐 | 无 | `./scripts/wine-smtc-mpris qqmusic run` |
| 其他 SMTC 播放器 | 无 | `./scripts/wine-smtc-mpris run '/path/to/player.exe'` |

`run` 在 `38765` 端口未监听时启动守护进程，等待其就绪，并在 Wine 进程
退出时发送 `clear` 请求。DLL 还会每秒发送一次心跳；心跳停止五秒后守护进程
会清理陈旧状态，可覆盖崩溃和强制终止的情况。

## 当前状态

已实现：

- 歌名、歌手、专辑歌手、专辑名称和曲目编号；
- 专辑封面：本地文件缩略图由 DLL 读取，上限 4 MiB，校验为常见图片格式后由
  守护进程缓存，并发布为 `mpris:artUrl`；HTTP(S) 缩略图 URL 直接发布；
- 播放、暂停和停止状态；
- 播放、暂停、停止、上一首和下一首命令；
- 当应用注册 `PlaybackPositionChangeRequested` 时，将 MPRIS `Seek` 和
  `SetPosition` 转发为该 SMTC 事件；
- 标准 `SystemMediaTransportControls::GetForCurrentView`、
  `ISystemMediaTransportControlsInterop::GetForWindow` 和
  `SystemMediaTransportControlsTimelineProperties` 激活路径；
- 根据 Windows 应用状态更新 MPRIS 能力位（`CanPlay`、`CanPause`、
  `CanGoNext`、`CanGoPrevious`、`CanSeek`）。

已验证：

- 在 Wine 11 下，开启应用专用的 Windows 10 兼容 override 后，网易云音乐 3.1
  可使用原始资源包把歌名、歌手和暂停状态发布到 MPRIS；
- 网易云在发布元数据后可持续运行超过两分钟，覆盖了原先
  `IMusicDisplayProperties2::SetAlbumTitle` 的空指针崩溃；
- PE32 标准激活探针可在 Wine 11 下通过，包括 `GetForCurrentView`、
  `GetForWindow` 和时间线构造；
- QQ 音乐的 32 位 `SMTCFeature.dll` 可通过 MPRIS 发布歌名、歌手、专辑、
  播放状态、时长和位置。

尚未实现：

- 其余 MediaPlayer 和 SMTC 扩展接口；
- 网易云每一次真实播放会话下完整的端到端元数据和媒体按键验证。

## 命令参考

| 命令 | 用途 |
| --- | --- |
| `build` | 构建守护进程、DLL、C shim 和探针。 |
| `install` | 将 DLL 安装到所选 prefix，并注册时间线运行时类。 |
| `run <exe> [args...]` | 通过桥接启动一个 Windows 应用。 |
| `uninstall` | 恢复 Wine DLL，并只删除本项目管理的注册项。 |
| `netease enable [--clear-cef-cache]` | 让 `cloudmusic.exe` 报告 Windows 10。 |
| `netease disable` | 删除该 override。 |
| `netease run [args...]` | 通过桥接启动网易云音乐。 |
| `qqmusic run [args...]` | 启动 QQ 音乐，并关闭其分离的黑色 X11 对话框。 |

## 仓库布局

~~~
protocol/                 共享 JSON 协议类型和常量
daemon/                   原生 MPRIS 守护进程
  src/main.rs             启动和监听
  src/player.rs           MPRIS 状态、能力位、陈旧状态看门狗
  src/server.rs           桥接连接与命令分发
  src/artwork.rs          封面校验与磁盘缓存
dll/                      Wine 替代 DLL
  src/lib.rs              DllGetActivationFactory
  src/factory.rs          激活工厂
  src/controls.rs         SystemMediaTransportControls
  src/standard.rs         GetForCurrentView shim
  src/timeline.rs         TimelineProperties 运行时类
  src/storage.rs          StorageFile 和流引用 shim
  src/bridge.rs           套接字客户端与状态发布
  mediaplayer_shim.c      C 实现的 MediaPlayer / 命令管理器 shim
probe/                    标准激活探针
scripts/
  wine-smtc-mpris         统一命令入口
  build.sh                构建驱动
  install.sh              DLL 安装
  uninstall.sh            DLL 恢复
  launch.sh               守护进程启动与 Wine 运行器
  apps/                   应用专用支持
  lib/                    可复用脚本工具
~~~

## 桥接协议

守护进程监听 `127.0.0.1:38765`。每个连接按行传输 JSON 对象；`player` 字段
标识桥接实例。

DLL 到守护进程：

~~~json
{"type":"update","player":"WineSMTC","state":{"title":"Song","artist":"Artist","playback_status":"Playing","is_enabled":true,"can_play":true}}
{"type":"heartbeat","player":"WineSMTC"}
{"type":"clear","player":"WineSMTC"}
{"type":"subscribe","player":"WineSMTC"}
~~~

守护进程到 DLL：

~~~json
{"type":"command","command":"Next"}
{"type":"seek","position_us":42000000}
~~~

这些类型位于 `protocol/`，Windows 和 Linux 两侧共同依赖它，避免协议在无声中
发生偏移。

## 检查与回滚

经桥接的播放器运行时：

~~~bash
gdbus call --session \
  --dest org.mpris.MediaPlayer2.WineSMTC \
  --object-path /org/mpris/MediaPlayer2 \
  --method org.freedesktop.DBus.Properties.Get \
  org.mpris.MediaPlayer2.Player Metadata
~~~

卸载前先停止所有经桥接启动的 Windows 应用。网易云安装还应先移除其兼容性
override：

~~~bash
./scripts/wine-smtc-mpris netease disable
./scripts/wine-smtc-mpris uninstall
~~~

## 网易云音乐

Wine 报告较旧 Windows 版本时，网易云会跳过 SMTC。`netease enable` 只向
`HKCU\Software\Wine\AppDefaults\cloudmusic.exe` 写入 `Version=win10`，
不会修改应用资源包。启动前还需在网易云自身设置中开启 SMTC。

若该设置曾被忽略，请先停止网易云，然后执行：

~~~bash
./scripts/wine-smtc-mpris netease enable --clear-cef-cache
~~~

只会把 CEF 的 `Cache`、`Code Cache` 和 `GPUCache` 目录重命名为带时间戳
的备份，不影响 Cookie、IndexedDB、本地设置和播放列表。若 CEF profile 不在默认
位置，可设置 `NETEASE_CEF_PROFILE`；可执行文件不在默认位置时设置
`NETEASE_CLOUD_MUSIC_EXE`。

### 在 XWayland 下最大化窗口

请使用合成器的最大化快捷键，而不是播放器自带的最大化按钮。当 `DISPLAY` 和 `WAYLAND_DISPLAY` 均已设置时，`netease run` 会预加载兼容库，让 Wine 按合成器分配的实际窗口尺寸绘制。兼容库只过滤 `cloudmusic.exe` 窗口的本地 Xlib 回复中的一对最大化标记，无需配置窗口规则或启动额外的 X 服务器。

`./scripts/wine-smtc-mpris build` 会为 64 位 Linux Wine 加载器（包括 WoW64）构建 `target/release/netease-x11-maximize.so`。若项目路径含空白字符或冒号，启动器会跳过兼容库。使用独立的 32 位 Wine 加载器时，可设置 `NETEASE_X11_MAXIMIZE_FIX=0` 关闭此功能。

## QQ 音乐

~~~bash
./scripts/wine-smtc-mpris qqmusic run
~~~

元数据、播放状态、媒体按键和时间线更新取决于应用实际通过 SMTC 发布的内容。
只有应用注册 `PlaybackPositionChangeRequested` 时 MPRIS 才支持 seek；当前
测试的 QQ 音乐版本会发布元数据和位置，但不注册该事件，因此发布
`CanSeek=false`。

QQ 音乐通过 HTTPS `RandomAccessStreamReference` 提供缩略图，桥接会直接发布该
地址。

在 Niri 和 Hyprland 下，QQ 音乐可能创建一个无标题、接近 X11 screen 尺寸的对话框，
它是正常带标题窗口的 transient 窗口。在 xwayland-satellite 下，该对话框可能被
合成到另一个浮动 X11 客户端中并拦截鼠标输入。入口会等待两秒，之后仅当窗口仍
同时满足 QQ 音乐窗口类、空标题、对话框类型、带标题的 transient 父窗口，以及
至少半个 X11 screen 的尺寸时才关闭它。它不会停止 `QQMusic.exe` 或
`qqmusicagent.exe`。

可使用 `QQ_MUSIC_ROOT` 指定非默认安装根目录，`QQ_MUSIC_EXE` 指定显式
启动器路径，`QQ_MUSIC_OVERLAY_CLOSE_DELAY` 调整等待秒数（默认 `2`），
`QQ_MUSIC_OVERLAY_CLOSE_TIMEOUT` 调整检测超时（默认 `12`）。

该 helper 也可复用于其他会创建同类分离 X11 对话框的 Wine 应用：

~~~bash
./scripts/lib/close_black_shadow_x11_dialog --class 'release_20141_x64.exe'
~~~

## 故障排查

- **没有出现 MPRIS 播放器。** 用 `nc -z 127.0.0.1 38765` 确认守护进程在监听，
  并检查 `$XDG_RUNTIME_DIR/wine-smtc-mpris/daemon.log`。必须通过
  `wine-smtc-mpris run` 启动应用，而不是普通 `wine`。
- **播放器可见但从不更新。** 确认安装时使用的 `WINEPREFIX` 与启动时一致，
  且应用确实开启了 SMTC。
- **没有封面。** 本地缩略图必须小于 4 MiB，且为 JPEG、PNG、GIF、BMP 或 WebP。
  桥接不会让 Wine 下载 HTTP(S) 封面。
- **网易云的 SMTC 开关不生效。** 停止网易云后重新执行
  `netease enable --clear-cef-cache`。
- **QQ 音乐残留黑色遮罩。** 安装 `xdotool` 和 `xprop`，或让入口通过 Nix 临时
  提供；也可以调大 `QQ_MUSIC_OVERLAY_CLOSE_TIMEOUT`。

## 开发验证

~~~bash
cargo fmt --all -- --check
cargo test -p wine-smtc-mpris-protocol -p wine-smtc-mpris-daemon
cargo check -p wine-smtc-mpris-dll
bash -n scripts/*.sh scripts/apps/*/*.sh
~~~

DLL crate 在 Linux 上也可以做类型检查；完整的 Windows 构建仍需构建脚本提供的
MinGW/Zig 工具链。完整构建后可通过桥接启动探针：

~~~bash
./scripts/wine-smtc-mpris run target/x86_64-pc-windows-gnu/release/wine-smtc-standard-probe.exe
./scripts/wine-smtc-mpris run target/i686-pc-windows-gnullvm/release/wine-smtc-standard-probe.exe
~~~

网易云探针会从
`scripts/apps/netease-cloud-music/winrt_utils_probe.c` 构建为
`target/winrt_utils_probe.exe`。

`dll/src/bindings.rs` 中的生成绑定派生自 MIT 许可证的
[theli-ua/wine-mpris](https://github.com/theli-ua/wine-mpris) 项目，具体提交
记录在 `NOTICE` 中。

## 许可证

MIT。生成的绑定保留上游 MIT 声明；详见 `NOTICE`。
