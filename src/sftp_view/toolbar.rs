//! SFTP 面板工具栏、路径面包屑与单栏容器。

use super::*;

pub(crate) fn pane_toolbar(s: &State, sftp: &SftpState, is_local: bool, c: &UiColors) -> El {
    let mut bar = row()
        .w_full()
        .shrink()
        .items_center()
        .gap(tokens::SPACE_0_5)
        .px(tokens::SPACE_1_5)
        .py(tokens::SPACE_0_5)
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border);
    if !is_local {
        bar = bar
            .child(
                sftp_icon_btn(
                    "sftp-upload",
                    &icons::UPLOAD_LINEAR,
                    s.tr("fileBrowser.upload"),
                    c,
                )
                .on_press(|_s: &mut State, tx: &mut Tx| {
                    tx.open_file(
                        FileDialogOptions {
                            title: "上传文件".into(),
                            ..FileDialogOptions::default()
                        },
                        |s: &mut State, result, _tx: &mut Tx| match result {
                            Ok(Some(path)) => {
                                s.sftp_upload_local_path(path.to_string_lossy().replace('\\', "/"));
                            }
                            Ok(None) => {}
                            Err(e) => s.status = format!("文件选择失败: {e}"),
                        },
                    );
                }),
            )
            .child(
                sftp_icon_btn(
                    "sftp-new-folder",
                    &icons::ADD_FOLDER_LINEAR,
                    s.tr("fileBrowser.newFolder"),
                    c,
                )
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.sftp_prompt_new_folder();
                    tx.instant();
                }),
            )
            .child(
                sftp_icon_btn(
                    "sftp-new-file",
                    &icons::ADD_SQUARE_LINEAR,
                    s.tr("fileBrowser.newFile"),
                    c,
                )
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.sftp_prompt_new_file();
                    tx.instant();
                }),
            );
    }
    let show_search = if is_local {
        sftp.show_local_search
    } else {
        sftp.show_remote_search
    };
    let local_flag = is_local;
    if show_search {
        let edit: fn(&mut State) -> &mut TextEdit = if is_local {
            |s| &mut s.sftp.as_mut().unwrap().local_search
        } else {
            |s| &mut s.sftp.as_mut().unwrap().remote_search
        };
        let search_edit = if is_local {
            &sftp.local_search
        } else {
            &sftp.remote_search
        };
        let input = single_line(search_edit, tokens::text_sm())
            .key(if is_local {
                "local-search-input"
            } else {
                "remote-search-input"
            })
            .label(s.tr("fileBrowser.search"))
            .placeholder(s.tr("fileBrowser.search"), c.text_tertiary)
            .color(c.text)
            .single_line()
            .autofocus()
            .grow(1.0)
            .min_w(0.0)
            .h(24.0)
            .px(tokens::SPACE_1)
            .fill(Color::TRANSPARENT)
            .border(0.0, Color::TRANSPARENT)
            .on_edit(edit);
        let query = search_edit.text.trim().to_lowercase();
        let (shown, total) = if is_local {
            let total = sftp.local_entries.len();
            let shown = sftp
                .local_entries
                .iter()
                .filter(|e| query.is_empty() || e.name.to_lowercase().contains(&query))
                .count();
            (shown, total)
        } else {
            let total = sftp.remote_entries.len();
            let shown = sftp
                .remote_entries
                .iter()
                .filter(|e| query.is_empty() || e.name.to_lowercase().contains(&query))
                .count();
            (shown, total)
        };
        bar = bar
            .child(input)
            .child(
                text(format!("{shown}/{total}"))
                    .font(tokens::text_xs())
                    .color(c.text_tertiary)
                    .shrink(),
            )
            .child(
                sftp_icon_btn(
                    if is_local {
                        "local-search-close"
                    } else {
                        "remote-search-close"
                    },
                    &icons::CLOSE_CIRCLE_LINEAR,
                    s.tr("common.close"),
                    c,
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    if let Some(sf) = &mut s.sftp {
                        if local_flag {
                            sf.show_local_search = false;
                            sf.local_search = TextEdit::new("");
                        } else {
                            sf.show_remote_search = false;
                            sf.remote_search = TextEdit::new("");
                        }
                    }
                    tx.instant();
                }),
            )
            .child(
                sftp_icon_btn(
                    if is_local {
                        "local-refresh"
                    } else {
                        "remote-refresh"
                    },
                    &icons::REFRESH_LINEAR,
                    s.tr("fileBrowser.refresh"),
                    c,
                )
                .on_press(move |s: &mut State, _tx: &mut Tx| {
                    if local_flag {
                        s.sftp_refresh_local();
                    } else {
                        s.sftp_refresh_remote();
                    }
                }),
            );
    } else {
        bar = bar
            .child(el().grow(1.0))
            .child(
                sftp_icon_btn(
                    if is_local {
                        "local-search"
                    } else {
                        "remote-search"
                    },
                    &icons::MAGNIFIER_LINEAR,
                    s.tr("fileBrowser.search"),
                    c,
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    if let Some(sf) = &mut s.sftp {
                        if local_flag {
                            sf.show_local_search = true;
                        } else {
                            sf.show_remote_search = true;
                        }
                    }
                    tx.instant();
                }),
            )
            .child(
                sftp_icon_btn(
                    if is_local {
                        "local-refresh"
                    } else {
                        "remote-refresh"
                    },
                    &icons::REFRESH_LINEAR,
                    s.tr("fileBrowser.refresh"),
                    c,
                )
                .on_press(move |s: &mut State, _tx: &mut Tx| {
                    if local_flag {
                        s.sftp_refresh_local();
                    } else {
                        s.sftp_refresh_remote();
                    }
                }),
            )
            .child(
                sftp_icon_btn(
                    "sftp-history",
                    &icons::CLOCK_CIRCLE_LINEAR,
                    s.tr("transfer.history"),
                    c,
                )
                .on_press(|s: &mut State, tx: &mut Tx| {
                    if let Some(sf) = &mut s.sftp {
                        sf.show_history = !sf.show_history;
                    }
                    tx.instant();
                }),
            );
    }
    bar
}

pub(crate) fn sftp_pane(s: &State, sftp: &SftpState, is_local: bool, c: &UiColors) -> El {
    let list = if is_local {
        sftp_local_list(s, sftp, c)
    } else {
        sftp_remote_list(s, sftp, c)
    };
    let mut pane = col()
        .min_w(0.0)
        .min_h(0.0)
        .h_full()
        .grow(1.0)
        .fill(c.bg_base)
        .child(pane_tab_bar(s, sftp, is_local, c))
        .child(pane_breadcrumb(s, sftp, is_local, c))
        .child(table_header(is_local, c))
        .child(list)
        .child(pane_toolbar(s, sftp, is_local, c));
    if is_local && !s.mobile {
        pane = pane.border_sides([0.0, tokens::HAIRLINE, 0.0, 0.0], c.border);
    }
    pane
}
