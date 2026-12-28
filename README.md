<p align="center">
  <img src="assets/icon.png" width="100" alt="Termax Logo">
</p>

<h1 align="center">Termax</h1>

<p align="center">
  基于 Rune 的原生 SSH / 本地终端客户端
</p>

<p align="center">
  <a href="./README.en.md">English</a> · 中文
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rune-native-2f81f7" alt="Rune">
  <img src="https://img.shields.io/badge/Rust-2024-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-blue" alt="Platform">
  <img src="https://img.shields.io/badge/License-MIT-green" alt="License">
</p>

<p align="center">
  <img src="assets/screenshot.png" width="720" alt="Termax Screenshot">
</p>

---

## 功能特性

- **SSH 连接** — 密码认证 / 密钥认证 / 已保存凭证引用 / 跳板机链 / HTTP & SOCKS5 代理
- **原生终端渲染** — 单一 Rust 进程 + Rune GPU 渲染；完整 ANSI 16/256/TrueColor、CJK 宽字符、emoji、IME 输入、鼠标上报、括号粘贴、超链接、搜索与回滚
- **多标签与分屏** — 标签拖拽排序、右键菜单、一键重连、左右/上下分屏、广播输入
- **SFTP 文件浏览器** — 本地/远程双栏、上传下载、分块进度与取消、传输历史、远程文件编辑（下载 → 监听 → 自动上传）
- **本地终端** — Windows / macOS / Linux 本地 Shell 与 WSL 支持
- **凭证管理** — AES-256-GCM 加密存储，统一管理密码与密钥凭证
- **端口转发** — 本地 (-L) / 远程 (-R) / 动态 (-D, SOCKS5)
- **系统监控** — CPU / 内存 / 磁盘 / 进程列表实时轮询，支持进程右键操作（kill / STOP / CONT / renice）
- **调试面板** — FPS / 进程内存指标与结构化日志导出
- **主题系统** — Termax Dark / Light、One Dark、Dracula，支持自定义主题与 16 色 ANSI 调色板
- **国际化** — 中文 / English 运行时切换
- **应用内更新** — Ed25519 签名清单校验、断点分块下载、重启安装交接
- **Android** — 移动端自适应布局，支持 SSH、SFTP、本地终端与系统监控

## 技术栈

| 层级 | 技术 |
|------|------|
| UI / 渲染 | Rune（原生 GPU 渲染、文本布局、IME、终端单元格网格） |
| 语言 | Rust 2024 edition |
| 业务 | tokio + russh + russh-sftp + portable-pty + vt100 |
| 存储 | SQLite（rusqlite）+ AES-256-GCM 凭证加密 |
| 打包 / 发布 | `rune bundle` + `rune-update` + GitHub Actions |

## 快速开始

### 环境要求

- [Rust](https://www.rust-lang.org/) stable（版本由 `rust-toolchain.toml` 指定，含 `rustfmt` / `clippy`）
- Windows / macOS / Linux 桌面环境
- 可选：Android 构建需要 Android SDK、NDK、JDK 与 Kotlin 编译器

Rune 依赖在 `Cargo.toml` 中通过固定 git commit 引用，首次构建会自动拉取，无需本地额外准备 Rune 仓库。

### 运行

```bash
git clone https://github.com/openmaxnet/Termax.git
cd Termax
cargo run
```

### 常用命令

| 命令 | 说明 |
|------|------|
| `cargo run` | 启动 Termax 桌面应用 |
| `cargo test` | 运行单元测试 |
| `cargo clippy --all-targets -- -D warnings` | Clippy 静态检查（CI 门禁） |
| `cargo fmt --all -- --check` | 格式检查（CI 门禁） |
| `cargo run -- --scene demo --snap demo.png` | 无头截图：终端渲染演示 |
| `cargo run -- --scene sftp --snap sftp.png` | 无头截图：SFTP 双栏演示 |
| `rune bundle --format win-setup,win-zip --json` | 构建 Windows 安装包与便携包 |
| `rune android build --abi arm64-v8a,x86_64` | 构建 Android APK |

### 打包与发布

安装固定版本的 Rune CLI 后执行打包：

```bash
cargo install --git https://github.com/anomalyco/rune \
  --rev 7aaba6d9a315a96c9e5dc25e360af728f40d3a34 rune-cli
rune bundle --format win-setup,win-zip --json
```

发布流水线、签名清单、自更新公钥与 Secrets / Variables 配置见 [docs/RELEASE.md](./docs/RELEASE.md)。

## 下载安装

从 [GitHub Releases](https://github.com/openmaxnet/Termax/releases) 下载最新版本：

| 平台 | 格式 | 状态 |
|------|------|------|
| Windows | `.exe` 安装向导 / 便携 `.zip` | ✅ 已支持 |
| macOS | `.dmg` / `.app.zip` | 🚧 流水线已配置，待签名与公证验证 |
| Linux | `.deb` / `.AppImage` / `.tar.gz` | 🚧 流水线已配置，待实机验证 |
| Android | `.apk`（arm64-v8a / x86_64） | 🧪 模拟器验证通过，CI 流水线已配置 |

Windows 安装向导支持自定义安装目录、桌面快捷方式、安装后启动与卸载清理，无需管理员权限。

## 项目结构

```
Termax/
├── src/
│   ├── main.rs / lib.rs      # 入口、模块声明、启动流程、Android JNI
│   ├── app/                  # State、状态动作、生命周期、演示场景、根视图
│   ├── ui/                   # 标题栏、侧栏、状态栏、主区域、菜单、模态、通用控件与输入组件
│   ├── dialogs/              # 新建连接、QuickPanel、选择器、设置弹窗
│   ├── manager_views/        # 连接 / 凭证 / 跳板机 / 代理管理
│   ├── sftp_view/            # SFTP 双栏浏览、传输历史与弹窗
│   ├── terminal/             # VT 解析核心、网格渲染、输入编码
│   ├── terminal_view/        # 终端区域布局与交互
│   ├── tools_views/          # 端口转发、系统监控、调试面板、进程菜单
│   ├── update/               # rune-update 接入与更新状态
│   ├── win_setup/            # Windows 自绘安装向导
│   ├── ssh/ sftp/ local/ monitor/ storage/  # 业务服务与持久化层
│   ├── theme.rs / tokens.rs / icons.rs / i18n.rs / prefs.rs
├── assets/                   # 应用图标、Windows 清单与截图
├── docs/                     # 架构、设计 token 与发布文档
├── res/                      # Android 资源
├── AndroidManifest.xml
├── Cargo.toml / Cargo.lock / build.rs / rune.toml
├── rustfmt.toml / clippy.toml / rust-toolchain.toml
└── .github/workflows/        # CI、桌面发布与 Android 构建流水线
```

## 开发指南

- 架构与分层约定：[docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md)
- 设计 token 说明：[docs/DESIGN_TOKENS.md](./docs/DESIGN_TOKENS.md)
- 发布与实机验证清单：[docs/RELEASE.md](./docs/RELEASE.md)
- 编码规范：[AGENTS.md](./AGENTS.md)

核心约定：

- 视图层只根据 `State` 与设计 token 构建界面，业务逻辑放在 `ssh/`、`sftp/`、`local/`、`monitor/`、`storage/` 等服务层。
- 所有单行输入框通过 `src/ui/input.rs` 的 `single_line()` 构造，统一垂直居中与 placeholder 字体。
- 中文注释优先解释“为什么”和约束条件；模块顶部使用 `//!` 说明职责。
- 提交前通过 `fmt`、`clippy -D warnings` 与 `cargo test` 三项门禁。

无头脚本联调示例：

```bash
cargo run -- --script local-script.json --realtime --at 5 --snap local.png --size 1100x720
```

## 许可证

[MIT License](./LICENSE)
