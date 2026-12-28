//! 调试面板：FPS/内存指标与日志列表。

use super::*;

// ── 调试面板 ──

pub fn debug_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_debug = false;
        tx.instant();
    };
    let collapsed = s.debug_collapsed;
    let header = row()
        .w_full()
        .items_center()
        .gap(tokens::SPACE_1)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1_5)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(icon(&icons::BUG_LINEAR, tokens::ICON_SM).color(c.accent))
        .child(
            text("Debug")
                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_SEMIBOLD))
                .color(c.text)
                .grow(1.0),
        )
        .child(
            icon_btn_small(
                "debug-collapse",
                if collapsed {
                    &icons::ALT_ARROW_DOWN_LINEAR
                } else {
                    &icons::ALT_ARROW_UP_LINEAR
                },
                "Debug",
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.debug_collapsed = !s.debug_collapsed;
                tx.instant();
            }),
        )
        .child(
            icon_btn_small(
                "debug-close",
                &icons::CLOSE_SQUARE_LINEAR,
                s.tr("common.close"),
                c,
            )
            .on_press(close),
        );

    let mut panel = col()
        .key("debug-panel")
        .role("dialog")
        .label("Debug")
        .pin(None, None, Some(20.0), Some(100.0))
        .w(320.0)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::MD_Y, tokens::shadow::MD_BLUR, c.shadow_md)
        .paint_order(30)
        .on_escape(close)
        .child(header);

    if !collapsed {
        let section_title = |label: String, c: &UiColors| {
            text(label.to_uppercase())
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD))
                .color(c.text_tertiary)
        };
        let metric_row = |label: &str, value: String, color: Color, c: &UiColors| {
            row()
                .w_full()
                .justify_between()
                .items_center()
                .py(1.0)
                .child(
                    text(label.to_string())
                        .font(tokens::text_sm())
                        .color(c.text_secondary),
                )
                .child(text(value).font(tokens::text_sm_medium()).color(color))
        };
        let (cw, ch) = s.cell_metrics();
        let active = s
            .tabs
            .get(s.active)
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "—".into());
        let fps = s.debug_fps.max(0.0);
        let fps_color = if fps <= 0.0 {
            c.text_tertiary
        } else if fps < 30.0 {
            c.red
        } else {
            c.green
        };
        let mem_text = match s.debug_mem_mb {
            Some(mb) => format!("{mb:.1} MB"),
            None => "—".into(),
        };

        let mut logs = col()
            .key("debug-logs")
            .w_full()
            .max_h(150.0)
            .py(tokens::SPACE_1)
            .gap(tokens::SPACE_0_5)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        if s.debug_logs.is_empty() {
            logs = logs.child(
                col()
                    .w_full()
                    .py(tokens::SPACE_4)
                    .gap(tokens::SPACE_1_5)
                    .center()
                    .child(icon(&icons::DOCUMENT_LINEAR, 20.0).color(c.text_tertiary))
                    .child(
                        text(s.tr("debug.noLogs"))
                            .font(tokens::text_sm_medium())
                            .color(c.text_tertiary),
                    ),
            );
        } else {
            for (i, line) in s.debug_logs.iter().rev().take(200).enumerate() {
                let (time, msg) = line
                    .split_once('\t')
                    .map(|(t, m)| (t.to_string(), m.to_string()))
                    .unwrap_or_else(|| (String::new(), line.clone()));
                let lower = msg.to_lowercase();
                let (cat, cat_color) = if lower.contains("error") {
                    ("ERROR".to_string(), c.red)
                } else if msg.starts_with("event") {
                    ("IPC".to_string(), c.text_link)
                } else if msg.starts_with("forward") {
                    ("LIFECYCLE".to_string(), c.yellow)
                } else if msg.starts_with("startup") || msg.starts_with("boot") {
                    ("STARTUP".to_string(), c.magenta)
                } else if msg.starts_with("memory") {
                    ("MEMORY".to_string(), c.green)
                } else {
                    (
                        msg.split_whitespace()
                            .next()
                            .unwrap_or("LOG")
                            .to_uppercase(),
                        c.text_tertiary,
                    )
                };
                let is_ipc = cat == "IPC";
                let ok = !lower.contains("error") && !lower.contains("failed");
                let mut row_el = row()
                    .key(format!("log-{i}"))
                    .w_full()
                    .gap(tokens::SPACE_1_5)
                    .items_center()
                    .px(tokens::SPACE_2)
                    .py(tokens::SPACE_0_5)
                    .child(
                        text(time)
                            .font(tokens::text_xs())
                            .color(c.text_tertiary)
                            .shrink(),
                    )
                    .child(
                        text(cat)
                            .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_MEDIUM))
                            .color(cat_color)
                            .w(52.0)
                            .align(rune::Align::End)
                            .shrink(),
                    )
                    .child(
                        text(msg)
                            .font(tokens::text_xs())
                            .color(c.text)
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                    );
                if lower.contains("error") || lower.contains("failed") {
                    row_el = row_el.child(text("✗").font(tokens::text_xs()).color(c.red).shrink());
                } else if ok && is_ipc {
                    row_el =
                        row_el.child(text("✓").font(tokens::text_xs()).color(c.green).shrink());
                }
                logs = logs.child(row_el);
            }
        }

        let body = col()
            .w_full()
            .max_h(350.0)
            .px(tokens::SPACE_2_5)
            .py(tokens::SPACE_2)
            .gap(tokens::SPACE_1)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(section_title(s.tr("debug.metrics").into(), c))
            .child(metric_row(
                "FPS",
                if fps > 0.0 {
                    format!("{fps:.0}")
                } else {
                    "—".into()
                },
                fps_color,
                c,
            ))
            .child(metric_row(s.tr("debug.memory"), mem_text, c.text, c))
            .child(metric_row(
                "JS Heap",
                s.tr("debug.notApplicable").to_string(),
                c.text_tertiary,
                c,
            ))
            .child(metric_row("主题", s.settings.app_theme.clone(), c.text, c))
            .child(metric_row(
                "字体大小",
                format!("{} px", s.settings.font_size),
                c.text,
                c,
            ))
            .child(metric_row(
                "单元格尺寸",
                format!("{cw:.1} × {ch:.1}"),
                c.text,
                c,
            ))
            .child(metric_row("当前标签", active, c.text, c))
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .pt(tokens::SPACE_2)
                    .child(section_title(
                        format!("{} ({})", s.tr("debug.ipc"), s.debug_logs.len()),
                        c,
                    ))
                    .child(
                        row()
                            .gap(tokens::SPACE_1)
                            .child(
                                row()
                                    .key("debug-clear")
                                    .role("button")
                                    .label(s.tr("debug.clear").to_string())
                                    .focusable(true)
                                    .press_on_return()
                                    .no_focus_ring()
                                    .cursor(rune::Cursor::Pointer)
                                    .h(22.0)
                                    .px(tokens::SPACE_1_5)
                                    .center()
                                    .radius(tokens::RADIUS_SM)
                                    .fill(Color::TRANSPARENT)
                                    .border(tokens::HAIRLINE, c.border)
                                    .hover_fill(c.bg_hover)
                                    .on_press(|s: &mut State, tx: &mut Tx| {
                                        s.debug_logs.clear();
                                        tx.instant();
                                    })
                                    .child(
                                        text(s.tr("debug.clear"))
                                            .font(tokens::text(
                                                tokens::FONT_XS - 1.0,
                                                tokens::WEIGHT_REGULAR,
                                            ))
                                            .color(c.text_secondary),
                                    ),
                            )
                            .child(
                                row()
                                    .key("debug-export")
                                    .role("button")
                                    .label(s.tr("debug.export").to_string())
                                    .focusable(true)
                                    .press_on_return()
                                    .no_focus_ring()
                                    .cursor(rune::Cursor::Pointer)
                                    .h(22.0)
                                    .px(tokens::SPACE_1_5)
                                    .center()
                                    .radius(tokens::RADIUS_SM)
                                    .fill(Color::TRANSPARENT)
                                    .border(tokens::HAIRLINE, c.border)
                                    .hover_fill(c.bg_hover)
                                    .on_press(|s: &mut State, tx: &mut Tx| {
                                        s.export_debug_logs(tx);
                                        tx.instant();
                                    })
                                    .child(
                                        text(s.tr("debug.export"))
                                            .font(tokens::text(
                                                tokens::FONT_XS - 1.0,
                                                tokens::WEIGHT_REGULAR,
                                            ))
                                            .color(c.text_secondary),
                                    ),
                            ),
                    ),
            )
            .child(
                col()
                    .w_full()
                    .radius(tokens::RADIUS_SM)
                    .fill(c.bg_surface)
                    .border(tokens::HAIRLINE, c.border)
                    .px(tokens::SPACE_2)
                    .py(tokens::SPACE_0_5)
                    .child(logs),
            );
        panel = panel.child(body);
    }

    panel
}
