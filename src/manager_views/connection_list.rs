//! 连接管理弹窗列表视图与入口按钮。

use super::*;

// ── 视图辅助 ──

pub(crate) fn modal_overlay(key: &'static str, child: El, c: &UiColors) -> El {
    el().key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .child(child)
}

pub(crate) fn input_field(
    key: &'static str,
    label: String,
    edit: &TextEdit,
    c: &UiColors,
    edit_key: fn(&mut State) -> &mut TextEdit,
    autofocus: bool,
) -> El {
    let mut field = single_line(edit, BODY)
        .key(key)
        .label(label.clone())
        .placeholder(label.clone(), c.text_tertiary)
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
    if matches!(key, "cf-password" | "cf-key-pass" | "cred-secret") {
        field = field.secure();
    }
    if autofocus {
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

// ── 连接管理列表 ──

pub fn connections_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_connections = false;
        s.conn_form = None;
        tx.instant();
    };
    let mut list = col().w_full().gap(tokens::SPACE_1).padding(tokens::SPACE_2);
    if s.configs.is_empty() {
        list = list.child(
            text(s.tr("manager.empty"))
                .font(LABEL)
                .color(c.text_tertiary)
                .padding(tokens::SPACE_2),
        );
    }
    for (i, cfg) in s.configs.iter().enumerate() {
        let id_edit = cfg.id.clone();
        let id_test = cfg.id.clone();
        let id_del = cfg.id.clone();
        let auth_label = match &cfg.auth_method {
            AuthMethod::Password(_) => s.tr("form.authPassword"),
            AuthMethod::Key { .. } => s.tr("form.authKey"),
            AuthMethod::Credential(_) => s.tr("form.authCredential"),
        };
        list =
            list.child(
                row()
                    .key(format!("conn-row-{i}"))
                    .w_full()
                    .min_h(48.0)
                    .px(tokens::SPACE_2_5)
                    .py(tokens::SPACE_1_5)
                    .gap(tokens::SPACE_2)
                    .items_center()
                    .radius(tokens::RADIUS_MD)
                    .fill(c.bg_surface)
                    .border(tokens::HAIRLINE, c.border)
                    .child(
                        col()
                            .gap(tokens::SPACE_0_5)
                            .grow(1.0)
                            .min_w(0.0)
                            .child(
                                row()
                                    .gap(tokens::SPACE_1_5)
                                    .items_center()
                                    .child(text(cfg.name.clone()).font(LABEL).color(c.text))
                                    .child(
                                        text(format!("[{}]", auth_label))
                                            .font(tokens::text(
                                                tokens::FONT_XS - 1.0,
                                                tokens::WEIGHT_REGULAR,
                                            ))
                                            .color(c.text_tertiary),
                                    ),
                            )
                            .child(
                                text(format!(
                                    "{}@{}:{}  {}",
                                    cfg.username,
                                    cfg.host,
                                    cfg.port,
                                    cfg.group.as_deref().unwrap_or("")
                                ))
                                .font(tokens::text_xs())
                                .color(c.text_secondary)
                                .truncate(),
                            ),
                    )
                    .child(
                        ui_button(format!("conn-test-{i}"), s.tr("manager.test"), false, c)
                            .on_press(move |s: &mut State, tx: &mut Tx| {
                                s.start_edit_connection(&id_test);
                                s.test_conn_form(tx);
                            }),
                    )
                    .child(
                        ui_button(format!("conn-edit-{i}"), s.tr("common.edit"), false, c)
                            .on_press(move |s: &mut State, tx: &mut Tx| {
                                s.start_edit_connection(&id_edit);
                                tx.instant();
                            }),
                    )
                    .child(
                        ui_button(format!("conn-del-{i}"), s.tr("common.delete"), false, c)
                            .on_press(move |s: &mut State, tx: &mut Tx| {
                                s.delete_connection_now(&id_del);
                                tx.instant();
                            }),
                    ),
            );
    }
    let dialog = col()
        .key("connections-dialog")
        .role("dialog")
        .label(s.tr("manager.title"))
        .w(if s.mobile { 350.0 } else { 680.0 })
        .h(if s.mobile { 560.0 } else { 500.0 })
        .padding(tokens::SPACE_4 + 2.0)
        .gap(tokens::SPACE_3)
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
                .justify_between()
                .child(dialog_title(
                    &icons::PROGRAMMING_OUTLINE,
                    s.tr("manager.title"),
                    c,
                ))
                .child(
                    row()
                        .gap(tokens::SPACE_2)
                        .child(
                            ui_button("conn-new", s.tr("manager.new"), true, c).on_press(
                                |s: &mut State, tx: &mut Tx| {
                                    s.start_new_connection();
                                    tx.instant();
                                },
                            ),
                        )
                        .child(
                            ui_button("connections-close", s.tr("common.close"), false, c)
                                .on_press(close),
                        ),
                ),
        )
        .child(
            col()
                .key("connections-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        );
    modal_overlay("connections-overlay", dialog, c)
}
