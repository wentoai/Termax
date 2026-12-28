//! 端口转发/监控/调试的 `State` 动作与后台任务管理。

use super::*;

impl State {
    pub fn push_log(&mut self, msg: String) {
        if self.debug_logs.len() >= 500 {
            self.debug_logs.remove(0);
        }
        self.debug_logs.push(format!("{}\t{msg}", now_hms()));
    }

    // ── 端口转发 ──

    pub fn open_forward_manager(&mut self) {
        self.show_forwards = true;
        self.forward_form = None;
    }

    pub fn start_forward_form(&mut self) {
        let mut form = ForwardRuleForm::new();
        form.config_id = self.configs.first().map(|c| c.id.clone());
        self.forward_form = Some(form);
    }

    pub fn start_forward(&mut self, tx: &mut Tx) {
        let prepared: Result<(ConnectionConfig, PortForwardRule), String> = (|| {
            let Some(form) = &self.forward_form else {
                return Err("表单未打开".into());
            };
            let config_id = form
                .config_id
                .clone()
                .ok_or_else(|| self.tr("forward.needConnection").to_string())?;
            let config = self
                .configs
                .iter()
                .find(|c| c.id == config_id)
                .cloned()
                .ok_or_else(|| self.tr("forward.needConnection").to_string())?;
            let listen_port: u16 = match form.listen_port.text.trim().parse() {
                Ok(p) if p > 0 => p,
                _ => return Err("监听端口无效".into()),
            };
            let target_port: u16 = form.target_port.text.trim().parse().unwrap_or(0);
            let direction = form.direction.clone();
            let is_dynamic = matches!(direction, ForwardDirection::Dynamic);
            if !is_dynamic && target_port == 0 {
                return Err("目标端口无效".into());
            }
            let listen_host = form.listen_host.text.trim().to_string();
            let description = if form.description.text.trim().is_empty() {
                format!("{}:{}", listen_host, listen_port)
            } else {
                form.description.text.trim().to_string()
            };
            let rule = PortForwardRule {
                description,
                direction,
                listen_host: if listen_host.is_empty() {
                    "127.0.0.1".into()
                } else {
                    listen_host
                },
                listen_port,
                target_host: form.target_host.text.trim().to_string(),
                target_port,
            };
            Ok((config, rule))
        })();
        match prepared {
            Ok((config, rule)) => {
                self.forward_form = None;
                self.start_forward_rule(config, rule);
            }
            Err(e) => {
                if let Some(f) = &mut self.forward_form {
                    f.error = Some(e);
                }
            }
        }
        tx.instant();
    }

    pub fn start_forward_rule(&mut self, config: ConnectionConfig, rule: PortForwardRule) {
        let id = uuid::Uuid::new_v4().to_string();
        let (cancel_tx, cancel_rx) = watch::channel(false);
        let listen = format!("{}:{}", rule.listen_host, rule.listen_port);
        let target = match rule.direction {
            ForwardDirection::Dynamic => format!("SOCKS5 {listen}"),
            _ => format!("{}:{}", rule.target_host, rule.target_port),
        };
        self.forwards.push(ForwardView {
            id: id.clone(),
            direction: rule.direction.clone(),
            config_id: config.id.clone(),
            description: rule.description.clone(),
            listen: listen.clone(),
            target,
            listen_host: rule.listen_host.clone(),
            listen_port: rule.listen_port,
            target_host: rule.target_host.clone(),
            target_port: rule.target_port,
            status: ForwardStatus::Running,
            error: None,
            config_name: config.name.clone(),
        });
        self.forward_handles.insert(id.clone(), cancel_tx);
        self.push_log(format!("forward start: {} ({})", rule.description, listen));
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        let fid = id.clone();
        crate::runtime::spawn(async move {
            let is_dynamic = matches!(rule.direction, ForwardDirection::Dynamic);
            let result = if is_dynamic {
                crate::ssh::forward::spawn_dynamic_forward(&config, rule, cancel_rx).await
            } else {
                crate::ssh::forward::spawn_local_forward(&config, rule, cancel_rx).await
            };
            if let Err(e) = result {
                let err = e.to_string();
                let msg = err.clone();
                handle.update(move |s: &mut State, _tx: &mut Tx| {
                    if let Some(f) = s.forwards.iter_mut().find(|f| f.id == fid)
                        && f.status == ForwardStatus::Running
                    {
                        f.status = ForwardStatus::Failed;
                        f.error = Some(err.clone());
                    }
                    s.push_log(format!("forward stopped: {msg}"));
                });
            }
        });
    }

    pub fn stop_forward(&mut self, id: &str) {
        if let Some(tx) = self.forward_handles.remove(id) {
            let _ = tx.send(true);
        }
        if let Some(f) = self.forwards.iter_mut().find(|f| f.id == id)
            && f.status == ForwardStatus::Running
        {
            f.status = ForwardStatus::Stopped;
        }
        self.push_log(format!("forward stop: {id}"));
    }

    /// 重新启动已停止的转发规则（根据 ForwardView 重建 PortForwardRule）
    pub fn start_existing_forward(&mut self, id: &str) {
        let Some(view) = self.forwards.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        let Some(config) = self
            .configs
            .iter()
            .find(|c| c.id == view.config_id)
            .cloned()
        else {
            self.status = self.tr("forward.needConnection").into();
            return;
        };
        self.stop_forward(id);
        self.forwards.retain(|f| f.id != id);
        let rule = PortForwardRule {
            description: view.description,
            direction: view.direction,
            listen_host: view.listen_host,
            listen_port: view.listen_port,
            target_host: view.target_host,
            target_port: view.target_port,
        };
        self.start_forward_rule(config, rule);
    }

    /// 编辑已有转发规则：停止旧任务并回填表单
    pub fn edit_forward(&mut self, id: &str) {
        let Some(view) = self.forwards.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        self.stop_forward(id);
        self.forwards.retain(|f| f.id != id);
        let mut form = ForwardRuleForm::new();
        form.config_id = Some(view.config_id);
        form.description = TextEdit::new(view.description);
        form.direction = view.direction;
        form.listen_host = TextEdit::new(view.listen_host);
        form.listen_port = TextEdit::new(view.listen_port.to_string());
        form.target_host = TextEdit::new(view.target_host);
        form.target_port = TextEdit::new(view.target_port.to_string());
        self.forward_form = Some(form);
    }

    /// 删除转发规则（先停止任务）
    pub fn remove_forward(&mut self, id: &str) {
        self.stop_forward(id);
        self.forwards.retain(|f| f.id != id);
    }

    // ── 系统监控 ──

    pub fn open_monitor(&mut self) {
        let Some(config) = self.active_tab().and_then(|t| t.config.clone()) else {
            self.status = self.tr("forward.needConnection").into();
            return;
        };
        self.show_monitor = true;
        self.monitor_error = None;
        self.monitor_data = None;
        self.monitor_loading = true;
        self.start_monitor_loop(config);
    }

    pub fn restart_monitor(&mut self) {
        if let Some(config) = self.monitor_config.clone() {
            self.monitor_error = None;
            self.monitor_loading = true;
            self.start_monitor_loop(config);
        }
    }

    fn start_monitor_loop(&mut self, config: ConnectionConfig) {
        let generation = MONITOR_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        self.monitor_config = Some(config.clone());
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        let interval_ms = self.monitor_interval_ms.max(1000);
        crate::runtime::spawn(async move {
            loop {
                if MONITOR_GEN.load(Ordering::SeqCst) != generation {
                    break;
                }
                let result = crate::monitor::client::fetch_system_info(&config).await;
                let h = handle.clone();
                h.update(move |s: &mut State, _tx: &mut Tx| {
                    if MONITOR_GEN.load(Ordering::SeqCst) != generation {
                        return;
                    }
                    s.monitor_loading = false;
                    match result {
                        Ok(data) => {
                            s.monitor_data = Some(data);
                            s.monitor_error = None;
                        }
                        Err(e) => {
                            s.monitor_error = Some(e.to_string());
                        }
                    }
                });
                tokio::time::sleep(std::time::Duration::from_millis(interval_ms)).await;
            }
        });
    }

    pub fn close_monitor(&mut self) {
        self.show_monitor = false;
        MONITOR_GEN.fetch_add(1, Ordering::SeqCst);
    }

    /// 通用远程进程命令执行（监控面板操作后刷新数据并记录日志）
    pub fn run_monitor_process_cmd(&mut self, cmd: String, success_msg: String) {
        let Some(config) = self.monitor_config.clone() else {
            return;
        };
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        let log_cmd = cmd.clone();
        crate::runtime::spawn(async move {
            let result = crate::monitor::client::exec_command(&config, &cmd).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| match result {
                Ok(_) => {
                    s.status = success_msg.clone();
                    s.push_log(format!("process: {log_cmd}"));
                    s.restart_monitor();
                }
                Err(e) => s.status = format!("执行失败: {e}"),
            });
        });
    }

    pub fn kill_monitor_process(&mut self, pid: u32) {
        self.monitor_kill_pid = None;
        self.run_monitor_process_cmd(format!("kill -9 {pid}"), format!("已结束进程 {pid}"));
    }

    /// 执行进程右键菜单中需要确认的动作
    pub fn confirm_monitor_proc_action(&mut self, tx: &mut Tx) {
        let Some((target, action)) = self.monitor_proc_confirm.take() else {
            return;
        };
        self.monitor_proc_menu = None;
        let pid = target.pid;
        match action {
            ProcessAction::Kill => {
                self.run_monitor_process_cmd(format!("kill {pid}"), format!("已结束进程 {pid}"))
            }
            ProcessAction::Kill9 => self
                .run_monitor_process_cmd(format!("kill -9 {pid}"), format!("已强制结束进程 {pid}")),
            ProcessAction::Suspend => self
                .run_monitor_process_cmd(format!("kill -STOP {pid}"), format!("已暂停进程 {pid}")),
            ProcessAction::Resume => self
                .run_monitor_process_cmd(format!("kill -CONT {pid}"), format!("已恢复进程 {pid}")),
        }
        tx.instant();
    }

    pub fn open_monitor_renice(&mut self, target: ProcessTarget) {
        self.monitor_proc_menu = None;
        let value = TextEdit::new(target.nice.to_string());
        self.monitor_renice = Some(ReniceDraft {
            target,
            value,
            error: None,
        });
    }

    pub fn confirm_monitor_renice(&mut self, tx: &mut Tx) {
        let Some(mut draft) = self.monitor_renice.take() else {
            return;
        };
        let raw = draft.value.text.trim().to_string();
        match parse_renice_value(&raw) {
            Ok(v) => {
                let pid = draft.target.pid;
                self.run_monitor_process_cmd(
                    format!("renice -n {v} -p {pid}"),
                    format!("已调整进程 {pid} 优先级为 {v}"),
                );
            }
            Err(e) => {
                draft.error = Some(e);
                self.monitor_renice = Some(draft);
            }
        }
        tx.instant();
    }

    // ── 调试面板 ──

    pub fn export_debug_logs(&mut self, tx: &mut Tx) {
        tx.save_file(
            FileDialogOptions {
                title: "导出日志".into(),
                file_name: Some("termax-debug.log".into()),
                ..FileDialogOptions::default()
            },
            |s: &mut State, result, _tx: &mut Tx| match result {
                Ok(Some(path)) => {
                    let content = s
                        .debug_logs
                        .iter()
                        .map(|l| l.replace('\t', " "))
                        .collect::<Vec<_>>()
                        .join("\n");
                    match std::fs::write(&path, content) {
                        Ok(()) => s.status = format!("日志已导出: {}", path.display()),
                        Err(e) => s.status = format!("导出失败: {e}"),
                    }
                }
                Ok(None) => {}
                Err(e) => s.status = format!("导出失败: {e}"),
            },
        );
    }
}
