//! 新建 SSH 连接弹窗表单（快捷连接入口）。

use super::*;

// ── 新建 SSH 连接 ──

pub(crate) fn form_field(
    key: &'static str,
    label: &'static str,
    edit_key: fn(&mut State) -> &mut TextEdit,
    s: &State,
    c: &UiColors,
    focused_first: bool,
) -> El {
    let edit: &TextEdit = match key {
        "field-name" => &s.form.name,
        "field-host" => &s.form.host,
        "field-port" => &s.form.port,
        "field-username" => &s.form.username,
        _ => &s.form.password,
    };
    let mut field = single_line(edit, BODY)
        .key(key)
        .label(label)
        .placeholder(label, c.text_tertiary)
        .color(c.text)
        .single_line()
        .w_full()
        .h(34.0)
        .px(tokens::SPACE_2_5)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_base)
        .border(tokens::HAIRLINE, c.border)
        .focus_border(c.accent)
        .on_edit(edit_key);
    if focused_first {
        field = field.autofocus();
    }
    col()
        .w_full()
        .gap(tokens::SPACE_1)
        .child(
            text(label)
                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                .color(c.text_secondary),
        )
        .child(field)
}

pub fn connection_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_form = false;
        s.form.error = None;
        s.focus_active_terminal(tx);
        tx.instant();
    };
    let dialog = col()
        .key("conn-dialog")
        .role("dialog")
        .label(s.tr("form.newSshTitle"))
        .w(if s.mobile {
            tokens::MOBILE_DIALOG_W
        } else {
            tokens::CONN_DIALOG_W
        })
        .padding(20.0)
        .gap(tokens::SPACE_3)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .modal_tx(true, close)
        .on_escape(close)
        .child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .items_center()
                .child(icon(&icons::ADD_SQUARE_OUTLINE, 20.0).color(c.accent))
                .child(
                    text(s.tr("form.newSshTitle"))
                        .font(tokens::text(tokens::FONT_XL, tokens::WEIGHT_SEMIBOLD))
                        .color(c.text),
                ),
        )
        .child(form_field(
            "field-name",
            s.tr("form.nameOptional"),
            |s| &mut s.form.name,
            s,
            c,
            true,
        ))
        .child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .child(col().grow(1.0).min_w(0.0).child(form_field(
                    "field-host",
                    s.tr("form.host"),
                    |s| &mut s.form.host,
                    s,
                    c,
                    false,
                )))
                .child(col().w(88.0).child(form_field(
                    "field-port",
                    s.tr("form.port"),
                    |s| &mut s.form.port,
                    s,
                    c,
                    false,
                ))),
        )
        .child(form_field(
            "field-username",
            s.tr("form.username"),
            |s| &mut s.form.username,
            s,
            c,
            false,
        ))
        .child(form_field(
            "field-password",
            s.tr("form.password"),
            |s| &mut s.form.password,
            s,
            c,
            false,
        ));
    let dialog = if let Some(err) = &s.form.error {
        dialog.child(
            text(err.clone())
                .key("form-error")
                .font(LABEL)
                .color(c.red)
                .w_full()
                .wrap(),
        )
    } else {
        dialog
    };
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("form-cancel", s.tr("common.cancel"), false, c).on_press(close))
            .child(
                ui_button("form-submit", s.tr("common.connect"), true, c).on_press(
                    |s: &mut State, tx: &mut Tx| {
                        s.submit_form(tx);
                    },
                ),
            ),
    );

    el().key("modal-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .child(dialog)
}
