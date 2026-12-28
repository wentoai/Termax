//! 跳板机与代理配置弹窗外壳。

use super::*;

pub fn bastion_form_modal(s: &State, c: &UiColors) -> El {
    let Some(form) = &s.bastion_form else {
        return el();
    };
    let close = |s: &mut State, tx: &mut Tx| {
        s.bastion_form = None;
        tx.instant();
    };
    let chips = row()
        .gap(tokens::SPACE_1)
        .child(
            choice_button(
                "bf-auth-password".into(),
                s.tr("form.authPassword").into(),
                form.auth_kind == AuthKind::Password,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.bastion_form {
                    f.auth_kind = AuthKind::Password;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "bf-auth-key".into(),
                s.tr("form.authKey").into(),
                form.auth_kind == AuthKind::Key,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.bastion_form {
                    f.auth_kind = AuthKind::Key;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "bf-auth-cred".into(),
                s.tr("form.authCredential").into(),
                form.auth_kind == AuthKind::Credential,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.bastion_form {
                    f.auth_kind = AuthKind::Credential;
                }
                tx.instant();
            }),
        );
    let f_name: fn(&mut State) -> &mut TextEdit = |s| &mut s.bastion_form.as_mut().unwrap().name;
    let f_host: fn(&mut State) -> &mut TextEdit = |s| &mut s.bastion_form.as_mut().unwrap().host;
    let f_port: fn(&mut State) -> &mut TextEdit = |s| &mut s.bastion_form.as_mut().unwrap().port;
    let f_user: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.bastion_form.as_mut().unwrap().username;
    let f_pw: fn(&mut State) -> &mut TextEdit = |s| &mut s.bastion_form.as_mut().unwrap().password;
    let f_path: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.bastion_form.as_mut().unwrap().key_path;
    let f_pass: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.bastion_form.as_mut().unwrap().key_passphrase;
    let title = if form.editing_index.is_some() {
        s.tr("manager.edit")
    } else {
        s.tr("form.addBastion")
    };
    let mut body = col()
        .w_full()
        .gap(tokens::SPACE_2_5)
        .child(input_field(
            "bf-name",
            s.tr("manager.name").into(),
            &form.name,
            c,
            f_name,
            true,
        ))
        .child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .child(col().grow(1.0).min_w(0.0).child(input_field(
                    "bf-host",
                    s.tr("form.host").into(),
                    &form.host,
                    c,
                    f_host,
                    false,
                )))
                .child(col().w(88.0).child(input_field(
                    "bf-port",
                    s.tr("form.port").into(),
                    &form.port,
                    c,
                    f_port,
                    false,
                ))),
        )
        .child(input_field(
            "bf-user",
            s.tr("form.username").into(),
            &form.username,
            c,
            f_user,
            false,
        ))
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_1)
                .child(
                    text(s.tr("form.authMethod"))
                        .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                        .color(c.text_secondary),
                )
                .child(chips),
        );
    match form.auth_kind {
        AuthKind::Password => {
            body = body.child(input_field(
                "bf-password",
                s.tr("form.password").into(),
                &form.password,
                c,
                f_pw,
                false,
            ));
        }
        AuthKind::Key => {
            body = body
                .child(input_field(
                    "bf-key-path",
                    s.tr("form.keyPath").into(),
                    &form.key_path,
                    c,
                    f_path,
                    false,
                ))
                .child(input_field(
                    "bf-key-pass",
                    s.tr("form.passphrase").into(),
                    &form.key_passphrase,
                    c,
                    f_pass,
                    false,
                ));
        }
        AuthKind::Credential => {
            let name = form
                .credential_id
                .as_ref()
                .and_then(|id| credential_store::find_by_id(id))
                .map(|c| c.name)
                .unwrap_or_else(|| s.tr("common.default").to_string());
            body = body.child(
                ui_button("bf-cred-pick", &format!("{name}  ▾"), false, c).on_press(
                    |s: &mut State, tx: &mut Tx| {
                        s.open_picker_for(PickerTarget::BastionCredential);
                        tx.instant();
                    },
                ),
            );
        }
    }
    let mut dialog = col()
        .key("bastion-form-dialog")
        .role("dialog")
        .label(title.to_string())
        .w(if s.mobile { 340.0 } else { 500.0 })
        .padding(tokens::SPACE_4 + 2.0)
        .gap(tokens::SPACE_2_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(dialog_title(&icons::SERVER_SQUARE_LINEAR, title, c))
        .child(body);
    if let Some(err) = &form.error {
        dialog = dialog.child(text(err.clone()).font(LABEL).color(c.red));
    }
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("bf-cancel", s.tr("common.cancel"), false, c).on_press(close))
            .child(
                ui_button("bf-save", s.tr("common.save"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.save_bastion_form(tx)),
            ),
    );
    modal_overlay("bastion-form-overlay", dialog, c)
}

pub fn proxy_form_modal(s: &State, c: &UiColors) -> El {
    let Some(form) = &s.proxy_form else {
        return el();
    };
    let close = |s: &mut State, tx: &mut Tx| {
        s.proxy_form = None;
        tx.instant();
    };
    let f_host: fn(&mut State) -> &mut TextEdit = |s| &mut s.proxy_form.as_mut().unwrap().host;
    let f_port: fn(&mut State) -> &mut TextEdit = |s| &mut s.proxy_form.as_mut().unwrap().port;
    let f_user: fn(&mut State) -> &mut TextEdit = |s| &mut s.proxy_form.as_mut().unwrap().username;
    let f_pw: fn(&mut State) -> &mut TextEdit = |s| &mut s.proxy_form.as_mut().unwrap().password;
    let chips = row()
        .gap(tokens::SPACE_1)
        .child(
            choice_button(
                "pf-http".into(),
                s.tr("form.proxyHttp").into(),
                !form.is_socks5,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.proxy_form {
                    f.is_socks5 = false;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "pf-socks5".into(),
                s.tr("form.proxySocks5").into(),
                form.is_socks5,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.proxy_form {
                    f.is_socks5 = true;
                }
                tx.instant();
            }),
        );
    let mut dialog = col()
        .key("proxy-form-dialog")
        .role("dialog")
        .label(s.tr("form.proxy"))
        .w(if s.mobile { 340.0 } else { 440.0 })
        .padding(tokens::SPACE_4 + 2.0)
        .gap(tokens::SPACE_2_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(dialog_title(
            &icons::PLUG_CIRCLE_LINEAR,
            s.tr("form.proxy"),
            c,
        ))
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_1)
                .child(
                    text(s.tr("form.proxyType"))
                        .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                        .color(c.text_secondary),
                )
                .child(chips),
        )
        .child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .child(col().grow(1.0).min_w(0.0).child(input_field(
                    "pf-host",
                    s.tr("form.host").into(),
                    &form.host,
                    c,
                    f_host,
                    true,
                )))
                .child(col().w(88.0).child(input_field(
                    "pf-port",
                    s.tr("form.port").into(),
                    &form.port,
                    c,
                    f_port,
                    false,
                ))),
        )
        .child(input_field(
            "pf-user",
            s.tr("form.username").into(),
            &form.username,
            c,
            f_user,
            false,
        ))
        .child(input_field(
            "pf-password",
            s.tr("form.password").into(),
            &form.password,
            c,
            f_pw,
            false,
        ));
    if let Some(err) = &form.error {
        dialog = dialog.child(text(err.clone()).font(LABEL).color(c.red));
    }
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("pf-cancel", s.tr("common.cancel"), false, c).on_press(close))
            .child(
                ui_button("pf-save", s.tr("common.save"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.save_proxy_form(tx)),
            ),
    );
    modal_overlay("proxy-form-overlay", dialog, c)
}

// 保留引用避免未使用导入
#[allow(dead_code)]
pub(crate) fn _unused() {
    let _ = Cursor::Pointer;
}
