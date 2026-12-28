# Termax Rune 架构说明

本文档说明 Termax 的分层、模块边界与开发规范，供开源贡献者参考。

## 分层

```
UI 层（src/ui, src/dialogs, src/*_view）
  ↓ 只依赖 State 快照与主题 token，负责构建 Rune El
应用层（src/app, src/*_views/state.rs）
  ↓ 负责 State 变更、弹窗协调、生命周期与后台任务调度
领域/服务层（src/ssh, src/sftp, src/local, src/monitor, src/terminal, src/update）
  ↓ 纯业务逻辑，不依赖 UI 组件
基础设施层（src/storage, src/prefs.rs, src/platform, src/win_setup）
  ↓ SQLite、偏好存储、平台 FFI、Windows 安装向导
```

### 目录职责

- `src/main.rs`：进程入口，Windows 先走安装/更新 CLI。
- `src/lib.rs`：模块声明、启动流程、Android `JNI_OnLoad`。
- `src/app/`：应用状态与根视图。
  - `types.rs` / `state.rs`：状态定义
  - `state_*.rs`：按领域拆分的 `impl State` 动作
  - `lifecycle.rs`：轮询、退出、IME、窗口位置
  - `scenes.rs`：无头演示场景
  - `view.rs`：根视图组合
- `src/ui/`：应用外壳与通用控件。
  - `widgets.rs`：按钮、图标按钮、芯片
  - `titlebar.rs` / `sidebar.rs` / `statusbar.rs` / `main_area.rs`
  - `modal.rs`：模态拖拽与缩放
  - `menus.rs`：右键菜单
  - `input.rs`：统一单行/多行输入构造
- `src/features` 对应视图：`dialogs/`、`manager_views/`、`sftp_view/`、`terminal_view/`、`tools_views/`。
- `src/terminal/`、`src/ssh/`、`src/sftp/`、`src/local/`、`src/monitor/`、`src/update/`：业务服务层。
- `src/storage/`、`src/prefs.rs`、`src/win_setup/`：持久化与平台集成。

## 输入控件规范

所有单行输入必须通过 `crate::ui::input::single_line(edit, style)` 构造：

- 自动设置 `.single_line()` 与 `.align_y(Align::Center)`，保证输入文字、placeholder、光标、选区与 IME 候选框在输入框内垂直居中；
- 自动设置 `.placeholder_font(style)`，保证预设提示与输入文字使用同一字体与行高；
- 各场景继续通过链式样式设置高度、内边距、填充与边框，保持原有视觉差异；
- 多行输入（如凭证密钥内容）使用 `crate::ui::input::multi_line(edit, style)`，保持顶部对齐。

新增输入框时请同步补齐 `placeholder` 文案（中英文），并在无头截图中检查空态与有值态。

## 质量门禁

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Windows 下如果 `cargo fmt` 受路径前缀影响，可直接运行：

```bash
rustfmt --edition 2024 src/lib.rs src/main.rs build.rs
```

## 注释约定

- 每个模块顶部使用 `//!` 说明职责与边界；
- 公开类型、函数与关键状态字段使用 `///` 说明用途、参数、返回值与副作用；
- 复杂逻辑解释原因（Why），不重复代码字面含义；
- 临时方案使用 `TODO` / `FIXME` 并说明原因。
