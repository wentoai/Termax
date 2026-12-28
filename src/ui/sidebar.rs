//! 浮动侧栏：连接树、分组折叠、工具按钮、搜索与拖拽调宽。

use super::*;

// ── 浮动侧栏（严格对齐原版 Sidebar.tsx 的浮动面板样式）────────────────────────

pub fn sidebar(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    sidebar_inner(s, cx, c, false)
}

/// 移动端「会话」页：全宽连接/本地 Shell/管理工具列表
pub fn mobile_sessions(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(sidebar_inner(s, cx, c, true))
}

pub(crate) fn sidebar_tool_btn(
    key: &str,
    glyph: &'static rune::Icon,
    label: &str,
    c: &UiColors,
) -> El {
    row()
        .key(key.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .cursor(Cursor::Pointer)
        .h(tokens::CONTROL_SM)
        .px(tokens::SPACE_2)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .hover_group()
        .child(
            icon(glyph, tokens::ICON_SM)
                .color(c.text_tertiary)
                .group_color(c.text),
        )
        .child(
            text(label.to_string())
                .font(tokens::text(11.5, tokens::WEIGHT_REGULAR))
                .color(c.text_secondary)
                .group_color(c.text)
                .truncate(),
        )
}

pub(crate) fn sidebar_group_head(label: &str, c: &UiColors) -> El {
    row()
        .w_full()
        .px(tokens::SPACE_2)
        .pt(tokens::SPACE_2)
        .pb(tokens::SPACE_1)
        .gap(tokens::SPACE_1)
        .items_center()
        .child(
            text(label.to_string())
                .font(tokens::text_xs_semibold())
                .color(c.text_tertiary),
        )
}

pub(crate) fn sidebar_config_item(s: &State, i: usize, indent: f32, c: &UiColors) -> El {
    let cfg = &s.configs[i];
    let cfg_click = cfg.clone();
    let is_active = s.active_tab().map(|t| t.title == cfg.name).unwrap_or(false);
    let hovered = s.sidebar_hover.as_deref() == Some(cfg.id.as_str());
    let ink = if is_active { c.accent } else { c.text };
    let hover_id = cfg.id.clone();
    let menu_id = cfg.id.clone();
    let mut info = col().grow(1.0).min_w(0.0).gap(tokens::HAIRLINE).child(
        text(cfg.name.clone())
            .font(tokens::text(
                tokens::FONT_SM,
                if is_active {
                    tokens::WEIGHT_SEMIBOLD
                } else {
                    tokens::WEIGHT_MEDIUM
                },
            ))
            .color(ink)
            .group_color(if is_active { c.accent } else { c.text })
            .min_w(0.0)
            .truncate(),
    );
    if hovered {
        info = info.child(
            text(format!("{}@{}:{}", cfg.username, cfg.host, cfg.port))
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                .color(c.text_tertiary)
                .min_w(0.0)
                .truncate(),
        );
    }

    row()
        .key(format!("cfg-{i}-{}", cfg.id))
        .role("button")
        .label(format!(
            "{} {}@{}:{}",
            cfg.name, cfg.username, cfg.host, cfg.port
        ))
        .focusable(true)
        .focus_on_press()
        .press_on_return()
        .cursor(Cursor::Pointer)
        .w_full()
        .py(5.0)
        .pr(tokens::SPACE_2)
        .pl(if is_active {
            6.0 + indent
        } else {
            8.0 + indent
        })
        .gap(tokens::SPACE_2)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(if is_active {
            c.accent_muted
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(c.bg_hover)
        .hover_group()
        .border_sides(
            [0.0, 0.0, 0.0, 2.0],
            if is_active {
                c.accent
            } else {
                Color::TRANSPARENT
            },
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.connect_ssh(cfg_click.clone());
            s.focus_active_terminal(tx);
            tx.instant();
        })
        .on_secondary_press(
            move |s: &mut State, press: rune::PointerPress, tx: &mut Tx| {
                s.open_sidebar_menu(
                    SidebarMenuTarget::Connection(menu_id.clone()),
                    press.x,
                    press.y,
                );
                tx.instant();
            },
        )
        .on_hover_change(move |s: &mut State, inside: bool, tx: &mut Tx| {
            let changed = if inside {
                if s.sidebar_hover.as_deref() != Some(hover_id.as_str()) {
                    s.sidebar_hover = Some(hover_id.clone());
                    true
                } else {
                    false
                }
            } else if s.sidebar_hover.as_deref() == Some(hover_id.as_str()) {
                s.sidebar_hover = None;
                true
            } else {
                false
            };
            if changed {
                tx.instant();
            }
        })
        .child(
            icon(&icons::LAPTOP_MINIMALISTIC_OUTLINE, tokens::ICON_SM)
                .color(if is_active { c.accent } else { c.text_tertiary })
                .group_color(if is_active {
                    c.accent
                } else {
                    c.text_secondary
                }),
        )
        .child(info)
}

pub(crate) fn sidebar_group_head_el(
    group: &str,
    count: usize,
    collapsed: bool,
    c: &UiColors,
) -> El {
    let gname = group.to_string();
    let menu_name = group.to_string();
    row()
        .key(format!("grp-{group}"))
        .role("button")
        .label(group.to_string())
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .w_full()
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1_5)
        .gap(tokens::SPACE_1)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .hover_group()
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if !s.sidebar_collapsed.remove(&gname) {
                s.sidebar_collapsed.insert(gname.clone());
            }
            tx.instant();
        })
        .on_secondary_press(
            move |s: &mut State, press: rune::PointerPress, tx: &mut Tx| {
                s.open_sidebar_menu(
                    SidebarMenuTarget::Group(menu_name.clone()),
                    press.x,
                    press.y,
                );
                tx.instant();
            },
        )
        .child(
            icon(
                if collapsed {
                    &icons::FOLDER_LINEAR
                } else {
                    &icons::FOLDER_OPEN_LINEAR
                },
                tokens::ICON_SM,
            )
            .color(c.accent),
        )
        .child(
            text(group.to_uppercase())
                .font(tokens::text_xs_semibold())
                .color(c.text_tertiary)
                .group_color(c.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .child(
            text(count.to_string())
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                .color(c.text_tertiary),
        )
        .child(
            icon(
                if collapsed {
                    &icons::ALT_ARROW_RIGHT_LINEAR
                } else {
                    &icons::ALT_ARROW_DOWN_LINEAR
                },
                tokens::ICON_XS,
            )
            .color(c.text_tertiary),
        )
}

pub(crate) fn sidebar_inner(s: &State, _cx: &mut Cx<State>, c: &UiColors, full_width: bool) -> El {
    // 连接列表（原版 Item：透明底，hover bg-hover，选中 accent-muted + 左侧 2px accent）
    let mut list = col().w_full().gap(tokens::HAIRLINE);
    if s.configs.is_empty() {
        list = list.child(
            col()
                .w_full()
                .py(20.0)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .child(
                    icon(&icons::SERVER_SQUARE_LINEAR, tokens::ICON_EMPTY).color(c.text_tertiary),
                )
                .child(
                    text(s.tr("sidebar.empty"))
                        .font(tokens::text_sm())
                        .color(c.text_muted_placeholder()),
                ),
        );
    }
    // 分组：保留配置顺序，组内折叠态由 sidebar_collapsed 控制
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    let mut ungrouped: Vec<usize> = Vec::new();
    for (i, cfg) in s.configs.iter().enumerate() {
        match cfg
            .group
            .as_deref()
            .map(str::trim)
            .filter(|g| !g.is_empty())
        {
            Some(g) => {
                if let Some((_, items)) = groups.iter_mut().find(|(name, _)| name == g) {
                    items.push(i);
                } else {
                    groups.push((g.to_string(), vec![i]));
                }
            }
            None => ungrouped.push(i),
        }
    }
    for (group, items) in &groups {
        let collapsed = s.sidebar_collapsed.contains(group);
        list = list.child(sidebar_group_head_el(group, items.len(), collapsed, c));
        if !collapsed {
            for &i in items {
                list = list.child(sidebar_config_item(s, i, 8.0, c));
            }
        }
    }
    for i in ungrouped {
        list = list.child(sidebar_config_item(s, i, 0.0, c));
    }

    // 本地 Shell
    let mut shell_rows = col().w_full().gap(tokens::HAIRLINE);
    for (i, (name, path)) in s.shells.iter().enumerate() {
        let path_click = path.clone();
        shell_rows = shell_rows.child(
            row()
                .key(format!("shell-{i}"))
                .role("button")
                .label(name.clone())
                .focusable(true)
                .focus_on_press()
                .press_on_return()
                .cursor(Cursor::Pointer)
                .w_full()
                .py(5.0)
                .px(tokens::SPACE_2)
                .gap(tokens::SPACE_2)
                .items_center()
                .radius(tokens::RADIUS_SM)
                .fill(Color::TRANSPARENT)
                .hover_fill(c.bg_hover)
                .hover_group()
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.connect_local(Some(path_click.clone()));
                    s.focus_active_terminal(tx);
                    tx.instant();
                })
                .child(
                    icon(&icons::LAPTOP_MINIMALISTIC_LINEAR, tokens::ICON_SM)
                        .color(c.text_tertiary)
                        .group_color(c.text_secondary),
                )
                .child(
                    text(name.clone())
                        .font(tokens::text_sm())
                        .color(c.text)
                        .min_w(0.0)
                        .truncate(),
                ),
        );
    }

    let mut scroll_children = col()
        .w_full()
        .gap(tokens::HAIRLINE)
        .child(list)
        .child(sidebar_group_head(s.tr("sidebar.localShell"), c))
        .child(shell_rows);

    // WSL 发行版
    if !s.wsl_distros.is_empty() {
        let mut wsl_rows = col().w_full().gap(tokens::HAIRLINE);
        for (i, d) in s.wsl_distros.iter().enumerate() {
            let distro = d.name.clone();
            wsl_rows = wsl_rows.child(
                row()
                    .key(format!("wsl-{i}"))
                    .role("button")
                    .label(d.name.clone())
                    .focusable(true)
                    .focus_on_press()
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .w_full()
                    .py(5.0)
                    .px(tokens::SPACE_2)
                    .gap(tokens::SPACE_2)
                    .items_center()
                    .radius(tokens::RADIUS_SM)
                    .fill(Color::TRANSPARENT)
                    .hover_fill(c.bg_hover)
                    .hover_group()
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.connect_wsl(distro.clone());
                        s.focus_active_terminal(tx);
                        tx.instant();
                    })
                    .child(
                        icon(&icons::LAPTOP_MINIMALISTIC_OUTLINE, tokens::ICON_SM)
                            .color(c.text_tertiary)
                            .group_color(c.text_secondary),
                    )
                    .child(
                        text(d.name.clone())
                            .font(tokens::text_sm())
                            .color(c.text)
                            .min_w(0.0)
                            .truncate(),
                    ),
            );
        }
        scroll_children = scroll_children
            .child(sidebar_group_head(s.tr("sidebar.wsl"), c))
            .child(wsl_rows);
    }

    let scroll = col()
        .key("sidebar-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(2.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(scroll_children);

    // 管理工具入口（保留功能，视觉使用原版 ghost 风格）
    let tools = col()
        .w_full()
        .px(6.0)
        .pb(tokens::SPACE_1_5)
        .pt(4.0)
        .gap(tokens::HAIRLINE)
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
        .child(
            row()
                .w_full()
                .gap(tokens::HAIRLINE)
                .child(
                    sidebar_tool_btn(
                        "open-connections",
                        &icons::SETTINGS_LINEAR,
                        s.tr("manager.title"),
                        c,
                    )
                    .grow(1.0)
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        s.open_connection_manager();
                        tx.instant();
                    }),
                )
                .child(
                    sidebar_tool_btn(
                        "open-credentials",
                        &icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN,
                        s.tr("cred.title"),
                        c,
                    )
                    .grow(1.0)
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        s.show_credentials = true;
                        s.reset_modal_frame(ModalKind::Credential);
                        s.cred_form = None;
                        tx.instant();
                    }),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(tokens::HAIRLINE)
                .child(
                    sidebar_tool_btn(
                        "open-forwards",
                        &icons::TRANSFER_HORIZONTAL_LINEAR,
                        s.tr("forward.title"),
                        c,
                    )
                    .grow(1.0)
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        s.open_forward_manager();
                        tx.instant();
                    }),
                )
                .child(
                    sidebar_tool_btn(
                        "open-monitor",
                        &icons::CHART_SQUARE_LINEAR,
                        s.tr("monitor.title"),
                        c,
                    )
                    .grow(1.0)
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        s.open_monitor();
                        tx.instant();
                    }),
                ),
        );
    let mut tools = tools;
    if s.settings.debug_mode {
        tools = tools.child(
            sidebar_tool_btn("open-debug", &icons::BUG_LINEAR, s.tr("debug.title"), c)
                .w_full()
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.show_debug = true;
                    tx.instant();
                }),
        );
    }

    let mut root = col()
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .radius(tokens::RADIUS_LG)
        .shadow(
            tokens::shadow::SIDEBAR_Y,
            tokens::shadow::SIDEBAR_BLUR,
            Color::BLACK.alpha(tokens::shadow::SIDEBAR_ALPHA),
        );
    root = if full_width {
        root.w_full().h_full()
    } else {
        root.w(s.settings.sidebar_width)
            .h((s.body_h - tokens::SIDEBAR_INSET * 2.0).max(120.0))
    };
    root = root
        .child(
            row()
                .w_full()
                .px(tokens::SPACE_2_5)
                .py(tokens::SPACE_2)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
                .child(icon(&icons::SERVER_SQUARE_LINEAR, tokens::ICON_SM).color(c.text_tertiary))
                .child(
                    text(s.tr("sidebar.title"))
                        .font(tokens::text_xs_semibold())
                        .color(c.text_tertiary),
                ),
        )
        .child(scroll)
        .child(tools);
    if !full_width {
        root = root.child(
            el().key("sidebar-resize-handle")
                .pin(None, Some(0.0), Some(-4.0), Some(0.0))
                .w(8.0)
                .hit()
                .cursor(Cursor::ResizeColumn)
                .on_drag(
                    |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| match d.phase {
                        rune::Phase::Down => {
                            d.data = s.settings.sidebar_width;
                        }
                        rune::Phase::Move => {
                            s.settings.sidebar_width = (d.data + d.dx).clamp(140.0, 400.0);
                            tx.instant();
                        }
                        rune::Phase::Up => {
                            if !d.cancelled() {
                                s.settings.sidebar_width = (d.data + d.dx).clamp(140.0, 400.0);
                                s.settings.save(&s.prefs);
                            }
                            tx.instant();
                        }
                    },
                ),
        );
    }
    root
}
