//! 连接管理 / 凭证管理弹窗与状态方法

use rune::tok::type_::{BODY, LABEL, TITLE};
use rune::{
    Color, Cursor, El, FileDialogOptions, ScrollSpec, TextEdit, Tx, col, el, icon, row, text,
};

use crate::app::{ModalKind, PickerTarget, State};
use crate::i18n::t;
use crate::icons;
use crate::ssh::config::{AuthMethod, BastionConfig, ConnectionConfig, ProxyConfig};
use crate::ssh::credential::{CredentialKind, SshCredential};
use crate::storage::{credential_store, crypto, store};
use crate::theme::UiColors;
use crate::tokens;
use crate::ui::input::{multi_line, single_line};
use crate::ui::{choice_button, dialog_title, modal_drag_header, modal_shell, ui_button};

mod bastion;
mod bastion_proxy_modals;
mod connection_form;
mod connection_list;
mod connection_modal;
mod credential_form_body;
mod credential_helpers;
mod credential_modals;
mod credentials_modal;
mod state;
#[cfg(test)]
mod tests;
/// 连接管理器左侧导航标签（对齐原版 ConnectionManager SettingTab）
mod types;

pub(crate) use bastion::*;
pub(crate) use bastion_proxy_modals::*;
pub(crate) use connection_form::*;
pub(crate) use connection_list::*;
pub(crate) use connection_modal::*;
pub(crate) use credential_form_body::*;
pub(crate) use credential_helpers::*;
pub(crate) use credential_modals::*;
pub(crate) use credentials_modal::*;
pub(crate) use types::*;
