//! 终端交互逻辑：全选、清屏、链接打开、鼠标上报、键盘输入、复制粘贴与滚轮。

use super::*;

/// 全选终端当前屏幕内容
pub(crate) fn select_all_terminal(s: &mut State, tx: &mut Tx) {
    if let Some(tab) = s.active_tab() {
        if let Ok(mut core) = tab.core.lock() {
            core.select_all();
        }
        s.repaint = s.repaint.wrapping_add(1);
        tx.instant();
    }
}

/// 清屏并清空回滚历史
pub(crate) fn clear_terminal(s: &mut State, tx: &mut Tx) {
    if let Some(tab) = s.active_tab() {
        if let Ok(mut core) = tab.core.lock() {
            core.clear();
        }
        s.search_status.clear();
        s.repaint = s.repaint.wrapping_add(1);
        tx.instant();
    }
}

pub(crate) fn open_link_at(s: &mut State, x: f32, y: f32, tx: &mut Tx) {
    let (cw, ch) = s.cell_metrics();
    let Some(tab) = s.active_tab() else {
        return;
    };
    let (rows_n, cols) = tab.core.lock().map(|c| c.size()).unwrap_or((24, 80));
    let col = ((x / cw).floor() as i64).clamp(0, cols.saturating_sub(1) as i64) as u16;
    let row_idx = ((y / ch).floor() as i64).clamp(0, rows_n.saturating_sub(1) as i64) as u16;
    let url = tab.core.lock().ok().and_then(|c| c.url_at(row_idx, col));
    if let Some(url) = url {
        if let Err(e) = tx.open_url(&url) {
            s.status = format!("打开链接失败: {e}");
        } else {
            s.status = url;
        }
    }
}

pub(crate) fn mouse_position(s: &State, x: f32, y: f32) -> Option<(u16, u16, bool, bool)> {
    let (cw, ch) = s.cell_metrics();
    let tab = s.active_tab()?;
    let (cols, rows_n, mode, sgr) = {
        let core = tab.core.lock().ok()?;
        let (rows_n, cols) = core.size();
        (cols, rows_n, core.mouse_mode(), core.mouse_sgr())
    };
    let col = ((x / cw).floor() as i64).clamp(0, cols.saturating_sub(1) as i64) as u16;
    let row_idx = ((y / ch).floor() as i64).clamp(0, rows_n.saturating_sub(1) as i64) as u16;
    let reporting = mode != vt100::MouseProtocolMode::None;
    Some((col, row_idx, reporting, sgr))
}

pub(crate) fn send_mouse_button(s: &mut State, button: u8, tx: &mut Tx) -> bool {
    let Some(p) = tx.press_point() else {
        return false;
    };
    let Some((col, row_idx, reporting, sgr)) = mouse_position(s, p.x, p.y) else {
        return false;
    };
    if !reporting {
        return false;
    }
    let mods = tx.mods();
    let bytes = encode_mouse(button, col, row_idx, true, false, mods, sgr);
    s.send_bytes(bytes);
    true
}

pub fn terminal_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = ev.mods;
    let ch = match &ev.key {
        Key::Command(c) => Some(*c),
        Key::Text(text) if text.chars().count() == 1 => text.chars().next(),
        _ => None,
    };
    // Ctrl+Shift+F 打开/关闭搜索栏
    if (mods.ctrl || mods.cmd) && mods.shift && ch.is_some_and(|c| c.eq_ignore_ascii_case(&'f')) {
        s.toggle_search(tx);
        return true;
    }
    // 搜索栏打开时 Escape 关闭搜索
    if ev.key == Key::Escape && s.search_open {
        s.toggle_search(tx);
        return true;
    }
    let is_paste =
        ch.is_some_and(|c| c.eq_ignore_ascii_case(&'v')) && ((mods.cmd || mods.ctrl) && mods.shift);
    let is_copy =
        ch.is_some_and(|c| c.eq_ignore_ascii_case(&'c')) && ((mods.cmd || mods.ctrl) && mods.shift);

    if is_copy {
        copy_selection(s, tx);
        return true;
    }
    if is_paste {
        paste_from_clipboard(s, tx);
        return true;
    }

    // macOS 下 Cmd+C / Cmd+V 也按应用快捷键处理
    if cfg!(target_os = "macos") && mods.cmd {
        if ch.is_some_and(|c| c.eq_ignore_ascii_case(&'c')) {
            copy_selection(s, tx);
            return true;
        }
        if ch.is_some_and(|c| c.eq_ignore_ascii_case(&'v')) {
            paste_from_clipboard(s, tx);
            return true;
        }
    }

    // 无选区时 Ctrl+C 正常发送 SIGINT；有选区时复制（贴近 xterm 习惯）
    if ch.is_some_and(|c| c.eq_ignore_ascii_case(&'c'))
        && mods.ctrl
        && !mods.shift
        && !mods.alt
        && !cfg!(target_os = "macos")
    {
        let has_sel = s
            .active_tab()
            .and_then(|tab| tab.core.lock().ok().map(|c| c.selection().is_some()))
            .unwrap_or(false);
        if has_sel {
            copy_selection(s, tx);
            return true;
        }
    }

    let modes = s
        .active_tab()
        .and_then(|tab| {
            tab.core.lock().ok().map(|c| TermModes {
                application_cursor: c.application_cursor(),
            })
        })
        .unwrap_or_default();

    if let Some(bytes) = encode_key(ev, modes) {
        s.send_bytes(bytes);
        true
    } else {
        false
    }
}

pub fn copy_selection(s: &mut State, tx: &mut Tx) {
    let text = {
        let Some(tab) = s.active_tab() else {
            return;
        };
        let mut guard = match tab.core.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        guard.selected_text()
    };
    let locale = s.settings.locale.clone();
    if !text.is_empty() {
        tx.copy(text);
        s.status = t(&locale, "status.copiedSelection").into();
    } else {
        s.status = t(&locale, "status.noSelection").into();
    }
    s.repaint = s.repaint.wrapping_add(1);
}

pub fn paste_from_clipboard(_s: &mut State, tx: &mut Tx) {
    tx.read_clipboard(|s: &mut State, content, tx| {
        let text = content.text().to_string();
        if !text.is_empty() {
            s.paste_text(&text);
            let locale = s.settings.locale.clone();
            s.status = t(&locale, "status.pasted").into();
            s.repaint = s.repaint.wrapping_add(1);
        }
        tx.request_poll();
    });
}

pub(crate) fn cell_at(x: f32, y: f32, cw: f32, ch: f32, cols: u16, rows: u16) -> (u16, u16) {
    let col = ((x / cw).floor() as i64).clamp(0, cols.saturating_sub(1) as i64) as u16;
    let row = ((y / ch).floor() as i64).clamp(0, rows.saturating_sub(1) as i64) as u16;
    (row, col)
}

pub fn terminal_drag(s: &mut State, d: &mut Drag, tx: &mut Tx) {
    let (cw, ch) = s.cell_metrics();
    let copy_on_select = s.settings.copy_on_select;
    let Some(tab) = s.active_tab_mut() else {
        return;
    };
    let (cols, rows, mode, sgr) = {
        let core = match tab.core.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let (rows, cols) = core.size();
        (cols, rows, core.mouse_mode(), core.mouse_sgr())
    };
    // 终端请求鼠标上报时，把鼠标事件编码发送到远程而不是本地选区
    if mode != vt100::MouseProtocolMode::None {
        let cur = cell_at(d.x, d.y, cw, ch, cols, rows);
        let mods = d.press_mods;
        let bytes = match d.phase {
            Phase::Down => Some(encode_mouse(0, cur.1, cur.0, true, false, mods, sgr)),
            Phase::Move => match mode {
                vt100::MouseProtocolMode::ButtonMotion | vt100::MouseProtocolMode::AnyMotion => {
                    Some(encode_mouse(0, cur.1, cur.0, true, true, mods, sgr))
                }
                _ => None,
            },
            Phase::Up => Some(encode_mouse(0, cur.1, cur.0, false, false, mods, sgr)),
        };
        if let Some(bytes) = bytes
            && let Some(handle) = &tab.tx
        {
            handle.input(bytes);
        }
        s.repaint = s.repaint.wrapping_add(1);
        return;
    }
    match d.phase {
        Phase::Down => {
            let cur = cell_at(d.x, d.y, cw, ch, cols, rows);
            tab.sel_anchor = Some(cur);
            if let Ok(mut core) = tab.core.lock() {
                core.set_selection(Some(Selection {
                    start: cur,
                    end: cur,
                }));
            }
        }
        Phase::Move => {
            if let Some(anchor) = tab.sel_anchor {
                let cur = cell_at(d.x, d.y, cw, ch, cols, rows);
                if let Ok(mut core) = tab.core.lock() {
                    core.set_selection(Some(Selection {
                        start: anchor,
                        end: cur,
                    }));
                }
            }
        }
        Phase::Up => {
            if let Some(anchor) = tab.sel_anchor.take() {
                let cur = cell_at(d.x, d.y, cw, ch, cols, rows);
                if let Ok(mut core) = tab.core.lock() {
                    core.set_selection(Some(Selection {
                        start: anchor,
                        end: cur,
                    }));
                }
            }
            if copy_on_select {
                copy_selection(s, tx);
            }
        }
    }
    s.repaint = s.repaint.wrapping_add(1);
}

pub fn terminal_wheel(s: &mut State, ev: WheelEvent, _tx: &mut Tx) -> bool {
    let (_, ch) = s.cell_metrics();
    // 鼠标上报模式下滚轮作为按键 64/65 上报
    if let Some((col, row_idx, reporting, sgr)) = mouse_position(s, ev.x, ev.y)
        && reporting
    {
        let button = if ev.dy >= 0.0 { 64 } else { 65 };
        let mods = if ev.mods.shift {
            Mods::SHIFT
        } else if ev.mods.ctrl {
            Mods::CTRL
        } else if ev.mods.alt {
            Mods::ALT
        } else {
            Mods::NONE
        };
        let bytes = encode_mouse(button, col, row_idx, true, false, mods, sgr);
        s.send_bytes(bytes);
        return true;
    }
    let lines = if ev.precise {
        (ev.dy / ch).round() as i32
    } else {
        ev.dy.round() as i32
    };
    let lines = if lines == 0 && ev.dy.abs() > 0.01 {
        ev.dy.signum() as i32
    } else {
        lines
    };
    if lines == 0 {
        return false;
    }
    if let Some(tab) = s.active_tab_mut() {
        if let Ok(mut core) = tab.core.lock() {
            core.scroll(lines);
        }
        s.repaint = s.repaint.wrapping_add(1);
        return true;
    }
    false
}

// 保留引用
#[allow(dead_code)]
pub(crate) fn _unused() {
    let _ = (
        LABEL,
        ScrollSpec {
            stick_bottom: false,
        },
    );
}
