//! 凭证管理列表弹窗与搜索/筛选交互。

use super::*;

pub fn credentials_modal(s: &State, c: &UiColors) -> El {
    let close = |s: &mut State, tx: &mut Tx| {
        s.show_credentials = false;
        s.cred_form = None;
        tx.instant();
    };
    let creds = credential_store::load();
    let query = s.cred_search.text.trim().to_lowercase();
    let filtered: Vec<&SshCredential> = creds
        .iter()
        .filter(|cred| {
            let is_key = matches!(cred.kind, CredentialKind::Key { .. });
            if (s.cred_filter == 1 && !is_key) || (s.cred_filter == 2 && is_key) {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            let key_name = match &cred.kind {
                CredentialKind::Key { name, .. } => name.to_lowercase(),
                _ => String::new(),
            };
            cred.name.to_lowercase().contains(&query)
                || cred
                    .tags
                    .iter()
                    .any(|tag| tag.to_lowercase().contains(&query))
                || key_name.contains(&query)
        })
        .collect();

    // 左侧筛选导航（120px）
    let nav = col()
        .w(120.0)
        .shrink()
        .h_full()
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_2)
        .gap(tokens::SPACE_0_5)
        .border_sides([0.0, tokens::HAIRLINE, 0.0, 0.0], c.border)
        .child(cred_filter_item(
            "cred-filter-all",
            &icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN,
            s.tr("cred.filterAll").to_string(),
            s.cred_filter == 0,
            0,
            c,
        ))
        .child(cred_filter_item(
            "cred-filter-key",
            &icons::KEY_LINEAR,
            s.tr("cred.filterKey").to_string(),
            s.cred_filter == 1,
            1,
            c,
        ))
        .child(cred_filter_item(
            "cred-filter-password",
            &icons::LOCK_KEYHOLE_LINEAR,
            s.tr("cred.filterPassword").to_string(),
            s.cred_filter == 2,
            2,
            c,
        ));

    // 右侧内容：列表视图 / 内联表单视图（对齐原版 CredentialManager）
    let content: El = if let Some(form) = &s.cred_form {
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(
                row()
                    .w_full()
                    .items_center()
                    .gap(tokens::SPACE_1_5)
                    .px(tokens::SPACE_3)
                    .py(tokens::SPACE_2)
                    .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
                    .child(
                        row()
                            .key("cred-back")
                            .role("button")
                            .label(s.tr("cred.backToList").to_string())
                            .focusable(true)
                            .press_on_return()
                            .no_focus_ring()
                            .cursor(Cursor::Pointer)
                            .h(24.0)
                            .px(tokens::SPACE_1)
                            .gap(tokens::SPACE_1)
                            .items_center()
                            .radius(tokens::RADIUS_SM)
                            .hover_fill(c.bg_hover)
                            .on_press(|s: &mut State, tx: &mut Tx| {
                                s.cred_form = None;
                                tx.instant();
                            })
                            .child(
                                icon(&icons::ARROW_LEFT_LINEAR, tokens::ICON_SM)
                                    .color(c.text_secondary),
                            )
                            .child(
                                text(s.tr("cred.backToList"))
                                    .font(tokens::text_sm())
                                    .color(c.text_secondary),
                            ),
                    )
                    .child(
                        text(if form.editing_id.is_some() {
                            s.tr("cred.edit").to_string()
                        } else {
                            s.tr("cred.add").to_string()
                        })
                        .font(tokens::text_sm())
                        .color(c.text_tertiary),
                    ),
            )
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .px(tokens::SPACE_4)
                    .py(tokens::SPACE_3)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(cred_form_body(s, form, c)),
            )
    } else {
        let edit_search: fn(&mut State) -> &mut TextEdit = |s| &mut s.cred_search;
        let search_input = single_line(&s.cred_search, tokens::text_xs())
            .key("cred-search-input")
            .label(s.tr("cred.search"))
            .placeholder(s.tr("cred.search"), c.text_tertiary)
            .color(c.text)
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .h(28.0)
            .px(tokens::SPACE_1)
            .fill(Color::TRANSPARENT)
            .border(0.0, Color::TRANSPARENT)
            .on_edit(edit_search);
        let search_bar = row()
            .w_full()
            .items_center()
            .gap(tokens::SPACE_2)
            .px(tokens::SPACE_2_5)
            .py(tokens::SPACE_2)
            .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
            .child(
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .items_center()
                    .gap(tokens::SPACE_1_5)
                    .px(tokens::SPACE_2_5)
                    .py(tokens::SPACE_0_5)
                    .radius(tokens::RADIUS_MD)
                    .fill(c.bg_base)
                    .child(icon(&icons::MAGNIFIER_LINEAR, tokens::ICON_SM).color(c.text_tertiary))
                    .child(search_input),
            );

        let mut list = col()
            .key("credentials-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(tokens::SPACE_0_5)
            .py(tokens::SPACE_0_5)
            .gap(tokens::SPACE_0_5)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        if filtered.is_empty() {
            list = list.child(
                col().w_full().h(160.0).center().child(
                    text(if query.is_empty() {
                        s.tr("cred.empty")
                    } else {
                        s.tr("cred.noMatch")
                    })
                    .font(tokens::text_sm())
                    .color(c.text_tertiary),
                ),
            );
        }
        for (i, cred) in filtered.iter().enumerate() {
            let is_key = matches!(cred.kind, CredentialKind::Key { .. });
            let id_menu = cred.id.clone();
            let id_edit = cred.id.clone();
            let id_edit_dbl = cred.id.clone();
            let id_del = cred.id.clone();
            let mut tags_row = row().gap(tokens::SPACE_1).shrink();
            for tag in cred.tags.iter().take(2) {
                tags_row = tags_row.child(
                    row()
                        .px(tokens::SPACE_1_5)
                        .py(tokens::SPACE_0_5)
                        .radius(tokens::RADIUS_SM)
                        .fill(c.bg_hover)
                        .child(
                            text(tag.clone())
                                .font(tokens::text_xs())
                                .color(c.text_tertiary),
                        ),
                );
            }
            if cred.tags.len() > 2 {
                tags_row = tags_row.child(
                    text(format!("+{}", cred.tags.len() - 2))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary),
                );
            }
            let mut row_el = row()
                .key(format!("cred-row-{i}"))
                .role("row")
                .label(cred.name.clone())
                .focusable(true)
                .w_full()
                .min_h(36.0)
                .px(tokens::SPACE_3)
                .py(tokens::SPACE_1)
                .gap(tokens::SPACE_2)
                .items_center()
                .radius(tokens::RADIUS_MD)
                .fill(Color::TRANSPARENT)
                .hover_fill(c.bg_hover)
                .on_secondary_press(
                    move |s: &mut State, press: rune::PointerPress, tx: &mut Tx| {
                        s.open_sidebar_menu(
                            crate::app::SidebarMenuTarget::Credential(id_menu.clone()),
                            press.x,
                            press.y,
                        );
                        tx.instant();
                    },
                )
                .on_double_press(move |s: &mut State, tx: &mut Tx| {
                    s.start_edit_credential(&id_edit_dbl);
                    tx.instant();
                })
                .child(
                    icon(
                        if is_key {
                            &icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN
                        } else {
                            &icons::LOCK_KEYHOLE_LINEAR
                        },
                        tokens::ICON_DEFAULT,
                    )
                    .color(c.text_tertiary),
                )
                .child(
                    text(cred.name.clone())
                        .font(tokens::text(tokens::FONT_BASE, tokens::WEIGHT_REGULAR))
                        .color(c.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(cred_kind_badge(is_key, s, c))
                .child(tags_row)
                .child(
                    text(format_date_ms(cred.updated_at))
                        .font(tokens::text_xs())
                        .color(c.text_tertiary)
                        .w(64.0)
                        .align(rune::Align::End)
                        .shrink(),
                );
            if s.mobile {
                let id_del_m = id_del.clone();
                row_el = row_el
                    .child(
                        tiny_row_icon_btn(
                            format!("cred-edit-{i}"),
                            &icons::PEN_LINEAR,
                            s.tr("cred.edit"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.start_edit_credential(&id_edit);
                            tx.instant();
                        }),
                    )
                    .child(
                        tiny_row_icon_btn(
                            format!("cred-del-{i}"),
                            &icons::TRASH_BIN_TRASH_LINEAR,
                            s.tr("cred.delete"),
                            c,
                        )
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.confirm_delete_cred = Some(id_del_m.clone());
                            tx.instant();
                        }),
                    );
            }
            list = list.child(row_el);
        }
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(search_bar)
            .child(list)
    };

    // 底部栏：左侧总数 + 关闭 / 添加
    let footer = row()
        .w_full()
        .shrink()
        .items_center()
        .gap(tokens::SPACE_2)
        .px(tokens::SPACE_4)
        .py(tokens::SPACE_2_5)
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
        .child(
            text(format!("{} {}", creds.len(), s.tr("cred.totalSuffix")))
                .font(tokens::text_xs())
                .color(c.text_tertiary)
                .grow(1.0),
        )
        .child(ui_button("credentials-close", s.tr("cred.close"), false, c).on_press(close))
        .child(ui_button("cred-new", s.tr("cred.add"), true, c).on_press(
            |s: &mut State, tx: &mut Tx| {
                s.start_new_credential();
                tx.instant();
            },
        ));

    let dialog = col()
        .key("credentials-dialog")
        .role("dialog")
        .label(s.tr("cred.title"))
        .w(if s.mobile { 350.0 } else { 600.0 })
        .h(if s.mobile { 560.0 } else { 500.0 })
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(modal_drag_header(
            ModalKind::Credential,
            row()
                .w_full()
                .items_center()
                .gap(tokens::SPACE_2)
                .px(tokens::SPACE_4)
                .py(tokens::SPACE_2_5)
                .child(
                    icon(
                        &icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN,
                        tokens::ICON_BUTTON,
                    )
                    .color(c.accent),
                )
                .child(
                    text(s.tr("cred.title"))
                        .font(tokens::text(tokens::FONT_LG, tokens::WEIGHT_SEMIBOLD))
                        .color(c.text)
                        .grow(1.0),
                ),
        ))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(nav)
                .child(content),
        )
        .child(footer);
    modal_shell(
        s,
        c,
        ModalKind::Credential,
        "credentials-overlay",
        dialog,
        350.0,
        560.0,
    )
}
