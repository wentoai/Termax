//! 进程右键菜单、操作确认与 renice 输入弹窗。

use super::*;

// ── 进程右键菜单 / 确认 / renice 提示 ──

pub fn monitor_proc_menu_backdrop() -> El {
    el().key("monitor-proc-menu-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .hit()
        .fill(Color::TRANSPARENT)
        .paint_order(39)
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.monitor_proc_menu = None;
            tx.instant();
        })
}

pub(crate) fn proc_menu_item(
    key: &'static str,
    glyph: &'static rune::Icon,
    label: String,
    danger: bool,
    c: &UiColors,
) -> El {
    let ink = if danger { c.red } else { c.text };
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(rune::Cursor::Pointer)
        .w_full()
        .h(26.0)
        .px(tokens::SPACE_2)
        .gap(tokens::SPACE_1_5)
        .items_center()
        .radius(tokens::RADIUS_SM)
        .hover_fill(c.bg_hover)
        .child(icon(glyph, tokens::ICON_13).color(if danger { c.red } else { c.text_tertiary }))
        .child(
            text(label)
                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_REGULAR))
                .color(ink),
        )
}

pub fn monitor_proc_context_menu(s: &State, cx: &mut Cx<State>, c: &UiColors) -> El {
    let Some((target, x, y)) = s.monitor_proc_menu.clone() else {
        return el();
    };
    let (win_w, win_h) = cx.window_size();
    let menu_w = 156.0;
    let is_stopped = target.state == "T";
    let items = 4;
    let menu_h = items as f32 * 26.0 + 8.0 + 2.0;
    let px = x.min(win_w - menu_w - 4.0).max(4.0);
    let py = y.min(win_h - menu_h - 4.0).max(4.0);

    let t_kill = target.clone();
    let t_kill9 = target.clone();
    let t_suspend = target.clone();
    let t_resume = target.clone();
    let t_renice = target.clone();
    let mut menu = col()
        .key("monitor-proc-menu")
        .role("menu")
        .absolute(px, py)
        .w(menu_w)
        .padding(tokens::SPACE_1)
        .gap(tokens::HAIRLINE)
        .radius(tokens::RADIUS_MD)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .shadow(tokens::shadow::MD_Y, tokens::shadow::MD_BLUR, c.shadow_md)
        .paint_order(40)
        .child(
            proc_menu_item(
                "proc-menu-kill",
                &icons::CLOSE_CIRCLE_LINEAR,
                s.tr("monitoring.kill").to_string(),
                false,
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.monitor_proc_menu = None;
                s.monitor_proc_confirm = Some((t_kill.clone(), ProcessAction::Kill));
                tx.instant();
            }),
        )
        .child(
            proc_menu_item(
                "proc-menu-kill9",
                &icons::DANGER_TRIANGLE_LINEAR,
                s.tr("monitoring.kill9").to_string(),
                true,
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.monitor_proc_menu = None;
                s.monitor_proc_confirm = Some((t_kill9.clone(), ProcessAction::Kill9));
                tx.instant();
            }),
        );
    if is_stopped {
        menu = menu.child(
            proc_menu_item(
                "proc-menu-resume",
                &icons::PLAY_LINEAR,
                s.tr("monitoring.resume").to_string(),
                false,
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.monitor_proc_menu = None;
                let pid = t_resume.pid;
                s.run_monitor_process_cmd(format!("kill -CONT {pid}"), format!("已恢复进程 {pid}"));
                tx.instant();
            }),
        );
    } else {
        menu = menu.child(
            proc_menu_item(
                "proc-menu-suspend",
                &icons::PAUSE_LINEAR,
                s.tr("monitoring.suspend").to_string(),
                false,
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.monitor_proc_menu = None;
                s.monitor_proc_confirm = Some((t_suspend.clone(), ProcessAction::Suspend));
                tx.instant();
            }),
        );
    }
    menu = menu.child(
        proc_menu_item(
            "proc-menu-renice",
            &icons::SLIDER_VERTICAL_LINEAR,
            format!("{} (-20~19)", s.tr("monitoring.renice")),
            false,
            c,
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.open_monitor_renice(t_renice.clone());
            tx.instant();
        }),
    );
    menu
}

pub(crate) fn proc_action_label(action: ProcessAction, s: &State) -> &'static str {
    match action {
        ProcessAction::Kill => s.tr("monitoring.kill"),
        ProcessAction::Kill9 => s.tr("monitoring.kill9"),
        ProcessAction::Suspend => s.tr("monitoring.suspend"),
        ProcessAction::Resume => s.tr("monitoring.resume"),
    }
}

pub(crate) fn proc_action_command(action: ProcessAction, pid: u32) -> String {
    match action {
        ProcessAction::Kill => format!("kill {pid}"),
        ProcessAction::Kill9 => format!("kill -9 {pid}"),
        ProcessAction::Suspend => format!("kill -STOP {pid}"),
        ProcessAction::Resume => format!("kill -CONT {pid}"),
    }
}

pub fn monitor_proc_confirm_modal(s: &State, c: &UiColors) -> El {
    let Some((target, action)) = &s.monitor_proc_confirm else {
        return el();
    };
    let cancel = |s: &mut State, tx: &mut Tx| {
        s.monitor_proc_confirm = None;
        tx.instant();
    };
    let title = proc_action_label(*action, s).to_string();
    let cmd = proc_action_command(*action, target.pid);
    let danger = matches!(action, ProcessAction::Kill9);
    let confirm_btn = if danger {
        el().key("proc-confirm-ok")
            .role("button")
            .label(s.tr("common.confirm"))
            .focusable(true)
            .press_on_return()
            .no_focus_ring()
            .cursor(rune::Cursor::Pointer)
            .h(tokens::CONTROL_MD)
            .px(tokens::SPACE_4)
            .center()
            .radius(tokens::RADIUS_MD)
            .fill(c.red)
            .hover_fill(c.red.alpha(0.85))
            .on_press(|s: &mut State, tx: &mut Tx| s.confirm_monitor_proc_action(tx))
            .child(
                text(s.tr("common.confirm"))
                    .font(tokens::text_sm_medium())
                    .color(Color::WHITE),
            )
    } else {
        ui_button("proc-confirm-ok", s.tr("common.confirm"), true, c)
            .on_press(|s: &mut State, tx: &mut Tx| s.confirm_monitor_proc_action(tx))
    };
    let dialog = col()
        .key("proc-confirm-dialog")
        .role("dialog")
        .label(title.clone())
        .w(if s.mobile {
            tokens::MOBILE_DIALOG_W
        } else {
            360.0
        })
        .padding(tokens::SPACE_5)
        .gap(tokens::SPACE_3_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, cancel)
        .on_escape(cancel)
        .child(text(title).font(TITLE).color(c.text))
        .child(
            col()
                .w_full()
                .gap(tokens::SPACE_0_5)
                .child(
                    text(cmd)
                        .font(tokens::mono(tokens::FONT_SM, tokens::FONT_SM * 1.3))
                        .color(c.text_secondary),
                )
                .child(
                    text(format!("PID {} — {}", target.pid, target.command))
                        .font(tokens::text_sm())
                        .color(c.text_secondary)
                        .truncate(),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(tokens::SPACE_2)
                .child(
                    ui_button("proc-confirm-cancel", s.tr("common.cancel"), false, c)
                        .on_press(cancel),
                )
                .child(confirm_btn),
        );
    el().key("proc-confirm-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .paint_order(50)
        .child(dialog)
}

pub fn monitor_renice_modal(s: &State, c: &UiColors) -> El {
    let Some(draft) = &s.monitor_renice else {
        return el();
    };
    let cancel = |s: &mut State, tx: &mut Tx| {
        s.monitor_renice = None;
        tx.instant();
    };
    let field = single_line(
        &draft.value,
        tokens::text(tokens::FONT_LG, tokens::WEIGHT_REGULAR),
    )
    .key("proc-renice-input")
    .label(s.tr("monitoring.renice"))
    .placeholder("0", c.text_tertiary)
    .color(c.text)
    .single_line()
    .autofocus()
    .w_full()
    .h(tokens::CONTROL_LG)
    .px(tokens::SPACE_3)
    .radius(tokens::RADIUS_MD)
    .fill(c.bg_surface)
    .border(tokens::HAIRLINE, Color::TRANSPARENT)
    .focus_border(c.border_focus)
    .on_edit(|s: &mut State| &mut s.monitor_renice.as_mut().unwrap().value)
    .on_submit(|s: &mut State, tx: &mut Tx| s.confirm_monitor_renice(tx));
    let mut dialog = col()
        .key("proc-renice-dialog")
        .role("dialog")
        .label(s.tr("monitoring.renice"))
        .w(if s.mobile {
            tokens::MOBILE_DIALOG_W
        } else {
            360.0
        })
        .padding(tokens::SPACE_5)
        .gap(tokens::SPACE_3_5)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, cancel)
        .on_escape(cancel)
        .child(
            text(format!("{} (-20 ~ 19)", s.tr("monitoring.renice")))
                .font(TITLE)
                .color(c.text),
        )
        .child(
            text(format!(
                "PID {} — {}",
                draft.target.pid, draft.target.command
            ))
            .font(tokens::text_sm())
            .color(c.text_secondary)
            .truncate(),
        )
        .child(field);
    if let Some(err) = &draft.error {
        dialog = dialog.child(text(err.clone()).font(tokens::text_sm()).color(c.red));
    }
    let dialog = dialog.child(
        row()
            .w_full()
            .justify_end()
            .gap(tokens::SPACE_2)
            .child(ui_button("renice-cancel", s.tr("common.cancel"), false, c).on_press(cancel))
            .child(
                ui_button("renice-ok", s.tr("common.confirm"), true, c)
                    .on_press(|s: &mut State, tx: &mut Tx| s.confirm_monitor_renice(tx)),
            ),
    );
    el().key("proc-renice-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(c.bg_overlay)
        .paint_order(50)
        .child(dialog)
}
