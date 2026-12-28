//! 通用界面控件：按钮、图标按钮、选择芯片与连接状态点。

use super::*;

/// 通用按钮（对齐原版 `components/ui/button.tsx` 的 default / outline 变体）
pub fn ui_button(key: impl Into<String>, label: &str, primary: bool, c: &UiColors) -> El {
    let fill = if primary { c.accent } else { c.bg_surface };
    let ink = if primary { Color::WHITE } else { c.text };
    el().key(key.into())
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .no_window_drag()
        .cursor(Cursor::Pointer)
        .h(tokens::CONTROL_MD)
        .px(tokens::SPACE_4)
        .center()
        .radius(tokens::RADIUS_MD)
        .fill(fill)
        .border(
            tokens::HAIRLINE,
            if primary {
                Color::TRANSPARENT
            } else {
                c.border
            },
        )
        .hover_fill(if primary { c.accent_hover } else { c.bg_hover })
        .press_fill(if primary { c.accent } else { c.bg_active })
        .focus_border(c.border_focus)
        .child(text(label).font(tokens::text_sm_medium()).color(ink))
}

/// 弹窗标题行：Solar 图标 + 标题文本（对齐原版 ConnectionManager 等弹窗标题）
pub fn dialog_title(glyph: &'static rune::Icon, label: impl Into<String>, c: &UiColors) -> El {
    row()
        .items_center()
        .gap(tokens::SPACE_2)
        .child(icon(glyph, tokens::ICON_BUTTON).color(c.accent))
        .child(text(label.into()).font(TITLE).color(c.text))
}

/// 图标按钮（原版 `Button variant="ghost" size="icon-sm"`：28×28，圆角 4，18px Solar 图标）
pub fn icon_btn(
    key: impl Into<String>,
    glyph: &'static rune::Icon,
    tip: &str,
    active: bool,
    c: &UiColors,
) -> El {
    let ink = if active {
        Color::WHITE
    } else {
        c.text_tertiary
    };
    el().key(key.into())
        .role("button")
        .label(tip.to_string())
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .no_window_drag()
        .cursor(Cursor::Pointer)
        .size(tokens::ICON_BUTTON_SIZE, tokens::ICON_BUTTON_SIZE)
        .center()
        .radius(tokens::RADIUS_SM)
        .fill(if active { c.accent } else { Color::TRANSPARENT })
        .hover_fill(if active { c.accent_hover } else { c.bg_hover })
        .press_fill(if active { c.accent } else { c.bg_active })
        .focus_border(c.border_focus)
        .hover_group()
        .child(
            icon(glyph, tokens::ICON_BUTTON)
                .color(ink)
                .group_color(if active { Color::WHITE } else { c.text }),
        )
}

/// 小型选项按钮（用于设置页三态/布尔切换）
/// 选项芯片按钮（原版认证方式/代理类型按钮：h-8 px-3 text-xs font-medium rounded-md border）
pub fn choice_button(key: String, label: String, selected: bool, c: &UiColors) -> El {
    el().key(key)
        .role("button")
        .label(label.clone())
        .checked(selected)
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .h(tokens::CONTROL_MD)
        .px(tokens::SPACE_3)
        .center()
        .radius(tokens::RADIUS_MD)
        .fill(if selected {
            c.accent_muted
        } else {
            Color::TRANSPARENT
        })
        .border(tokens::HAIRLINE, if selected { c.accent } else { c.border })
        .hover_fill(if selected { c.accent_muted } else { c.bg_hover })
        .child(
            text(label)
                .font(tokens::text_sm_medium())
                .color(if selected { c.accent } else { c.text_secondary }),
        )
}

pub fn status_dot(status: ConnStatus, c: &UiColors) -> El {
    let color = match status {
        ConnStatus::Connecting => c.yellow,
        ConnStatus::Connected => c.green,
        ConnStatus::Disconnected => c.red,
    };
    let dot = el()
        .size(tokens::CHECKBOX_DOT, tokens::CHECKBOX_DOT)
        .radius(3.0)
        .fill(color);
    if status == ConnStatus::Connected {
        dot.shadow(0.0, 4.0, c.green.alpha(0.75))
    } else {
        dot
    }
}
