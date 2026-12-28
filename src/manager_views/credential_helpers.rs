//! 凭证管理辅助：日期格式化、筛选、类型徽标与密钥文件选择。

use super::*;

// ── 凭证管理列表与表单 ──

pub(crate) fn format_date_ms(ts: u64) -> String {
    if ts == 0 {
        return String::new();
    }
    let secs = ts / 1000;
    let days = (secs / 86400) as i64;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02}")
}

pub(crate) fn cred_filter_item(
    key: &'static str,
    glyph: &'static rune::Icon,
    label: String,
    selected: bool,
    filter: u8,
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
        .w_full()
        .h(30.0)
        .px(tokens::SPACE_2)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .fill(if selected {
            c.accent_muted
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(if selected { c.accent_muted } else { c.bg_hover })
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.cred_filter = filter;
            s.cred_search = TextEdit::new("");
            s.cred_form = None;
            tx.instant();
        })
        .child(icon(glyph, tokens::ICON_MD).color(if selected {
            c.accent
        } else {
            c.text_secondary
        }))
        .child(
            text(label)
                .font(tokens::text(
                    tokens::FONT_SM,
                    if selected {
                        tokens::WEIGHT_MEDIUM
                    } else {
                        tokens::WEIGHT_REGULAR
                    },
                ))
                .color(if selected { c.accent } else { c.text_secondary }),
        )
}

pub(crate) fn open_cred_key_picker(tx: &mut Tx) {
    tx.open_file(
        FileDialogOptions {
            title: "选择私钥文件".into(),
            ..FileDialogOptions::default()
        },
        |s: &mut State, result, tx: &mut Tx| {
            match result {
                Ok(Some(path)) => match std::fs::read_to_string(&path) {
                    Ok(content) => {
                        if let Some(f) = &mut s.cred_form {
                            f.key_content = TextEdit::new(content);
                            f.key_file_name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            f.error = None;
                        }
                    }
                    Err(e) => {
                        if let Some(f) = &mut s.cred_form {
                            f.error = Some(format!("读取密钥文件失败: {e}"));
                        }
                    }
                },
                Ok(None) => {}
                Err(e) => {
                    if let Some(f) = &mut s.cred_form {
                        f.error = Some(format!("文件选择失败: {e}"));
                    }
                }
            }
            tx.instant();
        },
    );
}

pub(crate) fn cred_kind_badge(is_key: bool, s: &State, c: &UiColors) -> El {
    row()
        .shrink()
        .px(tokens::SPACE_1_5)
        .py(tokens::SPACE_0_5)
        .radius(tokens::RADIUS_SM)
        .fill(if is_key { c.accent_muted } else { c.bg_hover })
        .child(
            text(if is_key {
                s.tr("cred.kindKey")
            } else {
                s.tr("cred.kindPassword")
            })
            .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
            .color(if is_key { c.accent } else { c.text_secondary }),
        )
}

pub(crate) fn cred_kind_chip(
    key: &'static str,
    glyph: &'static rune::Icon,
    label: String,
    selected: bool,
    make_key: bool,
    c: &UiColors,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .checked(selected)
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .h(tokens::CONTROL_MD)
        .px(tokens::SPACE_3)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_MD)
        .fill(if selected {
            c.accent_muted
        } else {
            Color::TRANSPARENT
        })
        .border(tokens::HAIRLINE, if selected { c.accent } else { c.border })
        .hover_fill(if selected { c.accent_muted } else { c.bg_hover })
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if let Some(f) = &mut s.cred_form {
                f.is_key = make_key;
                f.error = None;
            }
            tx.instant();
        })
        .child(icon(glyph, tokens::ICON_SM).color(if selected {
            c.accent
        } else {
            c.text_secondary
        }))
        .child(
            text(label)
                .font(tokens::text_sm_medium())
                .color(if selected { c.accent } else { c.text_secondary }),
        )
}
