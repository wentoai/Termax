# Termax 项目开发规范

> 适用范围：Termax 原生 Rust / Rune 桌面与 Android 客户端。
> 核心原则：单一职责、分层清晰、中文注释、改动可验证、保持开源仓库整洁。

## 1. 技术栈

- Rust 2024 edition，单一 Cargo 包（`Cargo.toml`）。
- UI：Rune 原生 GPU 渲染（固定 git rev，禁止使用 `dev` 分支漂移构建）。
- 业务：SSH（`russh`）、SFTP（`russh-sftp`）、本地 PTY（`portable-pty`）、VT 解析（`vt100`）、SQLite（`rusqlite`）。
- 平台：Windows / macOS / Linux / Android；Windows 安装器与自更新由 `rune-update` 提供。

## 2. 目录与分层

```
src/
├── main.rs / lib.rs        # 入口、模块声明、启动流程、Android JNI
├── app/                    # State、状态动作、生命周期、演示场景、根视图
├── ui/                     # 应用外壳与通用控件（含统一输入组件 input.rs）
├── dialogs/                # 新建连接、QuickPanel、选择器、设置弹窗
├── manager_views/          # 连接 / 凭证 / 跳板机 / 代理管理
├── sftp_view/              # SFTP 工作区视图
├── terminal/               # 终端核心、网格渲染、输入编码
├── terminal_view/          # 终端区域布局与交互
├── tools_views/            # 端口转发 / 监控 / 调试 / 进程菜单
├── update/                 # rune-update 接入与更新 UI 状态
├── win_setup/              # Windows 自绘安装向导
├── ssh/ sftp/ local/ monitor/ storage/  # 业务服务与持久化
├── platform/               # 系统信息、运行时、平台辅助
└── theme.rs / tokens.rs / icons.rs / i18n.rs / prefs.rs
```

分层规则：

- 视图层只根据 `State` 快照和主题 token 构建 Rune `El`，不直接做 IO。
- 应用层通过 `impl State` 方法修改状态、协调弹窗与后台任务。
- 业务层（ssh/sftp/local/monitor/terminal/update）不依赖 UI 组件。
- 基础设施层负责 SQLite、prefs、Windows FFI、安装与更新。
- 每个模块顶部用 `//!` 说明职责和边界；单文件建议不超过 600 行。
- 新增功能优先放入对应领域目录，避免重新堆积到单一 `*_views.rs`。

## 3. 输入控件规范

所有单行输入框必须通过 `crate::ui::input::single_line(edit, style)` 构造：

- 内置 `.single_line()` 与 `.align_y(Align::Center)`，保证文字、placeholder、光标、选区、IME 候选框垂直居中。
- 内置 `.placeholder_font(style)`，保证预设提示与输入文字字体/行高一致。
- 各场景继续链式设置高度、内边距、填充、边框与 focus 样式。
- 多行输入（如凭证密钥）使用 `crate::ui::input::multi_line(edit, style)`，保持顶部对齐。
- 新增输入框必须提供 placeholder 文案，并同步 `src/i18n.rs` 中英文。

## 4. 样式与主题

- 颜色、间距、圆角、字号、控件高度统一引用 `src/tokens.rs` 与 `src/theme.rs`。
- 禁止在视图中散落颜色值或魔法尺寸；确实需要时优先补 token。
- 主题相关改动需检查深浅色与自定义主题覆盖。

## 5. 注释规范

- 注释使用中文，解释“为什么”和约束条件，不重复代码字面含义。
- 公共类型、函数、关键状态字段使用 `///` 文档注释。
- 模块使用 `//!` 文档注释。
- 临时方案使用 `TODO` / `FIXME` 并说明原因与触发条件。
- FFI（`win_setup` 等）必须标注 `#[allow(unsafe_code)]` 的作用域与安全前提。

## 6. 质量门禁

提交前必须通过：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Windows 本机如 `cargo fmt` 受路径前缀影响，可直接运行：

```bash
rustfmt --check --edition 2024 src/lib.rs src/main.rs build.rs
```

Android 目标检查：

```bash
cargo check --target x86_64-linux-android
```

新增或修改 UI 时，用无头截图回归：

```bash
cargo run -- --scene demo --snap demo.png
cargo run -- --scene sftp --snap sftp.png
cargo run -- --script <script.json> --at <time> --snap out.png --size 1100x720
```

## 7. 测试规范

- Rust 单元测试放在对应模块的 `tests.rs` 或 `#[cfg(test)] mod tests` 中。
- 测试命名清晰描述场景；测试必须独立、可重复，不依赖真实用户数据目录。
- 数据目录与 SQLite schema 保持与旧版本兼容（`%APPDATA%/Termax/termax.db`）。

## 8. 依赖与发布

- Rune 依赖固定为 `Cargo.toml` 中的 git `rev`；升级时同步更新 `rune`、`rune-update`、`build-dependencies` 及工作流默认 rev。
- 发布前验证 Windows `win-setup` 安装/卸载、图标与高 DPI 向导。
- 发布所需 Secrets / Variables 见 `docs/RELEASE.md`。

## 9. Git 提交规范

```
<type>(<scope>): <简短中文描述>
```

类型：`feat` | `fix` | `refactor` | `style` | `docs` | `test` | `chore`

示例：

```
feat(ui): 统一单行输入框垂直居中与 placeholder
refactor(app): 按领域拆分 State 动作模块
fix(win-setup): 修复高 DPI 下安装向导模糊
```
