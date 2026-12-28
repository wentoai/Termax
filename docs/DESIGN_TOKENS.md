# 设计令牌（Design Tokens）

Termax 沿用原版的 token 化思路，避免颜色、尺寸、字号散落在各个视图文件中。

## Token 来源与分工

| 类别 | 位置 | 对应原版 |
| --- | --- | --- |
| 颜色 / 阴影颜色 | `src/theme.rs` → `UiColors` | `src/themes/{termax,one-dark,dracula}.ts` 的 `--tx-*` 颜色变量 |
| 间距 / 圆角 / 字号 | `src/tokens.rs` | `src/index.css` 的 `--tx-space-*`、`--tx-radius-*`、`--tx-font-size-*` |
| 控件尺寸 | `src/tokens.rs` → `CONTROL_*`、`ICON_*` | `src/components/ui/{button,input,select}.tsx` |
| 布局尺寸 | `src/tokens.rs` → `layout` 常量 | `TitleBar.tsx` / `Sidebar.tsx` / `StatusBar.tsx` / `Splash.tsx` |
| 阴影偏移 | `src/tokens.rs` → `shadow::*` | `src/themes/*.ts` 的 `--tx-shadow-sm/md/lg` |

## 使用约定

- 透明背景统一用 `Color::TRANSPARENT`；遮罩用 `c.bg_overlay`，阴影用 `c.shadow_sm/md/lg`
  （局部固定透明度阴影用 `tokens::shadow::*`）
- 字号与字重通过 `tokens::text(...)` / `tokens::text_sm()` / `tokens::section_label()` 等函数获取
- 尺寸通过 `tokens::SPACE_*`、`tokens::RADIUS_*`、`tokens::CONTROL_*`、`tokens::ICON_*`、
  `tokens::TITLEBAR_H` / `TAB_H` / `STATUS_H` / `SIDEBAR_W` / `SETTINGS_W` 等引用
- 弹窗统一组合：`c.bg_overlay` 遮罩 + `c.bg_elevated` 面板 + `tokens::RADIUS_LG` +
  `c.border` + `tokens::shadow::LG_*` / `c.shadow_lg`
- 新增主题时只需在 `theme.rs` 的 `raw()` 增加一组 token，所有视图自动生效

## 迁移进度

已完成 token 化的模块：
- `src/ui.rs`：TitleBar、Tab、标签右键菜单、Sidebar（分组/hover/拖拽调宽）、StatusBar、Splash、移动端导航
- `src/dialogs.rs`：QuickPanel、设置弹窗（General / Terminal / About）、连接 / 选择器 / 确认弹窗
- `src/terminal_view.rs`：终端 padding、滚动条、悬浮工具栏、搜索面板
- `src/manager_views.rs` / `src/tools_views.rs` / `src/sftp_view.rs`：弹窗圆角、阴影、遮罩、标题图标、
  主要间距、边框与字号（其余内部细节继续渐进迁移）

新增 UI 时必须优先复用上述 token；出现第 3 处重复模式时抽取到 `ui/` 或 `hooks/` 对应层。
