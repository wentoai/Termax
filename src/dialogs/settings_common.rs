//! 设置弹窗共享辅助：ANSI 标签表、输入框样式与区块包装。

use super::*;

// ── 设置弹窗 ──

pub(crate) const ANSI_LABEL_KEYS: [&str; 16] = [
    "settings.ansiBlack",
    "settings.ansiRed",
    "settings.ansiGreen",
    "settings.ansiYellow",
    "settings.ansiBlue",
    "settings.ansiMagenta",
    "settings.ansiCyan",
    "settings.ansiWhite",
    "settings.ansiBrightBlack",
    "settings.ansiBrightRed",
    "settings.ansiBrightGreen",
    "settings.ansiBrightYellow",
    "settings.ansiBrightBlue",
    "settings.ansiBrightMagenta",
    "settings.ansiBrightCyan",
    "settings.ansiBrightWhite",
];

/// 将持久化的 16 色 ANSI 字符串拆分为 16 个输入框编辑状态
pub fn custom_ansi_edits(raw: &str) -> Vec<TextEdit> {
    let parts: Vec<&str> = raw.split(',').collect();
    (0..16)
        .map(|i| TextEdit::new(parts.get(i).map(|s| s.trim()).unwrap_or("").to_string()))
        .collect()
}

pub(crate) fn settings_section(label: String, child: El, c: &UiColors) -> El {
    col()
        .w_full()
        .gap(tokens::SPACE_2)
        .child(
            text(label.to_uppercase())
                .font(tokens::section_label())
                .color(c.text_secondary),
        )
        .child(child)
}

/// 原版 `SelectTrigger` / `Input` 视觉：h-9、bg-surface、rounded-md、无边框
pub(crate) fn select_surface(key: &'static str, label: String, c: &UiColors) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .cursor(Cursor::Pointer)
        .w_full()
        .h(tokens::CONTROL_LG)
        .px(tokens::SPACE_3)
        .py(tokens::SPACE_2)
        .gap(tokens::SPACE_2)
        .items_center()
        .justify_between()
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .hover_fill(c.bg_hover)
        .focus_fill(c.bg_hover)
        .focus_border(c.border_focus)
        .hover_group()
        .child(
            text(label)
                .font(tokens::control_text())
                .color(c.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .child(icon(&icons::ALT_ARROW_DOWN_LINEAR, tokens::ICON_DEFAULT).color(c.text_tertiary))
}

pub(crate) fn picker_button(
    key: &'static str,
    label: String,
    target: PickerTarget,
    c: &UiColors,
) -> El {
    select_surface(key, label, c).on_press(move |s: &mut State, tx: &mut Tx| {
        s.open_picker_for(target);
        tx.instant();
    })
}

pub(crate) fn toggle_select(
    key: &'static str,
    label: String,
    value: bool,
    apply: fn(&mut crate::prefs::AppSettings, bool),
    c: &UiColors,
) -> El {
    select_surface(key, label, c).on_press(move |s: &mut State, tx: &mut Tx| {
        s.update_settings(tx, |st| apply(st, !value));
    })
}

pub(crate) fn yes_no(s: &State, value: bool) -> String {
    if value {
        s.tr("common.yes").to_string()
    } else {
        s.tr("common.no").to_string()
    }
}

pub(crate) fn settings_input_style(field: El, c: &UiColors) -> El {
    field
        .h(tokens::CONTROL_LG)
        .px(tokens::SPACE_3)
        .py(tokens::SPACE_1)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .border(tokens::HAIRLINE, Color::TRANSPARENT)
        .focus_border(c.border_focus)
        .color(c.text)
        .shadow(tokens::shadow::SM_Y, tokens::shadow::SM_BLUR, c.shadow_sm)
}
