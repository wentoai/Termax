//! 凭证表单字段内容（名称、类型、密钥/密码、标签）。

use super::*;

pub(crate) fn cred_form_body(s: &State, form: &CredentialForm, c: &UiColors) -> El {
    let edit_name: fn(&mut State) -> &mut TextEdit = |s| &mut s.cred_form.as_mut().unwrap().name;
    let edit_secret: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.cred_form.as_mut().unwrap().secret;
    let edit_tags: fn(&mut State) -> &mut TextEdit = |s| &mut s.cred_form.as_mut().unwrap().tags;
    let kind_row = row()
        .gap(tokens::SPACE_1_5)
        .child(cred_kind_chip(
            "cred-kind-key",
            &icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN,
            s.tr("cred.kindKey").into(),
            form.is_key,
            true,
            c,
        ))
        .child(cred_kind_chip(
            "cred-kind-password",
            &icons::LOCK_KEYHOLE_LINEAR,
            s.tr("cred.kindPassword").into(),
            !form.is_key,
            false,
            c,
        ));

    let mut body = col()
        .w_full()
        .gap(tokens::SPACE_3_5)
        .child(conn_row(
            s.tr("cred.name"),
            conn_input(
                "cred-name",
                s.tr("cred.name"),
                s.tr("cred.name"),
                &form.name,
                edit_name,
                false,
                true,
                c,
            ),
            c,
        ))
        .child(conn_row(s.tr("cred.kind"), kind_row, c));

    if form.is_key {
        let key_box: El = if !form.key_file_name.is_empty() {
            row()
                .key("cred-key-file-box")
                .grow(1.0)
                .min_w(0.0)
                .h(tokens::CONTROL_MD)
                .px(tokens::SPACE_2_5)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .radius(tokens::RADIUS_SM)
                .fill(c.bg_base)
                .border(tokens::HAIRLINE, c.border)
                .child(icon(&icons::KEY_LINEAR, tokens::ICON_SM).color(c.accent))
                .child(
                    text(form.key_file_name.clone())
                        .font(tokens::text_xs())
                        .color(c.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(s.tr("cred.keyImported"))
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                        .color(c.green)
                        .shrink(),
                )
        } else {
            row()
                .key("cred-key-file-pick")
                .role("button")
                .label(s.tr("cred.selectKeyFile").to_string())
                .focusable(true)
                .press_on_return()
                .no_focus_ring()
                .cursor(Cursor::Pointer)
                .grow(1.0)
                .h(tokens::CONTROL_MD)
                .px(tokens::SPACE_2_5)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .radius(tokens::RADIUS_SM)
                .fill(c.bg_base)
                .border(tokens::HAIRLINE, c.border_default)
                .hover_fill(c.accent_muted)
                .on_press(|_s: &mut State, tx: &mut Tx| open_cred_key_picker(tx))
                .child(
                    icon(&icons::UPLOAD_MINIMALISTIC_LINEAR, tokens::ICON_SM)
                        .color(c.text_tertiary),
                )
                .child(
                    text(s.tr("cred.selectKeyFile"))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary),
                )
        };
        let mut key_row = row().gap(tokens::SPACE_2).items_center().child(key_box);
        if !form.key_file_name.is_empty() {
            key_row = key_row.child(
                tiny_row_icon_btn(
                    "cred-key-reselect".into(),
                    &icons::REFRESH_LINEAR,
                    s.tr("cred.reselect"),
                    c,
                )
                .on_press(|_s: &mut State, tx: &mut Tx| open_cred_key_picker(tx)),
            );
        }
        body = body
            .child(conn_row(s.tr("cred.keyFile"), key_row, c))
            .child(conn_row(
                s.tr("cred.passphrase"),
                conn_input(
                    "cred-secret",
                    s.tr("cred.passphrase"),
                    s.tr("cred.passphraseOptional"),
                    &form.secret,
                    edit_secret,
                    true,
                    false,
                    c,
                ),
                c,
            ));
    } else {
        body = body.child(conn_row(
            s.tr("cred.secret"),
            conn_input(
                "cred-secret",
                s.tr("cred.secret"),
                s.tr("cred.passwordPlaceholder"),
                &form.secret,
                edit_secret,
                true,
                false,
                c,
            ),
            c,
        ));
    }
    body = body.child(conn_row(
        s.tr("cred.tags"),
        conn_input(
            "cred-tags",
            s.tr("cred.tags"),
            s.tr("cred.tagsHint"),
            &form.tags,
            edit_tags,
            false,
            false,
            c,
        ),
        c,
    ));
    if let Some(err) = &form.error {
        body = body.child(
            row()
                .w_full()
                .justify_end()
                .child(text(err.clone()).font(tokens::text_xs()).color(c.red)),
        );
    }
    body.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .pt(tokens::SPACE_2)
            .child(
                ui_button("cred-cancel", s.tr("common.cancel"), false, c).on_press(
                    |s: &mut State, tx: &mut Tx| {
                        s.cred_form = None;
                        tx.instant();
                    },
                ),
            )
            .child(
                ui_button("cred-save", s.tr("common.save"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.save_credential_form(tx)),
            ),
    )
}
