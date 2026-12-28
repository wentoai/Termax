//! 设置弹窗外壳：导航、内容路由、保存/关闭与拖拽缩放。

use super::*;

pub fn settings_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_settings = false;
        s.picker = None;
        s.focus_active_terminal(tx);
        tx.instant();
    };
    let save_only = |s: &mut State, tx: &mut Tx| {
        s.settings.save(&s.prefs);
        tx.instant();
    };
    let save_close = |s: &mut State, tx: &mut Tx| {
        s.settings.save(&s.prefs);
        s.show_settings = false;
        s.picker = None;
        s.focus_active_terminal(tx);
        tx.instant();
    };
    let content: El = match s.settings_tab {
        SettingsTab::General => settings_general(s, c),
        SettingsTab::Terminal => settings_terminal(s, c),
        SettingsTab::About => settings_about(s, c),
    };

    let header = modal_drag_header(
        ModalKind::Settings,
        row()
            .w_full()
            .px(tokens::SPACE_6)
            .pt(tokens::SPACE_5)
            .gap(tokens::SPACE_2)
            .items_center()
            .child(icon(&icons::SETTINGS_LINEAR, 20.0).color(c.accent))
            .child(
                text(s.tr("settings.title"))
                    .font(tokens::text(tokens::FONT_XL, tokens::WEIGHT_SEMIBOLD))
                    .color(c.text),
            ),
    );

    let bottom_bar = row()
        .w_full()
        .px(tokens::SPACE_4)
        .py(tokens::SPACE_3)
        .gap(tokens::SPACE_2)
        .justify_end()
        .items_center()
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
        .child(ui_button("settings-cancel", s.tr("common.cancel"), false, c).on_press(close))
        .child(ui_button("settings-apply", s.tr("common.confirm"), false, c).on_press(save_only))
        .child(ui_button("settings-save", s.tr("common.save"), true, c).on_press(save_close));

    let dialog = if s.mobile {
        let tab_btn = |tab: SettingsTab, key: &'static str, label: &str, c: &UiColors| {
            let selected = s.settings_tab == tab;
            choice_button(key.to_string(), label.to_string(), selected, c).on_press(
                move |s: &mut State, tx: &mut Tx| {
                    s.settings_tab = tab;
                    tx.instant();
                },
            )
        };
        col()
            .key("settings-dialog")
            .role("dialog")
            .label(s.tr("settings.title"))
            .w(350.0)
            .h(tokens::SETTINGS_H)
            .radius(tokens::RADIUS_LG)
            .fill(c.bg_elevated)
            .border(tokens::HAIRLINE, c.border)
            .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
            .modal_tx(true, close)
            .on_escape(close)
            .child(header.clone())
            .child(
                row()
                    .w_full()
                    .px(tokens::SPACE_4)
                    .pt(tokens::SPACE_3_5)
                    .gap(tokens::SPACE_1)
                    .child(tab_btn(
                        SettingsTab::General,
                        "settings-tab-general",
                        s.tr("settings.tabGeneral"),
                        c,
                    ))
                    .child(tab_btn(
                        SettingsTab::Terminal,
                        "settings-tab-terminal",
                        s.tr("settings.tabTerminal"),
                        c,
                    ))
                    .child(tab_btn(
                        SettingsTab::About,
                        "settings-tab-about",
                        s.tr("settings.tabAbout"),
                        c,
                    )),
            )
            .child(
                col()
                    .key("settings-scroll")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .px(tokens::SPACE_4)
                    .pt(tokens::SPACE_3)
                    .pb(tokens::SPACE_2)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(content),
            )
            .child(bottom_bar)
    } else {
        // 原版 SettingsDialog 布局：620×560，左侧 160px 分类导航 + 1px 分隔线 + 右侧内容 + 底部按钮栏
        let nav_btn = |tab: SettingsTab,
                       key: &'static str,
                       glyph: &'static rune::Icon,
                       label: &str,
                       c: &UiColors| {
            let selected = s.settings_tab == tab;
            row()
                .key(key)
                .role("button")
                .label(label.to_string())
                .focusable(true)
                .press_on_return()
                .focus_on_press()
                .cursor(Cursor::Pointer)
                .w_full()
                .h(tokens::CONTROL_LG)
                .px(tokens::SPACE_2_5)
                .gap(tokens::SPACE_2)
                .items_center()
                .radius(tokens::RADIUS_MD)
                .fill(if selected {
                    c.accent_muted
                } else {
                    Color::TRANSPARENT
                })
                .hover_fill(c.bg_hover)
                .hover_group()
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.settings_tab = tab;
                    tx.instant();
                })
                .child(
                    icon(glyph, 17.0)
                        .color(if selected { c.accent } else { c.text_secondary })
                        .group_color(c.text),
                )
                .child(
                    text(label.to_string())
                        .font(tokens::text(
                            tokens::FONT_BASE,
                            if selected {
                                tokens::WEIGHT_MEDIUM
                            } else {
                                tokens::WEIGHT_REGULAR
                            },
                        ))
                        .color(if selected { c.accent } else { c.text_secondary })
                        .group_color(c.text),
                )
        };
        let nav = col()
            .w(tokens::SETTINGS_NAV_W)
            .gap(tokens::SPACE_0_5)
            .px(tokens::SPACE_2)
            .shrink()
            .child(nav_btn(
                SettingsTab::General,
                "settings-tab-general",
                &icons::SETTINGS_LINEAR,
                s.tr("settings.tabGeneral"),
                c,
            ))
            .child(nav_btn(
                SettingsTab::Terminal,
                "settings-tab-terminal",
                &icons::CODE_SQUARE_LINEAR,
                s.tr("settings.tabTerminal"),
                c,
            ))
            .child(nav_btn(
                SettingsTab::About,
                "settings-tab-about",
                &icons::INFO_CIRCLE_LINEAR,
                s.tr("settings.tabAbout"),
                c,
            ));
        col()
            .key("settings-dialog")
            .role("dialog")
            .label(s.tr("settings.title"))
            .w(tokens::SETTINGS_W)
            .h(tokens::SETTINGS_H)
            .radius(tokens::RADIUS_LG)
            .fill(c.bg_elevated)
            .border(tokens::HAIRLINE, c.border)
            .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
            .modal_tx(true, close)
            .on_escape(close)
            .child(header)
            .child(
                row()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .pt(tokens::SPACE_4)
                    .child(nav)
                    .child(el().w(1.0).fill(c.border).mx(8.0))
                    .child(
                        col()
                            .key("settings-scroll")
                            .grow(1.0)
                            .min_w(0.0)
                            .min_h(0.0)
                            .pr(tokens::SPACE_5)
                            .pb(tokens::SPACE_3)
                            .pl(tokens::SPACE_3)
                            .scroll(ScrollSpec {
                                stick_bottom: false,
                            })
                            .child(content),
                    ),
            )
            .child(bottom_bar)
    };

    modal_shell(
        s,
        c,
        ModalKind::Settings,
        "settings-overlay",
        dialog,
        350.0,
        tokens::SETTINGS_H,
    )
}
