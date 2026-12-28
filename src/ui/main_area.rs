//! 主内容区：终端/SFTP/空状态路由、标签栏与欢迎页。

use super::*;

// ── 主内容区 ──────────────────────────────────────────────────────────────

pub fn main_area(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    let content: El = if s.sftp.is_some() {
        crate::sftp_view::sftp_view(s, cx, c)
    } else if let Some(split) = &s.split {
        let left = s.tabs.iter().find(|t| t.id == split.left_tab_id);
        let right_t = s.tabs.iter().find(|t| t.id == split.right_tab_id);
        match (left, right_t) {
            (Some(left), Some(right)) => {
                let lp = crate::terminal_view::terminal_area(s, left, cx, c);
                let rp = crate::terminal_view::terminal_area(s, right, cx, c);
                match split.direction {
                    crate::app::SplitDirection::Horizontal => row()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .child(col().grow(1.0).min_w(0.0).h_full().min_h(0.0).child(lp))
                        .child(el().w(4.0).h_full().fill(c.border))
                        .child(col().grow(1.0).min_w(0.0).h_full().min_h(0.0).child(rp)),
                    crate::app::SplitDirection::Vertical => col()
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .child(col().w_full().grow(1.0).min_h(0.0).child(lp))
                        .child(el().w_full().h(4.0).fill(c.border))
                        .child(col().w_full().grow(1.0).min_h(0.0).child(rp)),
                }
            }
            _ => s
                .active_tab()
                .map(|tab| crate::terminal_view::terminal_area(s, tab, cx, c))
                .unwrap_or_else(|| welcome_view(s, c)),
        }
    } else if let Some(tab) = s.active_tab() {
        crate::terminal_view::terminal_area(s, tab, cx, c)
    } else {
        welcome_view(s, c)
    };
    let mut root = col()
        .key("main-area")
        .grow(1.0)
        .shrink()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(c.bg_elevated);
    if s.mobile {
        root = root.child(tab_bar_view_inner(s, c, true));
    }
    root.child(content)
}

pub fn tab_bar_view(s: &State, c: &UiColors) -> El {
    tab_bar_view_inner(s, c, false)
}

/// 移动端紧凑标签栏（桌面端标签已集成到 32px TitleBar）
pub(crate) fn tab_bar_view_inner(s: &State, c: &UiColors, compact: bool) -> El {
    let mut strip = row()
        .gap(tokens::SPACE_0_5)
        .items_center()
        .grow(1.0)
        .min_w(0.0);
    if s.tabs.is_empty() {
        strip = strip.child(
            text(s.tr("tabs.empty"))
                .font(tokens::text_sm())
                .color(c.text_tertiary)
                .px(tokens::SPACE_2),
        );
    }
    for (i, tab) in s.tabs.iter().enumerate() {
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
        } else {
            Color::TRANSPARENT
        };
        let tab_btn = row()
            .key(format!("tab-{}", tab.id))
            .role("tab")
            .label(tab.title.clone())
            .focusable(true)
            .focus_on_press()
            .press_on_return()
            .cursor(Cursor::Pointer)
            .h(tokens::CONTROL_SM)
            .max_w(180.0)
            .min_w(0.0)
            .px(tokens::SPACE_2)
            .gap(tokens::SPACE_1_5)
            .items_center()
            .radius(tokens::RADIUS_SM)
            .fill(fill)
            .hover_fill(c.bg_hover)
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
            .child(if selecting {
                if targeted {
                    el().size(tokens::ICON_SM, tokens::ICON_SM)
                        .radius(7.0)
                        .fill(c.accent)
                        .center()
                        .child(
                            icon(&icons::CHECK_CIRCLE_BROKEN, tokens::ICON_2XS).color(Color::WHITE),
                        )
                } else {
                    el().size(tokens::ICON_SM, tokens::ICON_SM)
                        .radius(7.0)
                        .border(1.5, c.border_default)
                }
            } else {
                status_dot(tab.status, c)
            })
            .child(
                text(tab.title.clone())
                    .font(tokens::text(
                        tokens::FONT_SM,
                        if active {
                            tokens::WEIGHT_MEDIUM
                        } else {
                            tokens::WEIGHT_REGULAR
                        },
                    ))
                    .color(if active { c.text } else { c.text_tertiary })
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
                    .hover_fill(c.bg_active)
                    .group_opacity(0.0, 1.0)
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.request_close_tab(&id_close, tx);
                    })
                    .child(
                        icon(&icons::CLOSE_SQUARE_OUTLINE, tokens::ICON_XS).color(c.text_tertiary),
                    ),
            );
        if s.tab_drag.as_ref().is_some_and(|d| d.target_gap == i) {
            strip = strip.child(
                el().key(format!("tab-drop-{i}"))
                    .w(2.0)
                    .h(20.0)
                    .radius(1.0)
                    .fill(c.accent),
            );
        }
        strip = strip.child(tab_btn);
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

    let mut controls = row().gap(tokens::SPACE_1).items_center();
    if s.broadcast_selecting {
        controls = controls
            .child(
                text(format!(
                    "{}: {} {}",
                    s.tr("broadcast.title"),
                    s.broadcast_targets.len(),
                    s.tr("broadcast.selected")
                ))
                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                .color(c.text_secondary),
            )
            .child(
                ui_button("broadcast-confirm", s.tr("broadcast.confirm"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.confirm_broadcast(tx)),
            )
            .child(
                ui_button("broadcast-cancel", s.tr("common.cancel"), false, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.toggle_broadcast(tx)),
            );
    } else {
        let search_btn = icon_btn(
            "tab-search",
            &icons::MAGNIFIER_LINEAR,
            s.tr("terminal.search"),
            s.search_open,
            c,
        )
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.toggle_search(tx);
        });
        controls = controls.child(search_btn);
        if !compact {
            let active_id = s.active_tab().map(|t| t.id.clone());
            let mut reconnect_btn = icon_btn(
                "tab-reconnect",
                &icons::REFRESH_LINEAR,
                s.tr("titleBar.reconnect"),
                false,
                c,
            );
            if let Some(id) = active_id {
                reconnect_btn = reconnect_btn.on_press(move |s: &mut State, tx: &mut Tx| {
                    s.reconnect_tab(&id, tx);
                });
            }
            let broadcast_label = if s.broadcast_active {
                s.tr("broadcast.active")
            } else {
                "广播"
            };
            controls = controls
                .child(reconnect_btn)
                .child(
                    ui_button("tab-broadcast", broadcast_label, s.broadcast_active, c)
                        .on_press(|s: &mut State, tx: &mut Tx| s.toggle_broadcast(tx)),
                )
                .child(
                    ui_button("split-h", s.tr("split.horizontal"), false, c).on_press(
                        |s: &mut State, tx: &mut Tx| {
                            s.do_split(crate::app::SplitDirection::Horizontal, tx);
                        },
                    ),
                )
                .child(
                    ui_button("split-v", s.tr("split.vertical"), false, c).on_press(
                        |s: &mut State, tx: &mut Tx| {
                            s.do_split(crate::app::SplitDirection::Vertical, tx);
                        },
                    ),
                );
            if s.split.is_some() {
                controls = controls.child(
                    ui_button("split-close", s.tr("split.close"), false, c)
                        .on_press(|s: &mut State, tx: &mut Tx| s.close_split(tx)),
                );
            }
        }
    }

    row()
        .w_full()
        .h(tokens::MOBILE_NAV_BUTTON_H)
        .px(6.0)
        .py(tokens::SPACE_0_5)
        .gap(tokens::SPACE_1)
        .items_center()
        .fill(c.bg_elevated)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(strip)
        .child(controls)
}

// ── Splash（严格对齐原版 Splash.tsx 的 ASCII 艺术字）────────────────────────

pub(crate) const SPLASH_ASCII: &str = concat!(
    "  ________________  __  ______   _  __\n",
    " /_  __/ ____/ __ \\/  |/  /   | | |/ /\n",
    "  / / / __/ / /_/ / /|_/ / /| | |   /\n",
    " / / / /___/ _, _/ /  / / ___ |/   |\n",
    "/_/ /_____/_/ |_/_/  /_/_/  |_/_/|_|\n",
);

pub fn welcome_view(s: &State, c: &UiColors) -> El {
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .center()
        .fill(c.bg_elevated)
        .child(
            text(SPLASH_ASCII.to_string())
                .font(tokens::mono(tokens::FONT_LG, tokens::FONT_LG * 1.3))
                .color(c.accent.alpha(0.7)),
        )
        .child(
            text(s.tr("splash.title"))
                .font(tokens::text_xs())
                .color(c.text_tertiary.alpha(0.4))
                .pt(2.0),
        )
}
