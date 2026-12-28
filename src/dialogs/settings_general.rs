//! 设置页 - 通用（语言、字体、主题、更新行为等）。

use super::*;

pub(crate) fn settings_general(s: &State, c: &UiColors) -> El {
    let locale_label = if s.settings.locale == "en-US" {
        "English"
    } else {
        "中文"
    };
    let ui_font_label = if s.settings.ui_font_family.is_empty() {
        s.tr("settings.uiFontDefault").to_string()
    } else {
        s.settings.ui_font_family.clone()
    };
    let app_theme_label = match s.settings.app_theme.as_str() {
        "system" => s.tr("settings.themeSystem"),
        "light" => s.tr("settings.themeLight"),
        _ => s.tr("settings.themeDark"),
    };
    let dark_theme_name = crate::theme::THEMES
        .iter()
        .find(|(id, _)| *id == s.settings.terminal_theme_dark)
        .map(|(_, name)| *name)
        .unwrap_or("Termax");
    let light_theme_name = crate::theme::THEMES
        .iter()
        .find(|(id, _)| *id == s.settings.terminal_theme_light)
        .map(|(_, name)| *name)
        .unwrap_or("Termax");

    col()
        .w_full()
        .gap(tokens::SPACE_5)
        .child(settings_section(
            s.tr("settings.language").into(),
            picker_button("set-locale", locale_label.into(), PickerTarget::Locale, c),
            c,
        ))
        .child(settings_section(
            s.tr("settings.theme").into(),
            col()
                .w_full()
                .gap(tokens::SPACE_2_5)
                .child(picker_button(
                    "set-app-theme",
                    app_theme_label.into(),
                    PickerTarget::AppTheme,
                    c,
                ))
                .child(
                    row()
                        .w_full()
                        .gap(tokens::SPACE_2)
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(tokens::SPACE_1)
                                .child(
                                    text(s.tr("settings.darkTerminalTheme"))
                                        .font(tokens::text_xs())
                                        .color(c.text_tertiary),
                                )
                                .child(picker_button(
                                    "set-theme-dark",
                                    dark_theme_name.into(),
                                    PickerTarget::TerminalThemeDark,
                                    c,
                                )),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(tokens::SPACE_1)
                                .child(
                                    text(s.tr("settings.lightTerminalTheme"))
                                        .font(tokens::text_xs())
                                        .color(c.text_tertiary),
                                )
                                .child(picker_button(
                                    "set-theme-light",
                                    light_theme_name.into(),
                                    PickerTarget::TerminalThemeLight,
                                    c,
                                )),
                        ),
                ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.uiFont").into(),
            picker_button("set-ui-font", ui_font_label, PickerTarget::UiFont, c),
            c,
        ))
        .child(settings_section(
            s.tr("settings.rememberWindowSize").into(),
            toggle_select(
                "set-remember",
                yes_no(s, s.settings.remember_window_size),
                s.settings.remember_window_size,
                |st, v| st.remember_window_size = v,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.confirmTabClose").into(),
            toggle_select(
                "set-confirm-close",
                yes_no(s, s.settings.confirm_tab_close),
                s.settings.confirm_tab_close,
                |st, v| st.confirm_tab_close = v,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.debugMode").into(),
            toggle_select(
                "set-debug",
                yes_no(s, s.settings.debug_mode),
                s.settings.debug_mode,
                |st, v| st.debug_mode = v,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.autoCheckUpdate").into(),
            toggle_select(
                "set-auto-update",
                yes_no(s, s.settings.auto_check_update),
                s.settings.auto_check_update,
                |st, v| st.auto_check_update = v,
                c,
            ),
            c,
        ))
}

pub(crate) fn small_soft_button(key: &'static str, label: &'static str, c: &UiColors) -> El {
    el().key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .cursor(Cursor::Pointer)
        .size(tokens::CONTROL_ICON_LG, tokens::CONTROL_ICON_LG)
        .center()
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .hover_fill(c.bg_hover)
        .press_fill(c.bg_active)
        .child(
            text(label.to_string())
                .font(tokens::text_sm())
                .color(c.text),
        )
}
