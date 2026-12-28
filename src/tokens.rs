//! 设计令牌（Design Tokens）
//!
//! 对齐原版设计 token：
//! - 颜色 / 阴影颜色：`theme::UiColors`
//! - 间距、圆角、字号、图标尺寸、控件高度、布局尺寸：本模块
//!
//! 约定：视图代码不直接写尺寸魔法数字，统一引用 `tokens::*` 与 `c.*` 颜色 token，
//! 便于全局调整视觉规范和后续主题扩展。

use rune::TextStyle;
use rune::tok::type_::{BODY, LABEL, TITLE};

// ── 间距（--tx-space-*） ────────────────────────────────────────────────
pub const SPACE_1: f32 = 4.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_5: f32 = 20.0;
pub const SPACE_6: f32 = 24.0;
/// 额外细分间距（原版 2px / 6px / 10px / 14px 等常用值）
pub const SPACE_0_5: f32 = 2.0;
pub const SPACE_1_5: f32 = 6.0;
pub const SPACE_2_5: f32 = 10.0;
pub const SPACE_3_5: f32 = 14.0;

// ── 圆角（--tx-radius-*） ───────────────────────────────────────────────
pub const RADIUS_XS: f32 = 2.0;
pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 6.0;
pub const RADIUS_LG: f32 = 8.0;
pub const RADIUS_XL: f32 = 10.0;

// ── 字号（--tx-font-size-*） ────────────────────────────────────────────
pub const FONT_XS: f32 = 11.0;
pub const FONT_SM: f32 = 12.0;
pub const FONT_BASE: f32 = 13.0;
pub const FONT_LG: f32 = 14.0;
pub const FONT_XL: f32 = 16.0;
pub const FONT_2XL: f32 = 18.0;
pub const FONT_HERO: f32 = 20.0;

pub const WEIGHT_REGULAR: f32 = 400.0;
pub const WEIGHT_MEDIUM: f32 = 500.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;
pub const WEIGHT_BOLD: f32 = 700.0;

pub fn text(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}
pub fn text_xs() -> TextStyle {
    text(FONT_XS, WEIGHT_REGULAR)
}
pub fn text_sm() -> TextStyle {
    text(FONT_SM, WEIGHT_REGULAR)
}
pub fn text_sm_medium() -> TextStyle {
    text(FONT_SM, WEIGHT_MEDIUM)
}
pub fn text_xs_semibold() -> TextStyle {
    text(FONT_XS, WEIGHT_SEMIBOLD)
}
/// 原版设置 Section 标签：12px / 600
pub fn section_label() -> TextStyle {
    text(FONT_SM, WEIGHT_SEMIBOLD)
}
/// 原版 Input / SelectTrigger 文本：text-sm（14px）
pub fn control_text() -> TextStyle {
    text(FONT_LG, WEIGHT_REGULAR)
}
pub fn mono(size: f32, line_height: f32) -> TextStyle {
    TextStyle::new(size, WEIGHT_REGULAR).mono().lh(line_height)
}

// ── 图标尺寸 ────────────────────────────────────────────────────────────
pub const ICON_2XS: f32 = 10.0;
pub const ICON_XS: f32 = 12.0;
pub const ICON_13: f32 = 13.0;
pub const ICON_SM: f32 = 14.0;
pub const ICON_MD: f32 = 15.0;
pub const ICON_DEFAULT: f32 = 16.0;
pub const ICON_NAV: f32 = 17.0;
pub const ICON_BUTTON: f32 = 18.0;
pub const ICON_TITLE: f32 = 20.0;
pub const ICON_ACTION: f32 = 22.0;
pub const ICON_EMPTY: f32 = 36.0;

/// 细线边框宽度
pub const HAIRLINE: f32 = 1.0;
/// 状态圆点 / 选中圆点
pub const CHECKBOX_DOT: f32 = 6.0;
pub const CHECKBOX_RADIUS: f32 = 3.0;
pub const MONITOR_DOT: f32 = 5.0;
pub const MONITOR_DOT_RADIUS: f32 = 2.5;

// ── 控件尺寸（对齐原版 button.tsx / input.tsx / select.tsx） ─────────────
pub const CONTROL_XS: f32 = 24.0;
pub const CONTROL_SM: f32 = 28.0;
pub const CONTROL_MD: f32 = 32.0;
pub const CONTROL_LG: f32 = 36.0; // h-9：Input / Select / Settings 按钮
pub const CONTROL_ICON_SM: f32 = 28.0; // size="icon-sm" h-7 w-7
pub const CONTROL_ICON: f32 = 32.0; // size="icon" h-8 w-8
pub const CONTROL_ICON_LG: f32 = 36.0;

// ── 布局尺寸（对齐原版 TitleBar / Sidebar / StatusBar / Splash） ───────────
pub const TITLEBAR_H: f32 = 32.0;
pub const TAB_H: f32 = 28.0;
pub const STATUS_H: f32 = 26.0;
pub const SIDEBAR_W: f32 = 220.0;
pub const SIDEBAR_INSET: f32 = 8.0;
pub const SIDEBAR_HEADER_H: f32 = 33.0;
pub const SPLITTER: f32 = 4.0;
pub const MOBILE_HEADER_H: f32 = 42.0;
pub const MOBILE_NAV_H: f32 = 52.0;
pub const MOBILE_NAV_BUTTON_H: f32 = 38.0;

// ── 弹窗尺寸 ────────────────────────────────────────────────────────────
pub const SETTINGS_W: f32 = 620.0;
pub const SETTINGS_H: f32 = 560.0;
pub const SETTINGS_NAV_W: f32 = 160.0;
pub const QUICK_PANEL_W: f32 = 380.0;
pub const QUICK_PANEL_MAX_H: f32 = 432.0; // 60vh @ 720p
pub const QUICK_PANEL_TOP: f32 = 48.0;
pub const CONN_DIALOG_W: f32 = 420.0;
pub const PICKER_W: f32 = 440.0;
pub const PICKER_H: f32 = 460.0;
pub const CONFIRM_W: f32 = 360.0;
pub const MOBILE_DIALOG_W: f32 = 340.0;

// ── 终端（对齐原版 xterm.css / settings 默认值） ─────────────────────────
pub const TERMINAL_PAD: f32 = 6.0;
pub const TERMINAL_SCROLLBAR_W: f32 = 4.0;
pub const TERMINAL_SCROLLBAR_SLOT: f32 = 8.0;
pub const TERMINAL_TOOLBAR_W: f32 = 240.0;
pub const SEARCH_BAR_H: f32 = 38.0;
pub const SEARCH_INPUT_H: f32 = 30.0;

// ── 阴影偏移 / 模糊（颜色 token 在 `UiColors::shadow_*`） ─────────────────
pub mod shadow {
    /// --tx-shadow-sm: 0 1px 2px
    pub const SM_Y: f32 = 1.0;
    pub const SM_BLUR: f32 = 2.0;
    /// --tx-shadow-md: 0 4px 12px
    pub const MD_Y: f32 = 4.0;
    pub const MD_BLUR: f32 = 12.0;
    /// --tx-shadow-lg: 0 8px 24px
    pub const LG_Y: f32 = 8.0;
    pub const LG_BLUR: f32 = 24.0;
    /// 原版 Sidebar: 0 4px 20px rgba(0,0,0,0.18)
    pub const SIDEBAR_Y: f32 = 4.0;
    pub const SIDEBAR_BLUR: f32 = 20.0;
    pub const SIDEBAR_ALPHA: f32 = 0.18;
    /// 原版 QuickPanel: 0 2px 10px rgba(0,0,0,0.12)
    pub const QUICK_Y: f32 = 2.0;
    pub const QUICK_BLUR: f32 = 10.0;
    pub const QUICK_ALPHA: f32 = 0.12;
    /// 原版终端悬浮工具栏: 0 2px 8px rgba(0,0,0,0.12)
    pub const TOOLBAR_Y: f32 = 2.0;
    pub const TOOLBAR_BLUR: f32 = 8.0;
    pub const TOOLBAR_ALPHA: f32 = 0.12;
}

// ── 常用派生 token ──────────────────────────────────────────────────────
/// 标题栏图标按钮尺寸（icon-sm：28×28）
pub const ICON_BUTTON_SIZE: f32 = CONTROL_ICON_SM;
/// 小号 button 文本（text-xs / font-medium）
pub fn button_text() -> TextStyle {
    text(FONT_SM, WEIGHT_MEDIUM)
}
/// 原版按钮默认字体（size default 也是 text-xs font-medium）
pub fn button_style() -> TextStyle {
    button_text()
}
/// `tok::type_` 快捷引用，供需要框架字体档位的场景复用
pub fn type_body() -> TextStyle {
    BODY
}
pub fn type_label() -> TextStyle {
    LABEL
}
pub fn type_title() -> TextStyle {
    TITLE
}
