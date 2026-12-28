//! 应用状态动作：表单提交、剪贴板粘贴与字节发送。

use super::*;

impl State {
    pub fn submit_form(&mut self, tx: &mut Tx) {
        let host = self.form.host.text.trim().to_string();
        let username = self.form.username.text.trim().to_string();
        let port: u16 = self.form.port.text.trim().parse().unwrap_or(22);
        if host.is_empty() {
            self.form.error = Some(self.tr("form.errHost").into());
            return;
        }
        if username.is_empty() {
            self.form.error = Some(self.tr("form.errUser").into());
            return;
        }
        let name = {
            let n = self.form.name.text.trim();
            if n.is_empty() {
                host.clone()
            } else {
                n.to_string()
            }
        };
        let config = ConnectionConfig {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            host,
            port,
            username,
            auth_method: AuthMethod::Password(self.form.password.text.clone()),
            group: None,
            bastion: Vec::new(),
            proxy: None,
        };
        if let Err(e) = store::add(config.clone()) {
            self.form.error = Some(format!("{}: {e}", self.tr("form.saveFailed")));
            return;
        }
        self.configs = store::load();
        self.form = ConnForm::fresh();
        self.show_form = false;
        self.connect_ssh(config);
        self.focus_active_terminal(tx);
        tx.instant();
    }

    pub fn paste_text(&mut self, text: &str) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let bracketed = tab
            .core
            .lock()
            .map(|c| c.bracketed_paste())
            .unwrap_or(false);
        let bytes = crate::terminal::encode_paste(text, bracketed);
        self.send_bytes(bytes);
    }

    pub fn send_bytes(&mut self, bytes: Vec<u8>) {
        let active_id = self.active_tab().map(|t| t.id.clone());
        if let Some(tab) = self.active_tab_mut()
            && let Some(tx) = &tab.tx
        {
            tx.input(bytes.clone());
            if let Ok(mut core) = tab.core.lock() {
                core.scroll_to_bottom();
            }
            self.repaint = self.repaint.wrapping_add(1);
        }
        // 广播输入：同步发送到其他选中的已连接标签
        if self.broadcast_active && !self.broadcast_selecting {
            let targets: Vec<String> = self.broadcast_targets.iter().cloned().collect();
            for id in targets {
                if Some(&id) != active_id.as_ref() {
                    self.send_bytes_to(&id, bytes.clone());
                }
            }
        }
    }

    pub fn send_bytes_to(&mut self, tab_id: &str, bytes: Vec<u8>) {
        if let Some(idx) = self.tab_index(tab_id) {
            let tab = &mut self.tabs[idx];
            if let Some(tx) = &tab.tx {
                tx.input(bytes);
            }
        }
    }
}
