//! 更新器的 `State` 动作：检查更新、下载安装与退出交接。

use super::*;

impl State {
    /// 手动检查更新：创建（或复用）更新服务并请求检查/下载/暂存
    pub fn check_updates(&mut self, tx: &mut Tx) {
        if !platform_enabled() {
            self.update_state = UpdateUiState::Disabled;
            tx.instant();
            return;
        }
        if !is_configured() {
            self.update_state =
                UpdateUiState::Error(t(&self.settings.locale, "update.notConfigured").to_string());
            tx.instant();
            return;
        }
        if self.update_state.is_busy() {
            return;
        }
        let Some(handle) = self.app_handle.clone() else {
            self.update_state = UpdateUiState::Disabled;
            tx.instant();
            return;
        };
        if self.update_service.is_none() {
            self.update_service = Some(start_service(handle, tx));
        }
        if let Some(svc) = &mut self.update_service {
            let ticket = svc.check();
            self.update_checks.push(ticket);
        }
        self.update_state = UpdateUiState::Checking;
        tx.wake_after(Duration::from_millis(200));
        tx.instant();
    }

    /// 安装已暂存的更新（触发退出同意与重启交接）
    pub fn install_update(&mut self, tx: &mut Tx) {
        let Some(svc) = &mut self.update_service else {
            return;
        };
        let ticket = svc.install();
        self.update_installs.push(ticket);
        if let UpdateUiState::Ready { version } = &self.update_state {
            self.update_state = UpdateUiState::Installing {
                version: version.clone(),
            };
        }
        self.poll_updater(tx);
        tx.instant();
    }

    /// 消费更新服务消息并同步 UI 状态（由 `poll` 与 waker 调用）
    pub fn poll_updater(&mut self, tx: &mut Tx) -> bool {
        let mut changed = false;
        let mut checked_view: Option<View> = None;
        let mut install_outcomes: Vec<Result<(), String>> = Vec::new();
        let mut view_snap: Option<(View, Option<(u64, u64)>, bool)> = None;
        let mut handoff_quit = false;
        let mut handoff_relaunch = false;

        if let Some(svc) = &mut self.update_service {
            let _ = svc.poll();

            let mut still_checks = Vec::new();
            for t in self.update_checks.drain(..) {
                match svc.take_answer(t) {
                    Some(Answer::Checked(view)) => checked_view = Some(view),
                    Some(_) => {}
                    None => still_checks.push(t),
                }
            }
            self.update_checks = still_checks;

            let mut still_installs = Vec::new();
            for t in self.update_installs.drain(..) {
                match svc.take_answer(t) {
                    Some(Answer::Installed(res)) => install_outcomes.push(res),
                    Some(_) => {}
                    None => still_installs.push(t),
                }
            }
            self.update_installs = still_installs;

            let snap = svc.snapshot().clone();
            let progress = snap.progress.map(|p| (p.downloaded, p.total));
            let is_handoff = svc.handoff_quit();
            view_snap = Some((snap.state, progress, is_handoff));
            if svc.take_handoff_quit() {
                handoff_quit = true;
                handoff_relaunch = svc.relaunches();
            }
        }

        if let Some(view) = checked_view {
            match view {
                View::UpToDate => {
                    self.update_state = UpdateUiState::UpToDate;
                    changed = true;
                }
                View::Error(msg) => {
                    self.update_state = UpdateUiState::Error(msg);
                    changed = true;
                }
                _ => {}
            }
        }

        for outcome in install_outcomes {
            if let Err(why) = outcome {
                tx.cancel_quit();
                if why == "Update cancelled" {
                    if let UpdateUiState::Installing { version } = &self.update_state {
                        self.update_state = UpdateUiState::Ready {
                            version: version.clone(),
                        };
                    }
                } else {
                    self.update_state = UpdateUiState::Error(why);
                }
                changed = true;
            }
        }

        if let Some((view, progress, is_handoff)) = view_snap {
            let next = match view {
                View::Disabled => Some(UpdateUiState::Disabled),
                View::Checking => Some(UpdateUiState::Checking),
                View::Downloading(version) => {
                    let (downloaded, total) = progress.unwrap_or((0, 0));
                    Some(UpdateUiState::Downloading {
                        version,
                        downloaded,
                        total,
                    })
                }
                View::UpToDate | View::Installed(_) => Some(UpdateUiState::UpToDate),
                View::Ready(version) => Some(UpdateUiState::Ready { version }),
                View::DownloadRequired(version) => Some(UpdateUiState::Available { version }),
                View::Installing(version) => Some(if is_handoff {
                    UpdateUiState::Installing { version }
                } else {
                    UpdateUiState::Ready { version }
                }),
                View::Error(msg) => Some(UpdateUiState::Error(msg)),
                View::Starting | View::Idle => None,
            };
            if let Some(next) = next
                && self.update_state != next
            {
                self.update_state = next;
                changed = true;
            }
        }

        if handoff_quit {
            if handoff_relaunch {
                tx.relaunch();
            } else {
                tx.quit();
            }
        }
        changed
    }

    /// 退出时通知更新服务（若启用了 install_on_quit 等被动安装逻辑）
    pub fn notify_updater_quit(&mut self) {
        if let Some(svc) = &mut self.update_service {
            let _ = svc.quitting();
        }
        self.update_checks.clear();
        self.update_installs.clear();
    }
}
