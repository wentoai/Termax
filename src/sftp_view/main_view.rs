//! SFTP 工作区主视图与重命名/新建弹窗入口。

use super::*;

pub fn sftp_view(s: &State, _cx: &mut Cx<State>, c: &UiColors) -> El {
    let Some(sftp) = &s.sftp else {
        return el().grow(1.0);
    };
    let body = if s.mobile {
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(sftp_pane(s, sftp, true, c))
            .child(el().w_full().h(tokens::HAIRLINE).fill(c.border))
            .child(sftp_pane(s, sftp, false, c))
    } else {
        row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(sftp_pane(s, sftp, true, c))
            .child(sftp_pane(s, sftp, false, c))
    };
    let mut root = col()
        .key("sftp-workspace")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(c.bg_elevated)
        .child(body);
    if sftp.show_history {
        root = root
            .child(
                el().key("sftp-history-backdrop")
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .hit()
                    .fill(Color::TRANSPARENT)
                    .paint_order(29)
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        if let Some(sf) = &mut s.sftp {
                            sf.show_history = false;
                        }
                        tx.instant();
                    }),
            )
            .child(transfer_history_panel(s, sftp, c).pin(None, None, Some(12.0), Some(88.0)));
    }
    root
}

pub fn sftp_prompt_modal(s: &State, c: &UiColors) -> El {
    let Some(sftp) = &s.sftp else {
        return el();
    };
    let Some(prompt) = &sftp.prompt else {
        return el();
    };
    let (title, placeholder) = match &prompt.kind {
        SftpPromptKind::NewFolder => (
            s.tr("sftp.newFolder").to_string(),
            s.tr("sftp.promptNewFolder"),
        ),
        SftpPromptKind::NewFile => (s.tr("sftp.newFile").to_string(), s.tr("sftp.promptNewFile")),
        SftpPromptKind::Rename(_) => (s.tr("sftp.rename").to_string(), s.tr("sftp.promptRename")),
    };
    let close = |s: &mut State, tx: &mut Tx| {
        if let Some(sf) = &mut s.sftp {
            sf.prompt = None;
        }
        tx.instant();
    };
    let field = single_line(&prompt.input, BODY)
        .key("sftp-prompt-input")
        .label(title.clone())
        .placeholder(placeholder, c.text_tertiary)
        .color(c.text)
        .single_line()
        .autofocus()
        .w_full()
        .h(34.0)
        .px(tokens::SPACE_2_5)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_base)
        .border(tokens::HAIRLINE, c.border)
        .focus_border(c.accent)
        .on_edit(|s: &mut State| {
            &mut s
                .sftp
                .as_mut()
                .and_then(|sf| sf.prompt.as_mut())
                .expect("sftp prompt")
                .input
        })
        .on_submit(|s: &mut State, tx: &mut Tx| s.sftp_confirm_prompt(tx));
    let mut dialog = col()
        .key("sftp-prompt-dialog")
        .role("dialog")
        .label(title.clone())
        .w(if s.mobile { 330.0 } else { 380.0 })
        .padding(tokens::SPACE_4 + 2.0)
        .gap(tokens::SPACE_3)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, close)
        .on_escape(close)
        .child(dialog_title(&icons::FOLDER_WITH_FILES_LINEAR, title, c))
        .child(field);
    if let Some(err) = &prompt.error {
        dialog = dialog.child(text(err.clone()).font(LABEL).color(c.red));
    }
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("sftp-prompt-cancel", s.tr("common.cancel"), false, c).on_press(close))
            .child(
                ui_button("sftp-prompt-ok", s.tr("common.ok"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.sftp_confirm_prompt(tx)),
            ),
    );
    el().key("sftp-prompt-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .child(dialog)
}

// 保留引用避免未使用导入
#[allow(dead_code)]
pub(crate) fn _unused() {
    let _: Option<AtomicBool> = None;
}
