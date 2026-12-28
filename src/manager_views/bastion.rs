//! 连接表单的跳板机与代理配置区块。

use super::*;

pub(crate) fn tiny_row_icon_btn(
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
        .cursor(Cursor::Pointer)
        .size(24.0, 24.0)
        .center()
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .child(icon(glyph, tokens::ICON_SM).color(c.text_tertiary))
}

/// 原版跳板机面板：表格列头 + 行列表 + 空状态 + 左下角「添加跳板机」按钮
pub(crate) fn bastion_section(s: &State, form: &ConnEditForm, c: &UiColors) -> El {
    let mut list = col().w_full().gap(tokens::SPACE_1).py(tokens::SPACE_1);
    if form.bastion.is_empty() {
        list = list.child(
            col()
                .w_full()
                .grow(1.0)
                .center()
                .gap(tokens::SPACE_2)
                .py(tokens::SPACE_6)
                .child(
                    icon(&icons::SHIELD_KEYHOLE_MINIMALISTIC_BROKEN, 32.0).color(c.text_tertiary),
                )
                .child(
                    text(s.tr("bastion.noHosts"))
                        .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_MEDIUM))
                        .color(c.text_tertiary),
                ),
        );
    }
    for (i, b) in form.bastion.iter().enumerate() {
        let idx_del = i;
        let idx_edit = i;
        list = list.child(
            row()
                .key(format!("bastion-row-{i}"))
                .role("row")
                .label(format!("{}@{}:{}", b.username, b.host, b.port))
                .w_full()
                .h(28.0)
                .px(tokens::SPACE_2)
                .gap(tokens::SPACE_1_5)
                .items_center()
                .radius(tokens::RADIUS_SM)
                .hover_fill(c.bg_hover)
                .child(
                    text((i + 1).to_string())
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                        .color(c.text_tertiary)
                        .w(28.0)
                        .align(rune::Align::Center),
                )
                .child(
                    text(if b.name.is_empty() {
                        "—".to_string()
                    } else {
                        b.name.clone()
                    })
                    .font(tokens::text_sm())
                    .color(c.text)
                    .w(100.0)
                    .align(rune::Align::Center)
                    .truncate(),
                )
                .child(
                    text(format!("{}:{}", b.host, b.port))
                        .font(tokens::text_sm())
                        .color(c.text_secondary)
                        .grow(1.0)
                        .min_w(0.0)
                        .align(rune::Align::Center)
                        .truncate(),
                )
                .child(
                    text(b.username.clone())
                        .font(tokens::text_sm())
                        .color(c.text_secondary)
                        .w(80.0)
                        .align(rune::Align::Center)
                        .truncate(),
                )
                .child(
                    tiny_row_icon_btn(
                        format!("bastion-edit-{i}"),
                        &icons::PEN_LINEAR,
                        s.tr("forward.edit"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.start_edit_bastion(idx_edit);
                        tx.instant();
                    }),
                )
                .child(
                    tiny_row_icon_btn(
                        format!("bastion-del-{i}"),
                        &icons::TRASH_BIN_TRASH_LINEAR,
                        s.tr("forward.delete"),
                        c,
                    )
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.delete_bastion(idx_del);
                        tx.instant();
                    }),
                ),
        );
    }

    let header = row()
        .w_full()
        .items_center()
        .gap(tokens::SPACE_1_5)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(el().w(28.0))
        .child(
            text(s.tr("manager.name"))
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_MEDIUM))
                .color(c.text_tertiary)
                .w(100.0)
                .align(rune::Align::Center),
        )
        .child(
            text(s.tr("bastion.host"))
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_MEDIUM))
                .color(c.text_tertiary)
                .grow(1.0)
                .align(rune::Align::Center),
        )
        .child(
            text(s.tr("bastion.username"))
                .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_MEDIUM))
                .color(c.text_tertiary)
                .w(80.0)
                .align(rune::Align::Center),
        )
        .child(el().w(56.0));

    let mut body = col().w_full().grow(1.0).min_h(0.0).child(header).child(
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(list),
    );

    let add_btn = row()
        .key("conn-add-bastion")
        .role("button")
        .label(s.tr("bastion.addHost").to_string())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .h(tokens::CONTROL_MD)
        .px(tokens::SPACE_4)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_surface)
        .hover_fill(c.bg_hover)
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.start_add_bastion();
            tx.instant();
        })
        .child(icon(&icons::ADD_CIRCLE_LINEAR, tokens::ICON_DEFAULT).color(c.text_secondary))
        .child(
            text(s.tr("bastion.addHost"))
                .font(tokens::text_sm_medium())
                .color(c.text),
        );
    body = body.child(row().w_full().pt(tokens::SPACE_2).child(add_btn));
    body
}

/// 原版代理面板：内联表单（类型芯片 + 主机 / 端口 / 用户名 / 密码）
pub(crate) fn proxy_section(s: &State, form: &ConnEditForm, c: &UiColors) -> El {
    let edit_host: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().proxy_host;
    let edit_port: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().proxy_port;
    let edit_user: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().proxy_user;
    let edit_pass: fn(&mut State) -> &mut TextEdit =
        |s| &mut s.conn_form.as_mut().unwrap().proxy_pass;

    let type_chip = |key: &'static str,
                     label: &str,
                     selected: bool,
                     enable: bool,
                     socks: bool,
                     c: &UiColors| {
        choice_button(key.to_string(), label.to_string(), selected, c).on_press(
            move |s: &mut State, tx: &mut Tx| {
                if let Some(f) = &mut s.conn_form {
                    f.proxy_enabled = enable;
                    f.proxy_socks5 = socks;
                }
                tx.instant();
            },
        )
    };
    let chips = row()
        .gap(tokens::SPACE_1)
        .child(type_chip(
            "proxy-type-none",
            s.tr("proxy.none"),
            !form.proxy_enabled,
            false,
            form.proxy_socks5,
            c,
        ))
        .child(type_chip(
            "proxy-type-http",
            s.tr("proxy.http"),
            form.proxy_enabled && !form.proxy_socks5,
            true,
            false,
            c,
        ))
        .child(type_chip(
            "proxy-type-socks5",
            s.tr("proxy.socks5"),
            form.proxy_enabled && form.proxy_socks5,
            true,
            true,
            c,
        ));

    let enable_on_edit = |s: &mut State| {
        if let Some(f) = &mut s.conn_form
            && !f.proxy_enabled
        {
            f.proxy_enabled = true;
            f.proxy_socks5 = false;
        }
    };

    col()
        .w_full()
        .gap(tokens::SPACE_2_5)
        .child(conn_row(s.tr("proxy.type"), chips, c))
        .child(conn_row(
            s.tr("proxy.host"),
            conn_input(
                "proxy-host",
                s.tr("proxy.host"),
                "127.0.0.1",
                &form.proxy_host,
                edit_host,
                false,
                false,
                c,
            )
            .on_input_change(move |s: &mut State, _| enable_on_edit(s)),
            c,
        ))
        .child(conn_row(
            s.tr("proxy.port"),
            conn_input(
                "proxy-port",
                s.tr("proxy.port"),
                "1080",
                &form.proxy_port,
                edit_port,
                false,
                false,
                c,
            )
            .on_input_change(move |s: &mut State, _| enable_on_edit(s)),
            c,
        ))
        .child(conn_row(
            s.tr("proxy.username"),
            conn_input(
                "proxy-user",
                s.tr("proxy.username"),
                s.tr("proxy.usernamePlaceholder"),
                &form.proxy_user,
                edit_user,
                false,
                false,
                c,
            )
            .on_input_change(move |s: &mut State, _| enable_on_edit(s)),
            c,
        ))
        .child(conn_row(
            s.tr("proxy.password"),
            conn_input(
                "proxy-pass",
                s.tr("proxy.password"),
                s.tr("proxy.passwordPlaceholder"),
                &form.proxy_pass,
                edit_pass,
                true,
                false,
                c,
            )
            .on_input_change(move |s: &mut State, _| enable_on_edit(s)),
            c,
        ))
}
