//! 终端标签页区域布局：网格渲染、选区、滚动条、工具栏与搜索栏挂载。

use super::*;

pub fn terminal_area(s: &State, tab: &TerminalTab, cx: &mut Cx<State>, c: &UiColors) -> El {
    let is_active = s.active_tab().map(|t| t.id == tab.id).unwrap_or(false);
    let focused = is_active
        && !s.show_form
        && !s.show_settings
        && s.picker.is_none()
        && s.confirm_close_tab.is_none();
    let version = s
        .theme_epoch
        .wrapping_mul(4)
        .wrapping_add(u64::from(cx.system_dark()));
    let palette = c.term_palette(version);
    let (cw, ch) = s.cell_metrics();
    let font_size = s.settings.font_size;
    let cursor_visible = if s.settings.cursor_blink {
        s.cursor_on
    } else {
        true
    };
    let cursor_style = s.settings.cursor_style.clone();
    let scrollbar_style = s.settings.scrollbar_style.clone();

    let (cols, rows_n, grid_rows, scroll_offset, scroll_max) = {
        let mut guard = match tab.core.lock() {
            Ok(g) => g,
            Err(_) => return el().grow(1.0),
        };
        let rows_rc = tab.renderer.borrow_mut().render(
            &mut guard,
            &palette,
            focused,
            font_size,
            ch,
            cw,
            &cursor_style,
            cursor_visible,
        );
        let (rows, cols) = guard.size();
        let offset = guard.scrollback();
        let max = guard.scrollback_max();
        (cols, rows, rows_rc, offset, max)
    };

    let tab_id_press = tab.id.clone();
    let tab_id_drag = tab.id.clone();
    let grid_el = grid(cols, cw, ch, grid_rows)
        .key(format!("terminal-{}", tab.id))
        .focusable(true)
        .no_focus_ring()
        .hit()
        .cursor(Cursor::Text)
        .ime_cursor()
        .ime_purpose(rune::ImePurpose::Terminal)
        .on_key(terminal_key)
        .on_wheel(terminal_wheel)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            // 点击分屏中的非活动终端时切换活动标签
            if let Some(idx) = s.tab_index(&tab_id_press)
                && s.active != idx
            {
                s.active = idx;
                s.repaint = s.repaint.wrapping_add(1);
            }
            // 超链接点击（Ctrl+Click 或配置为无需修饰键）
            if s.settings.enable_web_links {
                let need_ctrl = s.settings.web_links_modifier == "ctrl";
                let mods = tx.mods();
                if (!need_ctrl || mods.ctrl || mods.cmd)
                    && let Some(p) = tx.press_point()
                {
                    open_link_at(s, p.x, p.y, tx);
                }
            }
            tx.instant();
        })
        .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| {
            if let Some(idx) = s.tab_index(&tab_id_drag)
                && s.active != idx
            {
                s.active = idx;
            }
            terminal_drag(s, d, tx);
        })
        .on_secondary_press(|s: &mut State, _press, tx: &mut Tx| {
            // 终端启用鼠标上报时，右键作为鼠标事件转发
            if send_mouse_button(s, 2, tx) {
                return;
            }
            let action = s.settings.right_click_action.clone();
            match action.as_str() {
                "paste" => paste_from_clipboard(s, tx),
                "copyPaste" => {
                    let has_selection = s
                        .active_tab()
                        .and_then(|tab| tab.core.lock().ok().map(|c| c.selection().is_some()))
                        .unwrap_or(false);
                    if has_selection {
                        copy_selection(s, tx);
                    } else {
                        paste_from_clipboard(s, tx);
                    }
                }
                _ => {}
            }
        });

    let grid_col = col().grow(1.0).min_w(0.0).min_h(0.0).child(grid_el);
    let mut body = row()
        .key(format!("term-body-{}", tab.id))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(grid_col);
    // 滚动条（对齐原版 xterm.css：4px 宽、border-light 颜色、默认 0.3 透明度，有历史时始终可见）
    if scroll_max > 0 && scrollbar_style != "hidden" {
        let view_h = rows_n as f32 * ch;
        let track_h = (view_h - 4.0).max(24.0);
        let range = scroll_max.max(1) as f32;
        let total_rows = rows_n as f32 + scroll_max as f32;
        let thumb_h = ((rows_n as f32 / total_rows.max(1.0)) * track_h)
            .clamp(tokens::CONTROL_SM, track_h * 0.6);
        let pos = (scroll_offset as f32 / range).clamp(0.0, 1.0);
        let thumb_top = (track_h - thumb_h) * (1.0 - pos);
        let track_travel = (track_h - thumb_h).max(1.0);
        let drag_tab_id = tab.id.clone();
        body = body.child(
            col()
                .key(format!("term-scrollbar-{}", tab.id))
                .w(tokens::TERMINAL_SCROLLBAR_SLOT)
                .h(track_h)
                .items_center()
                .child(el().h(thumb_top))
                .child(
                    el().key(format!("term-scroll-thumb-{}", tab.id))
                        .hit()
                        .cursor(Cursor::Grab)
                        .w(tokens::TERMINAL_SCROLLBAR_W)
                        .h(thumb_h)
                        .radius(tokens::RADIUS_XS)
                        .fill(if scrollbar_style == "visible" {
                            c.border
                        } else {
                            c.border.alpha(0.3)
                        })
                        .hover_fill(c.border)
                        .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| {
                            let Some(idx) = s.tab_index(&drag_tab_id) else {
                                return;
                            };
                            match d.phase {
                                rune::Phase::Down => {
                                    let start = s.tabs[idx]
                                        .core
                                        .lock()
                                        .map(|c| c.scrollback() as f32)
                                        .unwrap_or(0.0);
                                    d.data = start;
                                }
                                rune::Phase::Move | rune::Phase::Up => {
                                    if d.cancelled() {
                                        return;
                                    }
                                    let start = d.data;
                                    let target =
                                        (start - d.dy * range / track_travel).clamp(0.0, range);
                                    if let Ok(mut core) = s.tabs[idx].core.lock() {
                                        core.scroll_to(target.round() as usize);
                                    }
                                    s.repaint = s.repaint.wrapping_add(1);
                                    tx.instant();
                                }
                            }
                        }),
                ),
        );
    }

    let layout_tab_id = tab.id.clone();
    let term_container = col()
        .key("term-wrap")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(c.bg_elevated)
        .px(tokens::TERMINAL_PAD)
        .pt(tokens::TERMINAL_PAD)
        .hit()
        .on_wheel(terminal_wheel)
        .on_layout_tx(move |s: &mut State, rect: [f32; 4], tx: &mut Tx| {
            let [_, _, w, h] = rect;
            // 原版 xterm 容器 padding: 6px 6px 0；右侧预留 8px 滚动条槽位（隐藏滚动条时不占位）
            let slot = if s.settings.scrollbar_style == "hidden" {
                0.0
            } else {
                tokens::TERMINAL_SCROLLBAR_SLOT
            };
            let avail_w = (w - tokens::TERMINAL_PAD * 2.0 - slot).max(0.0);
            let avail_h = (h - tokens::TERMINAL_PAD).max(0.0);
            if avail_w <= 0.0 || avail_h <= 0.0 {
                return;
            }
            let (cw, ch) = s.cell_metrics();
            let cols = ((avail_w / cw.max(1.0)).floor() as i64).clamp(1, 500) as u16;
            let rows_n = ((avail_h / ch.max(1.0)).floor() as i64).clamp(1, 300) as u16;
            let Some(idx) = s.tab_index(&layout_tab_id) else {
                return;
            };
            if let Some(tab) = s.tabs.get_mut(idx) {
                let size_changed = tab.cols != cols || tab.rows != rows_n;
                let moved =
                    (tab.last_w - avail_w).abs() > 0.5 || (tab.last_h - avail_h).abs() > 0.5;
                tab.last_w = avail_w;
                tab.last_h = avail_h;
                if size_changed {
                    tab.cols = cols;
                    tab.rows = rows_n;
                    if let Ok(mut core) = tab.core.lock() {
                        core.resize(rows_n, cols);
                    }
                    if let Some(tx_handle) = &tab.tx {
                        tx_handle.resize(cols, rows_n);
                    }
                }
                if size_changed || moved {
                    s.repaint = s.repaint.wrapping_add(1);
                    tx.instant();
                }
            }
        })
        .child(body);

    // 右上角悬浮工具栏（对齐原版 TerminalTab：悬停右上 50%×25% 区域显示，可固定）
    let toolbar_visible = s.toolbar_pinned || s.toolbar_hover || s.search_open;
    let toolbar = if toolbar_visible {
        Some(render_toolbar(s, c))
    } else {
        None
    };
    let mut zone_col = col()
        .w_full()
        .h_full()
        .items_end()
        .pt(tokens::SPACE_1)
        .pr(tokens::SPACE_2)
        .gap(tokens::SPACE_1);
    if let Some(tb) = toolbar {
        zone_col = zone_col.child(tb);
    }
    let zone = el()
        .key("term-toolbar-zone")
        .pin(None, Some(0.0), Some(0.0), None)
        .w_frac(0.5)
        .h_frac(0.25)
        .on_hover_change(|s: &mut State, inside: bool, tx: &mut Tx| {
            if s.toolbar_hover != inside {
                s.toolbar_hover = inside;
                tx.instant();
            }
        })
        .child(zone_col);
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(c.bg_elevated)
        .child(term_container)
        .child(zone)
}
