//! 连接/凭证管理的 `State` 动作：打开、编辑、保存、删除与测试连接。

use super::*;

impl State {
    // ── 跳板机 / 代理编辑 ──

    pub fn start_add_bastion(&mut self) {
        self.bastion_form = Some(BastionForm::new());
    }

    pub fn start_edit_bastion(&mut self, index: usize) {
        if let Some(cfg) = &self.conn_form
            && let Some(b) = cfg.bastion.get(index)
        {
            self.bastion_form = Some(BastionForm::from_bastion(index, b));
        }
    }

    pub fn save_bastion_form(&mut self, tx: &mut Tx) {
        let Some(form) = &self.bastion_form else {
            return;
        };
        match form.to_bastion() {
            Ok(b) => {
                let idx = form.editing_index;
                if let Some(cfg) = &mut self.conn_form {
                    if let Some(i) = idx {
                        if i < cfg.bastion.len() {
                            cfg.bastion[i] = b;
                        } else {
                            cfg.bastion.push(b);
                        }
                    } else {
                        cfg.bastion.push(b);
                    }
                }
                self.bastion_form = None;
            }
            Err(e) => {
                if let Some(f) = &mut self.bastion_form {
                    f.error = Some(e);
                }
            }
        }
        tx.instant();
    }

    pub fn delete_bastion(&mut self, index: usize) {
        if let Some(cfg) = &mut self.conn_form
            && index < cfg.bastion.len()
        {
            cfg.bastion.remove(index);
        }
    }

    pub fn start_edit_proxy(&mut self) {
        let form = self
            .conn_form
            .as_ref()
            .and_then(|c| c.proxy.as_ref())
            .map(ProxyForm::from_proxy)
            .unwrap_or_else(ProxyForm::new);
        self.proxy_form = Some(form);
    }

    pub fn save_proxy_form(&mut self, tx: &mut Tx) {
        let Some(form) = &self.proxy_form else {
            return;
        };
        match form.to_proxy() {
            Ok(p) => {
                if let Some(cfg) = &mut self.conn_form {
                    cfg.proxy = Some(p);
                }
                self.proxy_form = None;
            }
            Err(e) => {
                if let Some(f) = &mut self.proxy_form {
                    f.error = Some(e);
                }
            }
        }
        tx.instant();
    }

    pub fn remove_proxy(&mut self) {
        if let Some(cfg) = &mut self.conn_form {
            cfg.proxy = None;
        }
    }

    // ── 凭证管理 ──

    pub fn start_new_credential(&mut self) {
        self.cred_form = Some(CredentialForm::new());
        self.show_credentials = true;
        self.reset_modal_frame(ModalKind::Credential);
    }

    pub fn start_edit_credential(&mut self, id: &str) {
        if let Some(cred) = credential_store::find_by_id(id) {
            self.cred_form = Some(CredentialForm::from_credential(&cred));
        }
    }

    pub fn save_credential_form(&mut self, tx: &mut Tx) {
        let Some(form) = &self.cred_form else {
            return;
        };
        let name = form.name.text.trim().to_string();
        if name.is_empty() {
            if let Some(f) = &mut self.cred_form {
                f.error = Some(t("zh-CN", "cred.errNameRequired").into());
            }
            tx.instant();
            return;
        }
        let secret_plain = form.secret.text.clone();
        let key_plain = form.key_content.text.clone();
        let tags: Vec<String> = form
            .tags
            .text
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let now = now_millis();
        let editing_id = form.editing_id.clone();
        let is_key = form.is_key;
        let key_file_name = if form.key_file_name.trim().is_empty() {
            "private key".to_string()
        } else {
            form.key_file_name.trim().to_string()
        };
        let has_existing_key = form.has_existing_key;

        if editing_id.is_none() && is_key && key_plain.trim().is_empty() {
            if let Some(f) = &mut self.cred_form {
                f.error = Some(t("zh-CN", "cred.errKeyRequired").into());
            }
            tx.instant();
            return;
        }

        let mut error: Option<String> = None;
        if let Some(id) = editing_id {
            if let Some(mut cred) = credential_store::find_by_id(&id) {
                cred.name = name;
                cred.tags = tags;
                cred.updated_at = now;
                if is_key {
                    let stored_name = match &cred.kind {
                        CredentialKind::Key { name, .. } => name.clone(),
                        _ => key_file_name.clone(),
                    };
                    let stored_name = if has_existing_key {
                        stored_name
                    } else {
                        key_file_name.clone()
                    };
                    cred.kind = CredentialKind::Key {
                        name: stored_name,
                        passphrase_stored: !secret_plain.is_empty(),
                    };
                    match crypto::encrypt(&secret_plain) {
                        Ok(enc) if !secret_plain.is_empty() => {
                            cred.encrypted_secret = Some(enc);
                            cred.has_secret = true;
                        }
                        Ok(_) => {
                            cred.encrypted_secret = None;
                            cred.has_secret = false;
                        }
                        Err(e) => error = Some(e.to_string()),
                    }
                    if !key_plain.trim().is_empty() {
                        match crypto::encrypt(&key_plain) {
                            Ok(enc) => cred.encrypted_key_content = Some(enc),
                            Err(e) => error = Some(e.to_string()),
                        }
                    } else if cred.encrypted_key_content.is_none() {
                        error = Some(t("zh-CN", "cred.errKeyRequired").into());
                    }
                } else {
                    cred.kind = CredentialKind::Password(String::new());
                    cred.encrypted_key_content = None;
                    match crypto::encrypt(&secret_plain) {
                        Ok(enc) if !secret_plain.is_empty() => {
                            cred.encrypted_secret = Some(enc);
                            cred.has_secret = true;
                        }
                        Ok(_) => {
                            cred.encrypted_secret = None;
                            cred.has_secret = false;
                        }
                        Err(e) => error = Some(e.to_string()),
                    }
                }
                if error.is_none()
                    && let Err(e) = credential_store::update(&id, cred)
                {
                    error = Some(e);
                }
            } else {
                error = Some("凭证不存在".into());
            }
        } else {
            let mut cred = SshCredential {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                kind: if is_key {
                    CredentialKind::Key {
                        name: key_file_name,
                        passphrase_stored: !secret_plain.is_empty(),
                    }
                } else {
                    CredentialKind::Password(String::new())
                },
                encrypted_secret: None,
                encrypted_key_content: None,
                has_secret: !secret_plain.is_empty(),
                created_at: now,
                updated_at: now,
                tags,
            };
            if !secret_plain.is_empty() {
                match crypto::encrypt(&secret_plain) {
                    Ok(enc) => cred.encrypted_secret = Some(enc),
                    Err(e) => error = Some(e.to_string()),
                }
            }
            if is_key && error.is_none() {
                match crypto::encrypt(&key_plain) {
                    Ok(enc) => cred.encrypted_key_content = Some(enc),
                    Err(e) => error = Some(e.to_string()),
                }
            }
            if error.is_none()
                && let Err(e) = credential_store::add(cred)
            {
                error = Some(e);
            }
        }

        if let Some(e) = error {
            if let Some(f) = &mut self.cred_form {
                f.error = Some(e);
            }
        } else {
            self.cred_form = None;
            let locale = self.settings.locale.clone();
            self.status = t(&locale, "status.settingsSaved").into();
        }
        tx.instant();
    }

    pub fn delete_credential_now(&mut self, id: &str) {
        match credential_store::remove_by_id(id) {
            Ok(()) => {
                let locale = self.settings.locale.clone();
                self.status = t(&locale, "status.settingsSaved").into();
            }
            Err(e) => self.status = format!("删除凭证失败: {e}"),
        }
        self.confirm_delete_cred = None;
    }

    // ── 连接管理 ──

    pub fn open_connection_manager(&mut self) {
        self.show_connections = true;
        self.conn_form = None;
    }

    pub fn start_new_connection(&mut self) {
        self.reset_modal_frame(ModalKind::ConnForm);
        self.conn_form = Some(ConnEditForm::new());
    }

    pub fn start_edit_connection(&mut self, id: &str) {
        let cfg = self.configs.iter().find(|c| c.id == id).cloned();
        if let Some(cfg) = cfg {
            self.reset_modal_frame(ModalKind::ConnForm);
            self.conn_form = Some(ConnEditForm::from_config(&cfg));
        }
    }

    pub fn save_conn_form(&mut self, tx: &mut Tx) {
        let Some(form) = &self.conn_form else {
            return;
        };
        match form.to_config() {
            Ok(cfg) => {
                let result = if let Some(id) = &form.editing_id {
                    store::update(id, cfg)
                } else {
                    store::add(cfg)
                };
                match result {
                    Ok(()) => {
                        self.configs = store::load();
                        self.conn_form = None;
                        let locale = self.settings.locale.clone();
                        self.status = t(&locale, "status.settingsSaved").into();
                    }
                    Err(e) => {
                        if let Some(f) = &mut self.conn_form {
                            f.error = Some(e);
                        }
                    }
                }
            }
            Err(e) => {
                if let Some(f) = &mut self.conn_form {
                    f.error = Some(e);
                }
            }
        }
        tx.instant();
    }

    pub fn test_conn_form(&mut self, tx: &mut Tx) {
        let Some(form) = &mut self.conn_form else {
            return;
        };
        let cfg = match form.to_config() {
            Ok(c) => c,
            Err(e) => {
                form.error = Some(e);
                tx.instant();
                return;
            }
        };
        form.testing = true;
        form.test_status = None;
        let locale = self.settings.locale.clone();
        let Some(handle) = self.app_handle.clone() else {
            return;
        };
        crate::runtime::spawn(async move {
            let result = crate::ssh::client::test_connection(&cfg).await;
            handle.update(move |s: &mut State, _tx: &mut Tx| {
                if let Some(f) = &mut s.conn_form {
                    f.testing = false;
                    f.test_status = Some(match result {
                        Ok(msg) => (true, msg),
                        Err(e) => (false, friendly_test_error(&e.to_string(), &locale)),
                    });
                }
            });
        });
        tx.instant();
    }

    /// 复制连接配置（新 id + 名称追加「(副本)」，对应侧栏右键「复制配置」）
    pub fn duplicate_connection(&mut self, id: &str, tx: &mut Tx) {
        let Some(src) = self.configs.iter().find(|c| c.id == id).cloned() else {
            return;
        };
        let locale = self.settings.locale.clone();
        let mut copy = src;
        copy.id = uuid::Uuid::new_v4().to_string();
        copy.name = format!("{} {}", copy.name, t(&locale, "sidebar.duplicateSuffix"));
        match store::add(copy) {
            Ok(()) => {
                self.configs = store::load();
                self.status = t(&locale, "status.settingsSaved").into();
            }
            Err(e) => self.status = format!("复制连接失败: {e}"),
        }
        tx.instant();
    }

    pub fn delete_connection_now(&mut self, id: &str) {
        match store::remove_by_id(id) {
            Ok(()) => {
                self.configs = store::load();
                let locale = self.settings.locale.clone();
                self.status = t(&locale, "status.settingsSaved").into();
            }
            Err(e) => self.status = format!("删除连接失败: {e}"),
        }
    }
}
