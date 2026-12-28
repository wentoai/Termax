//! 通用选择器弹窗与关闭标签确认弹窗。

use super::*;

pub fn picker_modal(s: &State, c: &UiColors) -> El {
    let Some(picker) = &s.picker else {
        return el();
    };
    let close = |s: &mut State, tx: &mut Tx| {
        s.close_picker();
        tx.instant();
    };
    let mut list = col().w_full().gap(tokens::SPACE_0_5).padding(8.0);
    for (value, label) in &picker.options {
        let selected = *value == picker.current;
        let value_click = value.clone();
        list = list.child(
            el().key(format!("opt-{value}"))
                .role("option")
                .label(label.clone())
                .a11y_selected(selected)
                .focusable(true)
                .press_on_return()
                .focus_on_press()
                .cursor(Cursor::Pointer)
                .w_full()
                .h(34.0)
                .px(tokens::SPACE_2_5)
                .center_y()
                .radius(tokens::RADIUS_MD)
                .fill(if selected { c.bg_active } else { c.bg_surface })
                .hover_fill(c.bg_hover)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.picker_choose(value_click.clone(), tx);
                    tx.instant();
                })
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .child(
                            text(label.clone())
                                .font(LABEL)
                                .color(if selected { c.accent_hover } else { c.text })
                                .truncate(),
                        )
                        .child(
                            text(if selected { "✓" } else { "" })
                                .font(LABEL)
                                .color(c.accent),
                        ),
                ),
        );
    }
    let dialog = col()
        .key("picker-dialog")
        .role("dialog")
        .label(picker.title.clone())
        .w(if s.mobile {
            tokens::MOBILE_DIALOG_W
        } else {
            tokens::PICKER_W
        })
        .h(tokens::PICKER_H)
        .padding(18.0)
        .gap(tokens::SPACE_2_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .modal_tx(true, close)
        .on_escape(close)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(text(picker.title.clone()).font(TITLE).color(c.text))
                .child(ui_button("picker-cancel", s.tr("common.cancel"), false, c).on_press(close)),
        )
        .child(
            col()
                .key("picker-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .radius(tokens::RADIUS_MD)
                .fill(c.bg_base)
                .border(tokens::HAIRLINE, c.border)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(list),
        );

    el().key("picker-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .child(dialog)
}

// ── 关闭标签确认 ──

pub fn confirm_close_modal(s: &State, c: &UiColors) -> El {
    let cancel = |s: &mut State, tx: &mut Tx| {
        s.confirm_close_tab = None;
        tx.instant();
    };
    let (title, desc) = match &s.confirm_close_tab {
        Some(CloseRequest::Others(_)) => (
            s.tr("titleBar.closeOthers"),
            s.tr("tabs.confirmCloseOthers"),
        ),
        Some(CloseRequest::Right(_)) => {
            (s.tr("titleBar.closeRight"), s.tr("tabs.confirmCloseRight"))
        }
        _ => (s.tr("tabs.confirmClose"), s.tr("tabs.confirmClose")),
    };
    let dialog = col()
        .key("confirm-dialog")
        .role("dialog")
        .label(title)
        .w(if s.mobile {
            tokens::MOBILE_DIALOG_W
        } else {
            tokens::CONFIRM_W
        })
        .padding(20.0)
        .gap(tokens::SPACE_3_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .modal_tx(true, cancel)
        .on_escape(cancel)
        .child(text(title.to_string()).font(TITLE).color(c.text))
        .child(
            text(desc.to_string())
                .font(tokens::text_sm())
                .color(c.text_secondary),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(tokens::SPACE_2)
                .child(
                    ui_button("confirm-cancel", s.tr("common.cancel"), false, c).on_press(cancel),
                )
                .child(
                    ui_button("confirm-ok", s.tr("common.close"), true, c).on_press(
                        |s: &mut State, tx: &mut Tx| {
                            if let Some(req) = s.confirm_close_tab.take() {
                                match req {
                                    CloseRequest::Tab(id) => s.remove_tab(&id),
                                    CloseRequest::Others(id) => s.close_others_now(&id),
                                    CloseRequest::Right(id) => s.close_right_now(&id),
                                }
                                s.focus_active_terminal(tx);
                            }
                            tx.instant();
                        },
                    ),
                ),
        );
    el().key("confirm-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .child(dialog)
}
