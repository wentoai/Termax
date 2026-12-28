# Termax Rune v0.1.5

Termax 原生 Rust / Rune 版本首个正式发布：移除 Tauri + WebView + React + xterm.js 架构，改为单一 Rust 进程，使用 Rune 原生 GPU 渲染、IME 与终端单元格网格。

## 新增

- **Rune 原生应用**：完整实现标题栏、浮动侧栏、状态栏、QuickPanel、标签页、分屏与移动端布局。
- **SSH / 凭证管理**：密码与密钥认证、凭证引用、跳板机链、HTTP / SOCKS5 代理、AES-256-GCM 加密凭证存储。
- **原生终端**：ANSI 16/256/TrueColor、CJK 宽字符、emoji、IME 输入、鼠标上报、括号粘贴、超链接、终端搜索、滚动条拖拽与回滚历史。
- **SFTP 工作区**：本地 / 远程双栏浏览、上传下载、分块进度与取消、传输历史、远程编辑（下载 → 监听 → 自动上传）。
- **端口转发与系统监控**：本地 (-L) / 远程 (-R) / 动态 (-D) 转发规则；CPU / 内存 / 磁盘 / 进程实时监控与进程操作菜单。
- **调试面板**：FPS、进程内存指标与结构化日志导出。
- **主题与自定义**：Termax Dark / Light、One Dark、Dracula、自定义主题与 16 色 ANSI 调色板编辑器。
- **应用内更新**：Ed25519 签名清单校验、断点分块下载、重启安装交接。
- **Android 支持**：移动端自适应界面、Android 构建配置与 APK 发布流水线。
- **Windows 安装向导**：自绘无边框安装向导，支持选择安装目录、桌面快捷方式、安装后启动、卸载清理，自动嵌入应用图标并适配高 DPI。
- **完整文档**：新增 `docs/ARCHITECTURE.md`、`docs/DESIGN_TOKENS.md`、`docs/RELEASE.md`、`README.en.md` 与 MIT `LICENSE`。

## 移除

- 移除旧 Tauri v2 后端（`src-tauri/`）与 React / TypeScript / Vite / pnpm 前端（旧 `src/`、`package.json`、`pnpm-lock.yaml`、`vite.config.ts`、`tsconfig*.json` 等）。
- 移除 Node.js / pnpm / Vite / ESLint 相关依赖与构建脚本。
- 移除旧 Tauri 发布工作流与历史计划文档。

## 优化

- 统一单行输入组件：所有输入框强制垂直居中，预设提示与输入文字字体 / 行高一致，并补齐端口转发、设置等缺失的 placeholder。
- 按最佳实践拆分超大文件与分层：`app/`、`ui/`、`dialogs/`、`manager_views/`、`sftp_view/`、`terminal/`、`terminal_view/`、`tools_views/`、`update/`、`win_setup/`。
- 引入 `rustfmt.toml`、`clippy.toml`、`rust-toolchain.toml` 与 CI 门禁（`cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test`）。
- 补齐模块级中文文档注释与架构文档，统一代码风格与命名。
- 清理源码与文档中的旧 Tauri 引用，仓库根目录只保留 Rune 原生项目。
- 固定 Rune 依赖到 git commit，保证本地与 CI 可复现构建。

## 重写

- 使用 Rune 原生 GPU 渲染重写终端网格、文本布局、输入法、鼠标与窗口控制。
- 重写连接管理、凭证管理、设置、SFTP、端口转发、监控与调试面板视图，对齐原版界面与交互。
- 重写 Windows 安装器为原生 Win32 自绘向导，替代默认自解压进度窗。
- 重写更新器接入 `rune-update`，支持签名清单与跨平台更新后端。

## 修复

- 修复 Windows 安装包与安装后应用没有图标的问题：构建脚本嵌入 ICO 图标、版本信息与 Per-Monitor V2 DPI 清单，运行时加载窗口 / 任务栏图标。
- 修复安装器在高分屏下模糊的问题：启用 Per-Monitor V2 DPI 感知并按 DPI 缩放绘制。
- 修复安装器出现原生标题栏 / 控制台窗口的问题：改为无边框自绘窗口并启用 Windows GUI 子系统。
- 修复输入文字与 placeholder 在输入框内不垂直居中的问题。
- 修复连接测试错误提示不友好的问题，按超时 / 认证失败 / 密钥错误 / 无法连接等场景映射中英文文案。
- 修复标签页拖拽重排、滚动条拖拽、模态窗口拖拽缩放与移动端安全区适配问题。

## 构建与发布

- GitHub Actions 统一发布流水线：推送 `main` 且版本号变化时自动创建 `rune-v*` 标签与 Release，也支持手动触发与标签触发。
- 自动构建 Windows 安装包 / 便携包、macOS `.dmg` / `.app.zip`、Linux `.deb` / `.AppImage` / `.tar.gz` 与 Android APK。
- 自动生成 `latest.json` 签名清单（配置签名密钥时）并附带结构化更新日志。
