//! 移动端顶部栏与底部导航。

use super::*;

// ── 移动端 ────────────────────────────────────────────────────────────────

/// 移动端顶部栏：紧凑标题 + 复制 / 粘贴 / SFTP
pub fn mobile_header(s: &State, _cx: &mut Cx<State>, c: &UiColors) -> El {
    let can_copy = s.active_tab().is_some();
    let mut copy_btn = icon_btn(
        "btn-copy",
        &icons::COPY_LINEAR,
        s.tr("common.copy"),
        false,
        c,
    );
    if can_copy {
        copy_btn = copy_btn.on_press(|s: &mut State, tx: &mut Tx| {
            crate::terminal_view::copy_selection(s, tx);
            tx.request_poll();
        });
    }
    let sftp_config = s
        .active_tab()
        .filter(|t| t.status == ConnStatus::Connected)
        .and_then(|t| t.config.clone());
    let mut sftp_btn = icon_btn(
        "btn-sftp",
        &icons::FOLDER_WITH_FILES_LINEAR,
        s.tr("titleBar.sftpBrowser"),
        false,
        c,
    );
    if let Some(cfg) = sftp_config {
        sftp_btn = sftp_btn.on_press(move |s: &mut State, tx: &mut Tx| {
            s.open_sftp(cfg.clone());
            tx.instant();
        });
    }
    let active_text = match s.active_tab() {
        Some(tab) => format!("{} · {}×{}", tab.title, tab.cols, tab.rows),
        None => s.tr("status.noSession").to_string(),
    };
    row()
        .key("mobile-header")
        .w_full()
        .h(tokens::MOBILE_HEADER_H)
        .px(tokens::SPACE_2_5)
        .items_center()
        .gap(tokens::SPACE_1_5)
        .fill(c.bg_elevated)
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(
            el().size(tokens::ICON_TITLE, tokens::ICON_TITLE)
                .radius(5.0)
                .fill(c.accent)
                .center()
                .child(
                    text("T")
                        .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_BOLD))
                        .color(Color::WHITE),
                ),
        )
        .child(
            text("Termax")
                .font(tokens::text(tokens::FONT_LG, tokens::WEIGHT_SEMIBOLD))
                .color(c.text),
        )
        .child(
            text(active_text)
                .font(tokens::text_xs())
                .color(c.text_tertiary)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .child(copy_btn)
        .child(
            icon_btn(
                "btn-paste",
                &icons::CLIPBOARD_LINEAR,
                s.tr("common.paste"),
                false,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                crate::terminal_view::paste_from_clipboard(s, tx);
            }),
        )
        .child(sftp_btn)
}

/// 移动端底部导航：会话 / 终端 / 设置
pub fn mobile_nav(s: &State, c: &UiColors) -> El {
    let open_settings = |s: &mut State, tx: &mut Tx| {
        s.show_settings = true;
        s.reset_modal_frame(ModalKind::Settings);
        s.show_form = false;
        s.picker = None;
        s.settings_tab = SettingsTab::General;
        s.settings_editor_edit = TextEdit::new(s.settings.editor_command.clone());
        s.settings_scrollback_edit = TextEdit::new(s.settings.scrollback_lines.to_string());
        s.settings_download_edit = TextEdit::new(s.settings.download_path.clone());
        s.settings_custom_bg_edit = TextEdit::new(s.settings.custom_terminal_bg.clone());
        s.settings_custom_fg_edit = TextEdit::new(s.settings.custom_terminal_fg.clone());
        s.settings_custom_accent_edit = TextEdit::new(s.settings.custom_terminal_accent.clone());
        s.settings_custom_cursor_edit = TextEdit::new(s.settings.custom_terminal_cursor.clone());
        s.settings_custom_ansi_edits =
            crate::dialogs::custom_ansi_edits(&s.settings.custom_terminal_ansi);
        tx.instant();
    };
    row()
        .key("mobile-nav")
        .w_full()
        .h(tokens::MOBILE_NAV_H)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1_5)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .fill(c.bg_elevated)
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
        .child(
            choice_button(
                "mobile-nav-sessions".into(),
                s.tr("mobile.sessions").into(),
                s.mobile_page == MobilePage::Sessions,
                c,
            )
            .grow(1.0)
            .h(tokens::MOBILE_NAV_BUTTON_H)
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.mobile_page = MobilePage::Sessions;
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "mobile-nav-terminal".into(),
                s.tr("mobile.terminal").into(),
                s.mobile_page == MobilePage::Terminal && !s.show_settings,
                c,
            )
            .grow(1.0)
            .h(tokens::MOBILE_NAV_BUTTON_H)
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.mobile_page = MobilePage::Terminal;
                s.focus_active_terminal(tx);
                tx.instant();
            }),
        )
        .child(
            choice_button(
                "mobile-nav-settings".into(),
                s.tr("settings.title").into(),
                s.show_settings,
                c,
            )
            .grow(1.0)
            .h(tokens::MOBILE_NAV_BUTTON_H)
            .on_press(open_settings),
        )
}
