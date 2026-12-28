//! 连接编辑表单弹窗外壳、底部操作与测试连接状态。

use super::*;

pub fn conn_form_modal(s: &State, c: &UiColors) -> El {
    let Some(form) = &s.conn_form else {
        return el();
    };
    let close = |s: &mut State, tx: &mut Tx| {
        s.conn_form = None;
        s.bastion_form = None;
        s.proxy_form = None;
        tx.instant();
    };
    let title = if form.editing_id.is_some() {
        s.tr("manager.editTitle")
    } else {
        s.tr("manager.sshTitle")
    };

    // 左侧导航（120px）
    let nav = col()
        .w(120.0)
        .shrink()
        .h_full()
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_2)
        .gap(tokens::SPACE_0_5)
        .border_sides([0.0, tokens::HAIRLINE, 0.0, 0.0], c.border)
        .child(conn_nav_item(
            "conn-tab-general",
            &icons::SETTINGS_LINEAR,
            s.tr("manager.settingGeneral").to_string(),
            form.tab == ManagerTab::General,
            ManagerTab::General,
            c,
        ))
        .child(conn_nav_item(
            "conn-tab-bastion",
            &icons::SERVER_SQUARE_LINEAR,
            s.tr("manager.settingBastion").to_string(),
            form.tab == ManagerTab::Bastion,
            ManagerTab::Bastion,
            c,
        ))
        .child(conn_nav_item(
            "conn-tab-proxy",
            &icons::PLUG_CIRCLE_LINEAR,
            s.tr("manager.settingProxy").to_string(),
            form.tab == ManagerTab::Proxy,
            ManagerTab::Proxy,
            c,
        ))
        .child(conn_nav_item(
            "conn-tab-tunnel",
            &icons::TRANSFER_HORIZONTAL_LINEAR,
            s.tr("manager.settingTunnel").to_string(),
            form.tab == ManagerTab::Tunnel,
            ManagerTab::Tunnel,
            c,
        ));

    let content: El = match form.tab {
        ManagerTab::General => conn_general_tab(s, form, c),
        ManagerTab::Bastion => col().w_full().h_full().child(bastion_section(s, form, c)),
        ManagerTab::Proxy => col().w_full().h_full().child(proxy_section(s, form, c)),
        ManagerTab::Tunnel => col()
            .w_full()
            .h_full()
            .grow(1.0)
            .center()
            .gap(tokens::SPACE_2)
            .child(
                icon(&icons::TRANSFER_HORIZONTAL_LINEAR, tokens::ICON_EMPTY).color(c.text_tertiary),
            )
            .child(
                text(s.tr("manager.saveBeforeTunnel"))
                    .font(tokens::text_sm())
                    .color(c.text_tertiary)
                    .align(rune::Align::Center),
            ),
    };

    let content_scroll = col()
        .key("conn-content-scroll")
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .px(tokens::SPACE_4)
        .py(tokens::SPACE_3)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(content);

    let body = row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(nav)
        .child(content_scroll);

    // 底部操作栏：左测测试结果 + 取消 / 测试连接 / 保存
    let mut footer_left = row()
        .items_center()
        .gap(tokens::SPACE_1)
        .grow(1.0)
        .min_w(0.0);
    if let Some((ok, msg)) = &form.test_status {
        let label = if *ok {
            s.tr("manager.testSuccess").to_string()
        } else {
            msg.clone()
        };
        footer_left = footer_left.child(
            row()
                .key("cf-test-status")
                .items_center()
                .gap(tokens::SPACE_1)
                .child(
                    icon(
                        if *ok {
                            &icons::CHECK_CIRCLE_LINEAR
                        } else {
                            &icons::CLOSE_CIRCLE_LINEAR
                        },
                        tokens::ICON_SM,
                    )
                    .color(if *ok { c.green } else { c.red }),
                )
                .child(
                    text(label)
                        .font(tokens::text_sm())
                        .color(if *ok { c.green } else { c.red })
                        .min_w(0.0)
                        .truncate(),
                ),
        );
    } else if let Some(err) = &form.error {
        footer_left = footer_left.child(
            text(err.clone())
                .key("cf-error")
                .font(tokens::text_sm())
                .color(c.red)
                .min_w(0.0)
                .truncate(),
        );
    } else if form.testing {
        footer_left = footer_left.child(
            text(s.tr("manager.testing"))
                .font(tokens::text_sm())
                .color(c.yellow),
        );
    }

    let footer = row()
        .w_full()
        .shrink()
        .items_center()
        .gap(tokens::SPACE_2)
        .px(tokens::SPACE_4)
        .py(tokens::SPACE_2_5)
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
        .child(footer_left)
        .child(ui_button("cf-cancel", s.tr("manager.cancel"), false, c).on_press(close))
        .child(
            ui_button(
                "cf-test",
                if form.testing {
                    s.tr("manager.testing")
                } else {
                    s.tr("manager.test")
                },
                false,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| s.test_conn_form(tx)),
        )
        .child(
            ui_button(
                "cf-save",
                if form.editing_id.is_some() {
                    s.tr("manager.saveChanges")
                } else {
                    s.tr("manager.saveAndConnect")
                },
                true,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| s.save_conn_form(tx)),
        );

    let dialog = col()
        .key("conn-form-dialog")
        .role("dialog")
        .label(title)
        .w(if s.mobile { 350.0 } else { 600.0 })
        .h(if s.mobile { 560.0 } else { 500.0 })
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(modal_drag_header(
            ModalKind::ConnForm,
            row()
                .w_full()
                .items_center()
                .gap(tokens::SPACE_2)
                .px(tokens::SPACE_4)
                .py(tokens::SPACE_2_5)
                .child(icon(&icons::PROGRAMMING_OUTLINE, tokens::ICON_BUTTON).color(c.accent))
                .child(
                    text(title)
                        .font(tokens::text(tokens::FONT_LG, tokens::WEIGHT_SEMIBOLD))
                        .color(c.text)
                        .grow(1.0),
                ),
        ))
        .child(body)
        .child(footer);
    modal_shell(
        s,
        c,
        ModalKind::ConnForm,
        "conn-form-overlay",
        dialog,
        350.0,
        560.0,
    )
}
