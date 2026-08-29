# Wine SMTC MPRIS Bridge

[English](README.md) | [简体中文](README.zh-CN.md)

`wine-smtc-mpris` 是一个实验性的兼容层，使运行在 Wine 中的 Windows
媒体应用以 MPRIS 播放器的形式出现在 Linux 桌面环境中。它通过本地 TCP
在 Windows SMTC 事件和原生 MPRIS 守护进程之间转发数据，无需修改 Wine 源码，
也不依赖 Wine 尚未合并的 AF_UNIX 支持。

项目最初面向安装在 `~/.wine` 中的网易云音乐 3.1。网易云的
`winrt_utils.dll` 还会使用 `Windows.Media.Playback.MediaPlayer`，而 Wine 11
尚未实现其 `IMediaPlayer3`。本项目会将下列原生替代 DLL 安装到 Wine 的两个
架构目录中，分别是 64 位进程的 `system32` 和 32 位进程的 `syswow64`：

- `windows.media.mediacontrol.dll`：SMTC 元数据和媒体按键桥接。
- `windows.media.playback.mediaplayer.dll`：一个小型 `MediaPlayer` shim，提供
  网易云包装层使用的 `SystemMediaTransportControls` 和命令管理器调用。
- `windows.storage.dll`：为缩略图来源提供 `StorageFile` 和
  `RandomAccessStreamReference` shim，支持本地文件封面和 HTTPS 封面 URL。

这是一个以 ABI 兼容为目标的原型，并非 Wine 媒体栈的通用替代品。目前包含
64 位网易云验证路径，以及面向 QQ 音乐等应用的 32 位构建路径；每个应用仍需
根据其实际调用的 SMTC 接口进行端到端验证。

## 前提条件

- 已安装 Windows 播放器的 Wine 前缀，默认使用 `~/.wine`。
- Wine 11 或兼容的 Wine 构建；当前验证环境为 Wine 11。
- 本机 Rust 工具链与 Nix。`build` 会通过 Nix 提供 MinGW 和 Zig；原生守护进程
  以 musl 静态链接，避免其 ELF 解释器指向 Nix store 路径，在 NixOS 更新
  垃圾回收后失效。
- 本地桥接连接需要 `nc`。QQ 音乐的清理功能还需要 `xdotool` 和 `xprop`；若它们
  不在 `PATH`，QQ 入口会通过临时 Nix shell 提供。

## 安装

克隆项目，构建守护进程和 Wine DLL，再将其安装到包含播放器的 Wine 前缀：

```bash
git clone https://github.com/Mooling0602/wine-smtc-mpris.git
cd wine-smtc-mpris
./scripts/wine-smtc-mpris build
./scripts/wine-smtc-mpris install
```

若播放器在非默认前缀中，请在安装和启动命令上设置 `WINEPREFIX`：

```bash
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris install
```

不要直接用普通 `wine` 启动已支持的播放器。应通过下列入口启动，使 DLL override
和桥接守护进程只作用于对应进程。

## 已支持的应用

| 应用 | 一次性设置 | 启动命令 |
| --- | --- | --- |
| 网易云音乐 | `./scripts/wine-smtc-mpris netease enable` | `./scripts/wine-smtc-mpris netease run` |
| QQ 音乐 | 无 | `./scripts/wine-smtc-mpris qqmusic run` |
| 酷狗音乐 | 无 | `./scripts/wine-smtc-mpris kugou run` |
| 其他 SMTC 播放器 | 无 | `./scripts/wine-smtc-mpris run '/path/to/player.exe'` |

网易云还需在应用自身设置中开启 SMTC 后再启动。QQ 音乐专用入口会自动关闭 Niri 和
Hyprland 下可能出现的分离黑色 X11 对话框；它不会停止 `QQMusic.exe` 或
`qqmusicagent.exe`。

## 当前状态

桥接已实现：

- 歌名、歌手、专辑歌手和专辑名称；
- 专辑封面：本地文件缩略图会缓存到原生运行时目录，并以 `mpris:artUrl` 发布；
  HTTP(S) 缩略图 URL 会直接发布；
- 播放、暂停和停止状态；
- 播放、暂停、上一首、下一首和停止命令；
- 当 Windows 应用注册 `PlaybackPositionChangeRequested` 事件时，将 MPRIS
  `Seek` 和 `SetPosition` 请求转发为该 SMTC 事件；
- 对有位置变更处理器的应用发布 MPRIS 轨道 ID 和 seek 能力；
- 启动器进程退出时立即清空状态；Wine 进程崩溃或被强制终止后，桥接心跳看门狗
  会在五秒内清理陈旧状态；
- 标准 `SystemMediaTransportControls::GetForCurrentView` 激活路径、
  `ISystemMediaTransportControlsInterop::GetForWindow`，以及
  `SystemMediaTransportControlsTimelineProperties` 构造。

已验证：

- 在 Wine 11 下，网易云的 `WinRTUtilsSMTCCreate` 会以 `S_OK` 完成；
- 两个替代 DLL 可通过进程范围的 Wine override 加载；
- 原生 MPRIS 元数据和播放状态更新可通过本地桥接客户端工作；
- 开启应用专用的 Windows 10 兼容设置后，原始资源包的网易云音乐 3.1 可将
  歌名、歌手和暂停状态发布到 MPRIS；
- 网易云在发布 SMTC 元数据后可持续运行超过两分钟，修复了原先
  `IMusicDisplayProperties2::SetAlbumTitle` 时的空指针崩溃；
- PE32 标准激活探针可在 Wine 11 下成功运行，包括 `GetForCurrentView`、
  `GetForWindow` 和时间线构造；
- QQ 音乐的 32 位 `SMTCFeature.dll` 可将实际歌名、歌手、专辑、播放状态、
  时长和位置发布到 MPRIS，并解决此前缺失时间线运行时类导致的 SMTC 设置开关
  被重置的问题。

尚未实现：

- 其余的 MediaPlayer 和 SMTC 扩展接口；
- 网易云真实播放会话下完整的端到端元数据和媒体按键验证。

## 命令参考

| 命令 | 用途 |
| --- | --- |
| `build` | 构建原生守护进程、64 位 DLL、32 位 DLL 和验证探针。 |
| `install` | 将桥接 DLL 复制到所选 Wine 前缀，并添加缺失的时间线注册。 |
| `run <exe> [args...]` | 通过桥接启动一个 Windows 媒体应用。 |
| `uninstall` | 恢复原始 Wine DLL，并仅删除本项目创建的注册项。 |
| `netease enable` | 开启网易云专用的 Windows 10 兼容性 override。 |
| `netease disable` | 删除网易云专用的兼容性 override。 |
| `netease run [args...]` | 通过通用运行器启动网易云音乐。 |
| `qqmusic run [args...]` | 通过桥接启动 QQ 音乐，并关闭其分离的黑色 X11 对话框。 |
| `kugou run [args...]` | 通过酷狗音乐安装根目录的启动器和桥接启动。 |

交互式使用和新的自动化均应优先采用上面的统一入口。

## 脚本目录

- `scripts/wine-smtc-mpris` 是统一命令入口。
- `scripts/build.sh`、`scripts/install.sh`、`scripts/uninstall.sh` 和
  `scripts/wine-smtc-mpris-wine` 是核心构建、管理和通用 Wine 启动脚本。
- `scripts/apps/` 按应用存放特定第三方应用的支持工具，当前包含网易云音乐、QQ 音乐
  和酷狗音乐辅助脚本。
- `scripts/lib/` 存放脚本内部使用的依赖支持工具，包括 `zig-i686-linker`。
  其中还包括 `close_black_shadow_x11_dialog`。

## 运行模型

`run` 是唯一需要直接使用的运行入口。它会在守护进程尚未监听时自动启动它，
将相关 Wine SMTC override 限制在子进程范围内，并在该进程返回时发送清空请求。
如果 Wine 进程崩溃或被强制终止，DLL 心跳中断五秒后也会自动清空陈旧 MPRIS
元数据。

守护进程发布 `org.mpris.MediaPlayer2.WineSMTC`。这是一个单播放器桥接：一次只
运行一个经桥接的 Wine 媒体应用。启动第二个经桥接的应用会替换第一个应用的
媒体状态。

`run` 会保留已有的 `WINEDLLOVERRIDES` 条目，包括 `winealsa.drv=d` 等值。
它接受常规的 `WINEPREFIX` 和 `WINE` 环境变量，因此可为非默认前缀一致地执行
安装、配置和启动：

```bash
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris install
WINEPREFIX=/path/to/prefix ./scripts/wine-smtc-mpris run '/path/to/player.exe'
```

## 网易云音乐详解

网易云需要额外执行一次应用专用设置，因为在 Wine 报告较旧 Windows 版本时，
它的原生播放器会跳过 SMTC。安装后执行一次：

```bash
./scripts/wine-smtc-mpris netease enable
./scripts/wine-smtc-mpris netease run
```

`netease enable` 只会向
`HKCU\\Software\\Wine\\AppDefaults\\cloudmusic.exe` 写入 `Version=win10`，
不会修改应用资源包。启动前还需在网易云自身设置中开启 SMTC。

若该设置曾被忽略，请先停止网易云，然后执行：

```bash
./scripts/wine-smtc-mpris netease enable --clear-cef-cache
```

这只会将 CEF 的 `Cache`、`Code Cache` 和 `GPUCache` 目录重命名为带时间戳的
备份，不会影响 Cookie、IndexedDB、本地设置和播放列表。

## QQ 音乐详解

QQ 音乐应使用专用入口，而不是通用运行器：

```bash
./scripts/wine-smtc-mpris qqmusic run
```

元数据、播放状态、媒体按键和时间线更新取决于应用实际通过 SMTC 发布的内容。
只有应用注册 `PlaybackPositionChangeRequested` 时，MPRIS 才支持 seek；否则桥接
会发布 `CanSeek=false`。当前已测试的 QQ 音乐版本会发布元数据和位置，但不会
注册该事件，因此不能接受 MPRIS seek 请求。

QQ 音乐通过 HTTPS `RandomAccessStreamReference` 提供缩略图。桥接会将该地址作为
`mpris:artUrl` 发布，不会让 Wine 下载图片。网易云等应用提供的本地文件缩略图会由
DLL 读取，限制为 4 MiB、校验为常见图片格式后，再由原生守护进程缓存。

在 Niri 和 Hyprland 下，QQ 音乐可能创建一个无标题、接近 X11 screen 尺寸的对话框，
它是正常带标题窗口的 transient 窗口。在 xwayland-satellite 下，该对话框可能被合成
到另一个浮动 X11 客户端中，并拦截鼠标输入。它不是 `qqmusicagent.exe`，因此本项目
不会停止该进程。

QQ 音乐入口保留 Wine 的正常托管窗口，再等待两秒后通过 X11 的 `WM_DELETE_WINDOW`
协议仅关闭这个分离对话框。发送请求前和等待后都会同时检查：QQ 音乐窗口类、空标题、
对话框类型、带标题的 transient 父窗口，以及至少半个 X11 screen 的尺寸。它不会杀死
`QQMusic.exe`、操作 Niri 窗口、启用 Wine Wayland 驱动或 Wine 虚拟桌面。可使用
`QQ_MUSIC_OVERLAY_CLOSE_DELAY` 调整等待秒数（默认 `2`）。

清理功能需要 `xdotool` 和 `xprop`。在 Nix 系统中，若二者不在 `PATH`，入口会使用
包含 `nixpkgs#xdotool` 和 `nixpkgs#xprop` 的临时 shell；其他发行版请安装对应软件包。
可使用 `QQ_MUSIC_OVERLAY_CLOSE_TIMEOUT` 设置等待对话框出现的秒数（默认 `12`）。若
可执行文件不在默认位置，可设置 `QQ_MUSIC_EXE`。

### 分离 X11 对话框

`scripts/lib/close_black_shadow_x11_dialog` 可复用于其他会创建同类分离 X11 对话框的
Wine 应用。它要求提供应用的 X11 类名，并仅在检测到空标题、带标题 transient 父窗口的
对话框时关闭：

```bash
./scripts/lib/close_black_shadow_x11_dialog --class 'release_20141_x64.exe'
```

酷狗安装器包装默认使用这个类名：

```bash
./scripts/apps/kugou-music/close-installer-dialog
```

若安装器的可执行文件不同，可设置 `KUGOU_INSTALLER_X11_CLASS` 覆盖类名。通用脚本的
`--timeout` 和 `--delay` 默认分别为 `12` 秒和 `2` 秒。

### 酷狗音乐

安装酷狗音乐后使用专用入口：

```bash
./scripts/wine-smtc-mpris kugou run
```

安装器将完整运行时（包括 `dsp.dll`）放在版本号子目录中。顶层 `KuGou.exe` 才是正确的
启动器：它会先定位当前版本目录，再加载运行时。不要直接运行版本目录中的
`KuGou.exe`，否则会重复拼接版本号而无法找到 `kugou.dll`。非默认安装路径可设置
`KUGOU_MUSIC_ROOT`；需要指定其他根目录启动器时可设置 `KUGOU_MUSIC_EXE`。
入口还会优先使用酷狗自带的 `msvcp140_2.dll`，以补齐 Wine 内建运行库缺少的导出函数。

## 其他应用

其他使用 Windows SMTC 的播放器仍使用通用运行器：

```bash
./scripts/wine-smtc-mpris run '/path/to/player.exe'
```

## 检查与回滚

经桥接的播放器运行时，可用下面的命令检查元数据：

```bash
gdbus call --session \
  --dest org.mpris.MediaPlayer2.WineSMTC \
  --object-path /org/mpris/MediaPlayer2 \
  --method org.freedesktop.DBus.Properties.Get \
  org.mpris.MediaPlayer2.Player Metadata
```

卸载前先停止所有经桥接启动的 Windows 应用。网易云安装还应先移除其兼容性
override：

```bash
./scripts/wine-smtc-mpris netease disable
./scripts/wine-smtc-mpris uninstall
```

## 开发验证

`build` 使用本机 Rust 工具链，以及 Nix 的 MinGW 和 Zig 包。它会生成
`target/release/wine-smtc-mpris` 下的原生守护进程（musl 静态链接产物，构建时
从 `target/x86_64-unknown-linux-musl/release/` 复制而来，静态链接使其在 NixOS
store 垃圾回收后仍可执行）、各架构目标目录中的 Wine DLL，以及标准 WinRT 探针。
构建后可通过通用运行器启动探针：

```bash
./scripts/wine-smtc-mpris run target/x86_64-pc-windows-gnu/release/wine-smtc-standard-probe.exe
./scripts/wine-smtc-mpris run target/i686-pc-windows-gnullvm/release/wine-smtc-standard-probe.exe
```

`dll/src/bindings.rs` 中生成的绑定派生自采用 MIT 许可证的
[`theli-ua/wine-mpris`](https://github.com/theli-ua/wine-mpris) 项目。详见
`NOTICE`。
