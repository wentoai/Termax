//! 系统监控弹窗外壳、标签切换与共享指标辅助。

use super::*;

// ── 系统监控弹窗 ──

pub(crate) fn progress_bar(frac: f32, color: Color, c: &UiColors) -> El {
    let frac = frac.clamp(0.0, 1.0);
    row()
        .w_full()
        .h(8.0)
        .radius(tokens::RADIUS_SM)
        .fill(c.border)
        .child(
            el().grow(frac.max(0.001))
                .h(8.0)
                .radius(tokens::RADIUS_SM)
                .fill(color),
        )
        .child(el().grow((1.0 - frac).max(0.001)))
}

pub(crate) fn format_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{days}天 {hours}小时 {mins}分")
    } else if hours > 0 {
        format!("{hours}小时 {mins}分")
    } else {
        format!("{mins}分")
    }
}

pub(crate) fn icon_btn_small(
    key: &'static str,
    glyph: &'static rune::Icon,
    tip: &str,
    c: &UiColors,
) -> El {
    el().key(key)
        .role("button")
        .label(tip.to_string())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(rune::Cursor::Pointer)
        .size(tokens::CONTROL_SM, tokens::CONTROL_SM)
        .center()
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .child(icon(glyph, tokens::ICON_SM).color(c.text_tertiary))
}

pub(crate) fn monitor_tab_btn(
    s: &State,
    tab: MonitorTab,
    key: &'static str,
    label: &str,
    c: &UiColors,
) -> El {
    let active = s.monitor_tab == tab;
    el().key(key)
        .role("tab")
        .label(label.to_string())
        .checked(active)
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(rune::Cursor::Pointer)
        .grow(1.0)
        .py(5.0)
        .center()
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .border_sides(
            [0.0, 0.0, 2.0, 0.0],
            if active { c.accent } else { Color::TRANSPARENT },
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.monitor_tab = tab;
            tx.instant();
        })
        .child(
            text(label.to_string())
                .font(tokens::text(
                    tokens::FONT_XS,
                    if active {
                        tokens::WEIGHT_SEMIBOLD
                    } else {
                        tokens::WEIGHT_REGULAR
                    },
                ))
                .color(if active { c.accent } else { c.text_tertiary }),
        )
}

pub fn monitor_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.close_monitor();
        tx.instant();
    };
    let dot_color = if s.monitor_loading {
        c.yellow
    } else if s.monitor_error.is_some() {
        c.red
    } else if s.monitor_data.is_some() {
        c.green
    } else {
        c.text_tertiary
    };
    let interval_secs = (s.monitor_interval_ms / 1000).max(1);
    let interval_btn = row()
        .key("monitor-interval")
        .role("button")
        .label(format!("{interval_secs}s"))
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(rune::Cursor::Pointer)
        .h(tokens::CONTROL_SM)
        .w(56.0)
        .center()
        .radius(tokens::RADIUS_SM)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .hover_fill(c.bg_hover)
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.monitor_interval_ms = match s.monitor_interval_ms {
                0..=2000 => 5000,
                2001..=5000 => 10000,
                5001..=10000 => 30000,
                10001..=30000 => 60000,
                _ => 2000,
            };
            if s.show_monitor {
                s.restart_monitor();
            }
            tx.instant();
        })
        .child(
            text(format!("{interval_secs}s"))
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_MEDIUM))
                .color(c.text_secondary),
        );

    let header = row()
        .w_full()
        .items_center()
        .gap(tokens::SPACE_1)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1_5)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(icon(&icons::CHART_SQUARE_LINEAR, tokens::ICON_SM).color(c.accent))
        .child(
            text(s.tr("monitor.title"))
                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_SEMIBOLD))
                .color(c.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .child(
            el().size(tokens::CHECKBOX_DOT, tokens::CHECKBOX_DOT)
                .radius(tokens::CHECKBOX_RADIUS)
                .fill(dot_color),
        )
        .child(interval_btn)
        .child(
            icon_btn_small(
                "monitor-refresh",
                &icons::REFRESH_LINEAR,
                s.tr("fileBrowser.refresh"),
                c,
            )
            .on_press(|s: &mut State, _tx: &mut Tx| s.restart_monitor()),
        )
        .child(
            icon_btn_small(
                "monitor-close",
                &icons::CLOSE_CIRCLE_LINEAR,
                s.tr("common.close"),
                c,
            )
            .on_press(close),
        );

    let mut body = col().w_full();
    if s.monitor_loading && s.monitor_data.is_none() {
        match s.monitor_tab {
            MonitorTab::Overview => {
                let skel_card = |lines: usize, c: &UiColors| {
                    let fracs = [0.8, 0.55, 0.9, 0.65];
                    let mut card = col()
                        .w_full()
                        .gap(tokens::SPACE_1_5)
                        .px(tokens::SPACE_2)
                        .py(tokens::SPACE_2)
                        .radius(tokens::RADIUS_SM)
                        .fill(c.bg_surface);
                    for f in fracs.iter().take(lines) {
                        card = card.child(
                            row()
                                .w_full()
                                .h(8.0)
                                .radius(tokens::RADIUS_SM)
                                .fill(c.bg_hover)
                                .child(el().grow(*f))
                                .child(el().grow(1.0 - *f)),
                        );
                    }
                    card
                };
                body = body.child(
                    col()
                        .w_full()
                        .gap(6.0)
                        .child(
                            row()
                                .w_full()
                                .gap(6.0)
                                .child(skel_card(3, c).grow(1.0))
                                .child(skel_card(4, c).grow(1.0)),
                        )
                        .child(skel_card(2, c))
                        .child(skel_card(2, c)),
                );
            }
            MonitorTab::Processes => {
                let mut th = row()
                    .w_full()
                    .items_center()
                    .gap(tokens::SPACE_1_5)
                    .px(6.0)
                    .py(3.0);
                for w in [28.0, 32.0, 44.0, 20.0, 36.0, 40.0, 40.0, 72.0] {
                    th = th.child(el().w(w).h(8.0).radius(tokens::RADIUS_SM).fill(c.bg_hover));
                }
                body = body.child(
                    col()
                        .w_full()
                        .gap(0.0)
                        .child(th)
                        .child(process_skeleton_rows(c)),
                );
            }
        }
    } else if let Some(err) = &s.monitor_error
        && s.monitor_data.is_none()
    {
        body = body.child(
            col().w_full().py(tokens::SPACE_5).center().child(
                text(format!("{}: {err}", s.tr("monitor.fetchFailed")))
                    .font(tokens::text_xs())
                    .color(c.red)
                    .wrap(),
            ),
        );
    }
    if let Some(info) = &s.monitor_data {
        match s.monitor_tab {
            MonitorTab::Overview => body = body.child(monitor_overview(s, info, c)),
            MonitorTab::Processes => body = body.child(monitor_processes(s, info, c)),
        }
    }

    let panel = col()
        .absolute(0.0, 0.0)
        .key("monitor-panel")
        .role("dialog")
        .label(s.tr("monitor.title"))
        .pin(None, None, Some(8.0), Some(34.0))
        .w(if s.mobile { 340.0 } else { 520.0 })
        .h(if s.mobile { 400.0 } else { 480.0 })
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(4.0, 16.0, Color::BLACK.alpha(0.18))
        .paint_order(20)
        .on_escape(close)
        .child(header)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(tokens::SPACE_2)
                .px(tokens::SPACE_2)
                .py(tokens::SPACE_2)
                .child(
                    row()
                        .w_full()
                        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
                        .child(monitor_tab_btn(
                            s,
                            MonitorTab::Overview,
                            "monitor-tab-overview",
                            s.tr("monitor.overview"),
                            c,
                        ))
                        .child(monitor_tab_btn(
                            s,
                            MonitorTab::Processes,
                            "monitor-tab-processes",
                            s.tr("monitor.processes"),
                            c,
                        )),
                )
                .child(
                    col()
                        .key("monitor-body")
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .scroll(ScrollSpec {
                            stick_bottom: false,
                        })
                        .child(body),
                ),
        );

    el().key("monitor-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .child(
            el().key("monitor-backdrop")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(tokens::STATUS_H))
                .hit()
                .fill(Color::TRANSPARENT)
                .paint_order(18)
                .on_press(close),
        )
        .child(panel)
}
