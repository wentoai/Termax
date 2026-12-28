//! 凭证表单弹窗与删除确认弹窗。

use super::*;

pub fn credential_form_modal(s: &State, c: &UiColors) -> El {
    let Some(form) = &s.cred_form else {
        return el();
    };
    let close = |s: &mut State, tx: &mut Tx| {
        s.cred_form = None;
        tx.instant();
    };
    let edit_name: fn(&mut State) -> &mut TextEdit = |s| &mut s.cred_form.as_mut().unwrap().name;
    let edit_secret: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.cred_form.as_mut().unwrap().secret;
    let edit_tags: fn(&mut State) -> &mut TextEdit = |s| &mut s.cred_form.as_mut().unwrap().tags;
    let edit_key_content: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.cred_form.as_mut().unwrap().key_content;

    let kind_row = row()
        .w_full()
        .gap(tokens::SPACE_1)
        .child(
            choice_button(
                "cred-kind-password".into(),
                s.tr("cred.kindPassword").into(),
                !form.is_key,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.cred_form {
                    f.is_key = false;
                    f.error = None;
                }
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "cred-kind-key".into(),
                s.tr("cred.kindKey").into(),
                form.is_key,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.cred_form {
                    f.is_key = true;
                    f.error = None;
                }
                tx.instant();
            }),
        );

    let mut dialog = col()
        .key("credential-form-dialog")
        .role("dialog")
        .label(if form.editing_id.is_some() {
            s.tr("cred.edit").to_string()
        } else {
            s.tr("cred.new").to_string()
        })
        .w(if s.mobile { 340.0 } else { 520.0 })
        .h(540.0)
        .padding(tokens::SPACE_4 + 2.0)
        .gap(tokens::SPACE_2_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(dialog_title(
            &icons::KEY_LINEAR,
            if form.editing_id.is_some() {
                s.tr("cred.edit")
            } else {
                s.tr("cred.new")
            },
            c,
        ))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(tokens::SPACE_2_5)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(input_field(
                    "cred-name",
                    s.tr("cred.name").into(),
                    &form.name,
                    c,
                    edit_name,
                    true,
                ))
                .child(
                    col()
                        .w_full()
                        .gap(tokens::SPACE_1)
                        .child(
                            text(s.tr("cred.kind"))
                                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                                .color(c.text_secondary),
                        )
                        .child(kind_row),
                )
                .child(input_field(
                    "cred-secret",
                    if form.is_key {
                        s.tr("cred.passphrase").into()
                    } else {
                        s.tr("cred.secret").into()
                    },
                    &form.secret,
                    c,
                    edit_secret,
                    false,
                ))
                .child(if form.is_key {
                    let key_area = multi_line(&form.key_content, BODY)
                        .key("cred-key-content")
                        .label(s.tr("cred.keyContent"))
                        .placeholder(
                            if form.has_existing_key {
                                s.tr("cred.keyExisting")
                            } else {
                                s.tr("cred.keyPlaceholder")
                            },
                            c.text_tertiary,
                        )
                        .color(c.text)
                        .w_full()
                        .h(90.0)
                        .px(tokens::SPACE_2_5)
                        .py(tokens::SPACE_2)
                        .radius(tokens::RADIUS_MD)
                        .fill(c.bg_base)
                        .border(tokens::HAIRLINE, c.border)
                        .focus_border(c.accent)
                        .on_edit(edit_key_content);
                    col()
                        .w_full()
                        .gap(tokens::SPACE_1)
                        .child(
                            row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(if form.key_file_name.is_empty() {
                                        s.tr("cred.keyFile").to_string()
                                    } else {
                                        format!("{}: {}", s.tr("cred.keyFile"), form.key_file_name)
                                    })
                                    .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                                    .color(c.text_secondary),
                                )
                                .child(
                                    ui_button("cred-key-browse", s.tr("form.pickFile"), false, c)
                                        .on_press(|_s: &mut State, tx: &mut Tx| {
                                            tx.open_file(
                                                FileDialogOptions {
                                                    title: "选择私钥文件".into(),
                                                    ..FileDialogOptions::default()
                                                },
                                                |s: &mut State, result, tx: &mut Tx| {
                                                    match result {
                                                        Ok(Some(path)) => {
                                                            match std::fs::read_to_string(&path) {
                                                                Ok(content) => {
                                                                    if let Some(f) =
                                                                        &mut s.cred_form
                                                                    {
                                                                        f.key_content =
                                                                            TextEdit::new(content);
                                                                        f.key_file_name = path
                                                                            .file_name()
                                                                            .map(|n| {
                                                                                n.to_string_lossy()
                                                                                    .to_string()
                                                                            })
                                                                            .unwrap_or_default();
                                                                        f.error = None;
                                                                    }
                                                                }
                                                                Err(e) => {
                                                                    if let Some(f) =
                                                                        &mut s.cred_form
                                                                    {
                                                                        f.error = Some(format!(
                                                                            "读取密钥文件失败: {e}"
                                                                        ));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        Ok(None) => {}
                                                        Err(e) => {
                                                            if let Some(f) = &mut s.cred_form {
                                                                f.error = Some(format!(
                                                                    "文件选择失败: {e}"
                                                                ));
                                                            }
                                                        }
                                                    }
                                                    tx.instant();
                                                },
                                            );
                                        }),
                                ),
                        )
                        .child(key_area)
                } else {
                    col()
                })
                .child(input_field(
                    "cred-tags",
                    format!("{} ({})", s.tr("cred.tags"), s.tr("cred.tagsHint")),
                    &form.tags,
                    c,
                    edit_tags,
                    false,
                )),
        );
    if let Some(err) = &form.error {
        dialog = dialog.child(text(err.clone()).font(LABEL).color(c.red).w_full().wrap());
    }
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("cred-cancel", s.tr("common.cancel"), false, c).on_press(close))
            .child(
                ui_button("cred-save", s.tr("common.save"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.save_credential_form(tx)),
            ),
    );
    modal_overlay("cred-form-overlay", dialog, c)
}

pub fn confirm_delete_cred_modal(s: &State, c: &UiColors) -> El {
    let cancel = |s: &mut State, tx: &mut Tx| {
        s.confirm_delete_cred = None;
        tx.instant();
    };
    let cred = s
        .confirm_delete_cred
        .as_ref()
        .and_then(|id| credential_store::find_by_id(id));
    let cred_name = cred.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    let usage = s
        .confirm_delete_cred
        .as_ref()
        .map(|id| credential_store::check_usage(id))
        .unwrap_or_default();
    let desc = if usage.is_empty() {
        s.tr("cred.deleteHint").to_string()
    } else {
        s.tr("cred.deleteUsedWarning")
            .replace("{count}", &usage.len().to_string())
    };
    let mut desc_col = col()
        .w_full()
        .gap(tokens::SPACE_1)
        .child(text(desc).font(tokens::text_sm()).color(c.text_secondary));
    if !usage.is_empty() {
        let mut usage_list = col()
            .w_full()
            .gap(tokens::SPACE_0_5)
            .max_h(96.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        for name in usage {
            usage_list = usage_list.child(
                text(format!("- {name}"))
                    .font(tokens::text_sm())
                    .color(c.text_secondary),
            );
        }
        desc_col = desc_col.child(usage_list);
    }
    let dialog = col()
        .key("cred-confirm-dialog")
        .role("dialog")
        .label(s.tr("cred.deleteConfirm"))
        .w(if s.mobile { 330.0 } else { 360.0 })
        .padding(tokens::SPACE_5)
        .gap(tokens::SPACE_3_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, cancel)
        .on_escape(cancel)
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_0_5)
                .child(text(s.tr("cred.deleteConfirm")).font(TITLE).color(c.text))
                .child(
                    text(cred_name)
                        .font(tokens::text_sm())
                        .color(c.text_tertiary)
                        .truncate(),
                ),
        )
        .child(desc_col)
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(tokens::SPACE_2)
                .child(
                    ui_button("cred-confirm-cancel", s.tr("common.cancel"), false, c)
                        .on_press(cancel),
                )
                .child(
                    ui_button("cred-confirm-ok", s.tr("common.delete"), true, c).on_press(
                        |s: &mut State, tx: &mut Tx| {
                            if let Some(id) = s.confirm_delete_cred.take() {
                                s.delete_credential_now(&id);
                            }
                            tx.instant();
                        },
                    ),
                ),
        );
    modal_overlay("cred-confirm-overlay", dialog, c)
}
