//! 连接编辑表单字段与基本设置页。

use super::*;

// ── 连接编辑表单（对齐原版 ConnectionManager：600×500 左侧导航 + 内容 + 底部操作栏） ──

pub(crate) fn conn_input(
    key: &'static str,
    label: &str,
    placeholder: &str,
    edit: &TextEdit,
    edit_key: fn(&mut State) -> &mut TextEdit,
    secure: bool,
    autofocus: bool,
    c: &UiColors,
) -> El {
    let mut field = single_line(edit, tokens::text(tokens::FONT_LG, tokens::WEIGHT_REGULAR))
        .key(key)
        .label(label.to_string())
        .placeholder(placeholder.to_string(), c.text_tertiary)
        .color(c.text)
        .single_line()
        .w_full()
        .h(tokens::CONTROL_LG)
        .px(tokens::SPACE_3)
        .py(tokens::SPACE_1)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .border(tokens::HAIRLINE, Color::TRANSPARENT)
        .focus_border(c.border_focus)
        .shadow(tokens::shadow::SM_Y, tokens::shadow::SM_BLUR, c.shadow_sm)
        .on_edit(edit_key);
    if secure {
        field = field.secure();
    }
    if autofocus {
        field = field.autofocus();
    }
    field
}

/// 原版 ConnectionForm Row：固定 70px 右对齐标签 + 控件
pub(crate) fn conn_row(label: &str, control: El, c: &UiColors) -> El {
    row()
        .w_full()
        .gap(tokens::SPACE_2)
        .items_center()
        .child(
            text(label.to_string())
                .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_MEDIUM))
                .color(c.text_secondary)
                .w(70.0)
                .shrink()
                .align(rune::Align::End),
        )
        .child(control.grow(1.0).min_w(0.0))
}

pub(crate) fn conn_nav_item(
    key: &'static str,
    glyph: &'static rune::Icon,
    label: String,
    active: bool,
    tab: ManagerTab,
    c: &UiColors,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .w_full()
        .h(30.0)
        .px(tokens::SPACE_2)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(if active {
            c.accent_muted
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(if active { c.accent_muted } else { c.bg_hover })
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Some(f) = &mut s.conn_form {
                f.tab = tab;
            }
            tx.instant();
        })
        .child(icon(glyph, tokens::ICON_MD).color(if active { c.accent } else { c.text_secondary }))
        .child(
            text(label)
                .font(tokens::text(
                    tokens::FONT_SM,
                    if active {
                        tokens::WEIGHT_MEDIUM
                    } else {
                        tokens::WEIGHT_REGULAR
                    },
                ))
                .color(if active { c.accent } else { c.text_secondary }),
        )
}

pub(crate) fn conn_general_tab(s: &State, form: &ConnEditForm, c: &UiColors) -> El {
    let edit_name: fn(&mut State) -> &mut TextEdit = |s| &mut s.conn_form.as_mut().unwrap().name;
    let edit_group: fn(&mut State) -> &mut TextEdit = |s| &mut s.conn_form.as_mut().unwrap().group;
    let edit_host: fn(&mut State) -> &mut TextEdit = |s| &mut s.conn_form.as_mut().unwrap().host;
    let edit_port: fn(&mut State) -> &mut TextEdit = |s| &mut s.conn_form.as_mut().unwrap().port;
    let edit_user: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().username;
    let edit_pw: fn(&mut State) -> &mut TextEdit = |s| &mut s.conn_form.as_mut().unwrap().password;
    let edit_path: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().key_path;
    let edit_pass: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().key_passphrase;

    // 主机行：主机输入 + “端口”提示 + 70px 端口输入（原版布局）
    let host_row = row()
        .gap(tokens::SPACE_2)
        .items_center()
        .child(
            conn_input(
                "cf-host",
                s.tr("manager.host"),
                s.tr("manager.host"),
                &form.host,
                edit_host,
                false,
                false,
                c,
            )
            .grow(1.0),
        )
        .child(
            text(s.tr("manager.port"))
                .font(tokens::text_xs())
                .color(c.text_tertiary)
                .shrink(),
        )
        .child(
            conn_input(
                "cf-port",
                s.tr("manager.port"),
                "22",
                &form.port,
                edit_port,
                false,
                false,
                c,
            )
            .w(70.0)
            .shrink_by(0.0),
        );

    let auth_chips = row()
        .gap(tokens::SPACE_1)
        .child(
            choice_button(
                "auth-password".into(),
                s.tr("form.authPassword").into(),
                form.auth_kind == AuthKind::Password,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.conn_form {
                    f.auth_kind = AuthKind::Password;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "auth-key".into(),
                s.tr("form.authKey").into(),
                form.auth_kind == AuthKind::Key,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.conn_form {
                    f.auth_kind = AuthKind::Key;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "auth-cred".into(),
                s.tr("form.authCredential").into(),
                form.auth_kind == AuthKind::Credential,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.conn_form {
                    f.auth_kind = AuthKind::Credential;
                }
                tx.instant();
            }),
        );

    let mut body = col()
        .w_full()
        .gap(tokens::SPACE_3_5)
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_1_5)
                .child(conn_row(
                    s.tr("manager.name"),
                    conn_input(
                        "cf-name",
                        s.tr("manager.name"),
                        s.tr("manager.namePlaceholder"),
                        &form.name,
                        edit_name,
                        false,
                        true,
                        c,
                    ),
                    c,
                ))
                .child(conn_row(s.tr("manager.host"), host_row, c))
                .child(conn_row(
                    s.tr("manager.username"),
                    conn_input(
                        "cf-user",
                        s.tr("manager.username"),
                        s.tr("manager.usernamePlaceholder"),
                        &form.username,
                        edit_user,
                        false,
                        false,
                        c,
                    ),
                    c,
                ))
                .child(conn_row(
                    s.tr("manager.group"),
                    conn_input(
                        "cf-group",
                        s.tr("manager.group"),
                        s.tr("manager.group"),
                        &form.group,
                        edit_group,
                        false,
                        false,
                        c,
                    ),
                    c,
                )),
        )
        .child(col().w_full().gap(tokens::SPACE_1_5).child(conn_row(
            s.tr("manager.authType"),
            auth_chips,
            c,
        )));

    match form.auth_kind {
        AuthKind::Password => {
            let eye = el()
                .key("cf-pw-toggle")
                .role("button")
                .label(s.tr("manager.password"))
                .focusable(true)
                .press_on_return()
                .no_focus_ring()
                .cursor(Cursor::Pointer)
                .size(tokens::CONTROL_ICON, tokens::CONTROL_ICON)
                .center()
                .radius(tokens::RADIUS_SM)
                .hover_fill(c.bg_hover)
                .child(
                    icon(
                        if form.show_password {
                            &icons::EYE_CLOSED_LINEAR
                        } else {
                            &icons::EYE_LINEAR
                        },
                        tokens::ICON_DEFAULT,
                    )
                    .color(c.text_tertiary),
                )
                .on_press(|s: &mut State, tx: &mut Tx| {
                    if let Some(f) = &mut s.conn_form {
                        f.show_password = !f.show_password;
                    }
                    tx.instant();
                });
            let pw_input = conn_input(
                "cf-password",
                s.tr("manager.password"),
                s.tr("manager.password"),
                &form.password,
                edit_pw,
                !form.show_password,
                false,
                c,
            );
            body = body.child(conn_row(
                s.tr("manager.password"),
                row()
                    .gap(tokens::SPACE_1)
                    .items_center()
                    .child(pw_input.grow(1.0))
                    .child(eye),
                c,
            ));
        }
        AuthKind::Key => {
            let key_row = row()
                .gap(tokens::SPACE_1_5)
                .items_center()
                .child(
                    conn_input(
                        "cf-key-path",
                        s.tr("form.keyPath"),
                        s.tr("form.keyPath"),
                        &form.key_path,
                        edit_path,
                        false,
                        false,
                        c,
                    )
                    .grow(1.0),
                )
                .child(
                    el().key("cf-key-browse")
                        .role("button")
                        .label(s.tr("form.pickFile"))
                        .focusable(true)
                        .press_on_return()
                        .no_focus_ring()
                        .cursor(Cursor::Pointer)
                        .size(tokens::CONTROL_ICON, tokens::CONTROL_ICON)
                        .center()
                        .radius(tokens::RADIUS_SM)
                        .hover_fill(c.bg_hover)
                        .child(
                            icon(&icons::FOLDER_OPEN_LINEAR, tokens::ICON_DEFAULT)
                                .color(c.text_tertiary),
                        )
                        .on_press(|_s: &mut State, tx: &mut Tx| {
                            tx.open_file(
                                FileDialogOptions {
                                    title: "选择私钥文件".into(),
                                    ..FileDialogOptions::default()
                                },
                                |s: &mut State, result, tx: &mut Tx| {
                                    if let Ok(Some(path)) = result
                                        && let Some(f) = &mut s.conn_form
                                    {
                                        f.key_path = TextEdit::new(
                                            path.to_string_lossy().replace('\\', "/"),
                                        );
                                        f.error = None;
                                    }
                                    tx.instant();
                                },
                            );
                        }),
                );
            body = body
                .child(conn_row(s.tr("form.keyPath"), key_row, c))
                .child(conn_row(
                    s.tr("form.passphrase"),
                    conn_input(
                        "cf-key-pass",
                        s.tr("form.passphrase"),
                        s.tr("form.passphrase"),
                        &form.key_passphrase,
                        edit_pass,
                        true,
                        false,
                        c,
                    ),
                    c,
                ));
        }
        AuthKind::Credential => {
            let cred_name = form
                .credential_id
                .as_ref()
                .and_then(|id| credential_store::find_by_id(id))
                .map(|c| c.name)
                .unwrap_or_else(|| s.tr("common.default").to_string());
            let picker = row()
                .key("cf-cred-pick")
                .role("button")
                .label(cred_name.clone())
                .focusable(true)
                .press_on_return()
                .no_focus_ring()
                .cursor(Cursor::Pointer)
                .w_full()
                .h(tokens::CONTROL_LG)
                .px(tokens::SPACE_3)
                .gap(tokens::SPACE_2)
                .items_center()
                .justify_between()
                .radius(tokens::RADIUS_MD)
                .fill(c.bg_surface)
                .hover_fill(c.bg_hover)
                .shadow(tokens::shadow::SM_Y, tokens::shadow::SM_BLUR, c.shadow_sm)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.open_picker_for(PickerTarget::Credential);
                    tx.instant();
                })
                .child(
                    text(cred_name)
                        .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_REGULAR))
                        .color(c.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    icon(&icons::ALT_ARROW_DOWN_LINEAR, tokens::ICON_DEFAULT)
                        .color(c.text_tertiary),
                );
            body = body.child(conn_row(s.tr("form.authCredential"), picker, c));
        }
    }
    body
}
