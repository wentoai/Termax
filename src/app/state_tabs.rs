//! 应用状态动作：终端搜索、重连、广播、分屏、标签拖拽、字体与设置更新。

use super::*;

impl State {
    pub fn toggle_search(&mut self, tx: &mut Tx) {
        self.search_open = !self.search_open;
        if self.search_open {
            tx.focus_when_shown("terminal-search-input", true);
        } else {
            self.search_status.clear();
            self.focus_active_terminal(tx);
        }
        tx.instant();
    }

    pub fn search_terminal(&mut self, forward: bool, tx: &mut Tx) {
        let query = self.search_text.text.clone();
        if query.is_empty() {
            return;
        }
        let found = {
            let Some(tab) = self.active_tab() else {
                return;
            };
            let mut core = match tab.core.lock() {
                Ok(g) => g,
                Err(_) => return,
            };

            core.search(&query, forward)
        };
        if found {
            self.search_status = format!("已找到: {query}");
        } else {
            let locale = self.settings.locale.clone();
            self.search_status = crate::i18n::t(&locale, "status.noSelection").to_string();
        }
        self.repaint = self.repaint.wrapping_add(1);
        tx.instant();
    }

    /// 一键重连：重建 TermCore 并重新发起同配置连接
    pub fn reconnect_tab(&mut self, id: &str, tx: &mut Tx) {
        let Some(idx) = self.tab_index(id) else {
            return;
        };
        let config = self.tabs[idx].config.clone();
        let local_path = self.tabs[idx].local_path.clone();
        let wsl_distro = self.tabs[idx].wsl_distro.clone();
        let rows = self.tabs[idx].rows;
        let cols = self.tabs[idx].cols;
        if let Some(old_tx) = &self.tabs[idx].tx {
            old_tx.close();
        }
        let scrollback = self.settings.scrollback_lines as usize;
        let core = Arc::new(Mutex::new(TermCore::new_with_scrollback(
            rows, cols, scrollback,
        )));
        let sink = make_output_sink(core.clone(), id.to_string());
        let spawned = if let Some(cfg) = config {
            crate::ssh::client::spawn_session(id.to_string(), cfg, sink).map(TermTx::Ssh)
        } else if let Some(distro) = wsl_distro {
            wsl::spawn_wsl(&distro, {
                let sink2 = sink.clone();
                move |data| sink2(&data)
            })
            .map(TermTx::Local)
        } else if let Some(path) = local_path {
            spawn_local_pty(&path, move |data| sink(&data)).map(TermTx::Local)
        } else {
            Err("无法重连：缺少连接信息".into())
        };
        match spawned {
            Ok(tx_handle) => {
                let tab = &mut self.tabs[idx];
                tab.core = core;
                tab.renderer = RefCell::new(TermRenderer::default());
                tab.tx = Some(tx_handle);
                tab.status = if tab.config.is_some() {
                    ConnStatus::Connecting
                } else {
                    ConnStatus::Connected
                };
                tab.last_w = 0.0;
                tab.last_h = 0.0;
                self.active = idx;
                self.sftp = None;
                let locale = self.settings.locale.clone();
                self.status = crate::i18n::t(&locale, "status.connected").into();
                self.search_status.clear();
                tx.focus_when_shown(format!("terminal-{}", id), true);
            }
            Err(e) => {
                self.tabs[idx].status = ConnStatus::Disconnected;
                self.status = e;
            }
        }
        tx.instant();
    }

    /// 进入/退出广播多选模式，或停止已激活的广播
    pub fn toggle_broadcast(&mut self, tx: &mut Tx) {
        if self.broadcast_active {
            self.broadcast_active = false;
            self.broadcast_targets.clear();
            self.broadcast_selecting = false;
        } else if self.broadcast_selecting {
            self.broadcast_selecting = false;
            self.broadcast_targets.clear();
        } else {
            self.broadcast_selecting = true;
            self.broadcast_targets = self
                .tabs
                .iter()
                .filter(|t| t.status == ConnStatus::Connected && t.tx.is_some())
                .map(|t| t.id.clone())
                .collect();
        }
        tx.instant();
    }

    pub fn confirm_broadcast(&mut self, tx: &mut Tx) {
        if self.broadcast_targets.is_empty() {
            self.broadcast_selecting = false;
        } else {
            self.broadcast_selecting = false;
            self.broadcast_active = true;
        }
        tx.instant();
    }

    pub fn toggle_broadcast_target(&mut self, id: &str) {
        if self.broadcast_targets.contains(id) {
            self.broadcast_targets.remove(id);
        } else {
            self.broadcast_targets.insert(id.to_string());
        }
    }

    /// 左右/上下分屏：复用同配置标签或新建一个同配置终端
    pub fn do_split(&mut self, direction: SplitDirection, tx: &mut Tx) {
        if let Some(split) = &mut self.split {
            split.direction = direction;
            tx.instant();
            return;
        }
        let Some(active) = self.active_tab() else {
            return;
        };
        let left_id = active.id.clone();
        let cfg_id = active.config.as_ref().map(|c| c.id.clone());
        let local_path = active.local_path.clone();
        let wsl_distro = active.wsl_distro.clone();
        let config = active.config.clone();
        // 优先复用已有同配置标签
        let other = self.tabs.iter().find(|t| {
            t.id != left_id
                && ((cfg_id.is_some() && t.config.as_ref().map(|c| &c.id) == cfg_id.as_ref())
                    || (cfg_id.is_none()
                        && t.local_path == local_path
                        && t.wsl_distro == wsl_distro))
        });
        let right_id = if let Some(other) = other {
            other.id.clone()
        } else if let Some(cfg) = config {
            self.connect_ssh(cfg);
            self.active_tab().map(|t| t.id.clone()).unwrap_or_default()
        } else {
            let path = local_path.unwrap_or_else(|| self.default_shell.clone());
            if let Some(distro) = wsl_distro {
                self.connect_wsl(distro);
            } else {
                self.connect_local(Some(path));
            }
            self.active_tab().map(|t| t.id.clone()).unwrap_or_default()
        };
        if !right_id.is_empty() && right_id != left_id {
            // 左栏按标签顺序排列
            let (left, right) = match (self.tab_index(&left_id), self.tab_index(&right_id)) {
                (Some(li), Some(ri)) if li > ri => (right_id.clone(), left_id.clone()),
                _ => (left_id.clone(), right_id.clone()),
            };
            self.split = Some(SplitState {
                direction,
                left_tab_id: left,
                right_tab_id: right,
            });
            tx.focus_when_shown(format!("terminal-{right_id}"), true);
        }
        tx.instant();
    }

    pub fn close_split(&mut self, tx: &mut Tx) {
        self.split = None;
        self.focus_active_terminal(tx);
        tx.instant();
    }

    /// 根据窗口 x 坐标计算标签拖拽的目标插入缝隙（0..=tabs.len()）
    pub fn tab_gap_at_x(&self, x: f32) -> usize {
        let rects = self.tab_rects.borrow();
        for (i, tab) in self.tabs.iter().enumerate() {
            if let Some(rect) = rects.get(&tab.id) {
                let center = rect[0] + rect[2] * 0.5;
                if x < center {
                    return i;
                }
            }
        }
        self.tabs.len()
    }

    /// 更新拖拽中的目标插入位置，返回是否需要重绘
    pub fn update_tab_drag(&mut self, id: &str, x: f32) -> bool {
        let next = TabDragState {
            id: id.to_string(),
            target_gap: self.tab_gap_at_x(x),
        };
        if self.tab_drag.as_ref() != Some(&next) {
            self.tab_drag = Some(next);
            true
        } else {
            false
        }
    }

    /// 结束拖拽：按目标缝隙移动标签并清理指示状态
    pub fn finish_tab_drag(&mut self, id: &str, x: f32) {
        self.tab_drag = None;
        let Some(from) = self.tab_index(id) else {
            return;
        };
        let gap = self.tab_gap_at_x(x);
        let insert = if gap > from { gap - 1 } else { gap };
        if insert == from || insert > self.tabs.len() {
            return;
        }
        let active_id = self.active_tab().map(|t| t.id.clone());
        let tab = self.tabs.remove(from);
        let insert = insert.min(self.tabs.len());
        self.tabs.insert(insert, tab);
        if let Some(aid) = active_id
            && let Some(idx) = self.tab_index(&aid)
        {
            self.active = idx;
        }
    }

    pub fn cancel_tab_drag(&mut self) {
        self.tab_drag = None;
    }

    // ── 字体/尺寸 ──

    pub fn mono_css(&self) -> String {
        let family = self.settings.font_family.trim();
        let fallback = self.settings.terminal_font_fallback.trim();
        if family.is_empty() && fallback.is_empty() {
            "ui-monospace".into()
        } else {
            let mut parts: Vec<String> = Vec::new();
            if !family.is_empty() {
                let escaped = family.replace('\\', "\\\\").replace('"', "\\\"");
                parts.push(format!("\"{escaped}\""));
            }
            if !fallback.is_empty() {
                let escaped = fallback.replace('\\', "\\\\").replace('"', "\\\"");
                parts.push(format!("\"{escaped}\""));
            }
            parts.push("ui-monospace".into());
            parts.join(", ")
        }
    }

    pub fn ui_font_css(&self) -> String {
        let family = self.settings.ui_font_family.trim();
        if family.is_empty() {
            "Inter".into()
        } else {
            family.to_string()
        }
    }

    pub fn apply_fonts(&self, tx: &mut Tx) {
        tx.set_font_families(self.ui_font_css(), self.mono_css());
    }

    /// 当前终端单元格尺寸（宽 = 等宽 'M' 的推进宽度，高 = 按字号换算的行高）
    pub fn cell_metrics(&self) -> (f32, f32) {
        let size = self.settings.font_size.clamp(10.0, 24.0);
        let style = TextStyle::new(size, 400.0).mono();
        let (w, _) = rune::text::measure("M", &[], style, None);
        let cell_w = if w.is_finite() && w > 1.0 {
            w
        } else {
            size * 0.6
        };
        (cell_w, line_height_for(size))
    }

    fn relayout_terminals(&mut self, tx: &mut Tx) {
        let (cw, ch) = self.cell_metrics();
        for tab in &mut self.tabs {
            if tab.last_w > 0.0 && tab.last_h > 0.0 {
                let cols = ((tab.last_w / cw).floor() as i64).clamp(1, 500) as u16;
                let rows = ((tab.last_h / ch).floor() as i64).clamp(1, 300) as u16;
                if cols != tab.cols || rows != tab.rows {
                    tab.cols = cols;
                    tab.rows = rows;
                    if let Ok(mut core) = tab.core.lock() {
                        core.resize(rows, cols);
                    }
                    if let Some(handle) = &tab.tx {
                        handle.resize(cols, rows);
                    }
                }
            }
        }
        self.repaint = self.repaint.wrapping_add(1);
        tx.request_poll();
    }

    pub fn update_settings(&mut self, tx: &mut Tx, f: impl FnOnce(&mut AppSettings)) {
        let old_font_size = self.settings.font_size;
        let old_font_family = self.settings.font_family.clone();
        let old_font_fallback = self.settings.terminal_font_fallback.clone();
        let old_ui_font = self.settings.ui_font_family.clone();
        let old_theme = self.settings.terminal_theme_dark.clone();
        let old_theme_light = self.settings.terminal_theme_light.clone();
        let old_blink = self.settings.cursor_blink;
        f(&mut self.settings);
        self.settings.font_size = self.settings.font_size.clamp(10.0, 24.0);
        self.settings.save(&self.prefs);
        let font_changed = (self.settings.font_size - old_font_size).abs() > f32::EPSILON
            || self.settings.font_family != old_font_family
            || self.settings.terminal_font_fallback != old_font_fallback
            || self.settings.ui_font_family != old_ui_font;
        let theme_changed = self.settings.terminal_theme_dark != old_theme
            || self.settings.terminal_theme_light != old_theme_light;
        if theme_changed {
            self.theme_epoch = self.theme_epoch.wrapping_add(1);
        }
        if self.settings.local_shell_path.trim().is_empty() {
            // 保持默认 shell 逻辑
        }
        if font_changed {
            self.apply_fonts(tx);
            self.relayout_terminals(tx);
        }
        if self.settings.cursor_blink != old_blink {
            self.cursor_on = true;
            self.next_blink = 0.0;
        }
        if theme_changed {
            self.repaint = self.repaint.wrapping_add(1);
        }
        tx.request_poll();
        tx.instant();
    }
}
