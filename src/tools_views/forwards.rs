//! 端口转发列表与规则表单弹窗。

use super::*;

// ── 端口转发弹窗 ──

pub(crate) fn modal_overlay(key: &'static str, child: El, c: &UiColors) -> El {
    el().key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .child(child)
}

pub(crate) fn tool_row_icon_btn(
    key: String,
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
        .size(24.0, 24.0)
        .center()
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .child(rune::icon(glyph, tokens::ICON_SM).color(c.text_tertiary))
}

pub fn forwards_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_forwards = false;
        s.forward_form = None;
        tx.instant();
    };
    let head_font = tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD);
    let header = row()
        .w_full()
        .items_center()
        .gap(tokens::SPACE_1_5)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(
            text(s.tr("manager.name"))
                .font(head_font)
                .color(c.text_tertiary)
                .grow(1.0)
                .align(rune::Align::Center),
        )
        .child(
            text(s.tr("forward.type"))
                .font(head_font)
                .color(c.text_tertiary)
                .w(54.0)
                .align(rune::Align::Center),
        )
        .child(
            text(s.tr("forward.listen"))
                .font(head_font)
                .color(c.text_tertiary)
                .w(110.0)
                .align(rune::Align::Center),
        )
        .child(
            text(s.tr("forward.target"))
                .font(head_font)
                .color(c.text_tertiary)
                .w(110.0)
                .align(rune::Align::Center),
        )
        .child(
            text(s.tr("forward.status"))
                .font(head_font)
                .color(c.text_tertiary)
                .w(56.0)
                .align(rune::Align::Center),
        )
        .child(el().w(72.0));

    let mut list = col().w_full().gap(tokens::SPACE_1).py(tokens::SPACE_1);
    if s.forwards.is_empty() {
        list = list.child(
            col()
                .w_full()
                .grow(1.0)
                .center()
                .gap(tokens::SPACE_2)
                .py(tokens::SPACE_6)
                .child(icon(&icons::TRANSFER_HORIZONTAL_LINEAR, 32.0).color(c.text_tertiary))
                .child(
                    text(s.tr("forward.empty"))
                        .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_MEDIUM))
                        .color(c.text_tertiary),
                ),
        );
    }
    for (i, f) in s.forwards.iter().enumerate() {
        let id = f.id.clone();
        let editing = f.id.clone();
        let deleting = f.id.clone();
        let is_running = f.status == ForwardStatus::Running;
        let (status_text, status_color) = match f.status {
            ForwardStatus::Running => (s.tr("forward.running").to_string(), c.green),
            ForwardStatus::Stopped => (s.tr("forward.stopped").to_string(), c.text_tertiary),
            ForwardStatus::Failed => (s.tr("transfer.failed").to_string(), c.red),
        };
        let type_label = match f.direction {
            ForwardDirection::Local => s.tr("forward.local"),
            ForwardDirection::Remote => s.tr("forward.remote"),
            ForwardDirection::Dynamic => s.tr("forward.dynamic"),
        };
        let mut r = row()
            .key(format!("forward-row-{i}"))
            .role("row")
            .label(format!(
                "{} {} {} {}",
                f.description, type_label, f.listen, f.target
            ))
            .w_full()
            .h(28.0)
            .px(tokens::SPACE_2)
            .gap(tokens::SPACE_1_5)
            .items_center()
            .radius(tokens::RADIUS_SM)
            .fill(if is_running {
                c.bg_hover
            } else {
                Color::TRANSPARENT
            })
            .border(
                tokens::HAIRLINE,
                if is_running {
                    c.border
                } else {
                    Color::TRANSPARENT
                },
            )
            .hover_fill(c.bg_hover)
            .child(
                text(if f.description.is_empty() {
                    "—".to_string()
                } else {
                    f.description.clone()
                })
                .font(tokens::text_sm())
                .color(c.text)
                .grow(1.0)
                .min_w(0.0)
                .align(rune::Align::Center)
                .truncate(),
            )
            .child(
                text(type_label)
                    .font(tokens::text_sm())
                    .color(c.text_secondary)
                    .w(54.0)
                    .align(rune::Align::Center)
                    .truncate(),
            )
            .child(
                text(f.listen.clone())
                    .font(tokens::text_sm())
                    .color(c.text_secondary)
                    .w(110.0)
                    .align(rune::Align::Center)
                    .truncate(),
            )
            .child(
                text(f.target.clone())
                    .font(tokens::text_sm())
                    .color(c.text_secondary)
                    .w(110.0)
                    .align(rune::Align::Center)
                    .truncate(),
            )
            .child(
                row()
                    .w(56.0)
                    .justify_end()
                    .items_center()
                    .gap(tokens::SPACE_0_5)
                    .child(
                        text(status_text)
                            .font(tokens::text_xs())
                            .color(status_color)
                            .shrink(),
                    ),
            )
            .child(
                row()
                    .w(72.0)
                    .justify_end()
                    .items_center()
                    .gap(tokens::SPACE_0_5)
                    .child(if is_running {
                        tool_row_icon_btn(
                            format!("forward-stop-{i}"),
                            &icons::STOP_CIRCLE_LINEAR,
                            s.tr("forward.stop"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.stop_forward(&id);
                            tx.instant();
                        })
                    } else {
                        tool_row_icon_btn(
                            format!("forward-start-{i}"),
                            &icons::PLAY_CIRCLE_LINEAR,
                            s.tr("forward.start"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.start_existing_forward(&id);
                            tx.instant();
                        })
                    })
                    .child(
                        tool_row_icon_btn(
                            format!("forward-edit-{i}"),
                            &icons::PEN_LINEAR,
                            s.tr("forward.edit"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.edit_forward(&editing);
                            tx.instant();
                        }),
                    )
                    .child(
                        tool_row_icon_btn(
                            format!("forward-del-{i}"),
                            &icons::TRASH_BIN_TRASH_LINEAR,
                            s.tr("forward.delete"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.remove_forward(&deleting);
                            tx.instant();
                        }),
                    ),
            );
        if let Some(err) = &f.error {
            r = r.child(el());
            let _ = err;
        }
        list = list.child(r);
    }

    let add_btn = row()
        .key("forward-new")
        .role("button")
        .label(s.tr("forward.addRule").to_string())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(rune::Cursor::Pointer)
        .h(tokens::CONTROL_MD)
        .px(tokens::SPACE_4)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .hover_fill(c.bg_hover)
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.start_forward_form();
            tx.instant();
        })
        .child(icon(&icons::ADD_CIRCLE_LINEAR, tokens::ICON_DEFAULT).color(c.text_secondary))
        .child(
            text(s.tr("forward.addRule"))
                .font(tokens::text_sm_medium())
                .color(c.text),
        );

    let dialog = col()
        .key("forwards-dialog")
        .role("dialog")
        .label(s.tr("forward.title"))
        .w(if s.mobile { 350.0 } else { 600.0 })
        .h(if s.mobile { 560.0 } else { 500.0 })
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(tokens::SPACE_2)
                .px(tokens::SPACE_4)
                .py(tokens::SPACE_2_5)
                .child(
                    icon(&icons::TRANSFER_HORIZONTAL_LINEAR, tokens::ICON_BUTTON).color(c.accent),
                )
                .child(
                    text(s.tr("forward.title"))
                        .font(tokens::text(tokens::FONT_LG, tokens::WEIGHT_SEMIBOLD))
                        .color(c.text)
                        .grow(1.0),
                )
                .child(
                    icon_btn_small(
                        "forwards-close",
                        &icons::CLOSE_LINEAR,
                        s.tr("common.close"),
                        c,
                    )
                    .on_press(close),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(tokens::SPACE_4)
                .pt(tokens::SPACE_2)
                .child(header)
                .child(
                    col()
                        .key("forwards-scroll")
                        .w_full()
                        .grow(1.0)
                        .min_h(0.0)
                        .scroll(ScrollSpec {
                            stick_bottom: false,
                        })
                        .child(list),
                )
                .child(row().w_full().pt(tokens::SPACE_2).child(add_btn)),
        );
    modal_overlay("forwards-overlay", dialog, c)
}

pub fn forward_form_modal(s: &State, c: &UiColors) -> El {
    let Some(form) = &s.forward_form else {
        return el();
    };
    let close = |s: &mut State, tx: &mut Tx| {
        s.forward_form = None;
        tx.instant();
    };
    let config_label = form
        .config_id
        .as_ref()
        .and_then(|id| s.configs.iter().find(|c| &c.id == id))
        .map(|c| format!("{} ({}@{})", c.name, c.username, c.host))
        .unwrap_or_else(|| s.tr("common.default").to_string());
    let dir = match form.direction {
        ForwardDirection::Local => 0,
        ForwardDirection::Remote => 1,
        ForwardDirection::Dynamic => 2,
    };
    let dir_chips = row()
        .gap(tokens::SPACE_1)
        .child(
            choice_button(
                "fw-dir-local".into(),
                s.tr("forward.local").into(),
                dir == 0,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.forward_form {
                    f.direction = ForwardDirection::Local;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "fw-dir-remote".into(),
                s.tr("forward.remote").into(),
                dir == 1,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.forward_form {
                    f.direction = ForwardDirection::Remote;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "fw-dir-dynamic".into(),
                s.tr("forward.dynamic").into(),
                dir == 2,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.forward_form {
                    f.direction = ForwardDirection::Dynamic;
                }
                tx.instant();
            }),
        );

    let edit_desc: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.forward_form.as_mut().unwrap().description;
    let edit_lh: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.forward_form.as_mut().unwrap().listen_host;
    let edit_lp: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.forward_form.as_mut().unwrap().listen_port;
    let edit_th: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.forward_form.as_mut().unwrap().target_host;
    let edit_tp: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.forward_form.as_mut().unwrap().target_port;

    let field = |key: &'static str,
                 label: String,
                 placeholder: String,
                 edit: &TextEdit,
                 edit_key: fn(&mut State) -> &mut TextEdit| {
        col()
            .w_full()
            .gap(tokens::SPACE_1)
            .child(
                text(label.clone())
                    .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                    .color(c.text_secondary),
            )
            .child(
                single_line(edit, BODY)
                    .key(key)
                    .label(label)
                    .placeholder(placeholder, c.text_tertiary)
                    .color(c.text)
                    .single_line()
                    .w_full()
                    .h(34.0)
                    .px(tokens::SPACE_2_5)
                    .radius(tokens::RADIUS_MD)
                    .fill(c.bg_base)
                    .border(tokens::HAIRLINE, c.border)
                    .focus_border(c.accent)
                    .on_edit(edit_key),
            )
    };

    let is_dynamic = dir == 2;
    let mut content = col()
        .w_full()
        .gap(tokens::SPACE_2_5)
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_1)
                .child(
                    text(s.tr("sidebar.connections"))
                        .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                        .color(c.text_secondary),
                )
                .child(row().child(
                    ui_button("fw-config", &format!("{config_label}  ▾"), false, c).on_press(
                        |s: &mut State, tx: &mut Tx| {
                            s.open_picker_for(PickerTarget::ForwardConfig);
                            tx.instant();
                        },
                    ),
                )),
        )
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_1)
                .child(
                    text(s.tr("forward.direction"))
                        .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                        .color(c.text_secondary),
                )
                .child(dir_chips),
        )
        .child(field(
            "fw-desc",
            s.tr("forward.description").into(),
            s.tr("forward.descriptionPlaceholder").into(),
            &form.description,
            edit_desc,
        ))
        .child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .child(col().grow(1.0).min_w(0.0).child(field(
                    "fw-listen-host",
                    s.tr("forward.listenHost").into(),
                    s.tr("forward.listenHostPlaceholder").into(),
                    &form.listen_host,
                    edit_lh,
                )))
                .child(col().w(100.0).child(field(
                    "fw-listen-port",
                    s.tr("forward.listenPort").into(),
                    s.tr("forward.listenPortPlaceholder").into(),
                    &form.listen_port,
                    edit_lp,
                ))),
        );
    if !is_dynamic {
        content = content.child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .child(col().grow(1.0).min_w(0.0).child(field(
                    "fw-target-host",
                    s.tr("forward.targetHost").into(),
                    s.tr("forward.targetHostPlaceholder").into(),
                    &form.target_host,
                    edit_th,
                )))
                .child(col().w(100.0).child(field(
                    "fw-target-port",
                    s.tr("forward.targetPort").into(),
                    s.tr("forward.targetPortPlaceholder").into(),
                    &form.target_port,
                    edit_tp,
                ))),
        );
    }
    let mut dialog = col()
        .key("forward-form-dialog")
        .role("dialog")
        .label(s.tr("forward.title"))
        .w(if s.mobile { 340.0 } else { 500.0 })
        .h(480.0)
        .padding(tokens::SPACE_4 + 2.0)
        .gap(tokens::SPACE_3)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(dialog_title(
            &icons::TRANSFER_HORIZONTAL_LINEAR,
            s.tr("forward.title"),
            c,
        ))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(content),
        );
    if let Some(err) = &form.error {
        dialog = dialog.child(text(err.clone()).font(LABEL).color(c.red));
    }
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("fw-cancel", s.tr("common.cancel"), false, c).on_press(close))
            .child(
                ui_button("fw-start", s.tr("forward.start"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.start_forward(tx)),
            ),
    );
    modal_overlay("forward-form-overlay", dialog, c)
}
