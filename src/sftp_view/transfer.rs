//! SFTP 传输历史悬浮面板。

use super::*;

pub(crate) fn transfer_history_panel(s: &State, sftp: &SftpState, c: &UiColors) -> El {
    let mut body = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1_5)
        .gap(tokens::SPACE_0_5)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let active: Vec<&TransferItem> = sftp
        .transfers
        .iter()
        .filter(|t| t.status == TransferStatus::Running)
        .collect();
    if !active.is_empty() {
        body = body.child(
            text(format!(
                "{} ({})",
                s.tr("transfer.activeTransfers"),
                active.len()
            ))
            .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD))
            .color(c.text_tertiary)
            .px(tokens::SPACE_0_5)
            .py(tokens::SPACE_1),
        );
        for (i, item) in active.iter().enumerate() {
            let frac = if item.total_bytes > 0 {
                (item.bytes_written as f32 / item.total_bytes as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let id = item.id.clone();
            body = body.child(
                col()
                    .key(format!("active-xfer-{i}"))
                    .w_full()
                    .px(tokens::SPACE_1)
                    .py(tokens::SPACE_0_5)
                    .gap(tokens::SPACE_0_5)
                    .radius(tokens::RADIUS_SM)
                    .fill(c.bg_hover)
                    .child(
                        row()
                            .w_full()
                            .items_center()
                            .gap(tokens::SPACE_1_5)
                            .child(
                                icon(
                                    match item.direction {
                                        TransferDirection::Upload => &icons::UPLOAD_LINEAR,
                                        TransferDirection::Download => &icons::DOWNLOAD_LINEAR,
                                    },
                                    tokens::ICON_DEFAULT,
                                )
                                .color(c.accent),
                            )
                            .child(
                                text(item.file_name.clone())
                                    .font(tokens::text_xs())
                                    .color(c.text_secondary)
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .truncate(),
                            )
                            .child(
                                text(format!("{:.0}%", frac * 100.0))
                                    .font(tokens::text_xs())
                                    .color(c.text_secondary),
                            )
                            .child(
                                sftp_icon_btn(
                                    format!("xfer-cancel-{i}"),
                                    &icons::STOP_CIRCLE_LINEAR,
                                    s.tr("transfer.cancel"),
                                    c,
                                )
                                .on_press(
                                    move |s: &mut State, tx: &mut Tx| {
                                        s.sftp_cancel_transfer(&id);
                                        tx.instant();
                                    },
                                ),
                            ),
                    )
                    .child(
                        row()
                            .w_full()
                            .items_center()
                            .gap(tokens::SPACE_1)
                            .child(
                                row()
                                    .grow(1.0)
                                    .h(3.0)
                                    .radius(tokens::RADIUS_XS)
                                    .fill(c.bg_base)
                                    .child(
                                        el().grow(frac.max(0.001))
                                            .h(3.0)
                                            .radius(tokens::RADIUS_XS)
                                            .fill(c.accent),
                                    )
                                    .child(el().grow((1.0 - frac).max(0.001))),
                            )
                            .child(
                                text(if item.speed_bps > 0 {
                                    format!("{}/s", format_size(item.speed_bps))
                                } else {
                                    String::new()
                                })
                                .font(tokens::text_xs())
                                .color(c.text_tertiary),
                            )
                            .child(
                                text(format_size(item.bytes_written))
                                    .font(tokens::text_xs())
                                    .color(c.text_tertiary),
                            ),
                    ),
            );
        }
    }
    if !s.transfer_history.is_empty() {
        body = body.child(
            text(format!(
                "{} ({})",
                s.tr("transfer.history"),
                s.transfer_history.len()
            ))
            .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD))
            .color(c.text_tertiary)
            .px(tokens::SPACE_0_5)
            .py(tokens::SPACE_1),
        );
        for (i, h) in s.transfer_history.iter().rev().enumerate() {
            let idx = s.transfer_history.len() - 1 - i;
            let (glyph, color) = if h.cancelled {
                (&icons::CLOCK_CIRCLE_LINEAR, c.text_tertiary)
            } else if h.success {
                (&icons::CHECK_CIRCLE_BOLD, c.green)
            } else {
                (&icons::CLOSE_CIRCLE_BOLD, c.red)
            };
            let mut sub = format!("{} · {}", format_size(h.bytes), format_time(h.time));
            if let Some(err) = &h.error {
                sub = format!("{sub} · {err}");
            }
            body = body.child(
                row()
                    .key(format!("hist-{i}"))
                    .w_full()
                    .px(tokens::SPACE_1)
                    .py(tokens::SPACE_0_5)
                    .gap(tokens::SPACE_1_5)
                    .items_center()
                    .radius(tokens::RADIUS_SM)
                    .hover_fill(c.bg_hover)
                    .child(icon(glyph, tokens::ICON_DEFAULT).color(color))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(tokens::SPACE_0_5)
                            .child(
                                text(h.file_name.clone())
                                    .font(tokens::text_xs())
                                    .color(c.text_secondary)
                                    .truncate(),
                            )
                            .child(
                                text(sub)
                                    .font(tokens::text_xs())
                                    .color(c.text_tertiary)
                                    .truncate(),
                            ),
                    )
                    .child(
                        sftp_icon_btn(
                            format!("hist-del-{i}"),
                            &icons::TRASH_BIN_TRASH_LINEAR,
                            s.tr("transfer.delete"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            if idx < s.transfer_history.len() {
                                s.transfer_history.remove(idx);
                            }
                            tx.instant();
                        }),
                    ),
            );
        }
    }
    if active.is_empty() && s.transfer_history.is_empty() {
        body = body.child(
            col()
                .w_full()
                .grow(1.0)
                .center()
                .gap(tokens::SPACE_2)
                .child(icon(&icons::CLOCK_CIRCLE_LINEAR, 28.0).color(c.text_tertiary))
                .child(
                    text(s.tr("transfer.emptyHistory"))
                        .font(tokens::text_sm_medium())
                        .color(c.text_tertiary),
                ),
        );
    }
    let mut panel = col()
        .key("sftp-transfer-history")
        .w(360.0)
        .h(400.0)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .radius(tokens::RADIUS_LG)
        .shadow(8.0, 32.0, Color::BLACK.alpha(0.25))
        .paint_order(30)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(tokens::SPACE_1_5)
                .px(tokens::SPACE_2_5)
                .py(tokens::SPACE_1_5)
                .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
                .child(icon(&icons::CLOCK_CIRCLE_LINEAR, tokens::ICON_SM).color(c.text_tertiary))
                .child(
                    text(s.tr("transfer.history").to_uppercase())
                        .font(tokens::text_xs_semibold())
                        .color(c.text_tertiary)
                        .grow(1.0),
                )
                .child(
                    sftp_icon_btn(
                        "transfer-history-close",
                        &icons::CLOSE_LINEAR,
                        s.tr("transfer.close"),
                        c,
                    )
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        if let Some(sf) = &mut s.sftp {
                            sf.show_history = false;
                        }
                        tx.instant();
                    }),
                ),
        )
        .child(body);
    if !s.transfer_history.is_empty() {
        panel = panel.child(
            row()
                .w_full()
                .justify_end()
                .px(tokens::SPACE_2)
                .py(tokens::SPACE_1)
                .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
                .child(
                    row()
                        .key("transfer-clear-all")
                        .role("button")
                        .label(s.tr("transfer.clearAll").to_string())
                        .focusable(true)
                        .press_on_return()
                        .no_focus_ring()
                        .cursor(Cursor::Pointer)
                        .px(tokens::SPACE_1_5)
                        .h(24.0)
                        .items_center()
                        .radius(tokens::RADIUS_SM)
                        .hover_fill(c.bg_hover)
                        .child(
                            text(s.tr("transfer.clearAll"))
                                .font(tokens::text_xs())
                                .color(c.text_tertiary),
                        )
                        .on_press(|s: &mut State, tx: &mut Tx| {
                            s.transfer_history.clear();
                            tx.instant();
                        }),
                ),
        );
    }
    panel
}
