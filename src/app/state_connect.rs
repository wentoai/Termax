//! 应用状态动作：SSH/本地/WSL 连接、关闭标签页与侧栏/标签右键菜单。

use super::*;

impl State {
    // ── 会话管理 ──

    /// 新建 SSH 标签页并异步发起连接
    pub fn connect_ssh(&mut self, config: ConnectionConfig) {
        let id = uuid::Uuid::new_v4().to_string();
        let scrollback = self.settings.scrollback_lines as usize;
        let core = Arc::new(Mutex::new(TermCore::new_with_scrollback(
            24, 80, scrollback,
        )));
        let sink = make_output_sink(core.clone(), id.clone());
        match crate::ssh::client::spawn_session(id.clone(), config.clone(), sink) {
            Ok(cmd_tx) => {
                self.status = format!(
                    "{} {}@{}:{} ...",
                    self.tr("status.connectingTo"),
                    config.username,
                    config.host,
                    config.port
                );
                self.tabs.push(TerminalTab {
                    id,
                    title: config.name.clone(),
                    status: ConnStatus::Connecting,
                    config: Some(config.clone()),
                    core,
                    renderer: RefCell::new(TermRenderer::default()),
                    tx: Some(TermTx::Ssh(cmd_tx)),
                    cols: 80,
                    rows: 24,
                    sel_anchor: None,
                    last_w: 0.0,
                    last_h: 0.0,
                    local_path: None,
                    wsl_distro: None,
                });
                self.active = self.tabs.len() - 1;
                self.mobile_page = MobilePage::Terminal;
            }
            Err(e) => {
                self.status = format!("{}: {e}", self.tr("status.connectFailed"));
            }
        }
    }

    /// 新建本地终端标签页
    pub fn connect_local(&mut self, shell_path: Option<String>) {
        let configured = self.settings.local_shell_path.trim().to_string();
        let path = shell_path.unwrap_or_else(|| {
            if !configured.is_empty() {
                configured
            } else {
                self.default_shell.clone()
            }
        });
        self.spawn_local(path, None);
    }

    /// 新建 WSL 终端标签页
    pub fn connect_wsl(&mut self, distro: String) {
        self.spawn_local(String::new(), Some(distro));
    }

    fn spawn_local(&mut self, path: String, wsl_distro: Option<String>) {
        let id = uuid::Uuid::new_v4().to_string();
        let scrollback = self.settings.scrollback_lines as usize;
        let core = Arc::new(Mutex::new(TermCore::new_with_scrollback(
            24, 80, scrollback,
        )));
        let sink = make_output_sink(core.clone(), id.clone());
        let sink_clone = sink.clone();
        let result = if let Some(distro) = &wsl_distro {
            wsl::spawn_wsl(distro, move |data: Vec<u8>| sink_clone(&data))
        } else {
            spawn_local_pty(&path, move |data: Vec<u8>| sink_clone(&data))
        };
        match result {
            Ok(cmd_tx) => {
                let title = if let Some(distro) = &wsl_distro {
                    format!("WSL — {distro}")
                } else {
                    std::path::Path::new(&path)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "终端".into())
                };
                self.tabs.push(TerminalTab {
                    id: id.clone(),
                    title,
                    status: ConnStatus::Connected,
                    config: None,
                    core,
                    renderer: RefCell::new(TermRenderer::default()),
                    tx: Some(TermTx::Local(cmd_tx)),
                    cols: 80,
                    rows: 24,
                    sel_anchor: None,
                    last_w: 0.0,
                    last_h: 0.0,
                    local_path: if wsl_distro.is_some() {
                        None
                    } else {
                        Some(path.clone())
                    },
                    wsl_distro: wsl_distro.clone(),
                });
                self.active = self.tabs.len() - 1;
                self.mobile_page = MobilePage::Terminal;
                self.status = if let Some(d) = wsl_distro {
                    format!("WSL: {d}")
                } else {
                    format!("{}: {path}", self.tr("status.localTerminal"))
                };
                crate::events::emit(crate::events::BackendEvent::Ready { session_id: id });
            }
            Err(e) => {
                self.status = format!("{}: {e}", self.tr("status.localFailed"));
            }
        }
    }

    pub fn request_close_tab(&mut self, id: &str, tx: &mut Tx) {
        if self.settings.confirm_tab_close {
            self.confirm_close_tab = Some(CloseRequest::Tab(id.to_string()));
            tx.instant();
        } else {
            self.remove_tab(id);
            self.focus_active_terminal(tx);
            tx.instant();
        }
    }

    pub fn request_close_others(&mut self, id: &str, tx: &mut Tx) {
        if self.tabs.len() <= 1 {
            return;
        }
        if self.settings.confirm_tab_close {
            self.confirm_close_tab = Some(CloseRequest::Others(id.to_string()));
            tx.instant();
        } else {
            self.close_others_now(id);
            self.focus_active_terminal(tx);
            tx.instant();
        }
    }

    pub fn close_others_now(&mut self, id: &str) {
        let ids: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| t.id != id)
            .map(|t| t.id.clone())
            .collect();
        for tid in ids {
            self.remove_tab(&tid);
        }
        if let Some(idx) = self.tab_index(id) {
            self.active = idx;
        }
    }

    pub fn request_close_right(&mut self, id: &str, tx: &mut Tx) {
        let Some(idx) = self.tab_index(id) else {
            return;
        };
        if idx + 1 >= self.tabs.len() {
            return;
        }
        if self.settings.confirm_tab_close {
            self.confirm_close_tab = Some(CloseRequest::Right(id.to_string()));
            tx.instant();
        } else {
            self.close_right_now(id);
            self.focus_active_terminal(tx);
            tx.instant();
        }
    }

    pub fn close_right_now(&mut self, id: &str) {
        let Some(idx) = self.tab_index(id) else {
            return;
        };
        let ids: Vec<String> = self.tabs[idx + 1..].iter().map(|t| t.id.clone()).collect();
        for tid in ids {
            self.remove_tab(&tid);
        }
    }

    pub fn open_tab_menu(&mut self, id: &str, x: f32, y: f32) {
        self.sidebar_menu = None;
        self.tab_menu = Some((id.to_string(), x, y));
    }

    pub fn open_sidebar_menu(&mut self, target: SidebarMenuTarget, x: f32, y: f32) {
        self.tab_menu = None;
        self.sidebar_menu = Some((target, x, y));
    }

    pub fn remove_tab(&mut self, id: &str) {
        if let Some(idx) = self.tab_index(id) {
            let tab = self.tabs.remove(idx);
            if let Some(tx) = &tab.tx {
                tx.close();
            }
            if let Some(split) = &self.split
                && (split.left_tab_id == id || split.right_tab_id == id)
            {
                self.split = None;
            }
            self.broadcast_targets.remove(id);
            if self.tab_drag.as_ref().is_some_and(|d| d.id == *id) {
                self.tab_drag = None;
            }
            if self.active >= self.tabs.len() {
                self.active = self.tabs.len().saturating_sub(1);
            }
            if self.tabs.is_empty() {
                self.status = self.tr("status.ready").into();
            }
        }
    }
}
