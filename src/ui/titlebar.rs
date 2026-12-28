//! 桌面 32px 标题栏：窗口控制、集成标签页、工具栏与标签拖拽。

use super::*;

// ── 桌面标题栏（32px，严格对齐原版 TitleBar.tsx）────────────────────────────

pub(crate) fn title_bar_separator(c: &UiColors) -> El {
    el().w(tokens::HAIRLINE)
        .h(18.0)
        .mx(tokens::SPACE_1)
        .fill(c.border)
}

pub(crate) fn menu_btn(
    key: &'static str,
    glyph: &'static rune::Icon,
    label: &str,
    c: &UiColors,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .no_window_drag()
        .cursor(Cursor::Pointer)
        .w_full()
        .h(tokens::CONTROL_SM)
        .px(tokens::SPACE_2_5)
        .gap(tokens::SPACE_2)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .hover_fill(c.bg_hover)
        .hover_group()
        .child(
            icon(glyph, tokens::ICON_MD)
                .color(c.text_tertiary)
                .group_color(c.text),
        )
        .child(
            text(label.to_string())
                .font(tokens::text_sm())
                .color(c.text),
        )
}

pub(crate) fn title_tab(s: &State, i: usize, c: &UiColors) -> El {
    let tab = &s.tabs[i];
    let active = i == s.active;
    let id_click = tab.id.clone();
    let id_close = tab.id.clone();
    let layout_id = tab.id.clone();
    let drag_id = tab.id.clone();
    let id_menu = tab.id.clone();
    let selecting = s.broadcast_selecting;
    let targeted = s.broadcast_targets.contains(&tab.id);
    let fill = if active {
        c.bg_base
    } else if selecting && targeted {
        c.bg_hover
    } else {
        Color::TRANSPARENT
    };
    let title_color = if active || selecting && targeted {
        c.text
    } else {
        c.text_tertiary
    };
    let weight = if active { 500.0 } else { 400.0 };

    let indicator = if selecting {
        if targeted {
            el().size(tokens::ICON_SM, tokens::ICON_SM)
                .radius(7.0)
                .fill(c.accent)
                .center()
                .child(icon(&icons::CHECK_CIRCLE_BROKEN, tokens::ICON_2XS).color(Color::WHITE))
        } else {
            el().size(tokens::ICON_SM, tokens::ICON_SM)
                .radius(7.0)
                .fill(Color::TRANSPARENT)
                .border(1.5, c.border_default)
        }
    } else {
        status_dot(tab.status, c)
    };

    let mut tab_el = row()
        .key(format!("tab-{}", tab.id))
        .role("tab")
        .label(tab.title.clone())
        .focusable(true)
        .focus_on_press()
        .press_on_return()
        .no_window_drag()
        .cursor(Cursor::Grab)
        .h(tokens::CONTROL_SM)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_0_5)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(fill)
        .hover_fill(if active { c.bg_base } else { c.bg_hover })
        .hover_group()
        .on_layout_tx(move |s: &mut State, rect: [f32; 4], _tx: &mut Tx| {
            s.tab_rects.borrow_mut().insert(layout_id.clone(), rect);
        })
        .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| {
            let x = d.window_point()[0];
            match d.phase {
                rune::Phase::Down | rune::Phase::Move => {
                    if s.update_tab_drag(&drag_id, x) {
                        tx.instant();
                    }
                }
                rune::Phase::Up => {
                    if d.cancelled() {
                        s.cancel_tab_drag();
                    } else {
                        s.finish_tab_drag(&drag_id, x);
                    }
                    tx.instant();
                }
            }
        })
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if s.broadcast_selecting {
                s.toggle_broadcast_target(&id_click);
                tx.instant();
                return;
            }
            if let Some(idx) = s.tab_index(&id_click) {
                s.active = idx;
                if let Some(split) = &mut s.split
                    && id_click != split.left_tab_id
                    && id_click != split.right_tab_id
                {
                    split.right_tab_id = id_click.clone();
                }
            }
            s.sftp = None;
            s.focus_active_terminal(tx);
            tx.instant();
        })
        .on_secondary_press(
            move |s: &mut State, press: rune::PointerPress, tx: &mut Tx| {
                s.open_tab_menu(&id_menu, press.x, press.y);
                tx.instant();
            },
        )
        .child(indicator)
        .child(
            text(tab.title.clone())
                .font(tokens::text(tokens::FONT_SM, weight))
                .color(title_color)
                .group_color(c.text)
                .min_w(0.0)
                .truncate(),
        )
        .child(
            el().key(format!("tab-close-{}", tab.id))
                .role("button")
                .label(format!("{} {}", s.tr("common.close"), tab.title))
                .focusable(true)
                .cursor(Cursor::Pointer)
                .size(tokens::ICON_DEFAULT, tokens::ICON_DEFAULT)
                .center()
                .radius(2.0)
                .fill(Color::TRANSPARENT)
                .hover_fill(c.bg_active)
                .group_opacity(0.0, 1.0)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.request_close_tab(&id_close, tx);
                })
                .child(icon(&icons::CLOSE_SQUARE_OUTLINE, tokens::ICON_XS).color(c.text_tertiary)),
        );
    if s.broadcast_active && targeted {
        tab_el = tab_el.border_sides([0.0, 0.0, 2.0, 0.0], c.accent);
    }
    tab_el
}

pub(crate) fn title_bar_tabs(s: &State, c: &UiColors) -> El {
    if s.tabs.is_empty() {
        return el().grow(1.0);
    }
    let mut strip = row().items_center().gap(tokens::HAIRLINE).h_full();
    for (i, _tab) in s.tabs.iter().enumerate() {
        if s.tab_drag.as_ref().is_some_and(|d| d.target_gap == i) {
            strip = strip.child(
                el().key(format!("tab-drop-{i}"))
                    .w(2.0)
                    .h(20.0)
                    .radius(1.0)
                    .fill(c.accent),
            );
        }
        strip = strip.child(title_tab(s, i, c));
    }
    if s.tab_drag
        .as_ref()
        .is_some_and(|d| d.target_gap == s.tabs.len())
    {
        strip = strip.child(
            el().key("tab-drop-end")
                .w(2.0)
                .h(20.0)
                .radius(1.0)
                .fill(c.accent),
        );
    }
    row()
        .items_center()
        .h_full()
        .grow(1.0)
        .min_w(0.0)
        .gap(tokens::HAIRLINE)
        .child(el().h_full().grow(1.0).min_w(0.0).scroll_x().child(strip))
}

/// 顶部标题栏（`Titlebar::new(32.0).controls(false)`，自绘窗口按钮以 1:1 对齐原版）
pub fn header_bar(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    let is_maximized = cx.is_maximized();
    let tabs_el = title_bar_tabs(s, c);

    // LEFT: 侧栏切换 + 新建连接
    let sidebar_tip = s.tr("titleBar.toggleSidebar");
    let toggle_sidebar = icon_btn(
        "btn-sidebar-toggle",
        if s.sidebar_open {
            &icons::SIDEBAR_MINIMALISTIC_LINEAR
        } else {
            &icons::SIDEBAR_MINIMALISTIC_OUTLINE
        },
        sidebar_tip,
        false,
        c,
    )
    .on_press(|s: &mut State, tx: &mut Tx| {
        s.sidebar_open = !s.sidebar_open;
        s.show_split_menu = false;
        tx.instant();
    });
    let new_conn = icon_btn(
        "btn-new-ssh",
        &icons::ADD_SQUARE_OUTLINE,
        s.tr("titleBar.newConnection"),
        false,
        c,
    )
    .on_press(|s: &mut State, tx: &mut Tx| {
        s.show_quick = true;
        s.quick_search = TextEdit::new("");
        s.show_form = false;
        s.show_settings = false;
        s.picker = None;
        s.show_split_menu = false;
        tx.instant();
    });
    let left = row()
        .items_center()
        .h_full()
        .gap(tokens::HAIRLINE)
        .child(toggle_sidebar)
        .child(new_conn);

    // RIGHT: SFTP / 分屏 / 广播 / 分隔线 / 主题 / 凭证 / 设置 / 分隔线 / 窗口控制
    let mut right = row().items_center().h_full().gap(tokens::HAIRLINE);

    let sftp_config = s
        .active_tab()
        .filter(|t| t.status == ConnStatus::Connected)
        .and_then(|t| t.config.clone());
    let mut sftp_btn = icon_btn(
        "btn-sftp",
        &icons::FOLDER_WITH_FILES_LINEAR,
        s.tr("titleBar.sftpBrowser"),
        false,
        c,
    );
    if let Some(cfg) = sftp_config {
        sftp_btn = sftp_btn.on_press(move |s: &mut State, tx: &mut Tx| {
            s.show_split_menu = false;
            s.open_sftp(cfg.clone());
            tx.instant();
        });
    }
    right = right.child(sftp_btn);

    if s.active_tab().is_some() {
        let split_icon = if s.split.is_some() {
            &icons::MINIMIZE_SQUARE_LINEAR
        } else {
            &icons::MIRROR_RIGHT_OUTLINE
        };
        let split_tip = if s.split.is_some() {
            s.tr("titleBar.closeSplit")
        } else {
            s.tr("titleBar.splitTerminal")
        };
        let split_btn = icon_btn("btn-split-menu", split_icon, split_tip, false, c).on_press(
            |s: &mut State, tx: &mut Tx| {
                s.show_split_menu = !s.show_split_menu;
                tx.instant();
            },
        );
        let mut wrap = row().items_center().h_full().child(split_btn);
        if s.show_split_menu {
            let mut menu = col()
                .key("split-menu")
                .absolute(0.0, 30.0)
                .w(132.0)
                .padding(4.0)
                .gap(tokens::HAIRLINE)
                .radius(tokens::RADIUS_MD)
                .fill(c.bg_elevated)
                .border(tokens::HAIRLINE, c.border)
                .shadow(tokens::shadow::MD_Y, tokens::shadow::MD_BLUR, c.shadow_md);
            menu = menu.child(
                menu_btn(
                    "split-menu-right",
                    &icons::SLIDER_VERTICAL_LINEAR,
                    s.tr("titleBar.splitRight"),
                    c,
                )
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.show_split_menu = false;
                    s.do_split(crate::app::SplitDirection::Horizontal, tx);
                }),
            );
            menu = menu.child(
                menu_btn(
                    "split-menu-down",
                    &icons::SLIDER_HORIZONTAL_OUTLINE,
                    s.tr("titleBar.splitDown"),
                    c,
                )
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.show_split_menu = false;
                    s.do_split(crate::app::SplitDirection::Vertical, tx);
                }),
            );
            if s.split.is_some() {
                menu = menu.child(el().w_full().h(tokens::HAIRLINE).my(4.0).fill(c.border));
                menu = menu.child(
                    menu_btn(
                        "split-menu-close",
                        &icons::CLOSE_SQUARE_LINEAR,
                        s.tr("titleBar.closeSplit"),
                        c,
                    )
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        s.show_split_menu = false;
                        s.close_split(tx);
                    }),
                );
            }
            wrap = wrap.child(menu);
        }
        right = right.child(wrap);
    }

    // 广播按钮：仅终端 Tab ≥ 2 时显示
    if s.tabs.len() >= 2 {
        right = right.child(
            icon_btn(
                "btn-broadcast",
                &icons::COMPASS_SQUARE_BROKEN,
                s.tr("broadcast.title"),
                s.broadcast_active || s.broadcast_selecting,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.show_split_menu = false;
                s.toggle_broadcast(tx);
            }),
        );
    }

    right = right.child(title_bar_separator(c));

    let theme_icon = match s.settings.app_theme.as_str() {
        "system" => &icons::TABLET_BROKEN,
        "dark" => &icons::MOON_LINEAR,
        _ => &icons::SUN_LINEAR,
    };
    right = right.child(
        icon_btn(
            "btn-theme-toggle",
            theme_icon,
            s.tr("titleBar.toggleTheme"),
            false,
            c,
        )
        .on_press(|s: &mut State, tx: &mut Tx| {
            let next = match s.settings.app_theme.as_str() {
                "dark" => "light",
                "light" => "system",
                _ => "dark",
            };
            s.update_settings(tx, |st| st.app_theme = next.into());
        }),
    );
    right = right.child(
        icon_btn(
            "btn-credential",
            &icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN,
            s.tr("cred.title"),
            false,
            c,
        )
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.show_split_menu = false;
            s.show_credentials = true;
            s.reset_modal_frame(ModalKind::Credential);
            s.cred_form = None;
            tx.instant();
        }),
    );
    right = right.child(
        icon_btn(
            "btn-settings",
            &icons::SETTINGS_LINEAR,
            s.tr("titleBar.settings"),
            false,
            c,
        )
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.show_split_menu = false;
            s.show_settings = true;
            s.reset_modal_frame(ModalKind::Settings);
            s.show_form = false;
            s.picker = None;
            s.settings_tab = SettingsTab::General;
            s.settings_editor_edit = TextEdit::new(s.settings.editor_command.clone());
            s.settings_scrollback_edit = TextEdit::new(s.settings.scrollback_lines.to_string());
            s.settings_download_edit = TextEdit::new(s.settings.download_path.clone());
            s.settings_custom_bg_edit = TextEdit::new(s.settings.custom_terminal_bg.clone());
            s.settings_custom_fg_edit = TextEdit::new(s.settings.custom_terminal_fg.clone());
            s.settings_custom_accent_edit =
                TextEdit::new(s.settings.custom_terminal_accent.clone());
            s.settings_custom_cursor_edit =
                TextEdit::new(s.settings.custom_terminal_cursor.clone());
            s.settings_custom_ansi_edits =
                crate::dialogs::custom_ansi_edits(&s.settings.custom_terminal_ansi);
            tx.instant();
        }),
    );

    right = right.child(title_bar_separator(c));

    // 窗口控制按钮（原版图标 + hover 红底关闭）
    let minimize = icon_btn(
        "btn-window-min",
        &icons::MINIMIZE_SQUARE_MINIMALISTIC_OUTLINE,
        s.tr("titleBar.minimize"),
        false,
        c,
    )
    .on_press(|_s: &mut State, tx: &mut Tx| tx.minimize());
    let maximize = icon_btn(
        "btn-window-max",
        if is_maximized {
            &icons::MINIMIZE_SQUARE_3_LINEAR
        } else {
            &icons::MAXIMIZE_SQUARE_3_LINEAR
        },
        if is_maximized {
            s.tr("titleBar.restore")
        } else {
            s.tr("titleBar.maximize")
        },
        false,
        c,
    )
    .on_press(|_s: &mut State, tx: &mut Tx| tx.toggle_maximized());
    let close_btn = el()
        .key("btn-window-close")
        .role("button")
        .label(s.tr("titleBar.close").to_string())
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .no_window_drag()
        .cursor(Cursor::Pointer)
        .size(tokens::ICON_BUTTON_SIZE, tokens::ICON_BUTTON_SIZE)
        .center()
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(crate::theme::hex("#ef4444"))
        .hover_group()
        .on_press(|_s: &mut State, tx: &mut Tx| tx.close_window())
        .child(
            icon(&icons::NOTIFICATION_REMOVE_OUTLINE, tokens::ICON_BUTTON)
                .color(c.text)
                .group_color(Color::WHITE),
        );
    right = right.child(minimize).child(maximize).child(close_btn);

    row()
        .key("titlebar")
        .w_full()
        .h(tokens::CONTROL_MD)
        .px(tokens::SPACE_1)
        .py(0.25)
        .items_center()
        .gap(tokens::SPACE_0_5)
        .fill(c.bg_elevated)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .window_drag()
        .paint_order(10)
        .child(left)
        .child(tabs_el)
        .child(right)
}
