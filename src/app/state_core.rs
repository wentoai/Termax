//! 应用核心状态初始化与查询：标签访问、弹窗边框缓存、终端聚焦。

use super::*;

impl State {
    pub fn new(prefs: Arc<Mutex<Prefs>>, settings: AppSettings) -> Self {
        let shells_info = detect_shells();
        let shells: Vec<(String, String)> = shells_info
            .iter()
            .map(|s| (s.name.clone(), s.path.clone()))
            .collect();
        let detected_default = shells_info
            .iter()
            .find(|s| s.default)
            .or_else(|| shells_info.first())
            .map(|s| s.path.clone())
            .unwrap_or_else(|| {
                if cfg!(target_os = "android") {
                    "/system/bin/sh".to_string()
                } else if cfg!(windows) {
                    "powershell.exe".to_string()
                } else {
                    "/bin/sh".to_string()
                }
            });
        let default_shell = if !settings.local_shell_path.trim().is_empty() {
            settings.local_shell_path.clone()
        } else {
            detected_default
        };
        let wsl_distros = if cfg!(windows) && !rune::is_headless() {
            wsl::detect_distros()
        } else {
            Vec::new()
        };
        let mono_fonts: Vec<String> = rune::text::installed_families()
            .iter()
            .filter(|f| f.monospace())
            .map(|f| f.name().to_string())
            .collect();
        let settings_editor_edit = TextEdit::new(settings.editor_command.clone());
        let settings_scrollback_edit = TextEdit::new(settings.scrollback_lines.to_string());
        let settings_download_edit = TextEdit::new(settings.download_path.clone());
        let settings_custom_bg_edit = TextEdit::new(settings.custom_terminal_bg.clone());
        let settings_custom_fg_edit = TextEdit::new(settings.custom_terminal_fg.clone());
        let settings_custom_accent_edit = TextEdit::new(settings.custom_terminal_accent.clone());
        let settings_custom_cursor_edit = TextEdit::new(settings.custom_terminal_cursor.clone());
        let settings_custom_ansi_edits =
            crate::dialogs::custom_ansi_edits(&settings.custom_terminal_ansi);

        Self {
            configs: store::load(),
            shells,
            wsl_distros,
            default_shell,
            tabs: Vec::new(),
            active: 0,
            status: String::new(),
            show_form: false,
            form: ConnForm::fresh(),
            show_settings: false,
            settings_tab: SettingsTab::General,
            viewport_w: 1100.0,
            viewport_h: 720.0,
            settings_frame: ModalKind::Settings.default_frame(),
            conn_form_frame: ModalKind::ConnForm.default_frame(),
            cred_frame: ModalKind::Credential.default_frame(),
            settings,
            prefs,
            mono_fonts,
            picker: None,
            confirm_close_tab: None,
            ime_preedit: String::new(),
            repaint: 1,
            theme_epoch: 1,
            cursor_on: true,
            next_blink: 0.0,
            last_placement: None,
            app_handle: None,
            sftp: None,
            transfer_history: Vec::new(),
            show_connections: false,
            conn_form: None,
            show_credentials: false,
            cred_form: None,
            confirm_delete_cred: None,
            cred_filter: 0,
            cred_search: TextEdit::new(""),
            bastion_form: None,
            proxy_form: None,
            show_forwards: false,
            forward_form: None,
            forwards: Vec::new(),
            forward_handles: std::collections::HashMap::new(),
            show_monitor: false,
            monitor_config: None,
            monitor_data: None,
            monitor_error: None,
            monitor_loading: false,
            monitor_tab: crate::tools_views::MonitorTab::Overview,
            monitor_kill_pid: None,
            monitor_proc_menu: None,
            monitor_proc_confirm: None,
            monitor_renice: None,
            monitor_interval_ms: 2000,
            monitor_sort: None,
            debug_collapsed: false,
            debug_fps: 0.0,
            debug_mem_mb: None,
            debug_last_frame: 0.0,
            debug_last_mem_sample: 0.0,
            debug_last_ui: 0.0,
            show_debug: false,
            debug_logs: Vec::new(),
            update_state: crate::update::UpdateUiState::Idle,
            #[cfg(not(target_os = "android"))]
            update_service: None,
            #[cfg(not(target_os = "android"))]
            update_checks: Vec::new(),
            #[cfg(not(target_os = "android"))]
            update_installs: Vec::new(),
            search_open: false,
            search_text: TextEdit::new(""),
            search_status: String::new(),
            toolbar_hover: false,
            toolbar_pinned: false,
            split: None,
            settings_editor_edit,
            settings_scrollback_edit,
            settings_download_edit,
            settings_custom_bg_edit,
            settings_custom_fg_edit,
            settings_custom_accent_edit,
            settings_custom_cursor_edit,
            settings_custom_ansi_edits,
            broadcast_active: false,
            broadcast_selecting: false,
            broadcast_targets: std::collections::HashSet::new(),
            tab_rects: RefCell::new(std::collections::HashMap::new()),
            tab_drag: None,
            mobile: cfg!(target_os = "android"),
            mobile_page: MobilePage::default(),
            sidebar_open: false,
            show_split_menu: false,
            body_h: 0.0,
            show_quick: false,
            quick_search: TextEdit::new(""),
            tab_menu: None,
            sidebar_hover: None,
            sidebar_collapsed: std::collections::HashSet::new(),
            sidebar_menu: None,
        }
    }

    pub fn tr(&self, key: &'static str) -> &'static str {
        t(&self.settings.locale, key)
    }

    pub fn active_tab(&self) -> Option<&TerminalTab> {
        self.tabs.get(self.active)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut TerminalTab> {
        self.tabs.get_mut(self.active)
    }

    pub fn modal_frame(&self, kind: ModalKind) -> &ModalFrame {
        match kind {
            ModalKind::Settings => &self.settings_frame,
            ModalKind::ConnForm => &self.conn_form_frame,
            ModalKind::Credential => &self.cred_frame,
        }
    }

    pub fn modal_frame_mut(&mut self, kind: ModalKind) -> &mut ModalFrame {
        match kind {
            ModalKind::Settings => &mut self.settings_frame,
            ModalKind::ConnForm => &mut self.conn_form_frame,
            ModalKind::Credential => &mut self.cred_frame,
        }
    }

    pub fn reset_modal_frame(&mut self, kind: ModalKind) {
        *self.modal_frame_mut(kind) = kind.default_frame();
    }

    pub fn tab_index(&self, id: &str) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    /// 聚焦当前活动标签页的终端网格
    pub fn focus_active_terminal(&self, tx: &mut Tx) {
        if let Some(tab) = self.active_tab() {
            tx.focus_when_shown(format!("terminal-{}", tab.id), true);
        }
    }
}
