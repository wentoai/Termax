//! 应用生命周期回调：窗口位置、退出确认、事件轮询、IME 输入与更新器推进。

use super::*;

/// 窗口位置变化：记住窗口尺寸/位置（`remember_window_size` 开启时）
pub fn on_placement(s: &mut State, placement: WindowPlacement, _tx: &mut Tx) -> bool {
    if s.settings.remember_window_size {
        s.last_placement = Some(placement);
        prefs::save_placement_async(s.prefs.clone(), placement);
    }
    false
}

/// 退出请求：更新重启需要走 `QuitReason::Update`，Termax 无未保存文档，直接同意
pub fn on_quit_request(
    _s: &mut State,
    _reason: rune::QuitReason,
    _tx: &mut Tx,
) -> rune::QuitResponse {
    rune::QuitResponse::Quit
}

/// 应用退出：通知更新服务，释放被动安装/后台任务
pub fn on_quit(s: &mut State, _tx: &mut Tx) {
    s.notify_updater_quit();
}

/// 后台事件消费（Rune 每帧开始时调用；返回 true 表示需要重建视图）
pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = false;

    if s.poll_updater(tx) {
        changed = true;
    }
    if s.update_state.is_busy() {
        tx.wake_after(Duration::from_millis(200));
    }

    let events = crate::events::drain();
    for ev in events {
        changed = true;
        match &ev {
            crate::events::BackendEvent::Output { session_id } => {
                s.push_log(format!("event: output ({session_id})"));
            }
            crate::events::BackendEvent::Ready { session_id } => {
                s.push_log(format!("event: ready ({session_id})"));
            }
            crate::events::BackendEvent::Error { session_id, error } => {
                s.push_log(format!("event: error ({session_id}): {error}"));
            }
            crate::events::BackendEvent::SftpEditUploaded {
                remote_path,
                success,
                ..
            } => {
                s.push_log(format!(
                    "event: sftp-edit-uploaded {remote_path} success={success}"
                ));
            }
        }
        match ev {
            crate::events::BackendEvent::Output { session_id } => {
                let mut osc52: Option<String> = None;
                let mut title_change: Option<String> = None;
                let mut pending_reply = Vec::new();
                let mut reply_tx = None;
                if let Some(idx) = s.tab_index(&session_id) {
                    let core = s.tabs[idx].core.clone();
                    if let Ok(mut c) = core.lock() {
                        if let Some(text) = c.take_clipboard_request() {
                            osc52 = Some(text);
                        }
                        title_change = c.take_title_change();
                        pending_reply = c.take_pending_input();
                    }
                    if let Some(t) = title_change
                        && t != "终端"
                        && !t.is_empty()
                    {
                        s.tabs[idx].title = t;
                    }
                    if !pending_reply.is_empty() {
                        reply_tx = s.tabs[idx].tx.clone();
                    }
                }
                if let Some(text) = osc52 {
                    tx.copy(text);
                }
                if let Some(handle) = reply_tx {
                    handle.input(pending_reply);
                }
            }
            crate::events::BackendEvent::Ready { session_id } => {
                if let Some(idx) = s.tab_index(&session_id) {
                    s.tabs[idx].status = ConnStatus::Connected;
                    let title = s.tabs[idx].title.clone();
                    s.status = format!("{}: {title}", s.tr("status.connected"));
                    let (cols, rows) = (s.tabs[idx].cols, s.tabs[idx].rows);
                    if let Some(tx_handle) = &s.tabs[idx].tx {
                        tx_handle.resize(cols, rows);
                    }
                }
            }
            crate::events::BackendEvent::Error { session_id, error } => {
                if let Some(idx) = s.tab_index(&session_id) {
                    s.tabs[idx].status = ConnStatus::Disconnected;
                }
                s.status = error;
            }
            crate::events::BackendEvent::SftpEditUploaded {
                session_id: _,
                remote_path,
                success,
                error,
            } => {
                let locale = s.settings.locale.clone();
                if success {
                    s.status = format!("{}: {remote_path}", t(&locale, "sftp.editorFinished"));
                } else {
                    s.status = format!(
                        "{}: {}",
                        t(&locale, "sftp.editorFailed"),
                        error.unwrap_or_default()
                    );
                }
            }
        }
    }

    // 调试面板：保持 16ms 采样以估算 FPS 与内存占用，UI 以约 4Hz 刷新
    if s.show_debug {
        if s.debug_last_frame > 0.0 && now > s.debug_last_frame {
            let dt = (now - s.debug_last_frame) as f32;
            if dt > 0.0005 && dt < 1.0 {
                let inst = 1.0 / dt;
                s.debug_fps = if s.debug_fps <= 0.0 {
                    inst
                } else {
                    s.debug_fps * 0.85 + inst * 0.15
                };
            }
        }
        s.debug_last_frame = now;
        if s.debug_last_mem_sample <= 0.0 || now - s.debug_last_mem_sample >= 0.5 {
            s.debug_mem_mb = crate::sysinfo::process_memory_mb();
            s.debug_last_mem_sample = now;
        }
        if s.debug_last_ui <= 0.0 || now - s.debug_last_ui >= 0.25 {
            s.debug_last_ui = now;
            changed = true;
        }
        tx.wake_after(Duration::from_millis(16));
    }

    // 光标闪烁：约 530ms 周期，仅在活动终端且无弹窗时运行
    let blink_needed = s.settings.cursor_blink
        && s.active_tab().is_some()
        && !s.show_form
        && !s.show_settings
        && s.picker.is_none()
        && s.confirm_close_tab.is_none();
    if blink_needed {
        const PERIOD: f64 = 0.53;
        if s.next_blink <= 0.0 || s.next_blink <= now - PERIOD * 2.0 {
            s.next_blink = now + PERIOD;
        }
        if now >= s.next_blink {
            s.cursor_on = !s.cursor_on;
            s.next_blink = now + PERIOD;
            changed = true;
        }
        let remaining = (s.next_blink - now).clamp(0.02, PERIOD);
        tx.wake_after(Duration::from_secs_f64(remaining));
    } else if !s.cursor_on {
        s.cursor_on = true;
        changed = true;
    }

    changed
}

/// 应用自绘 IME（`El::ime_cursor`）：提交文本直接发送到终端
pub fn on_ime(s: &mut State, ev: &Ime, _tx: &mut Tx) -> bool {
    match ev {
        Ime::Commit(text) => {
            if !text.is_empty() {
                s.send_bytes(text.as_bytes().to_vec());
            }
            s.ime_preedit.clear();
            true
        }
        Ime::Preedit(text, _, _) => {
            s.ime_preedit = text.clone();
            true
        }
        Ime::Enabled => true,
        Ime::Disabled => {
            s.ime_preedit.clear();
            true
        }
        _ => false,
    }
}
