//! 连接/凭证管理表单类型与默认值。

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ManagerTab {
    General,
    Bastion,
    Proxy,
    Tunnel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthKind {
    Password,
    Key,
    Credential,
}

pub struct ConnEditForm {
    pub editing_id: Option<String>,
    pub tab: ManagerTab,
    pub show_password: bool,
    pub name: TextEdit,
    pub group: TextEdit,
    pub host: TextEdit,
    pub port: TextEdit,
    pub username: TextEdit,
    pub auth_kind: AuthKind,
    pub password: TextEdit,
    pub key_path: TextEdit,
    pub key_passphrase: TextEdit,
    pub credential_id: Option<String>,
    pub bastion: Vec<BastionConfig>,
    pub proxy: Option<ProxyConfig>,
    /// 代理页内联编辑状态（对齐原版 ProxyConfig 面板）
    pub proxy_enabled: bool,
    pub proxy_socks5: bool,
    pub proxy_host: TextEdit,
    pub proxy_port: TextEdit,
    pub proxy_user: TextEdit,
    pub proxy_pass: TextEdit,
    pub error: Option<String>,
    pub test_status: Option<(bool, String)>,
    pub testing: bool,
}

impl ConnEditForm {
    pub fn new() -> Self {
        Self {
            editing_id: None,
            tab: ManagerTab::General,
            show_password: false,
            name: TextEdit::new(""),
            group: TextEdit::new(""),
            host: TextEdit::new(""),
            port: TextEdit::new("22"),
            username: TextEdit::new("root"),
            auth_kind: AuthKind::Password,
            password: TextEdit::new(""),
            key_path: TextEdit::new(""),
            key_passphrase: TextEdit::new(""),
            credential_id: None,
            bastion: Vec::new(),
            proxy: None,
            proxy_enabled: false,
            proxy_socks5: true,
            proxy_host: TextEdit::new("127.0.0.1"),
            proxy_port: TextEdit::new("1080"),
            proxy_user: TextEdit::new(""),
            proxy_pass: TextEdit::new(""),
            error: None,
            test_status: None,
            testing: false,
        }
    }

    pub fn from_config(cfg: &ConnectionConfig) -> Self {
        let mut form = Self::new();
        form.editing_id = Some(cfg.id.clone());
        form.name = TextEdit::new(cfg.name.clone());
        form.group = TextEdit::new(cfg.group.clone().unwrap_or_default());
        form.host = TextEdit::new(cfg.host.clone());
        form.port = TextEdit::new(cfg.port.to_string());
        form.username = TextEdit::new(cfg.username.clone());
        match &cfg.auth_method {
            AuthMethod::Password(pw) => {
                form.auth_kind = AuthKind::Password;
                form.password = TextEdit::new(pw.clone());
            }
            AuthMethod::Key { path, passphrase } => {
                form.auth_kind = AuthKind::Key;
                form.key_path = TextEdit::new(path.clone());
                form.key_passphrase = TextEdit::new(passphrase.clone().unwrap_or_default());
            }
            AuthMethod::Credential(id) => {
                form.auth_kind = AuthKind::Credential;
                form.credential_id = Some(id.clone());
            }
        }
        form.bastion = cfg.bastion.clone();
        form.proxy = cfg.proxy.clone();
        if let Some(p) = &cfg.proxy {
            form.proxy_enabled = true;
            form.proxy_socks5 = matches!(p.proxy_type, crate::ssh::config::ProxyType::Socks5);
            form.proxy_host = TextEdit::new(p.host.clone());
            form.proxy_port = TextEdit::new(p.port.to_string());
            form.proxy_user = TextEdit::new(p.username.clone().unwrap_or_default());
            form.proxy_pass = TextEdit::new(p.password.clone().unwrap_or_default());
        }
        form
    }

    pub fn to_config(&self) -> Result<ConnectionConfig, String> {
        let host = self.host.text.trim().to_string();
        let username = self.username.text.trim().to_string();
        if host.is_empty() {
            return Err(t("zh-CN", "form.errHost").into());
        }
        if username.is_empty() {
            return Err(t("zh-CN", "form.errUser").into());
        }
        let port: u16 = self.port.text.trim().parse().unwrap_or(22);
        let name = {
            let n = self.name.text.trim();
            if n.is_empty() {
                host.clone()
            } else {
                n.to_string()
            }
        };
        let auth_method = match self.auth_kind {
            AuthKind::Password => AuthMethod::Password(self.password.text.clone()),
            AuthKind::Key => AuthMethod::Key {
                path: self.key_path.text.trim().to_string(),
                passphrase: {
                    let p = self.key_passphrase.text.trim();
                    if p.is_empty() {
                        None
                    } else {
                        Some(p.to_string())
                    }
                },
            },
            AuthKind::Credential => {
                let id = self
                    .credential_id
                    .clone()
                    .ok_or_else(|| "请选择凭证".to_string())?;
                AuthMethod::Credential(id)
            }
        };
        Ok(ConnectionConfig {
            id: self
                .editing_id
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            name,
            host,
            port,
            username,
            auth_method,
            group: {
                let g = self.group.text.trim();
                if g.is_empty() {
                    None
                } else {
                    Some(g.to_string())
                }
            },
            bastion: self.bastion.clone(),
            proxy: if self.proxy_enabled {
                let host = self.proxy_host.text.trim().to_string();
                if host.is_empty() {
                    return Err("请填写代理主机".into());
                }
                let port: u16 = self.proxy_port.text.trim().parse().unwrap_or(1080);
                let username = {
                    let u = self.proxy_user.text.trim();
                    if u.is_empty() {
                        None
                    } else {
                        Some(u.to_string())
                    }
                };
                let password = {
                    let p = self.proxy_pass.text.trim();
                    if p.is_empty() {
                        None
                    } else {
                        Some(p.to_string())
                    }
                };
                Some(ProxyConfig {
                    proxy_type: if self.proxy_socks5 {
                        crate::ssh::config::ProxyType::Socks5
                    } else {
                        crate::ssh::config::ProxyType::Http
                    },
                    host,
                    port,
                    username,
                    password,
                })
            } else {
                None
            },
        })
    }
}

/// 跳板机编辑子表单
pub struct BastionForm {
    pub editing_index: Option<usize>,
    pub name: TextEdit,
    pub host: TextEdit,
    pub port: TextEdit,
    pub username: TextEdit,
    pub auth_kind: AuthKind,
    pub password: TextEdit,
    pub key_path: TextEdit,
    pub key_passphrase: TextEdit,
    pub credential_id: Option<String>,
    pub error: Option<String>,
}

impl BastionForm {
    pub fn new() -> Self {
        Self {
            editing_index: None,
            name: TextEdit::new(""),
            host: TextEdit::new(""),
            port: TextEdit::new("22"),
            username: TextEdit::new("root"),
            auth_kind: AuthKind::Password,
            password: TextEdit::new(""),
            key_path: TextEdit::new(""),
            key_passphrase: TextEdit::new(""),
            credential_id: None,
            error: None,
        }
    }

    pub fn from_bastion(index: usize, b: &BastionConfig) -> Self {
        let mut f = Self::new();
        f.editing_index = Some(index);
        f.name = TextEdit::new(b.name.clone());
        f.host = TextEdit::new(b.host.clone());
        f.port = TextEdit::new(b.port.to_string());
        f.username = TextEdit::new(b.username.clone());
        match &b.auth_method {
            AuthMethod::Password(pw) => {
                f.auth_kind = AuthKind::Password;
                f.password = TextEdit::new(pw.clone());
            }
            AuthMethod::Key { path, passphrase } => {
                f.auth_kind = AuthKind::Key;
                f.key_path = TextEdit::new(path.clone());
                f.key_passphrase = TextEdit::new(passphrase.clone().unwrap_or_default());
            }
            AuthMethod::Credential(id) => {
                f.auth_kind = AuthKind::Credential;
                f.credential_id = Some(id.clone());
            }
        }
        f
    }

    pub fn to_bastion(&self) -> Result<BastionConfig, String> {
        let host = self.host.text.trim().to_string();
        let username = self.username.text.trim().to_string();
        if host.is_empty() {
            return Err("请填写跳板机主机".into());
        }
        if username.is_empty() {
            return Err("请填写跳板机用户名".into());
        }
        let port: u16 = self.port.text.trim().parse().unwrap_or(22);
        let name = {
            let n = self.name.text.trim();
            if n.is_empty() {
                host.clone()
            } else {
                n.to_string()
            }
        };
        let auth_method = match self.auth_kind {
            AuthKind::Password => AuthMethod::Password(self.password.text.clone()),
            AuthKind::Key => AuthMethod::Key {
                path: self.key_path.text.trim().to_string(),
                passphrase: {
                    let p = self.key_passphrase.text.trim();
                    if p.is_empty() {
                        None
                    } else {
                        Some(p.to_string())
                    }
                },
            },
            AuthKind::Credential => AuthMethod::Credential(
                self.credential_id
                    .clone()
                    .ok_or_else(|| "请选择跳板机凭证".to_string())?,
            ),
        };
        Ok(BastionConfig {
            name,
            host,
            port,
            username,
            auth_method,
        })
    }
}

/// 代理编辑子表单
pub struct ProxyForm {
    pub is_socks5: bool,
    pub host: TextEdit,
    pub port: TextEdit,
    pub username: TextEdit,
    pub password: TextEdit,
    pub error: Option<String>,
}

impl ProxyForm {
    pub fn new() -> Self {
        Self {
            is_socks5: true,
            host: TextEdit::new("127.0.0.1"),
            port: TextEdit::new("1080"),
            username: TextEdit::new(""),
            password: TextEdit::new(""),
            error: None,
        }
    }

    pub fn from_proxy(p: &ProxyConfig) -> Self {
        Self {
            is_socks5: matches!(p.proxy_type, crate::ssh::config::ProxyType::Socks5),
            host: TextEdit::new(p.host.clone()),
            port: TextEdit::new(p.port.to_string()),
            username: TextEdit::new(p.username.clone().unwrap_or_default()),
            password: TextEdit::new(p.password.clone().unwrap_or_default()),
            error: None,
        }
    }

    pub fn to_proxy(&self) -> Result<ProxyConfig, String> {
        let host = self.host.text.trim().to_string();
        if host.is_empty() {
            return Err("请填写代理主机".into());
        }
        let port: u16 = self
            .port
            .text
            .trim()
            .parse()
            .map_err(|_| "代理端口无效".to_string())?;
        if port == 0 {
            return Err("代理端口无效".into());
        }
        let username = self.username.text.trim().to_string();
        let password = self.password.text.clone();
        Ok(ProxyConfig {
            proxy_type: if self.is_socks5 {
                crate::ssh::config::ProxyType::Socks5
            } else {
                crate::ssh::config::ProxyType::Http
            },
            host,
            port,
            username: if username.is_empty() {
                None
            } else {
                Some(username.to_string())
            },
            password: if password.is_empty() {
                None
            } else {
                Some(password.clone())
            },
        })
    }
}

pub struct CredentialForm {
    pub editing_id: Option<String>,
    pub name: TextEdit,
    pub is_key: bool,
    pub secret: TextEdit,
    pub key_content: TextEdit,
    pub key_file_name: String,
    pub has_existing_key: bool,
    pub tags: TextEdit,
    pub error: Option<String>,
}

impl CredentialForm {
    pub fn new() -> Self {
        Self {
            editing_id: None,
            name: TextEdit::new(""),
            is_key: true,
            secret: TextEdit::new(""),
            key_content: TextEdit::new(""),
            key_file_name: String::new(),
            has_existing_key: false,
            tags: TextEdit::new(""),
            error: None,
        }
    }

    pub fn from_credential(cred: &SshCredential) -> Self {
        let mut form = Self::new();
        form.editing_id = Some(cred.id.clone());
        form.name = TextEdit::new(cred.name.clone());
        form.is_key = matches!(cred.kind, CredentialKind::Key { .. });
        form.has_existing_key = cred.encrypted_key_content.is_some();
        if let Some(enc) = &cred.encrypted_secret
            && let Ok(plain) = crypto::decrypt(enc)
        {
            form.secret = TextEdit::new(plain);
        }
        if let CredentialKind::Key { name, .. } = &cred.kind {
            form.key_file_name = name.clone();
        }
        form.tags = TextEdit::new(cred.tags.join(", "));
        form
    }
}

pub(crate) fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 将底层 SSH 测试错误归类为原版友好提示（对齐 ConnectionManager handleTest）
pub fn friendly_test_error(raw: &str, locale: &str) -> String {
    let lower = raw.to_lowercase();
    let key = if lower.contains("timed out") || lower.contains("timeout") {
        "manager.testTimeout"
    } else if lower.contains("incorrect password") || lower.contains("key rejected") {
        "manager.testAuthFailed"
    } else if lower.contains("key error") {
        "manager.testKeyError"
    } else if lower.contains("auth error") || lower.contains("authentication failed") {
        "manager.testAuthFailed"
    } else if lower.contains("connection failed") || lower.contains("connection refused") {
        "manager.testConnFailed"
    } else {
        "manager.testFail"
    };
    t(locale, key).to_string()
}
