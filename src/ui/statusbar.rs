//! 底部状态栏：连接数、广播状态、监控徽标与终端状态。

use super::*;

// ── 状态栏（26px，严格对齐原版 StatusBar.tsx）────────────────────────────────

pub(crate) fn status_monitor_badge(
    glyph: &'static rune::Icon,
    value: String,
    color: Color,
    c: &UiColors,
) -> El {
    row()
        .items_center()
        .gap(3.0)
        .child(
            el().size(tokens::MONITOR_DOT, tokens::MONITOR_DOT)
                .radius(tokens::MONITOR_DOT_RADIUS)
                .fill(color),
        )
        .child(icon(glyph, tokens::ICON_2XS).color(c.text_secondary))
        .child(
            text(value)
                .font(tokens::mono(
                    tokens::FONT_XS - 1.0,
                    (tokens::FONT_XS - 1.0) * 1.3,
                ))
                .color(c.text_secondary),
        )
}

pub(crate) fn status_monitor_button(s: &State, c: &UiColors) -> El {
    let info = s.monitor_data.as_ref();
    let active_host = s
        .active_tab()
        .map(|t| t.title.clone())
        .unwrap_or_else(|| s.tr("monitoring.title").to_string());
    let mut content = row().items_center().gap(tokens::SPACE_2);
    let mut clickable = false;
    if let Some(info) = info {
        let pct = |v: f64| -> (String, Color) {
            let color = if v > 80.0 {
                c.red
            } else if v > 50.0 {
                c.yellow
            } else {
                c.green
            };
            (format!("{:.0}%", v.round()), color)
        };
        let (cpu, cpu_c) = pct(info.cpu.usage_percent);
        let (mem, mem_c) = pct(info.memory.usage_percent);
        content = content
            .child(status_monitor_badge(&icons::CPU_LINEAR, cpu, cpu_c, c))
            .child(status_monitor_badge(&icons::SERVER_LINEAR, mem, mem_c, c));
        if let Some(max_disk) = info
            .disks
            .iter()
            .map(|d| d.usage_percent)
            .fold(None::<f64>, |acc, v| Some(acc.map_or(v, |a| a.max(v))))
        {
            let color = if max_disk > 80.0 { c.red } else { c.green };
            content = content.child(status_monitor_badge(
                &icons::ARCHIVE_DOWN_MINIMLISTIC_LINEAR,
                format!("{:.0}%", max_disk.round()),
                color,
                c,
            ));
        }
        clickable = true;
    } else if s
        .active_tab()
        .map(|t| t.config.is_some() && t.status == ConnStatus::Connected)
        .unwrap_or(false)
    {
        content = content
            .child(icon(&icons::CHART_SQUARE_LINEAR, tokens::ICON_13).color(c.text_secondary))
            .child(
                text(active_host)
                    .font(tokens::text_xs())
                    .color(c.text_secondary),
            );
        clickable = true;
    }
    let btn = row()
        .key("status-monitor")
        .role(if clickable { "button" } else { "group" })
        .items_center()
        .gap(tokens::SPACE_2)
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_0_5)
        .radius(tokens::RADIUS_SM)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .child(content);
    if clickable {
        btn.cursor(Cursor::Pointer)
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.open_monitor();
                tx.instant();
            })
    } else {
        btn
    }
}

pub fn status_bar(s: &State, _cx: &mut Cx<State>, c: &UiColors) -> El {
    let connection_count = s
        .tabs
        .iter()
        .filter(|t| t.status == ConnStatus::Connected)
        .count();
    let locale = &s.settings.locale;
    let left_text = if connection_count > 0 {
        crate::i18n::t(locale, "statusBar.connections")
            .replace("{count}", &connection_count.to_string())
    } else {
        crate::i18n::t(locale, "statusBar.noConnections").to_string()
    };
    let mut left = row()
        .items_center()
        .gap(tokens::SPACE_1_5)
        .child(
            el().size(tokens::CHECKBOX_DOT, tokens::CHECKBOX_DOT)
                .radius(3.0)
                .fill(if connection_count > 0 {
                    c.green
                } else {
                    c.text_tertiary
                }),
        )
        .child(
            text(left_text)
                .font(tokens::text_xs())
                .color(c.text_tertiary),
        );
    if s.broadcast_active {
        left = left.child(
            row()
                .key("status-broadcast")
                .role("button")
                .cursor(Cursor::Pointer)
                .items_center()
                .gap(tokens::SPACE_1)
                .px(6.0)
                .py(0.25)
                .radius(tokens::RADIUS_SM)
                .hover_fill(c.bg_hover)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.toggle_broadcast(tx);
                })
                .child(
                    el().size(tokens::MONITOR_DOT, tokens::MONITOR_DOT)
                        .radius(tokens::MONITOR_DOT_RADIUS)
                        .fill(c.accent),
                )
                .child(
                    text(
                        crate::i18n::t(locale, "statusBar.broadcasting")
                            .replace("{count}", &s.broadcast_targets.len().to_string()),
                    )
                    .font(tokens::text_xs())
                    .color(c.accent),
                ),
        );
    }

    let has_active_ssh = s
        .active_tab()
        .map(|t| t.config.is_some() && t.status == ConnStatus::Connected)
        .unwrap_or(false);
    let active_local = s.active_tab().filter(|t| t.config.is_none());
    let mut right = row().items_center().gap(tokens::SPACE_0_5);
    if active_local.is_some() {
        if let Some(tab) = active_local {
            right = right.child(
                row()
                    .items_center()
                    .gap(tokens::SPACE_1)
                    .px(tokens::SPACE_2)
                    .child(
                        icon(&icons::LAPTOP_MINIMALISTIC_OUTLINE, tokens::ICON_XS)
                            .color(c.text_secondary),
                    )
                    .child(
                        text(tab.title.clone())
                            .font(tokens::text_xs())
                            .color(c.text_secondary),
                    ),
            );
        }
    } else if has_active_ssh || s.monitor_data.is_some() {
        right = right.child(status_monitor_button(s, c));
    }

    row()
        .key("statusbar")
        .w_full()
        .h(tokens::STATUS_H)
        .px(tokens::SPACE_3)
        .items_center()
        .justify_between()
        .fill(c.bg_elevated)
        .border_sides([tokens::HAIRLINE, 0.0, 0.0, 0.0], c.border)
        .child(left)
        .child(right)
}

/// 占位色（空闲空状态文字）
pub(crate) trait PlaceholderColor {
    fn text_muted_placeholder(&self) -> Color;
}
impl PlaceholderColor for UiColors {
    fn text_muted_placeholder(&self) -> Color {
        self.text_tertiary
    }
}

// 供未来 BODY 字体复用
#[allow(dead_code)]
pub(crate) fn _unused_types() {
    let _ = (BODY, LABEL);
}
