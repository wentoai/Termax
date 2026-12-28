//! SFTP 浏览器辅助：文件图标、权限/属主格式化与基础行组件。

use super::*;

// ── 视图 ──

pub(crate) fn file_icon_for(name: &str, is_dir: bool) -> &'static rune::Icon {
    if is_dir {
        return &icons::FOLDER_LINEAR;
    }
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "ico" | "svg" | "webp" => {
            &icons::GALLERY_WIDE_LINEAR
        }
        "mp4" | "avi" | "mkv" | "mov" | "webm" => &icons::PLAY_STREAM_LINEAR,
        "mp3" | "wav" | "flac" | "aac" | "ogg" => &icons::HEADPHONES_ROUND_LINEAR,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" => &icons::DOCUMENT_TEXT_LINEAR,
        "txt" | "md" | "csv" | "log" => &icons::DOCUMENT_LINEAR,
        "ts" | "tsx" | "js" | "jsx" | "py" | "rs" | "go" | "java" | "c" | "cpp" | "h" | "css"
        | "html" | "json" | "xml" | "yaml" | "yml" | "toml" | "sh" | "bash" | "ps1" => {
            &icons::CODE_LINEAR
        }
        "zip" | "tar" | "gz" | "rar" | "7z" => &icons::ARCHIVE_LINEAR,
        "exe" | "dll" | "so" | "msi" | "app" => &icons::WIDGET_LINEAR,
        "ttf" | "otf" | "woff" | "woff2" => &icons::TEXT_UNDERLINE_LINEAR,
        "db" | "sqlite" | "sqlite3" => &icons::DATABASE_LINEAR,
        "env" | "cfg" | "conf" | "ini" => &icons::SETTINGS_LINEAR,
        "lock" => &icons::LOCK_LINEAR,
        _ => &icons::FILE_LINEAR,
    }
}

pub(crate) fn format_mode(mode: Option<u32>) -> String {
    let Some(mode) = mode else {
        return String::new();
    };
    let chars = ["---", "--x", "-w-", "-wx", "r--", "r-x", "rw-", "rwx"];
    let ty = mode & 0o170000;
    let prefix = if ty == 0o040000 {
        'd'
    } else if ty == 0o120000 {
        'l'
    } else {
        '-'
    };
    format!(
        "{prefix}{}{}{}",
        chars[((mode >> 6) & 7) as usize],
        chars[((mode >> 3) & 7) as usize],
        chars[(mode & 7) as usize]
    )
}

pub(crate) fn format_owner(id: Option<u32>, explicit: Option<&String>) -> String {
    if let Some(name) = explicit
        && !name.is_empty()
    {
        return name.clone();
    }
    let Some(id) = id else {
        return String::new();
    };
    match id {
        0 => "root".into(),
        1 => "daemon".into(),
        2 => "bin".into(),
        3 => "sys".into(),
        4 => "adm".into(),
        6 => "lp".into(),
        7 => "man".into(),
        8 => "mail".into(),
        10 => "uucp".into(),
        11 => "proxy".into(),
        13 => "www-data".into(),
        34 => "backup".into(),
        38 => "mysql".into(),
        65534 => "nobody".into(),
        other => other.to_string(),
    }
}

pub(crate) fn sftp_icon_btn(
    key: impl Into<String>,
    glyph: &'static rune::Icon,
    tip: &str,
    c: &UiColors,
) -> El {
    icon_btn(key, glyph, tip, false, c).hover_fill(c.bg_hover)
}

pub(crate) fn pane_tab_bar(s: &State, sftp: &SftpState, is_local: bool, c: &UiColors) -> El {
    let mut bar = row()
        .w_full()
        .h(34.0)
        .px(tokens::SPACE_1)
        .py(tokens::SPACE_0_5)
        .gap(tokens::HAIRLINE)
        .items_center()
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border);
    let tab = row()
        .h(28.0)
        .px(tokens::SPACE_2)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(c.bg_base)
        .child(
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(if is_local { c.green } else { c.yellow }),
        )
        .child(
            text(if is_local {
                s.tr("sftp.local").to_string()
            } else {
                sftp.config.name.clone()
            })
            .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_MEDIUM))
            .color(c.text)
            .max_w(120.0)
            .min_w(0.0)
            .truncate(),
        );
    if is_local {
        bar = bar.child(tab);
    } else {
        bar = bar.child(
            tab.child(
                el().key("sftp-remote-close-tab")
                    .role("button")
                    .label(s.tr("sftpWorkspace.closeTab"))
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .size(16.0, 16.0)
                    .center()
                    .child(
                        icon(&icons::CLOSE_SQUARE_OUTLINE, tokens::ICON_13).color(c.text_tertiary),
                    )
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        s.close_sftp();
                        s.focus_active_terminal(tx);
                        tx.instant();
                    }),
            ),
        );
        bar = bar.child(
            el().key("sftp-add-tab")
                .role("button")
                .label(s.tr("sftpWorkspace.newTab"))
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .size(tokens::CONTROL_SM, tokens::CONTROL_SM)
                .center()
                .radius(tokens::RADIUS_SM)
                .fill(Color::TRANSPARENT)
                .hover_fill(c.bg_hover)
                .child(icon(&icons::ADD_SQUARE_LINEAR, tokens::ICON_DEFAULT).color(c.text_tertiary))
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.open_picker_for(crate::app::PickerTarget::SftpConfig);
                    tx.instant();
                }),
        );
    }
    bar
}

pub(crate) fn crumb(
    key: String,
    label: String,
    active: bool,
    on_click: impl Fn(&mut State, &mut Tx) + 'static,
    c: &UiColors,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .h(28.0)
        .px(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .hover_fill(c.bg_hover)
        .on_press(move |s: &mut State, tx: &mut Tx| on_click(s, tx))
        .child(
            text(label)
                .font(tokens::text_xs())
                .color(if active { c.text } else { c.text_tertiary })
                .max_w(60.0)
                .truncate(),
        )
}

pub(crate) fn pane_breadcrumb(s: &State, sftp: &SftpState, is_local: bool, c: &UiColors) -> El {
    let up_key = if is_local {
        "sftp-local-up"
    } else {
        "sftp-remote-up"
    };
    let up_btn = if is_local {
        sftp_icon_btn(
            up_key,
            &icons::ALT_ARROW_UP_LINEAR,
            s.tr("fileBrowser.goUp"),
            c,
        )
        .on_press(|s: &mut State, _tx: &mut Tx| {
            let parent = s
                .sftp
                .as_ref()
                .map(|sf| parent_local(&sf.local_path))
                .unwrap_or_default();
            s.sftp_navigate_local(parent);
        })
    } else {
        sftp_icon_btn(
            up_key,
            &icons::ALT_ARROW_UP_LINEAR,
            s.tr("fileBrowser.goUp"),
            c,
        )
        .on_press(|s: &mut State, _tx: &mut Tx| {
            let parent = s
                .sftp
                .as_ref()
                .map(|sf| parent_remote(&sf.remote_path))
                .unwrap_or_else(|| "/".into());
            s.sftp_navigate_remote(parent);
        })
    };
    let mut crumbs = row().gap(1.0).items_center().grow(1.0).min_w(0.0).h_full();
    if is_local {
        let segments: Vec<&str> = sftp
            .local_path
            .split(['/', '\\'])
            .filter(|seg| !seg.is_empty())
            .collect();
        if segments.is_empty() {
            crumbs = crumbs.child(crumb(
                "crumb-local-root".into(),
                "计算机".into(),
                true,
                |_s, _tx| {},
                c,
            ));
        } else {
            let is_drive = segments[0].ends_with(':');
            for (i, seg) in segments.iter().enumerate() {
                crumbs = crumbs.child(
                    icon(&icons::ALT_ARROW_RIGHT_OUTLINE, tokens::ICON_2XS).color(c.text_tertiary),
                );
                let full = if is_drive {
                    if i == 0 {
                        format!("{seg}/")
                    } else {
                        format!("{}/{}", segments[0], segments[1..=i].join("/"))
                    }
                } else {
                    format!("/{}", segments[..=i].join("/"))
                };
                let active = full == sftp.local_path
                    || full.trim_end_matches('/') == sftp.local_path.trim_end_matches('/');
                let nav = full.clone();
                crumbs = crumbs.child(crumb(
                    format!("crumb-local-{i}"),
                    (*seg).to_string(),
                    active,
                    move |s, _tx| s.sftp_navigate_local(nav.clone()),
                    c,
                ));
            }
        }
    } else {
        let segments: Vec<&str> = sftp
            .remote_path
            .split('/')
            .filter(|seg| !seg.is_empty())
            .collect();
        if segments.is_empty() {
            crumbs = crumbs.child(crumb(
                "crumb-remote-root".into(),
                "/".into(),
                true,
                |_s, _tx| {},
                c,
            ));
        } else {
            for (i, seg) in segments.iter().enumerate() {
                crumbs = crumbs.child(
                    icon(&icons::ALT_ARROW_RIGHT_OUTLINE, tokens::ICON_2XS).color(c.text_tertiary),
                );
                let full = format!("/{}", segments[..=i].join("/"));
                let active = full == sftp.remote_path;
                let nav = full.clone();
                crumbs = crumbs.child(crumb(
                    format!("crumb-remote-{i}"),
                    (*seg).to_string(),
                    active,
                    move |s, _tx| s.sftp_navigate_remote(nav.clone()),
                    c,
                ));
            }
        }
    }
    row()
        .w_full()
        .h(32.0)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_0_5)
        .gap(tokens::SPACE_1)
        .items_center()
        .border_sides([0.0, 0.0, tokens::HAIRLINE, 0.0], c.border)
        .child(up_btn)
        .child(crumbs)
}

pub(crate) fn table_header(is_local: bool, c: &UiColors) -> El {
    let head_font = tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD);
    let mut r = row()
        .w_full()
        .h(36.0)
        .px(tokens::SPACE_3)
        .gap(tokens::SPACE_1)
        .items_center()
        .child(
            text("名称")
                .font(head_font)
                .color(c.text_tertiary)
                .grow(1.0)
                .min_w(0.0),
        )
        .child(text("大小").font(head_font).color(c.text_tertiary).w(72.0))
        .child(text("日期").font(head_font).color(c.text_tertiary).w(126.0));
    if !is_local {
        r = r
            .child(
                text("权限")
                    .font(head_font)
                    .color(c.text_tertiary)
                    .w(76.0)
                    .align(rune::Align::Center),
            )
            .child(
                text("属主")
                    .font(head_font)
                    .color(c.text_tertiary)
                    .w(56.0)
                    .align(rune::Align::Center),
            )
            .child(
                text("属组")
                    .font(head_font)
                    .color(c.text_tertiary)
                    .w(56.0)
                    .align(rune::Align::Center),
            );
    }
    r
}

pub(crate) fn pane_message(msg: String, color: rune::Color, c: &UiColors) -> El {
    col()
        .w_full()
        .h(96.0)
        .center()
        .child(text(msg).font(tokens::text_sm()).color(color))
        .fill(c.bg_base)
}

pub(crate) fn file_row_base(key: String, label: String, selected: bool, c: &UiColors) -> El {
    row()
        .key(key)
        .role("row")
        .label(label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .w_full()
        .h(26.0)
        .px(tokens::SPACE_2)
        .gap(tokens::SPACE_1)
        .items_center()
        .radius(tokens::RADIUS_MD)
        .fill(if selected {
            c.bg_active
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(c.bg_hover)
}
