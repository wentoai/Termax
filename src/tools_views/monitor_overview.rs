//! 系统监控概览页：CPU、内存、磁盘卡片与进度条。

use super::*;

pub(crate) fn monitor_fmt_size(bytes: u64) -> String {
    let gb = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    if gb >= 0.1 {
        return format!("{gb:.1} GB");
    }
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 0.1 {
        return format!("{mb:.0} MB");
    }
    format!("{:.0} KB", bytes as f64 / 1024.0)
}

pub(crate) fn monitor_metric_card(
    key: String,
    glyph: &'static rune::Icon,
    label: &str,
    child: El,
    c: &UiColors,
) -> El {
    col()
        .key(key)
        .min_w(0.0)
        .gap(tokens::SPACE_1)
        .px(tokens::SPACE_2_5)
        .py(tokens::SPACE_2)
        .radius(tokens::RADIUS_SM)
        .fill(c.bg_base)
        .border(tokens::HAIRLINE, c.border)
        .child(
            row()
                .gap(tokens::SPACE_1)
                .items_center()
                .child(icon(glyph, tokens::ICON_XS).color(c.text_tertiary))
                .child(
                    text(label.to_string())
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_MEDIUM))
                        .color(c.text_tertiary),
                ),
        )
        .child(child)
}

pub(crate) fn monitor_ratio_color(pct: f64, c: &UiColors) -> Color {
    if pct > 80.0 {
        c.red
    } else if pct > 50.0 {
        c.yellow
    } else {
        c.green
    }
}

pub(crate) fn monitor_progress(frac: f32, color: Color, h: f32, c: &UiColors) -> El {
    let frac = frac.clamp(0.0, 1.0);
    row()
        .w_full()
        .h(h)
        .radius(h * 0.5)
        .fill(c.bg_hover)
        .child(el().grow(frac.max(0.001)).h(h).radius(h * 0.5).fill(color))
        .child(el().grow((1.0 - frac).max(0.001)))
}

pub(crate) fn monitor_cpu_gauge(percent: f64, c: &UiColors) -> El {
    let pct = percent.clamp(0.0, 100.0);
    el().size(64.0, 64.0)
        .radius(32.0)
        .border(6.0, monitor_ratio_color(pct, c))
        .center()
        .child(
            text(format!("{:.0}%", pct))
                .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_SEMIBOLD))
                .color(c.text),
        )
}

pub(crate) fn monitor_memory_bar(info: &SystemInfo, c: &UiColors) -> El {
    let total = info.memory.total_bytes as f64;
    let used_pct = if total > 0.0 {
        (info.memory.used_bytes as f64 / total) * 100.0
    } else {
        0.0
    };
    let avail_pct = if total > 0.0 {
        (info.memory.available_bytes as f64 / total) * 100.0
    } else {
        0.0
    };
    let other_pct = (100.0 - used_pct - avail_pct).max(0.0);
    col()
        .w_full()
        .gap(tokens::SPACE_1)
        .child(
            row()
                .w_full()
                .justify_between()
                .child(
                    text(format!(
                        "{} / {}",
                        monitor_fmt_size(info.memory.used_bytes),
                        monitor_fmt_size(info.memory.total_bytes)
                    ))
                    .font(tokens::text_xs())
                    .color(c.text_secondary),
                )
                .child(
                    text(format!("{:.0}%", info.memory.usage_percent))
                        .font(tokens::text_xs())
                        .color(c.text_secondary),
                ),
        )
        .child(
            row()
                .w_full()
                .h(8.0)
                .radius(tokens::RADIUS_SM)
                .fill(c.bg_hover)
                .child(
                    el().grow((used_pct / 100.0).max(0.001) as f32)
                        .h(8.0)
                        .fill(c.accent),
                )
                .child(
                    el().grow((other_pct / 100.0).max(0.001) as f32)
                        .h(8.0)
                        .fill(c.border),
                )
                .child(
                    el().grow((avail_pct / 100.0).max(0.001) as f32)
                        .h(8.0)
                        .fill(c.green.alpha(0.3)),
                ),
        )
}

pub(crate) fn monitor_overview(s: &State, info: &SystemInfo, c: &UiColors) -> El {
    let label_style = tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_SEMIBOLD);
    let mem_kv = |label: String, value: String, c: &UiColors| {
        row()
            .gap(tokens::SPACE_1)
            .items_center()
            .child(
                text(format!("{label}: "))
                    .font(tokens::text_xs())
                    .color(c.text_tertiary),
            )
            .child(text(value).font(tokens::text_xs()).color(c.text))
    };

    let host_card = monitor_metric_card(
        "metric-host".into(),
        &icons::LAPTOP_MINIMALISTIC_LINEAR,
        s.tr("monitoring.hostname"),
        text(if info.hostname.is_empty() {
            "—".to_string()
        } else {
            info.hostname.clone()
        })
        .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_SEMIBOLD))
        .color(c.text)
        .truncate(),
        c,
    )
    .grow(1.0);
    let os_card = monitor_metric_card(
        "metric-os".into(),
        &icons::INFO_CIRCLE_LINEAR,
        s.tr("monitoring.os"),
        text(format!(
            "{} {}",
            if info.os.name.is_empty() {
                "Linux"
            } else {
                &info.os.name
            },
            info.os.version
        ))
        .font(tokens::text_sm())
        .color(c.text)
        .truncate(),
        c,
    )
    .grow(1.0);
    let uptime_card = monitor_metric_card(
        "metric-uptime".into(),
        &icons::CLOCK_CIRCLE_LINEAR,
        s.tr("monitoring.uptime"),
        text(if info.uptime.raw.is_empty() {
            format_uptime(info.uptime.seconds)
        } else {
            info.uptime.raw.clone()
        })
        .font(tokens::text(tokens::FONT_SM, tokens::WEIGHT_SEMIBOLD))
        .color(c.text),
        c,
    )
    .grow(1.0);
    let load_card = monitor_metric_card(
        "metric-load".into(),
        &icons::CHART_SQUARE_OUTLINE,
        s.tr("monitoring.loadAvg"),
        row()
            .gap(tokens::SPACE_2)
            .child(
                text(format!("{:.2}", info.load_avg.one_min))
                    .font(tokens::mono(tokens::FONT_BASE, tokens::FONT_BASE * 1.3))
                    .color(c.text),
            )
            .child(
                text(format!("{:.2}", info.load_avg.five_min))
                    .font(tokens::mono(tokens::FONT_BASE, tokens::FONT_BASE * 1.3))
                    .color(c.text),
            )
            .child(
                text(format!("{:.2}", info.load_avg.fifteen_min))
                    .font(tokens::mono(tokens::FONT_BASE, tokens::FONT_BASE * 1.3))
                    .color(c.text),
            ),
        c,
    )
    .grow(1.0);

    let cpu_card = monitor_metric_card(
        "metric-cpu".into(),
        &icons::CPU_LINEAR,
        s.tr("monitoring.cpu"),
        row()
            .gap(tokens::SPACE_3)
            .items_center()
            .child(monitor_cpu_gauge(info.cpu.usage_percent, c))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(tokens::SPACE_0_5)
                    .child(
                        text(if info.cpu.model.is_empty() {
                            "Unknown".to_string()
                        } else {
                            info.cpu.model.clone()
                        })
                        .font(tokens::text_xs())
                        .color(c.text)
                        .truncate(),
                    )
                    .child(
                        row()
                            .gap(tokens::SPACE_1)
                            .child(
                                text(format!("{}: ", s.tr("monitoring.cores")))
                                    .font(tokens::text_xs())
                                    .color(c.text_tertiary),
                            )
                            .child(
                                text(info.cpu.cores.to_string())
                                    .font(tokens::text_xs())
                                    .color(c.text),
                            ),
                    ),
            ),
        c,
    );

    let memory_card = monitor_metric_card(
        "metric-memory".into(),
        &icons::SERVER_LINEAR,
        s.tr("monitoring.memory"),
        col()
            .w_full()
            .gap(tokens::SPACE_2)
            .child(monitor_memory_bar(info, c))
            .child(
                row()
                    .w_full()
                    .gap(tokens::SPACE_1)
                    .child(col().grow(1.0).child(mem_kv(
                        s.tr("monitoring.total").to_string(),
                        monitor_fmt_size(info.memory.total_bytes),
                        c,
                    )))
                    .child(col().grow(1.0).child(mem_kv(
                        s.tr("monitoring.used").to_string(),
                        monitor_fmt_size(info.memory.used_bytes),
                        c,
                    ))),
            )
            .child(
                row()
                    .w_full()
                    .gap(tokens::SPACE_1)
                    .child(col().grow(1.0).child(mem_kv(
                        s.tr("monitoring.free").to_string(),
                        monitor_fmt_size(info.memory.free_bytes),
                        c,
                    )))
                    .child(col().grow(1.0).child(mem_kv(
                        s.tr("monitoring.available").to_string(),
                        monitor_fmt_size(info.memory.available_bytes),
                        c,
                    ))),
            ),
        c,
    );

    let disk_body: El = if info.disks.is_empty() {
        col()
            .w_full()
            .py(tokens::SPACE_3)
            .gap(tokens::SPACE_1_5)
            .center()
            .child(icon(&icons::NOTIFICATION_UNREAD_LINES_BROKEN, 24.0).color(c.text_tertiary))
            .child(
                text(s.tr("monitoring.noDiskData"))
                    .font(tokens::text_sm_medium())
                    .color(c.text_tertiary),
            )
    } else {
        let max_pct = info
            .disks
            .iter()
            .map(|d| d.usage_percent)
            .fold(0.0f64, f64::max);
        let mut col_el = col().w_full().gap(tokens::SPACE_1_5).child(
            row()
                .w_full()
                .gap(tokens::SPACE_2)
                .items_center()
                .child(
                    row()
                        .grow(1.0)
                        .h(8.0)
                        .radius(tokens::RADIUS_SM)
                        .fill(c.bg_hover)
                        .child(
                            el().grow((max_pct / 100.0).max(0.001) as f32)
                                .h(8.0)
                                .radius(tokens::RADIUS_SM)
                                .fill(if max_pct > 80.0 {
                                    c.red
                                } else if max_pct > 50.0 {
                                    c.yellow
                                } else {
                                    c.accent
                                }),
                        )
                        .child(el().grow((1.0 - max_pct / 100.0).max(0.001) as f32)),
                )
                .child(
                    text(format!("{max_pct:.0}%"))
                        .font(tokens::mono(tokens::FONT_SM, tokens::FONT_SM * 1.3))
                        .color(c.text),
                ),
        );
        for d in &info.disks {
            let pct = d.usage_percent;
            col_el = col_el.child(
                col()
                    .key(format!("disk-{}-{}", d.mount_point, d.filesystem))
                    .w_full()
                    .gap(tokens::SPACE_0_5)
                    .px(tokens::SPACE_1)
                    .py(tokens::SPACE_0_5)
                    .radius(tokens::RADIUS_SM)
                    .hover_fill(c.bg_hover)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(
                                text(d.mount_point.clone())
                                    .font(tokens::text(tokens::FONT_XS, tokens::WEIGHT_MEDIUM))
                                    .color(c.text_secondary),
                            )
                            .child(
                                text(format!("{pct:.0}%"))
                                    .font(tokens::mono(tokens::FONT_XS, tokens::FONT_XS * 1.3))
                                    .color(c.text_secondary),
                            ),
                    )
                    .child(monitor_progress(
                        (pct / 100.0) as f32,
                        if pct > 80.0 {
                            c.red
                        } else if pct > 50.0 {
                            c.yellow
                        } else {
                            c.accent
                        },
                        6.0,
                        c,
                    ))
                    .child(
                        text(format!(
                            "{} / {}",
                            monitor_fmt_size(d.used_bytes),
                            monitor_fmt_size(d.total_bytes)
                        ))
                        .font(tokens::text(tokens::FONT_XS - 1.0, tokens::WEIGHT_REGULAR))
                        .color(c.text_tertiary),
                    ),
            );
        }
        col_el
    };
    let disk_card = monitor_metric_card(
        "metric-disk".into(),
        &icons::NOTIFICATION_UNREAD_LINES_BROKEN,
        s.tr("monitoring.disk"),
        disk_body,
        c,
    );
    let _ = label_style;

    col()
        .w_full()
        .gap(6.0)
        .child(row().w_full().gap(6.0).child(host_card).child(os_card))
        .child(row().w_full().gap(6.0).child(uptime_card).child(load_card))
        .child(cpu_card)
        .child(memory_card)
        .child(disk_card)
}
