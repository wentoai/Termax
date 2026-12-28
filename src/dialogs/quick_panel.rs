//! QuickPanel 快速连接面板：搜索、最近连接与快捷入口。

use super::*;

// ── 选择器弹窗 ──

/// 原版 QuickPanel：搜索 + 三个快捷操作 + 已保存连接列表（点击标题栏 + 打开）
pub fn quick_panel_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_quick = false;
        tx.instant();
    };
    let query = s.quick_search.text.trim().to_lowercase();
    let matches = |a: &str, b: &str| {
        query.is_empty() || a.to_lowercase().contains(&query) || b.to_lowercase().contains(&query)
    };
    let search = row()
        .w_full()
        .px(tokens::SPACE_2_5)
        .py(tokens::SPACE_2)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(icon(&icons::MAGNIFIER_LINEAR, 14.0).color(c.text_tertiary))
        .child(
            single_line(&s.quick_search, BODY)
                .key("quick-search-input")
                .label(s.tr("quick.search"))
                .placeholder(s.tr("quick.search"), c.text_tertiary)
                .color(c.text)
                .single_line()
                .autofocus()
                .grow(1.0)
                .min_w(0.0)
                .h(tokens::CONTROL_SM)
                .px(tokens::SPACE_2)
                .radius(tokens::RADIUS_MD)
                .fill(c.bg_base)
                .border(0.0, Color::TRANSPARENT)
                .on_edit(|s: &mut State| &mut s.quick_search)
                .on_input_change(|s: &mut State, _| {
                    s.repaint = s.repaint.wrapping_add(1);
                }),
        );

    let new_ssh_desc = s.tr("quick.newSSHDesc");
    let local_desc = s.tr("quick.localDesc");
    let wsl_desc = s.tr("quick.wslDesc");
    let mut actions_row = row()
        .w_full()
        .px(tokens::SPACE_2)
        .py(10.0)
        .gap(tokens::SPACE_2)
        .items_start();
    let mut any_action = false;
    if matches(s.tr("quick.newSSH"), new_ssh_desc) {
        any_action = true;
        actions_row = actions_row.child(
            col()
                .key("quick-new-ssh")
                .role("button")
                .label(s.tr("quick.newSSH").to_string())
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .grow(1.0)
                .py(tokens::SPACE_3)
                .px(6.0)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .radius(tokens::RADIUS_MD)
                .hover_fill(c.bg_hover)
                .hover_group()
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.show_quick = false;
                    s.start_new_connection();
                    s.show_settings = false;
                    s.picker = None;
                    tx.instant();
                })
                .child(icon(&icons::PROGRAMMING_BROKEN, 22.0).color(c.accent))
                .child(
                    text(s.tr("quick.newSSH"))
                        .font(tokens::text_sm_medium())
                        .color(c.text),
                )
                .child(
                    text(new_ssh_desc)
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                        .color(c.text_tertiary)
                        .w_full()
                        .wrap()
                        .align(rune::Align::Center),
                ),
        );
    }
    if matches(s.tr("quick.local"), local_desc) {
        any_action = true;
        actions_row = actions_row.child(
            col()
                .key("quick-local")
                .role("button")
                .label(s.tr("quick.local").to_string())
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .grow(1.0)
                .py(tokens::SPACE_3)
                .px(6.0)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .radius(tokens::RADIUS_MD)
                .hover_fill(c.bg_hover)
                .hover_group()
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.show_quick = false;
                    s.connect_local(None);
                    s.focus_active_terminal(tx);
                    tx.instant();
                })
                .child(icon(&icons::LAPTOP_MINIMALISTIC_OUTLINE, 22.0).color(c.accent))
                .child(
                    text(s.tr("quick.local"))
                        .font(tokens::text_sm_medium())
                        .color(c.text),
                )
                .child(
                    text(local_desc)
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                        .color(c.text_tertiary)
                        .w_full()
                        .wrap()
                        .align(rune::Align::Center),
                ),
        );
    }
    if matches(s.tr("quick.wsl"), wsl_desc) {
        any_action = true;
        actions_row = actions_row.child(
            col()
                .key("quick-wsl")
                .role("button")
                .label(s.tr("quick.wsl").to_string())
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .grow(1.0)
                .py(tokens::SPACE_3)
                .px(6.0)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .radius(tokens::RADIUS_MD)
                .hover_fill(c.bg_hover)
                .hover_group()
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.show_quick = false;
                    if let Some(d) = s.wsl_distros.first().cloned() {
                        s.connect_wsl(d.name);
                    }
                    s.focus_active_terminal(tx);
                    tx.instant();
                })
                .child(icon(&icons::CPU_LINEAR, 22.0).color(c.accent))
                .child(
                    text(s.tr("quick.wsl"))
                        .font(tokens::text_sm_medium())
                        .color(c.text),
                )
                .child(
                    text(wsl_desc)
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                        .color(c.text_tertiary)
                        .w_full()
                        .wrap()
                        .align(rune::Align::Center),
                ),
        );
    }

    let filtered: Vec<_> = s
        .configs
        .iter()
        .filter(|cfg| matches(&cfg.name, &cfg.host))
        .collect();
    let mut list = col().w_full().gap(1.0);
    if !filtered.is_empty() {
        list = list.child(
            row().w_full().px(tokens::SPACE_2_5).py(5.0).child(
                text(s.tr("quick.saved"))
                    .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD))
                    .color(c.text_tertiary),
            ),
        );
        for (i, cfg) in filtered.iter().enumerate() {
            let cfg_connect = (*cfg).clone();
            let cfg_sftp = (*cfg).clone();
            let row_item = row()
                .key(format!("quick-item-{i}"))
                .w_full()
                .gap(0.0)
                .items_center()
                .radius(tokens::RADIUS_SM)
                .hover_fill(c.bg_hover)
                .hover_group()
                .child(
                    row()
                        .key(format!("quick-connect-{i}"))
                        .role("button")
                        .label(format!("{} {}@{}", cfg.name, cfg.username, cfg.host))
                        .focusable(true)
                        .press_on_return()
                        .cursor(Cursor::Pointer)
                        .grow(1.0)
                        .min_w(0.0)
                        .px(tokens::SPACE_2)
                        .py(tokens::SPACE_1_5)
                        .gap(tokens::SPACE_2)
                        .items_center()
                        .radius(tokens::RADIUS_SM)
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.show_quick = false;
                            s.connect_ssh(cfg_connect.clone());
                            s.focus_active_terminal(tx);
                            tx.instant();
                        })
                        .child(
                            icon(&icons::LAPTOP_MINIMALISTIC_OUTLINE, 15.0)
                                .color(c.text_tertiary)
                                .group_color(c.text_secondary),
                        )
                        .child(
                            text(cfg.name.clone())
                                .font(tokens::text_sm())
                                .color(c.text)
                                .grow(1.0)
                                .min_w(0.0)
                                .truncate(),
                        )
                        .child(
                            text(format!("{}@{}", cfg.username, cfg.host))
                                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                                .color(c.text_tertiary),
                        ),
                )
                .child(
                    el().key(format!("quick-sftp-{i}"))
                        .role("button")
                        .label(format!("SFTP {}", cfg.name))
                        .focusable(true)
                        .cursor(Cursor::Pointer)
                        .size(tokens::CONTROL_SM, tokens::CONTROL_SM)
                        .center()
                        .radius(tokens::RADIUS_SM)
                        .hover_fill(c.bg_active)
                        .hover_group()
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.show_quick = false;
                            s.open_sftp(cfg_sftp.clone());
                            tx.instant();
                        })
                        .child(
                            icon(&icons::FOLDER_WITH_FILES_LINEAR, 14.0)
                                .color(c.text_tertiary)
                                .group_color(c.text),
                        ),
                );
            list = list.child(row_item);
        }
    }
    if !any_action && filtered.is_empty() {
        list = list.child(
            col()
                .w_full()
                .grow(1.0)
                .py(40.0)
                .gap(tokens::SPACE_2)
                .items_center()
                .child(icon(&icons::CLOSE_CIRCLE_LINEAR, 36.0).color(c.text_tertiary))
                .child(
                    text(s.tr("quick.noResults"))
                        .font(tokens::text_sm())
                        .color(c.text_tertiary),
                ),
        );
    }

    let panel_h = if s.mobile {
        (190.0 + filtered.len() as f32 * 40.0).clamp(280.0, 520.0)
    } else {
        (180.0 + filtered.len() as f32 * 40.0).clamp(240.0, tokens::QUICK_PANEL_MAX_H)
    };
    let panel = col()
        .key("quick-panel")
        .role("dialog")
        .label(s.tr("quick.search"))
        .w(if s.mobile { 340.0 } else { 380.0 })
        .h(panel_h)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(
            tokens::shadow::QUICK_Y,
            tokens::shadow::QUICK_BLUR,
            Color::BLACK.alpha(tokens::shadow::QUICK_ALPHA),
        )
        .modal_tx(true, close)
        .on_escape(close)
        .child(search)
        .child(actions_row)
        .child(
            col()
                .key("quick-list")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(4.0)
                .py(4.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        );

    el().key("quick-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .items_start()
        .justify_center()
        .pt(tokens::QUICK_PANEL_TOP)
        .fill(Color::TRANSPARENT)
        .child(panel)
}
