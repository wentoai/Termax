//! 设置页 - 终端（配色、字体、回滚、滚动条、ANSI 自定义色）。

use super::*;

pub(crate) fn settings_terminal(s: &State, c: &UiColors) -> El {
    let font_label = if s.settings.font_family.is_empty() {
        s.tr("settings.fontDefault").to_string()
    } else {
        s.settings.font_family.clone()
    };
    let fallback_label = if s.settings.terminal_font_fallback.is_empty() {
        s.tr("settings.fontFallbackNone").to_string()
    } else {
        s.settings.terminal_font_fallback.clone()
    };
    let cursor_label = match s.settings.cursor_style.as_str() {
        "bar" => format!("{}  │", s.tr("settings.cursorBar")),
        "underline" => format!("{}  _", s.tr("settings.cursorUnderline")),
        _ => format!("{}  ▮", s.tr("settings.cursorBlock")),
    };
    let right_click_label = match s.settings.right_click_action.as_str() {
        "copyPaste" => s.tr("settings.rightClickCopyPaste"),
        "none" => s.tr("settings.rightClickNone"),
        _ => s.tr("settings.rightClickPaste"),
    };
    let modifier_label = if s.settings.web_links_modifier == "ctrl" {
        s.tr("settings.modifierCtrl")
    } else {
        s.tr("settings.modifierNone")
    };
    let shell_label = if s.settings.local_shell_path.is_empty() {
        s.tr("common.default").to_string()
    } else {
        s.settings.local_shell_path.clone()
    };
    let scrollbar_label = match s.settings.scrollbar_style.as_str() {
        "visible" => s.tr("settings.scrollbarVisible"),
        "hidden" => s.tr("settings.scrollbarHidden"),
        _ => s.tr("settings.scrollbarAuto"),
    };
    let font_size = s.settings.font_size;

    let font_size_box = el()
        .w(56.0)
        .h(tokens::CONTROL_ICON_LG)
        .center()
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .child(
            text(format!("{:.0}", font_size))
                .key("font-size-value")
                .font(tokens::text_sm())
                .color(c.text),
        );

    let font_size_ctrl = row()
        .gap(tokens::SPACE_0_5)
        .items_center()
        .shrink()
        .child(
            small_soft_button("font-size-dec", "−", c).on_press(|s: &mut State, tx: &mut Tx| {
                s.update_settings(tx, |st| {
                    st.font_size = (st.font_size - 1.0).clamp(10.0, 24.0)
                });
            }),
        )
        .child(font_size_box)
        .child(small_soft_button("font-size-inc", "+", c).on_press(
            |s: &mut State, tx: &mut Tx| {
                s.update_settings(tx, |st| {
                    st.font_size = (st.font_size + 1.0).clamp(10.0, 24.0)
                });
            },
        ));

    col()
        .w_full()
        .gap(tokens::SPACE_4)
        .child(settings_section(
            s.tr("settings.fontFamily").into(),
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .items_center()
                .child(col().grow(1.0).min_w(0.0).child(picker_button(
                    "set-font",
                    font_label,
                    PickerTarget::FontFamily,
                    c,
                )))
                .child(font_size_ctrl),
            c,
        ))
        .child(settings_section(
            s.tr("settings.fallback").into(),
            picker_button(
                "set-font-fallback",
                fallback_label,
                PickerTarget::FontFallback,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.cursorStyle").into(),
            picker_button("set-cursor", cursor_label, PickerTarget::CursorStyle, c),
            c,
        ))
        .child(settings_section(
            s.tr("settings.cursorBlink").into(),
            toggle_select(
                "set-blink",
                yes_no(s, s.settings.cursor_blink),
                s.settings.cursor_blink,
                |st, v| st.cursor_blink = v,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.copyOnSelect").into(),
            toggle_select(
                "set-copy-on-select",
                yes_no(s, s.settings.copy_on_select),
                s.settings.copy_on_select,
                |st, v| st.copy_on_select = v,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.scrollbackLines").into(),
            settings_input_style(
                single_line(&s.settings_scrollback_edit, BODY)
                    .key("settings-scrollback-input")
                    .label(s.tr("settings.scrollbackLines"))
                    .placeholder(s.tr("settings.scrollbackPlaceholder"), c.text_tertiary)
                    .color(c.text)
                    .single_line()
                    .w_full()
                    .on_edit(|s: &mut State| &mut s.settings_scrollback_edit)
                    .on_input_change(|s: &mut State, _| {
                        if let Ok(v) = s.settings_scrollback_edit.text.trim().parse::<u32>() {
                            let clamped = v.clamp(500, 50_000);
                            s.settings.scrollback_lines = clamped;
                            s.settings.save(&s.prefs);
                        }
                    }),
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.scrollbarStyle").into(),
            picker_button(
                "set-scrollbar-style",
                scrollbar_label.into(),
                PickerTarget::ScrollbarStyle,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.rightClickAction").into(),
            picker_button(
                "set-right-click",
                right_click_label.into(),
                PickerTarget::RightClickAction,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.enableWebLinks").into(),
            toggle_select(
                "set-web-links",
                yes_no(s, s.settings.enable_web_links),
                s.settings.enable_web_links,
                |st, v| st.enable_web_links = v,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.webLinksModifier").into(),
            picker_button(
                "set-web-links-mod",
                modifier_label.into(),
                PickerTarget::WebLinksModifier,
                c,
            ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.localShell").into(),
            picker_button("set-local-shell", shell_label, PickerTarget::LocalShell, c),
            c,
        ))
        .child(settings_section(
            s.tr("settings.editorCommand").into(),
            col()
                .w_full()
                .gap(tokens::SPACE_1)
                .child(settings_input_style(
                    single_line(&s.settings_editor_edit, BODY)
                        .key("settings-editor-input")
                        .label(s.tr("settings.editorCommand"))
                        .placeholder(s.tr("settings.editorCommandPlaceholder"), c.text_tertiary)
                        .single_line()
                        .w_full()
                        .on_edit(|s: &mut State| &mut s.settings_editor_edit)
                        .on_input_change(|s: &mut State, _| {
                            s.settings.editor_command =
                                s.settings_editor_edit.text.trim().to_string();
                            s.settings.save(&s.prefs);
                        }),
                    c,
                ))
                .child(
                    text(s.tr("settings.editorCommandHint"))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary)
                        .w_full(),
                ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.downloadPath").into(),
            col()
                .w_full()
                .gap(tokens::SPACE_1)
                .child(settings_input_style(
                    single_line(&s.settings_download_edit, BODY)
                        .key("settings-download-input")
                        .label(s.tr("settings.downloadPath"))
                        .placeholder(s.tr("settings.downloadPathPlaceholder"), c.text_tertiary)
                        .single_line()
                        .w_full()
                        .on_edit(|s: &mut State| &mut s.settings_download_edit)
                        .on_input_change(|s: &mut State, _| {
                            s.settings.download_path =
                                s.settings_download_edit.text.trim().to_string();
                            s.settings.save(&s.prefs);
                        }),
                    c,
                ))
                .child(
                    text(s.tr("settings.downloadPathHint"))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary)
                        .w_full(),
                ),
            c,
        ))
        .child(settings_section(
            s.tr("settings.customColors").into(),
            col()
                .w_full()
                .gap(tokens::SPACE_2)
                .child(
                    text(s.tr("settings.customColorsHint"))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary)
                        .w_full(),
                )
                .child(
                    row()
                        .w_full()
                        .gap(tokens::SPACE_2)
                        .child(custom_color_field(
                            "settings-custom-bg",
                            s.tr("settings.customBg"),
                            "#121314",
                            &s.settings_custom_bg_edit,
                            c,
                            |s| &mut s.settings_custom_bg_edit,
                            apply_custom_bg,
                        ))
                        .child(custom_color_field(
                            "settings-custom-fg",
                            s.tr("settings.customFg"),
                            "#bfbfbf",
                            &s.settings_custom_fg_edit,
                            c,
                            |s| &mut s.settings_custom_fg_edit,
                            apply_custom_fg,
                        )),
                )
                .child(
                    row()
                        .w_full()
                        .gap(tokens::SPACE_2)
                        .child(custom_color_field(
                            "settings-custom-accent",
                            s.tr("settings.customAccent"),
                            "#2f81f7",
                            &s.settings_custom_accent_edit,
                            c,
                            |s| &mut s.settings_custom_accent_edit,
                            apply_custom_accent,
                        ))
                        .child(custom_color_field(
                            "settings-custom-cursor",
                            s.tr("settings.customCursor"),
                            "#2f81f7",
                            &s.settings_custom_cursor_edit,
                            c,
                            |s| &mut s.settings_custom_cursor_edit,
                            apply_custom_cursor,
                        )),
                )
                .child(
                    text(s.tr("settings.customAnsiHint"))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary)
                        .w_full(),
                )
                .child(ansi_grid(s, c)),
            c,
        ))
}

pub(crate) fn ansi_color_field(s: &State, idx: usize, c: &UiColors) -> El {
    let edit = &s.settings_custom_ansi_edits[idx];
    col()
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .gap(tokens::SPACE_0_5)
        .child(
            text(s.tr(ANSI_LABEL_KEYS[idx]).to_string())
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                .color(c.text_tertiary),
        )
        .child(settings_input_style(
            single_line(edit, tokens::text_xs())
                .key(format!("settings-ansi-{idx}"))
                .label(s.tr(ANSI_LABEL_KEYS[idx]))
                .placeholder("#rrggbb", c.text_tertiary)
                .single_line()
                .w_full()
                .px(tokens::SPACE_2)
                .on_edit(move |s: &mut State| &mut s.settings_custom_ansi_edits[idx])
                .on_input_change(move |s: &mut State, _| {
                    let joined: Vec<String> = s
                        .settings_custom_ansi_edits
                        .iter()
                        .map(|e| e.text.trim().to_string())
                        .collect();
                    s.settings.custom_terminal_ansi = joined.join(",");
                    s.settings.save(&s.prefs);
                    s.theme_epoch = s.theme_epoch.wrapping_add(1);
                    s.repaint = s.repaint.wrapping_add(1);
                }),
            c,
        ))
}

pub(crate) fn ansi_grid(s: &State, c: &UiColors) -> El {
    let mut grid = col().w_full().gap(tokens::SPACE_2);
    for row_i in 0..4 {
        let mut r = row().w_full().gap(tokens::SPACE_2);
        for col_i in 0..4 {
            let idx = row_i * 4 + col_i;
            r = r.child(ansi_color_field(s, idx, c));
        }
        grid = grid.child(r);
    }
    grid
}

pub(crate) fn custom_color_field(
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    edit: &TextEdit,
    c: &UiColors,
    edit_key: fn(&mut State) -> &mut TextEdit,
    apply: fn(&mut State, &str),
) -> El {
    col()
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .gap(tokens::SPACE_1)
        .child(
            text(label.to_string())
                .font(tokens::text_xs())
                .color(c.text_secondary),
        )
        .child(settings_input_style(
            single_line(edit, BODY)
                .key(key)
                .label(label.to_string())
                .placeholder(placeholder.to_string(), c.text_tertiary)
                .single_line()
                .w_full()
                .on_edit(edit_key)
                .on_input_change(move |s: &mut State, _| {
                    let value = edit_key(s).text.trim().to_string();
                    apply(s, &value);
                    s.settings.save(&s.prefs);
                    s.theme_epoch = s.theme_epoch.wrapping_add(1);
                    s.repaint = s.repaint.wrapping_add(1);
                }),
            c,
        ))
}

pub(crate) fn apply_custom_bg(s: &mut State, v: &str) {
    s.settings.custom_terminal_bg = v.to_string();
}
pub(crate) fn apply_custom_fg(s: &mut State, v: &str) {
    s.settings.custom_terminal_fg = v.to_string();
}
pub(crate) fn apply_custom_accent(s: &mut State, v: &str) {
    s.settings.custom_terminal_accent = v.to_string();
}
pub(crate) fn apply_custom_cursor(s: &mut State, v: &str) {
    s.settings.custom_terminal_cursor = v.to_string();
}
