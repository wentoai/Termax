//! 应用状态动作：选择器打开/关闭/选项应用与设置持久化联动。

use super::*;

impl State {
    pub fn open_picker_for(&mut self, target: PickerTarget) {
        let (title, options, current) = match target {
            PickerTarget::Locale => (
                self.tr("settings.language"),
                vec![
                    ("zh-CN".into(), "中文".into()),
                    ("en-US".into(), "English".into()),
                ],
                self.settings.locale.clone(),
            ),
            PickerTarget::AppTheme => (
                self.tr("settings.theme"),
                vec![
                    ("system".into(), self.tr("settings.themeSystem").into()),
                    ("dark".into(), self.tr("settings.themeDark").into()),
                    ("light".into(), self.tr("settings.themeLight").into()),
                ],
                self.settings.app_theme.clone(),
            ),
            PickerTarget::TerminalThemeDark => (
                self.tr("settings.darkTerminalTheme"),
                crate::theme::THEMES
                    .iter()
                    .map(|(id, name)| (id.to_string(), name.to_string()))
                    .collect(),
                self.settings.terminal_theme_dark.clone(),
            ),
            PickerTarget::TerminalThemeLight => (
                self.tr("settings.lightTerminalTheme"),
                crate::theme::THEMES
                    .iter()
                    .map(|(id, name)| (id.to_string(), name.to_string()))
                    .collect(),
                self.settings.terminal_theme_light.clone(),
            ),
            PickerTarget::UiFont => {
                let mut opts = vec![(
                    "__default__".to_string(),
                    self.tr("settings.uiFontDefault").to_string(),
                )];
                for fam in &self.mono_fonts {
                    opts.push((fam.clone(), fam.clone()));
                }
                let current = if self.settings.ui_font_family.is_empty() {
                    "__default__".to_string()
                } else {
                    self.settings.ui_font_family.clone()
                };
                (self.tr("settings.uiFont"), opts, current)
            }
            PickerTarget::ScrollbarStyle => (
                self.tr("settings.scrollbarStyle"),
                vec![
                    (
                        "visible".into(),
                        self.tr("settings.scrollbarVisible").into(),
                    ),
                    ("hidden".into(), self.tr("settings.scrollbarHidden").into()),
                    ("auto".into(), self.tr("settings.scrollbarAuto").into()),
                ],
                self.settings.scrollbar_style.clone(),
            ),
            PickerTarget::FontFallback => {
                let mut opts = vec![(
                    "__default__".to_string(),
                    self.tr("settings.fontFallbackNone").to_string(),
                )];
                for fam in &self.mono_fonts {
                    opts.push((fam.clone(), fam.clone()));
                }
                let current = if self.settings.terminal_font_fallback.is_empty() {
                    "__default__".to_string()
                } else {
                    self.settings.terminal_font_fallback.clone()
                };
                (self.tr("settings.fallback"), opts, current)
            }
            PickerTarget::FontFamily => {
                let mut opts = vec![(
                    "__default__".to_string(),
                    self.tr("settings.fontDefault").to_string(),
                )];
                for fam in &self.mono_fonts {
                    opts.push((fam.clone(), fam.clone()));
                }
                let current = if self.settings.font_family.is_empty() {
                    "__default__".to_string()
                } else {
                    self.settings.font_family.clone()
                };
                (self.tr("settings.fontFamily"), opts, current)
            }
            PickerTarget::CursorStyle => (
                self.tr("settings.cursorStyle"),
                vec![
                    ("block".into(), self.tr("settings.cursorBlock").into()),
                    (
                        "underline".into(),
                        self.tr("settings.cursorUnderline").into(),
                    ),
                    ("bar".into(), self.tr("settings.cursorBar").into()),
                ],
                self.settings.cursor_style.clone(),
            ),
            PickerTarget::RightClickAction => (
                self.tr("settings.rightClickAction"),
                vec![
                    ("paste".into(), self.tr("settings.rightClickPaste").into()),
                    (
                        "copyPaste".into(),
                        self.tr("settings.rightClickCopyPaste").into(),
                    ),
                    ("none".into(), self.tr("settings.rightClickNone").into()),
                ],
                self.settings.right_click_action.clone(),
            ),
            PickerTarget::WebLinksModifier => (
                self.tr("settings.webLinksModifier"),
                vec![
                    ("none".into(), self.tr("settings.modifierNone").into()),
                    ("ctrl".into(), self.tr("settings.modifierCtrl").into()),
                ],
                self.settings.web_links_modifier.clone(),
            ),
            PickerTarget::LocalShell => {
                let mut opts: Vec<(String, String)> = self
                    .shells
                    .iter()
                    .map(|(name, path)| (path.clone(), format!("{name} — {path}")))
                    .collect();
                opts.push(("__default__".into(), self.tr("common.default").into()));
                let current = if self.settings.local_shell_path.is_empty() {
                    "__default__".to_string()
                } else {
                    self.settings.local_shell_path.clone()
                };
                (self.tr("settings.localShell"), opts, current)
            }
            PickerTarget::Credential => {
                let creds = crate::storage::credential_store::load();
                let opts: Vec<(String, String)> = creds
                    .iter()
                    .map(|cred| {
                        let kind = match &cred.kind {
                            crate::ssh::credential::CredentialKind::Key { .. } => "Key",
                            crate::ssh::credential::CredentialKind::Password(_) => "Password",
                        };
                        (cred.id.clone(), format!("{} ({kind})", cred.name))
                    })
                    .collect();
                let current = self
                    .conn_form
                    .as_ref()
                    .and_then(|f| f.credential_id.clone())
                    .unwrap_or_default();
                (self.tr("form.authCredential"), opts, current)
            }
            PickerTarget::ForwardConfig => {
                let opts: Vec<(String, String)> = self
                    .configs
                    .iter()
                    .map(|c| {
                        (
                            c.id.clone(),
                            format!("{} ({}@{})", c.name, c.username, c.host),
                        )
                    })
                    .collect();
                let current = self
                    .forward_form
                    .as_ref()
                    .and_then(|f| f.config_id.clone())
                    .unwrap_or_default();
                (self.tr("sidebar.connections"), opts, current)
            }
            PickerTarget::SftpConfig => {
                let opts: Vec<(String, String)> = self
                    .configs
                    .iter()
                    .map(|c| {
                        (
                            c.id.clone(),
                            format!("{} ({}@{})", c.name, c.username, c.host),
                        )
                    })
                    .collect();
                let current = self
                    .sftp
                    .as_ref()
                    .map(|sf| sf.config.id.clone())
                    .unwrap_or_default();
                (self.tr("sftpWorkspace.newTab"), opts, current)
            }
            PickerTarget::BastionCredential => {
                let creds = crate::storage::credential_store::load();
                let opts: Vec<(String, String)> = creds
                    .iter()
                    .map(|cred| {
                        let kind = match &cred.kind {
                            crate::ssh::credential::CredentialKind::Key { .. } => "Key",
                            crate::ssh::credential::CredentialKind::Password(_) => "Password",
                        };
                        (cred.id.clone(), format!("{} ({kind})", cred.name))
                    })
                    .collect();
                let current = self
                    .bastion_form
                    .as_ref()
                    .and_then(|f| f.credential_id.clone())
                    .unwrap_or_default();
                (self.tr("form.authCredential"), opts, current)
            }
        };
        self.picker = Some(PickerState {
            title: title.to_string(),
            options,
            current,
            target,
        });
    }

    pub fn close_picker(&mut self) {
        self.picker = None;
    }

    pub fn picker_choose(&mut self, value: String, tx: &mut Tx) {
        let Some(picker) = self.picker.take() else {
            return;
        };
        match picker.target {
            PickerTarget::Locale => self.update_settings(tx, |s| s.locale = value),
            PickerTarget::AppTheme => self.update_settings(tx, |s| s.app_theme = value),
            PickerTarget::TerminalThemeDark => self.update_settings(tx, |s| {
                s.terminal_theme_dark = value;
                if s.app_theme != "system" {
                    s.app_theme = "dark".into();
                }
            }),
            PickerTarget::TerminalThemeLight => self.update_settings(tx, |s| {
                s.terminal_theme_light = value;
                if s.app_theme != "system" {
                    s.app_theme = "light".into();
                }
            }),
            PickerTarget::FontFamily => self.update_settings(tx, |s| {
                s.font_family = if value == "__default__" {
                    String::new()
                } else {
                    value
                };
            }),
            PickerTarget::FontFallback => self.update_settings(tx, |s| {
                s.terminal_font_fallback = if value == "__default__" {
                    String::new()
                } else {
                    value
                };
            }),
            PickerTarget::UiFont => self.update_settings(tx, |s| {
                s.ui_font_family = if value == "__default__" {
                    String::new()
                } else {
                    value
                };
            }),
            PickerTarget::ScrollbarStyle => self.update_settings(tx, |s| s.scrollbar_style = value),
            PickerTarget::CursorStyle => self.update_settings(tx, |s| s.cursor_style = value),
            PickerTarget::RightClickAction => {
                self.update_settings(tx, |s| s.right_click_action = value)
            }
            PickerTarget::WebLinksModifier => {
                self.update_settings(tx, |s| s.web_links_modifier = value)
            }
            PickerTarget::LocalShell => self.update_settings(tx, |s| {
                s.local_shell_path = if value == "__default__" {
                    String::new()
                } else {
                    value
                };
            }),
            PickerTarget::Credential => {
                if let Some(form) = &mut self.conn_form {
                    form.credential_id = Some(value);
                }
                tx.instant();
            }
            PickerTarget::ForwardConfig => {
                if let Some(form) = &mut self.forward_form {
                    form.config_id = Some(value);
                }
                tx.instant();
            }
            PickerTarget::BastionCredential => {
                if let Some(form) = &mut self.bastion_form {
                    form.credential_id = Some(value);
                }
                tx.instant();
            }
            PickerTarget::SftpConfig => {
                if let Some(cfg) = self.configs.iter().find(|c| c.id == value).cloned() {
                    self.open_sftp(cfg);
                }
                tx.instant();
            }
        }
    }
}
