//! 设置页 - 关于与更新状态。

use super::*;

pub(crate) fn info_row(label: &str, value: &str, c: &UiColors) -> El {
    row()
        .w_full()
        .justify_between()
        .items_center()
        .py(tokens::SPACE_0_5)
        .child(
            text(label.to_string())
                .font(tokens::text_sm())
                .color(c.text_secondary),
        )
        .child(
            text(value.to_string())
                .font(tokens::mono(tokens::FONT_SM, tokens::FONT_SM * 1.3))
                .color(c.text),
        )
}

pub(crate) fn settings_about(s: &State, c: &UiColors) -> El {
    let update = &s.update_state;
    let status_text = update.describe(&s.settings.locale);
    let status_color = match update {
        crate::update::UpdateUiState::Error(_) => c.red,
        crate::update::UpdateUiState::Ready { .. } | crate::update::UpdateUiState::UpToDate => {
            c.green
        }
        crate::update::UpdateUiState::Checking
        | crate::update::UpdateUiState::Downloading { .. }
        | crate::update::UpdateUiState::Installing { .. } => c.yellow,
        _ => c.text_secondary,
    };
    let mut update_row = row()
        .key("update-row")
        .w_full()
        .items_center()
        .gap(tokens::SPACE_2)
        .child(
            text(status_text)
                .key("update-status")
                .font(tokens::text_sm())
                .color(status_color)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        );
    match update {
        crate::update::UpdateUiState::Ready { .. } => {
            update_row = update_row.child(
                ui_button("update-install", s.tr("update.restart"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.install_update(tx)),
            );
        }
        crate::update::UpdateUiState::Idle
        | crate::update::UpdateUiState::UpToDate
        | crate::update::UpdateUiState::Error(_)
        | crate::update::UpdateUiState::Available { .. } => {
            update_row = update_row.child(
                ui_button("update-check", s.tr("update.check"), false, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.check_updates(tx)),
            );
        }
        _ => {}
    }

    col()
        .w_full()
        .gap(tokens::SPACE_5)
        .child(
            col()
                .w_full()
                .items_center()
                .gap(tokens::SPACE_1_5)
                .px(tokens::SPACE_2_5)
                .py(tokens::SPACE_4)
                .radius(tokens::RADIUS_MD)
                .fill(c.bg_surface)
                .child(
                    el().size(48.0, 48.0)
                        .radius(tokens::RADIUS_MD)
                        .fill(c.accent)
                        .center()
                        .child(
                            text("T")
                                .font(tokens::text(tokens::FONT_HERO, tokens::WEIGHT_BOLD))
                                .color(Color::WHITE),
                        ),
                )
                .child(
                    text("Termax")
                        .font(tokens::text(tokens::FONT_XL, tokens::WEIGHT_SEMIBOLD))
                        .color(c.text),
                )
                .child(
                    row()
                        .items_center()
                        .gap(tokens::SPACE_1_5)
                        .child(
                            text(format!("v{}", crate::update::VERSION))
                                .font(tokens::mono(tokens::FONT_XS, tokens::FONT_XS * 1.3))
                                .color(c.text_secondary),
                        )
                        .child(
                            el().role("button")
                                .cursor(Cursor::Pointer)
                                .on_press(|s: &mut State, tx: &mut Tx| s.check_updates(tx))
                                .child(
                                    text(s.tr("update.check"))
                                        .font(tokens::text_xs())
                                        .color(c.text_link),
                                ),
                        ),
                )
                .child(
                    text(s.tr("settings.aboutDesc"))
                        .font(tokens::text_sm())
                        .color(c.text_tertiary)
                        .align(rune::Align::Center),
                )
                .child(
                    row()
                        .gap(tokens::SPACE_3)
                        .child(
                            text("Termax Team")
                                .font(tokens::text_xs())
                                .color(c.text_tertiary),
                        )
                        .child(text("GitHub").font(tokens::text_xs()).color(c.text_link)),
                ),
        )
        .child(settings_section(
            s.tr("settings.technology").into(),
            col()
                .w_full()
                .gap(tokens::SPACE_1_5)
                .child(info_row(
                    s.tr("settings.version"),
                    crate::update::VERSION,
                    c,
                ))
                .child(info_row(
                    s.tr("settings.basedOn"),
                    "Rune (native Rust GPU UI)",
                    c,
                ))
                .child(info_row(
                    "SSH / SFTP",
                    "russh · russh-sftp · portable-pty",
                    c,
                ))
                .child(info_row("Terminal core", "vt100 + rune::grid", c))
                .child(info_row("Updater", "rune-update · Ed25519 + SHA-256", c)),
            c,
        ))
        .child(settings_section(s.tr("update.title").into(), update_row, c))
}
