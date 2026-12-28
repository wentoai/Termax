//! 应用根视图组装：根据状态叠加主区域、弹窗、菜单与覆盖层。

use super::*;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    let dark = crate::theme::resolve_dark(&s.settings.app_theme, system_dark);
    let theme_id = if dark {
        &s.settings.terminal_theme_dark
    } else {
        &s.settings.terminal_theme_light
    };
    let mut c = UiColors::new(theme_id, dark);
    if theme_id == "custom" {
        c.apply_terminal_overrides(
            &s.settings.custom_terminal_bg,
            &s.settings.custom_terminal_fg,
            &s.settings.custom_terminal_accent,
            &s.settings.custom_terminal_cursor,
        );
        c.apply_terminal_ansi(&s.settings.custom_terminal_ansi);
    }

    // 安全区域与软键盘避让（桌面端通常为 0）
    let [safe_top, safe_right, safe_bottom, safe_left] = cx.safe_area();
    let bottom_inset = safe_bottom.max(cx.keyboard_inset());

    let root = col()
        .key("app-root")
        .w_full()
        .h_full()
        .pt(safe_top)
        .pr(safe_right)
        .pb(bottom_inset)
        .pl(safe_left)
        .fill(c.bg_base)
        .on_layout_tx(|s: &mut State, rect: [f32; 4], tx: &mut Tx| {
            let (w, h) = (rect[2], rect[3]);
            let vp_changed = (s.viewport_w - w).abs() > 0.5 || (s.viewport_h - h).abs() > 0.5;
            if vp_changed {
                s.viewport_w = w.max(320.0);
                s.viewport_h = h.max(320.0);
            }
            let is_mobile = cfg!(target_os = "android") || rect[2] < 720.0;
            if s.mobile != is_mobile {
                s.mobile = is_mobile;
            }
            if vp_changed || is_mobile != s.mobile {
                tx.instant();
            }
        })
        .on_paste(|s: &mut State, text: &str, tx: &mut Tx| {
            if s.show_settings || s.show_form || s.picker.is_some() {
                return;
            }
            s.paste_text(text);
            tx.request_poll();
        });

    let mut layout = if s.mobile {
        let header = crate::ui::mobile_header(s, cx, &c);
        let content: El = match s.mobile_page {
            MobilePage::Sessions => crate::ui::mobile_sessions(s, cx, &c),
            MobilePage::Terminal => col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(crate::ui::main_area(s, cx, &c)),
        };
        let nav = crate::ui::mobile_nav(s, &c);
        root.child(header).child(content).child(nav)
    } else {
        // 原版布局：标题栏（32px）+ 主区域 + 状态栏（26px）；侧栏为浮动面板（默认关闭）
        let header = crate::ui::header_bar(s, cx, &c);
        let mut body = col()
            .key("main-body")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .on_layout_tx(|s: &mut State, rect: [f32; 4], tx: &mut Tx| {
                let h = rect[3];
                if (s.body_h - h).abs() > 0.5 {
                    s.body_h = h;
                    tx.instant();
                }
            })
            .child(crate::ui::main_area(s, cx, &c));
        if s.sidebar_open {
            body = body.child(
                crate::ui::sidebar(s, cx, &c)
                    .absolute(crate::tokens::SIDEBAR_INSET, crate::tokens::SIDEBAR_INSET)
                    .max_h_full(),
            );
        }
        let status = crate::ui::status_bar(s, cx, &c);
        root.child(header).child(body).child(status)
    };
    if s.show_quick {
        layout = layout.child(crate::dialogs::quick_panel_modal(s, &c));
    }
    if s.show_form {
        layout = layout.child(crate::dialogs::connection_modal(s, &c));
    }
    if s.show_settings {
        layout = layout.child(crate::dialogs::settings_modal(s, &c));
    }
    if s.confirm_close_tab.is_some() {
        layout = layout.child(crate::dialogs::confirm_close_modal(s, &c));
    }
    if s.sftp.as_ref().and_then(|sf| sf.prompt.as_ref()).is_some() {
        layout = layout.child(crate::sftp_view::sftp_prompt_modal(s, &c));
    }
    if s.show_connections && s.conn_form.is_none() {
        layout = layout.child(crate::manager_views::connections_modal(s, &c));
    }
    if s.conn_form.is_some() {
        layout = layout.child(crate::manager_views::conn_form_modal(s, &c));
    }
    if s.bastion_form.is_some() {
        layout = layout.child(crate::manager_views::bastion_form_modal(s, &c));
    }
    if s.proxy_form.is_some() {
        layout = layout.child(crate::manager_views::proxy_form_modal(s, &c));
    }
    if s.show_credentials {
        layout = layout.child(crate::manager_views::credentials_modal(s, &c));
    }
    if s.confirm_delete_cred.is_some() {
        layout = layout.child(crate::manager_views::confirm_delete_cred_modal(s, &c));
    }
    if s.show_forwards && s.forward_form.is_none() {
        layout = layout.child(crate::tools_views::forwards_modal(s, &c));
    }
    if s.forward_form.is_some() {
        layout = layout.child(crate::tools_views::forward_form_modal(s, &c));
    }
    if s.show_monitor {
        layout = layout.child(crate::tools_views::monitor_modal(s, &c));
    }
    if s.monitor_kill_pid.is_some() {
        layout = layout.child(crate::tools_views::monitor_kill_modal(s, &c));
    }
    if s.monitor_proc_menu.is_some() {
        layout = layout.child(crate::tools_views::monitor_proc_menu_backdrop());
        layout = layout.child(crate::tools_views::monitor_proc_context_menu(s, cx, &c));
    }
    if s.monitor_proc_confirm.is_some() {
        layout = layout.child(crate::tools_views::monitor_proc_confirm_modal(s, &c));
    }
    if s.monitor_renice.is_some() {
        layout = layout.child(crate::tools_views::monitor_renice_modal(s, &c));
    }
    if s.sidebar_menu.is_some() {
        layout = layout.child(crate::ui::sidebar_menu_backdrop());
        layout = layout.child(crate::ui::sidebar_context_menu(s, cx, &c));
    }
    if s.tab_menu.is_some() {
        layout = layout.child(crate::ui::tab_menu_backdrop());
        layout = layout.child(crate::ui::tab_context_menu(s, cx, &c));
    }
    if s.picker.is_some() {
        layout = layout.child(crate::dialogs::picker_modal(s, &c));
    }
    if s.show_debug {
        layout = layout.child(crate::tools_views::debug_modal(s, &c));
    }
    layout
}

// 供 demo_scene 等场景复用的辅助（避免未使用导入警告）
#[allow(dead_code)]
pub(crate) fn _scene_helpers_used() {
    let _ = (
        type_::BODY,
        TextStyle::new(12.0, 400.0),
        el(),
        row(),
        text("x"),
    );
}
