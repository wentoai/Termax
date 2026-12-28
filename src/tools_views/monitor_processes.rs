//! 系统监控进程列表：排序、骨架屏与终止确认弹窗。

use super::*;

pub(crate) fn process_state_label(state: &str) -> &'static str {
    match state {
        "R" => "RUN",
        "S" => "SLP",
        "D" => "UNI",
        "Z" => "ZOM",
        "T" => "STP",
        _ => "—",
    }
}

pub(crate) fn process_state_color(state: &str, c: &UiColors) -> Color {
    match state {
        "S" => c.accent,
        "D" => c.yellow,
        "Z" => c.red,
        "T" => c.text_tertiary,
        _ => c.text_tertiary,
    }
}

pub(crate) fn process_fmt_vsize(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1.0 {
        format!("{mb:.0}M")
    } else {
        format!("{:.0}K", bytes as f64 / 1024.0)
    }
}

pub(crate) fn process_th(
    s: &State,
    key: &'static str,
    col_idx: u8,
    label: &str,
    width: Option<f32>,
    c: &UiColors,
) -> El {
    let active = s.monitor_sort.map(|(k, _)| k == col_idx).unwrap_or(false);
    let asc = s.monitor_sort.map(|(_, a)| a).unwrap_or(true);
    let text_color = if active { c.accent } else { c.text_tertiary };
    let mut th = row()
        .key(key)
        .role("columnheader")
        .label(label.to_string())
        .focusable(true)
        .press_on_return()
        .no_focus_ring()
        .cursor(rune::Cursor::Pointer)
        .gap(2.0)
        .items_center()
        .py(3.0)
        .px(6.0)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.monitor_sort = match s.monitor_sort {
                Some((k, true)) if k == col_idx => Some((col_idx, false)),
                Some((k, false)) if k == col_idx => None,
                _ => Some((col_idx, true)),
            };
            tx.instant();
        })
        .child(
            text(label.to_string())
                .font(tokens::text(
                    tokens::FONT_XS,
                    if active {
                        tokens::WEIGHT_SEMIBOLD
                    } else {
                        tokens::WEIGHT_MEDIUM
                    },
                ))
                .color(text_color),
        )
        .child(
            icon(
                if active {
                    if asc {
                        &icons::ALT_ARROW_UP_LINEAR
                    } else {
                        &icons::ALT_ARROW_DOWN_LINEAR
                    }
                } else {
                    &icons::SORT_VERTICAL_OUTLINE
                },
                tokens::ICON_2XS,
            )
            .color(if active {
                c.accent
            } else {
                c.text_tertiary.alpha(0.35)
            }),
        );
    if let Some(w) = width {
        th = th.w(w);
    }
    th
}

pub(crate) fn process_skeleton_rows(c: &UiColors) -> El {
    let widths = [
        [20.0, 36.0, 48.0, 16.0, 32.0, 44.0, 36.0, 88.0],
        [24.0, 28.0, 40.0, 20.0, 40.0, 36.0, 44.0, 64.0],
        [22.0, 32.0, 52.0, 16.0, 36.0, 32.0, 28.0, 80.0],
        [26.0, 40.0, 36.0, 20.0, 28.0, 40.0, 40.0, 72.0],
        [20.0, 24.0, 44.0, 16.0, 44.0, 36.0, 32.0, 56.0],
        [24.0, 36.0, 40.0, 20.0, 32.0, 28.0, 36.0, 96.0],
        [22.0, 28.0, 48.0, 16.0, 40.0, 44.0, 40.0, 68.0],
        [26.0, 32.0, 36.0, 20.0, 36.0, 32.0, 28.0, 84.0],
    ];
    let mut rows = col().w_full().gap(0.0);
    for (ri, ws) in widths.iter().enumerate() {
        let mut r = row()
            .key(format!("proc-skeleton-{ri}"))
            .w_full()
            .items_center()
            .gap(tokens::SPACE_1_5)
            .px(6.0)
            .py(4.0)
            .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border);
        for w in ws {
            r = r.child(el().w(*w).h(8.0).radius(tokens::RADIUS_SM).fill(c.bg_hover));
        }
        rows = rows.child(r);
    }
    rows
}

pub(crate) fn monitor_processes(s: &State, info: &SystemInfo, c: &UiColors) -> El {
    if info.processes.is_empty() {
        return col()
            .w_full()
            .py(tokens::SPACE_5)
            .gap(tokens::SPACE_1_5)
            .center()
            .child(icon(&icons::CPU_LINEAR, 28.0).color(c.text_tertiary))
            .child(
                text(s.tr("monitoring.noProcessData"))
                    .font(tokens::text_sm_medium())
                    .color(c.text_tertiary),
            );
    }
    let mut procs: Vec<&crate::monitor::parser::ProcessInfo> = info.processes.iter().collect();
    if let Some((key, asc)) = s.monitor_sort {
        procs.sort_by(|a, b| {
            let ord = match key {
                0 => a.state.cmp(&b.state),
                1 => a.pid.cmp(&b.pid),
                2 => a.user.to_lowercase().cmp(&b.user.to_lowercase()),
                3 => a.nice.cmp(&b.nice),
                4 => a.vsize.cmp(&b.vsize),
                5 => a
                    .cpu_percent
                    .partial_cmp(&b.cpu_percent)
                    .unwrap_or(std::cmp::Ordering::Equal),
                6 => a
                    .mem_percent
                    .partial_cmp(&b.mem_percent)
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => a.command.to_lowercase().cmp(&b.command.to_lowercase()),
            };
            if asc { ord } else { ord.reverse() }
        });
    }
    let header = row()
        .w_full()
        .items_center()
        .fill(c.bg_elevated)
        .child(process_th(
            s,
            "proc-th-state",
            0,
            s.tr("monitoring.state"),
            Some(44.0),
            c,
        ))
        .child(process_th(s, "proc-th-pid", 1, "PID", Some(56.0), c))
        .child(process_th(
            s,
            "proc-th-user",
            2,
            s.tr("monitoring.user"),
            Some(78.0),
            c,
        ))
        .child(process_th(s, "proc-th-ni", 3, "NI", Some(40.0), c))
        .child(process_th(s, "proc-th-vsz", 4, "VSZ", Some(64.0), c))
        .child(process_th(s, "proc-th-cpu", 5, "CPU%", Some(58.0), c))
        .child(process_th(s, "proc-th-mem", 6, "MEM%", Some(58.0), c))
        .child(process_th(s, "proc-th-cmd", 7, s.tr("monitoring.command"), None, c).grow(1.0));

    let mut rows = col().w_full().gap(0.0);
    for (i, p) in procs.iter().enumerate() {
        let pid = p.pid;
        let target = ProcessTarget {
            pid,
            command: p.command.clone(),
            state: p.state.clone(),
            nice: p.nice,
        };
        let menu_target = target.clone();
        let mobile_target = target.clone();
        let mono = tokens::mono(tokens::FONT_XS, tokens::FONT_XS * 1.3);
        let mut row_el = row()
            .key(format!("proc-{i}-{pid}"))
            .role("row")
            .label(format!("{} {} {}", p.pid, p.user, p.command))
            .w_full()
            .h(22.0)
            .items_center()
            .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
            .hover_fill(c.bg_hover)
            .on_secondary_press(
                move |s: &mut State, press: rune::PointerPress, tx: &mut Tx| {
                    s.monitor_proc_menu = Some((menu_target.clone(), press.x, press.y));
                    tx.instant();
                },
            )
            .child(
                text(process_state_label(&p.state))
                    .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_SEMIBOLD))
                    .color(process_state_color(&p.state, c))
                    .w(44.0)
                    .px(6.0)
                    .py(3.0),
            )
            .child(
                text(pid.to_string())
                    .font(mono)
                    .color(c.text)
                    .w(56.0)
                    .px(6.0),
            )
            .child(
                text(if p.user.is_empty() {
                    "—".to_string()
                } else {
                    p.user.clone()
                })
                .font(tokens::text_xs())
                .color(c.text)
                .w(78.0)
                .px(6.0)
                .truncate(),
            )
            .child(
                text(p.nice.to_string())
                    .font(mono)
                    .color(c.text)
                    .w(40.0)
                    .px(6.0),
            )
            .child(
                text(process_fmt_vsize(p.vsize))
                    .font(mono)
                    .color(c.text)
                    .w(64.0)
                    .px(6.0),
            )
            .child(
                text(format!("{:.1}", p.cpu_percent))
                    .font(mono)
                    .color(c.text)
                    .w(58.0)
                    .px(6.0),
            )
            .child(
                text(format!("{:.1}", p.mem_percent))
                    .font(mono)
                    .color(c.text)
                    .w(58.0)
                    .px(6.0),
            )
            .child(
                text(p.command.clone())
                    .font(tokens::text_xs())
                    .color(c.text)
                    .max_w(140.0)
                    .min_w(0.0)
                    .grow(1.0)
                    .px(6.0)
                    .truncate(),
            );
        if s.mobile {
            row_el = row_el.child(
                tool_row_icon_btn(
                    format!("kill-{i}"),
                    &icons::CLOSE_CIRCLE_LINEAR,
                    s.tr("monitoring.kill"),
                    c,
                )
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.monitor_proc_confirm = Some((mobile_target.clone(), ProcessAction::Kill));
                    tx.instant();
                }),
            );
        }
        rows = rows.child(row_el);
    }
    col().w_full().gap(0.0).child(header).child(rows)
}

pub fn monitor_kill_modal(s: &State, c: &UiColors) -> El {
    let cancel = |s: &mut State, tx: &mut Tx| {
        s.monitor_kill_pid = None;
        tx.instant();
    };
    let pid = s.monitor_kill_pid.unwrap_or(0);
    let dialog = col()
        .key("monitor-kill-dialog")
        .role("dialog")
        .label(s.tr("monitor.killTitle"))
        .w(if s.mobile { 330.0 } else { 360.0 })
        .padding(tokens::SPACE_5)
        .gap(14.0)
        .radius(tokens::RADIUS_LG)
        .fill(c.bg_elevated)
        .shadow(tokens::shadow::LG_Y, tokens::shadow::LG_BLUR, c.shadow_lg)
        .border(tokens::HAIRLINE, c.border)
        .modal_tx(true, cancel)
        .on_escape(cancel)
        .child(
            text(format!("{} (PID {pid})?", s.tr("monitor.killConfirm")))
                .font(TITLE)
                .color(c.text),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(tokens::SPACE_2)
                .child(ui_button("kill-cancel", s.tr("common.cancel"), false, c).on_press(cancel))
                .child(
                    ui_button("kill-ok", s.tr("common.confirm"), true, c).on_press(
                        move |s: &mut State, tx: &mut Tx| {
                            s.kill_monitor_process(pid);
                            tx.instant();
                        },
                    ),
                ),
        );
    modal_overlay("monitor-kill-overlay", dialog, c)
}
