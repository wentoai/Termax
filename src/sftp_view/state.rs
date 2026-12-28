//! SFTP 的 `State` 动作：目录加载、上传下载、传输历史与远程编辑。

use super::*;

// ── State 上的 SFTP 操作 ──

impl State {
    pub fn open_sftp(&mut self, config: ConnectionConfig) {
        let home = dirs::home_dir()
            .unwrap_or_else(crate::storage::db::app_data_dir)
            .to_string_lossy()
            .replace('\\', "/");
        let (local_path, local_entries) = match local_fs::list_files(&home) {
            Ok(entries) => (home, entries),
            Err(_) => (String::new(), local_fs::list_files("").unwrap_or_default()),
        };
        self.sftp = Some(SftpState {
            config,
            remote_path: ".".into(),
            remote_entries: Vec::new(),
            remote_loading: true,
            remote_error: None,
            selected_remote: None,
            local_path,
            local_entries,
            selected_local: None,
            transfers: Vec::new(),
            prompt: None,
            show_history: false,
            local_search: TextEdit::new(""),
            remote_search: TextEdit::new(""),
            show_local_search: false,
            show_remote_search: false,
            dir_sizes: HashMap::new(),
        });
        self.mobile_page = crate::app::MobilePage::Terminal;
        self.sftp_refresh_remote();
    }

    pub fn close_sftp(&mut self) {
        self.sftp = None;
    }

    fn sftp_update_remote<F>(&mut self, f: F)
    where
        F: FnOnce(&mut State) + Send + 'static,
    {
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            handle.update(move |s: &mut State, _tx: &mut Tx| f(s));
        });
    }

    pub fn sftp_refresh_remote(&mut self) {
        let Some(sftp) = &mut self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let path = sftp.remote_path.clone();
        sftp.remote_loading = true;
        sftp.remote_error = None;
        let Some(handle) = self.app_handle.clone() else {
            // 无 AppHandle（单元测试）时同步不可用，保持 loading 状态
            return;
        };
        crate::runtime::spawn(async move {
            let result = client::list_directory_with_cwd(&config, &path).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| {
                if let Some(sftp) = &mut s.sftp {
                    sftp.remote_loading = false;
                    match result {
                        Ok((cwd, entries)) => {
                            sftp.remote_path = cwd;
                            sftp.remote_entries = entries;
                            sftp.remote_error = None;
                            // 清理不存在路径的选区
                            if let Some(sel) = &sftp.selected_remote
                                && !sftp.remote_entries.iter().any(|e| &e.path == sel)
                            {
                                sftp.selected_remote = None;
                            }
                        }
                        Err(e) => {
                            sftp.remote_entries.clear();
                            sftp.remote_error = Some(e.to_string());
                        }
                    }
                }
            });
        });
    }

    pub fn sftp_navigate_remote(&mut self, path: String) {
        if let Some(sftp) = &mut self.sftp {
            sftp.remote_path = path;
            sftp.selected_remote = None;
        }
        self.sftp_refresh_remote();
    }

    pub fn sftp_refresh_local(&mut self) {
        let Some(sftp) = &mut self.sftp else {
            return;
        };
        match local_fs::list_files(&sftp.local_path) {
            Ok(entries) => {
                sftp.local_entries = entries;
                if let Some(sel) = &sftp.selected_local
                    && !sftp.local_entries.iter().any(|e| &e.path == sel)
                {
                    sftp.selected_local = None;
                }
            }
            Err(e) => {
                sftp.local_entries.clear();
                self.status = format!("本地目录读取失败: {e}");
            }
        }
    }

    pub fn sftp_navigate_local(&mut self, path: String) {
        if let Some(sftp) = &mut self.sftp {
            sftp.local_path = path;
            sftp.selected_local = None;
        }
        self.sftp_refresh_local();
    }

    pub fn sftp_prompt_new_folder(&mut self) {
        if let Some(sftp) = &mut self.sftp {
            sftp.prompt = Some(SftpPrompt {
                kind: SftpPromptKind::NewFolder,
                input: TextEdit::new(""),
                error: None,
            });
        }
    }

    pub fn sftp_prompt_new_file(&mut self) {
        if let Some(sftp) = &mut self.sftp {
            sftp.prompt = Some(SftpPrompt {
                kind: SftpPromptKind::NewFile,
                input: TextEdit::new(""),
                error: None,
            });
        }
    }

    pub fn sftp_prompt_rename(&mut self) {
        let Some(sftp) = &mut self.sftp else {
            return;
        };
        let Some(entry) = sftp.selected_remote_entry() else {
            self.status = self.tr("common.confirm").into();
            return;
        };
        let name = entry.name.clone();
        let path = entry.path.clone();
        sftp.prompt = Some(SftpPrompt {
            kind: SftpPromptKind::Rename(path),
            input: TextEdit::new(name),
            error: None,
        });
    }

    pub fn sftp_confirm_prompt(&mut self, tx: &mut Tx) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let Some(prompt) = &sftp.prompt else {
            return;
        };
        let name = prompt.input.text.trim().to_string();
        if name.is_empty() || name.contains('/') {
            if let Some(sftp) = &mut self.sftp
                && let Some(p) = &mut sftp.prompt
            {
                p.error = Some("名称无效".into());
            }
            tx.instant();
            return;
        }
        let kind_rename = match &prompt.kind {
            SftpPromptKind::Rename(old) => Some(old.clone()),
            _ => None,
        };
        let is_folder = matches!(prompt.kind, SftpPromptKind::NewFolder);
        if let Some(sftp) = &mut self.sftp {
            sftp.prompt = None;
        }
        if let Some(old) = kind_rename {
            self.sftp_rename_path(old, name);
        } else if is_folder {
            self.sftp_new_folder(name);
        } else {
            self.sftp_new_file(name);
        }
        tx.instant();
    }

    pub fn sftp_new_folder(&mut self, name: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let path = join_remote(&sftp.remote_path, &name);
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            let result = client::create_dir(&config, &path).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(()) => s.sftp_refresh_remote(),
                Err(e) => s.status = format!("新建文件夹失败: {e}"),
            });
        });
    }

    pub fn sftp_new_file(&mut self, name: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let path = join_remote(&sftp.remote_path, &name);
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            let result = client::write_file(&config, &path, Vec::new()).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(()) => s.sftp_refresh_remote(),
                Err(e) => s.status = format!("新建文件失败: {e}"),
            });
        });
    }

    pub fn sftp_rename_path(&mut self, old_path: String, new_name: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let new_path = join_remote(&parent_remote(&old_path), &new_name);
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            let result = client::rename(&config, &old_path, &new_path).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(()) => s.sftp_refresh_remote(),
                Err(e) => s.status = format!("重命名失败: {e}"),
            });
        });
    }

    pub fn sftp_delete_path(&mut self, path: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            let result = client::remove_entry(&config, &path).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(()) => {
                    if let Some(sftp) = &mut s.sftp {
                        sftp.selected_remote = None;
                    }
                    s.sftp_refresh_remote();
                }
                Err(e) => s.status = format!("删除失败: {e}"),
            });
        });
    }

    pub fn sftp_calc_size_path(&mut self, path: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        self.status = "正在计算目录大小...".into();
        crate::runtime::spawn(async move {
            let result = client::calc_dir_size(&config, &path).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(r) => {
                    let prefix = if r.incomplete { "≥ " } else { "" };
                    s.status = format!(
                        "目录大小: {prefix}{} ({} 项, {} ms)",
                        format_size(r.size),
                        r.entries_scanned,
                        r.ms
                    );
                    if let Some(sftp) = &mut s.sftp {
                        sftp.dir_sizes.insert(path, r);
                    }
                }
                Err(e) => s.status = format!("计算目录大小失败: {e}"),
            });
        });
    }

    pub fn sftp_edit_remote(&mut self, path: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let editor = self.settings.editor_command.trim().to_string();
        let editor = if editor.is_empty() {
            None
        } else {
            Some(editor)
        };
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            let result = crate::sftp::editor::start_edit(config, path, editor).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(_id) => {
                    let locale = s.settings.locale.clone();
                    s.status = crate::i18n::t(&locale, "sftp.editStarted").into();
                }
                Err(e) => s.status = format!("远程编辑失败: {e}"),
            });
        });
    }

    pub fn sftp_upload_local_path(&mut self, local_path: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let file_name = std::path::Path::new(&local_path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        let remote_path = join_remote(&sftp.remote_path, &file_name);
        let id = uuid::Uuid::new_v4().to_string();
        let size = std::fs::metadata(&local_path).map(|m| m.len()).unwrap_or(0);
        if let Some(sftp) = &mut self.sftp {
            sftp.transfers.push(TransferItem {
                id: id.clone(),
                file_name: file_name.clone(),
                direction: TransferDirection::Upload,
                bytes_written: 0,
                total_bytes: size.max(1),
                speed_bps: 0,
                status: TransferStatus::Running,
                local_path: local_path.clone(),
                remote_path: remote_path.clone(),
            });
            sftp.show_history = true;
        }
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        let registry = transfer_registry();
        let cancelled = registry.register(id.clone());
        let (ptx, mut prx) = tokio::sync::mpsc::unbounded_channel::<client::TransferProgress>();
        let prog_handle = handle.clone();
        let prog_id = id.clone();
        let forwarder = tokio::spawn(async move {
            while let Some(p) = prx.recv().await {
                let h = prog_handle.clone();
                let pid = prog_id.clone();
                h.update(move |s: &mut State, _tx: &mut Tx| {
                    if let Some(sftp) = &mut s.sftp
                        && let Some(t) = sftp.transfers.iter_mut().find(|t| t.id == pid)
                    {
                        t.bytes_written = p.bytes_written;
                        t.total_bytes = p.total_bytes.max(1);
                        t.speed_bps = p.speed_bps;
                    }
                });
            }
        });
        crate::runtime::spawn(async move {
            let result = match tokio::fs::read(&local_path).await {
                Ok(content) => {
                    client::upload_file_content_chunked(
                        &config,
                        &remote_path,
                        content,
                        id.clone(),
                        ptx,
                        cancelled,
                    )
                    .await
                }
                Err(e) => Err(crate::error::AppError::Io(format!("读取本地文件失败: {e}"))),
            };
            registry.unregister(&id);
            forwarder.await.ok();
            let fin_id = id.clone();
            handle.update(move |s: &mut State, _tx: &mut Tx| {
                let (status, success, cancelled, error) = match &result {
                    Ok(()) => (TransferStatus::Done, true, false, None),
                    Err(crate::error::AppError::Cancelled) => {
                        (TransferStatus::Cancelled, false, true, None)
                    }
                    Err(e) => (
                        TransferStatus::Failed(e.to_string()),
                        false,
                        false,
                        Some(e.to_string()),
                    ),
                };
                if let Some(sftp) = &mut s.sftp
                    && let Some(t) = sftp.transfers.iter_mut().find(|t| t.id == fin_id)
                {
                    if status == TransferStatus::Done {
                        t.bytes_written = t.total_bytes;
                    }
                    t.status = status;
                }
                s.transfer_history.push(HistoryItem {
                    file_name: sftp_file_name_hint(s, &fin_id).unwrap_or_default(),
                    direction: TransferDirection::Upload,
                    bytes: sftp_bytes_hint(s, &fin_id),
                    success,
                    cancelled,
                    error,
                    time: now_secs(),
                });
                let locale = s.settings.locale.clone();
                if success {
                    s.status = crate::i18n::t(&locale, "sftp.uploaded").into();
                    s.sftp_refresh_remote();
                } else if cancelled {
                    s.status = crate::i18n::t(&locale, "sftp.cancelled").into();
                } else {
                    s.status = format!(
                        "{}: {}",
                        crate::i18n::t(&locale, "sftp.failed"),
                        s.transfer_history
                            .last()
                            .and_then(|h| h.error.clone())
                            .unwrap_or_default()
                    );
                }
            });
        });
    }

    pub fn sftp_download_remote_path(&mut self, remote_path: String) {
        let Some(sftp) = &self.sftp else {
            return;
        };
        let config = sftp.config.clone();
        let file_name = remote_path.rsplit('/').next().unwrap_or("file").to_string();
        let configured = self.settings.download_path.trim().to_string();
        let base = if configured.is_empty() {
            local_fs::default_download_dir().unwrap_or_else(|| PathBuf::from("."))
        } else {
            PathBuf::from(configured)
        };
        let local_target = resolve_download_path(&base, &file_name);
        let local_str = local_target.to_string_lossy().to_string();
        let id = uuid::Uuid::new_v4().to_string();
        if let Some(sftp) = &mut self.sftp {
            sftp.transfers.push(TransferItem {
                id: id.clone(),
                file_name: file_name.clone(),
                direction: TransferDirection::Download,
                bytes_written: 0,
                total_bytes: 1,
                speed_bps: 0,
                status: TransferStatus::Running,
                local_path: local_str.clone(),
                remote_path: remote_path.clone(),
            });
            sftp.show_history = true;
        }
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        let registry = transfer_registry();
        let cancelled = registry.register(id.clone());
        let (ptx, mut prx) = tokio::sync::mpsc::unbounded_channel::<client::TransferProgress>();
        let prog_handle = handle.clone();
        let prog_id = id.clone();
        let forwarder = tokio::spawn(async move {
            while let Some(p) = prx.recv().await {
                let h = prog_handle.clone();
                let pid = prog_id.clone();
                h.update(move |s: &mut State, _tx: &mut Tx| {
                    if let Some(sftp) = &mut s.sftp
                        && let Some(t) = sftp.transfers.iter_mut().find(|t| t.id == pid)
                    {
                        t.bytes_written = p.bytes_written;
                        t.total_bytes = p.total_bytes.max(1);
                        t.speed_bps = p.speed_bps;
                    }
                });
            }
        });
        crate::runtime::spawn(async move {
            let result = client::download_file_with_progress(
                &config,
                &remote_path,
                &local_str,
                id.clone(),
                ptx,
                cancelled,
            )
            .await;
            registry.unregister(&id);
            forwarder.await.ok();
            let fin_id = id.clone();
            handle.update(move |s: &mut State, _tx: &mut Tx| {
                let (status, success, cancelled, error) = match &result {
                    Ok(()) => (TransferStatus::Done, true, false, None),
                    Err(crate::error::AppError::Cancelled) => {
                        (TransferStatus::Cancelled, false, true, None)
                    }
                    Err(e) => (
                        TransferStatus::Failed(e.to_string()),
                        false,
                        false,
                        Some(e.to_string()),
                    ),
                };
                let mut file_name = String::new();
                let mut bytes = 0u64;
                if let Some(sftp) = &mut s.sftp
                    && let Some(t) = sftp.transfers.iter_mut().find(|t| t.id == fin_id)
                {
                    if status == TransferStatus::Done {
                        t.bytes_written = t.total_bytes;
                    }
                    file_name = t.file_name.clone();
                    bytes = t.bytes_written;
                    t.status = status;
                }
                s.transfer_history.push(HistoryItem {
                    file_name,
                    direction: TransferDirection::Download,
                    bytes,
                    success,
                    cancelled,
                    error,
                    time: now_secs(),
                });
                let locale = s.settings.locale.clone();
                if success {
                    s.status = format!(
                        "{}: {local_str}",
                        crate::i18n::t(&locale, "sftp.downloaded")
                    );
                    s.sftp_refresh_local();
                } else if cancelled {
                    s.status = crate::i18n::t(&locale, "sftp.cancelled").into();
                } else {
                    s.status = format!(
                        "{}: {}",
                        crate::i18n::t(&locale, "sftp.failed"),
                        s.transfer_history
                            .last()
                            .and_then(|h| h.error.clone())
                            .unwrap_or_default()
                    );
                }
            });
        });
    }

    pub fn sftp_cancel_transfer(&mut self, id: &str) {
        transfer_registry().cancel(id);
        if let Some(sftp) = &mut self.sftp
            && let Some(t) = sftp.transfers.iter_mut().find(|t| t.id == id)
            && t.status == TransferStatus::Running
        {
            t.status = TransferStatus::Cancelled;
        }
    }
}

pub(crate) fn sftp_file_name_hint(s: &State, id: &str) -> Option<String> {
    s.sftp
        .as_ref()?
        .transfers
        .iter()
        .find(|t| t.id == id)
        .map(|t| t.file_name.clone())
}

pub(crate) fn sftp_bytes_hint(s: &State, id: &str) -> u64 {
    s.sftp
        .as_ref()
        .and_then(|sf| sf.transfers.iter().find(|t| t.id == id))
        .map(|t| t.bytes_written)
        .unwrap_or(0)
}
