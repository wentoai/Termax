//! 标签页与侧栏右键菜单视图及点击分发。

use super::*;

// ── 标签右键菜单（对齐原版 TitleBar ContextMenu） ──

/// 右键菜单关闭遮罩层（点击任意处关闭）
pub fn tab_menu_backdrop() -> El {
    el().key("tab-menu-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .hit()
        .fill(Color::TRANSPARENT)
        .paint_order(19)
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.tab_menu = None;
            tx.instant();
        })
}

pub(crate) fn tab_menu_item(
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
        .no_focus_ring()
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
            icon(glyph, tokens::ICON_SM)
                .color(c.text_tertiary)
                .group_color(c.text),
        )
        .child(
            text(label.to_string())
                .font(tokens::text_sm())
                .color(c.text),
        )
}

pub fn tab_context_menu(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    let Some((id, x, y)) = s.tab_menu.clone() else {
        return el();
    };
    let Some(tab) = s.tabs.iter().find(|t| t.id == id) else {
        return el();
    };
    let (win_w, win_h) = cx.window_size();
    let menu_w = 180.0;
    let menu_h = 150.0;
    let px = x.min(win_w - menu_w - 4.0).max(4.0);
    let py = y.min(win_h - menu_h - 4.0).max(4.0);
    let id_close = id.clone();
    let id_others = id.clone();
    let id_right = id.clone();
    col()
        .key("tab-context-menu")
        .role("menu")
        .absolute(px, py)
        .w(menu_w)
        .padding(tokens::SPACE_1)
        .gap(tokens::HAIRLINE)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::MD_Y, tokens::shadow::MD_BLUR, c.shadow_md)
        .paint_order(20)
        .child(
            row()
                .w_full()
                .h(tokens::CONTROL_SM)
                .px(tokens::SPACE_2_5)
                .gap(tokens::SPACE_2)
                .items_center()
                .child(
                    icon(&icons::LAPTOP_MINIMALISTIC_OUTLINE, tokens::ICON_SM)
                        .color(c.text_tertiary),
                )
                .child(
                    text(tab.title.clone())
                        .font(tokens::text_sm())
                        .color(c.text_secondary)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                ),
        )
        .child(
            el().w_full()
                .h(tokens::HAIRLINE)
                .my(tokens::SPACE_1)
                .fill(c.border),
        )
        .child(
            tab_menu_item(
                "tab-menu-close",
                &icons::CLOSE_CIRCLE_LINEAR,
                s.tr("titleBar.closeTab"),
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.tab_menu = None;
                s.request_close_tab(&id_close, tx);
            }),
        )
        .child(
            tab_menu_item(
                "tab-menu-close-others",
                &icons::CLOSE_SQUARE_LINEAR,
                s.tr("titleBar.closeOthers"),
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.tab_menu = None;
                s.request_close_others(&id_others, tx);
            }),
        )
        .child(
            tab_menu_item(
                "tab-menu-close-right",
                &icons::CLOSE_SQUARE_LINEAR,
                s.tr("titleBar.closeRight"),
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.tab_menu = None;
                s.request_close_right(&id_right, tx);
            }),
        )
}

// ── 侧栏右键菜单（对齐原版 Sidebar ConnectionTree/Item ContextMenu） ──

pub fn sidebar_menu_backdrop() -> El {
    el().key("sidebar-menu-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .hit()
        .fill(Color::TRANSPARENT)
        .paint_order(19)
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.sidebar_menu = None;
            tx.instant();
        })
}

pub(crate) fn menu_separator(c: &UiColors) -> El {
    el().w_full()
        .h(tokens::HAIRLINE)
        .my(tokens::SPACE_1)
        .fill(c.border)
}

pub fn sidebar_context_menu(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    let Some((target, x, y)) = s.sidebar_menu.clone() else {
        return el();
    };
    let (win_w, win_h) = cx.window_size();
    let menu_w = 186.0;
    let (body, menu_h) = match &target {
        SidebarMenuTarget::Group(group) => {
            let g_all = group.clone();
            let g_none = group.clone();
            let g_copy = group.clone();
            let body = col()
                .w_full()
                .gap(tokens::HAIRLINE)
                .child(
                    tab_menu_item(
                        "side-menu-expand-all",
                        &icons::FOLDER_OPEN_LINEAR,
                        s.tr("sidebar.expandAll"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.sidebar_collapsed.clear();
                        let _ = &g_all;
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                )
                .child(
                    tab_menu_item(
                        "side-menu-collapse-all",
                        &icons::FOLDER_LINEAR,
                        s.tr("sidebar.collapseAll"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        for cfg in &s.configs {
                            if let Some(g) = cfg
                                .group
                                .as_deref()
                                .map(str::trim)
                                .filter(|g| !g.is_empty())
                            {
                                s.sidebar_collapsed.insert(g.to_string());
                            }
                        }
                        let _ = &g_none;
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                )
                .child(menu_separator(c))
                .child(
                    tab_menu_item(
                        "side-menu-copy-group",
                        &icons::COPY_LINEAR,
                        &format!("{} \"{}\"", s.tr("sidebar.copyGroup"), g_copy),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        tx.copy(g_copy.clone());
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                );
            (body, 3.0 * 28.0 + 2.0 * 8.0 + 2.0)
        }
        SidebarMenuTarget::Connection(id) => {
            let Some(cfg) = s.configs.iter().find(|c| c.id == *id) else {
                return el();
            };
            let cfg_connect = cfg.clone();
            let id_edit = id.clone();
            let cfg_sftp = cfg.clone();
            let id_dup = id.clone();
            let id_del = id.clone();
            let body = col()
                .w_full()
                .gap(tokens::HAIRLINE)
                .child(
                    tab_menu_item(
                        "side-menu-connect",
                        &icons::PLUG_CIRCLE_LINEAR,
                        s.tr("sidebar.connect"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.connect_ssh(cfg_connect.clone());
                        s.focus_active_terminal(tx);
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                )
                .child(
                    tab_menu_item(
                        "side-menu-edit",
                        &icons::SETTINGS_LINEAR,
                        s.tr("sidebar.edit"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.start_edit_connection(&id_edit);
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                )
                .child(
                    tab_menu_item(
                        "side-menu-browse",
                        &icons::FOLDER_WITH_FILES_LINEAR,
                        s.tr("sidebar.browseFiles"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.open_sftp(cfg_sftp.clone());
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                )
                .child(
                    tab_menu_item(
                        "side-menu-dup",
                        &icons::COPY_LINEAR,
                        s.tr("sidebar.duplicate"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.sidebar_menu = None;
                        s.duplicate_connection(&id_dup, tx);
                    }),
                )
                .child(menu_separator(c))
                .child(
                    sidebar_menu_danger_item(
                        "side-menu-delete",
                        &icons::TRASH_BIN_TRASH_LINEAR,
                        s.tr("sidebar.delete"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.delete_connection_now(&id_del);
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                );
            (body, 5.0 * 28.0 + 8.0 + 8.0 + 2.0)
        }
        SidebarMenuTarget::Credential(id) => {
            let id_edit = id.clone();
            let id_del = id.clone();
            let body = col()
                .w_full()
                .gap(tokens::HAIRLINE)
                .child(
                    tab_menu_item("cred-menu-edit", &icons::PEN_LINEAR, s.tr("cred.edit"), c)
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.start_edit_credential(&id_edit);
                            s.sidebar_menu = None;
                            tx.instant();
                        }),
                )
                .child(
                    sidebar_menu_danger_item(
                        "cred-menu-delete",
                        &icons::TRASH_BIN_TRASH_LINEAR,
                        s.tr("cred.delete"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.confirm_delete_cred = Some(id_del.clone());
                        s.sidebar_menu = None;
                        tx.instant();
                    }),
                );
            (body, 2.0 * 28.0 + 8.0 + 2.0)
        }
    };
    let px = x.min(win_w - menu_w - 4.0).max(4.0);
    let py = y.min(win_h - menu_h - 4.0).max(4.0);
    col()
        .key("sidebar-context-menu")
        .role("menu")
        .absolute(px, py)
        .w(menu_w)
        .padding(tokens::SPACE_1)
        .gap(tokens::HAIRLINE)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::MD_Y, tokens::shadow::MD_BLUR, c.shadow_md)
        .paint_order(20)
        .child(body)
}

pub(crate) fn sidebar_menu_danger_item(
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
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .w_full()
        .h(tokens::CONTROL_SM)
        .px(tokens::SPACE_2_5)
        .gap(tokens::SPACE_2)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .hover_fill(c.bg_hover)
        .hover_group()
        .child(icon(glyph, tokens::ICON_SM).color(c.red))
        .child(text(label.to_string()).font(tokens::text_sm()).color(c.red))
}
