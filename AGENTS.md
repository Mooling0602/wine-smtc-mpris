# 开发规范

本仓库把 Wine 下 Windows 媒体应用的 SMTC 状态桥接到 Linux 的 MPRIS。DLL 替换 Wine 缺少的 WinRT 媒体类，daemon 发布 `org.mpris.MediaPlayer2.WineSMTC`，两者通过 `127.0.0.1:38765` 上的 JSON 行协议通信。Wine 本身不修改，也不依赖 AF_UNIX。

## 仓库边界

- 不提交 Wine、MinGW、Zig、mpris-server 等上游项目的完整源码；上游通过 Cargo 依赖、Nix 固定源或系统包引用。
- 不提交 `target/`、本地 Wine prefix、日志、截图或其他构建产物。
- 不修改 Wine 本身。兼容逻辑只放在替换 DLL、daemon 和启动脚本里。
- `windows.storage.dll` 与 `windows.media.mediacontrol.dll` 来自同一份 Rust shim，由安装器复制成两个文件名；不要为它新增独立 crate 或构建目标。
- 共享协议类型放 `protocol/`；daemon 只放 MPRIS、网络和封面缓存；DLL 只放 WinRT 兼容逻辑；应用专用逻辑放 `scripts/apps/<app>/`。
- `dll/src/bindings.rs` 是来源于 theli-ua/wine-mpris、由 `windows-bindgen` 生成的绑定，保留它是为了 ABI 兼容；不要手工大改，来源和许可证记录在 `NOTICE`。

## 构建与验证

完整构建：

```bash
./scripts/wine-smtc-mpris build
```

等价于 `./scripts/build.sh`。需要 Nix、rustup，以及 `x86_64-unknown-linux-musl`、`x86_64-pc-windows-gnu`、`i686-pc-windows-gnullvm` 三个 target。daemon 必须静态链接 musl，避免 NixOS 回收 glibc store 路径后无法启动。

日常检查：

```bash
cargo fmt --all -- --check
cargo test -p wine-smtc-mpris-protocol -p wine-smtc-mpris-daemon
cargo check --workspace
```

- 修改 DLL、C shim 或 `protocol/` 后，必须做一次完整构建（x64 和 x86），并在 Wine 中启动受支持应用验证；只跑 Linux 目标检查不足以证明 Windows ABI。
- 修改 daemon 或 MPRIS 逻辑后，用 `gdbus` 检查 `Metadata`、`PlaybackStatus` 和 `Can*` 属性，并验证 MPRIS 的 `Play`、`Next` 等命令能转发到应用。
- 修改安装器或卸载器后，在临时 prefix 和假 DLL 上连续执行 install/uninstall 两次，确认原 DLL 恢复、备份清理、无副作用。不要在真实 prefix 上测试卸载。
- 修改 shell 脚本后，对所有脚本运行 `bash -n`，并保持可执行位；`--help` 不应依赖 Wine、daemon 或网络。
- 修改 C shim 后 x64 和 x86 都要编译；保持 `-O2 -Wall` 下没有新增警告。
- 修改协议字段时，daemon 和 DLL 必须一起重建。新增可选字段用 `Option` 并给默认值；不要部署协议不一致的两半。
- 手工调试 daemon 时，日志在 `$XDG_RUNTIME_DIR/wine-smtc-mpris/daemon.log`，端口固定为 `38765`；先确认没有旧的 daemon 占用端口。

## 提交信息

使用约定式提交，**只写标题，不写正文或 footer**。

格式：

```text
<type>(<scope>): <subject>
```

常用 type：

- `feat`：新增功能
- `fix`：修复缺陷
- `refactor`：不改变行为的重构
- `build`：构建、依赖或安装配置
- `docs`：文档
- `test`：测试
- `chore`：维护性工作

示例：

```text
feat: add SMTC bridge for Wine media players
fix(dll): handle missing album artist
refactor(protocol): share playback state types
docs: document the QQ Music launcher
```

不要写：

```text
feat: add bridge

This adds a new implementation...
```

提交前确认：

```bash
git status --short
git diff --check
```

## 代码风格

- Rust 使用 2021 edition，提交前运行 `cargo fmt`。错误用 `anyhow::Result` 传播，错误信息带上文件或连接上下文；daemon 主循环不要 panic。
- `unsafe` 只包住必要的 WinRT/COM 调用，并在附近说明安全前提。
- DLL 中 WinRT/COM 命名跟随 windows-rs 和现有绑定；不要为了“整齐”重命名接口。
- C 代码使用 4 空格缩进，Windows 类型和 COM 命名跟随现有 shim。
- Shell 使用 `set -euo pipefail`、2 空格缩进，变量加引号，错误走 stderr；用法错误返回 64，与现有脚本一致。
- JSON 字段用 snake_case，由 `protocol/` 的 serde 类型定义；不要在 daemon 和 DLL 各写一份。
- 不引入与任务无关的格式化或大规模重排。

## 许可证

- 自有代码使用 MIT，见 `LICENSE`。
- `dll/src/bindings.rs` 的来源是 theli-ua/wine-mpris，上游声明 MIT，见 `NOTICE`。
- Wine、MinGW、Zig、mpris-server 等依赖按其各自许可证分发；不要把这些项目的源码复制进本仓库。
