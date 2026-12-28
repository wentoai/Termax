//! SFTP 本地与远程文件列表渲染。

use super::*;

pub(crate) fn sftp_local_list(s: &State, sftp: &SftpState, c: &UiColors) -> El {
    let query = sftp.local_search.text.trim().to_lowercase();
    let mut entries: Vec<&LocalFileEntry> = sftp
        .local_entries
        .iter()
        .filter(|e| query.is_empty() || e.name.to_lowercase().contains(&query))
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let mut list = col()
        .key("sftp-local-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(tokens::SPACE_1)
        .py(tokens::SPACE_0_5)
        .gap(tokens::SPACE_0_5)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if entries.is_empty() {
        list = list.child(pane_message(
            if query.is_empty() {
                s.tr("fileBrowser.emptyDirectory").to_string()
            } else {
                s.tr("quick.noResults").to_string()
            },
            c.text_tertiary,
            c,
        ));
    }
    for (i, entry) in entries.iter().enumerate() {
        let selected = sftp.selected_local.as_deref() == Some(entry.path.as_str());
        let path = entry.path.clone();
        let path_open = entry.path.clone();
        let is_dir = entry.is_dir;
        list = list.child(
            file_row_base(format!("local-row-{i}"), entry.name.clone(), selected, c)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    if let Some(sf) = &mut s.sftp {
                        sf.selected_local = Some(path.clone());
                    }
                    tx.instant();
                })
                .on_double_press(move |s: &mut State, tx: &mut Tx| {
                    if is_dir {
                        s.sftp_navigate_local(path_open.clone());
                        tx.instant();
                    }
                })
                .child(
                    icon(
                        file_icon_for(&entry.name, entry.is_dir),
                        tokens::ICON_DEFAULT,
                    )
                    .color(c.text_tertiary),
                )
                .child(
                    text(entry.name.clone())
                        .font(tokens::text_sm())
                        .color(c.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(if entry.is_dir {
                        "…".into()
                    } else {
                        format_size(entry.size)
                    })
                    .font(tokens::text_sm())
                    .color(if entry.is_dir {
                        c.text_tertiary
                    } else {
                        c.text
                    })
                    .w(72.0)
                    .align(rune::Align::End),
                )
                .child(
                    text(format_time(entry.mtime))
                        .font(tokens::text_sm())
                        .color(c.text)
                        .w(126.0),
                ),
        );
    }
    list
}

pub(crate) fn sftp_remote_list(s: &State, sftp: &SftpState, c: &UiColors) -> El {
    let query = sftp.remote_search.text.trim().to_lowercase();
    let mut entries: Vec<&FileEntry> = sftp
        .remote_entries
        .iter()
        .filter(|e| query.is_empty() || e.name.to_lowercase().contains(&query))
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let mut list = col()
        .key("sftp-remote-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(tokens::SPACE_1)
        .py(tokens::SPACE_0_5)
        .gap(tokens::SPACE_0_5)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if sftp.remote_loading && sftp.remote_entries.is_empty() {
        for i in 0..12 {
            let w = [120.0, 90.0, 150.0, 100.0, 170.0, 80.0][i % 6];
            list = list.child(
                row()
                    .w_full()
                    .h(26.0)
                    .px(tokens::SPACE_2)
                    .items_center()
                    .gap(tokens::SPACE_2)
                    .child(
                        el().size(16.0, 16.0)
                            .radius(tokens::RADIUS_SM)
                            .fill(c.bg_hover),
                    )
                    .child(el().w(w).h(12.0).radius(tokens::RADIUS_SM).fill(c.bg_hover)),
            );
        }
    } else if let Some(err) = &sftp.remote_error {
        list = list.child(pane_message(err.clone(), c.red, c));
    } else if entries.is_empty() {
        list = list.child(pane_message(
            if query.is_empty() {
                s.tr("fileBrowser.emptyDirectory").to_string()
            } else {
                s.tr("quick.noResults").to_string()
            },
            c.text_tertiary,
            c,
        ));
    }
    for (i, entry) in entries.iter().enumerate() {
        let selected = sftp.selected_remote.as_deref() == Some(entry.path.as_str());
        let path = entry.path.clone();
        let path_open = entry.path.clone();
        let is_dir = entry.is_dir;
        let size_label = if is_dir {
            if let Some(ds) = sftp.dir_sizes.get(&entry.path) {
                let prefix = if ds.incomplete { "≥ " } else { "" };
                format!("{prefix}{}", format_size(ds.size))
            } else {
                "…".into()
            }
        } else {
            format_size(entry.size)
        };
        let perm = format_mode(entry.permissions);
        let owner = format_owner(entry.uid, entry.user.as_ref());
        let group = format_owner(entry.gid, entry.group.as_ref());
        list = list.child(
            file_row_base(format!("remote-row-{i}"), entry.name.clone(), selected, c)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    if let Some(sf) = &mut s.sftp {
                        sf.selected_remote = Some(path.clone());
                    }
                    tx.instant();
                })
                .on_double_press(move |s: &mut State, tx: &mut Tx| {
                    if is_dir {
                        s.sftp_navigate_remote(path_open.clone());
                        tx.instant();
                    }
                })
                .child(
                    icon(
                        file_icon_for(&entry.name, entry.is_dir),
                        tokens::ICON_DEFAULT,
                    )
                    .color(c.text_tertiary),
                )
                .child(
                    text(entry.name.clone())
                        .font(tokens::text_sm())
                        .color(c.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(size_label)
                        .font(tokens::text_sm())
                        .color(if is_dir && !sftp.dir_sizes.contains_key(&entry.path) {
                            c.text_tertiary
                        } else {
                            c.text
                        })
                        .w(72.0)
                        .align(rune::Align::End),
                )
                .child(
                    text(format_time(entry.mtime))
                        .font(tokens::text_sm())
                        .color(c.text)
                        .w(126.0),
                )
                .child(
                    text(perm)
                        .font(tokens::text_sm())
                        .color(c.text)
                        .w(76.0)
                        .align(rune::Align::Center),
                )
                .child(
                    text(owner)
                        .font(tokens::text_sm())
                        .color(c.text)
                        .w(56.0)
                        .align(rune::Align::Center)
                        .truncate(),
                )
                .child(
                    text(group)
                        .font(tokens::text_sm())
                        .color(c.text)
                        .w(56.0)
                        .align(rune::Align::Center)
                        .truncate(),
                ),
        );
    }
    list
}
