//! Termax Rune 应用状态与生命周期
//!
//! 视图拆分到 `ui`（外壳/侧栏/标签/状态栏）、`terminal_view`（终端区域与交互）、
//! `dialogs`（连接/设置/选择器弹窗）；本文件负责状态、后台事件消费与连接管理。

use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::col;
use rune::prefs::Prefs;
use rune::tok::type_;
use rune::{Cx, El, Ime, TextEdit, TextStyle, Tx, WindowPlacement, el, row, text};

use crate::i18n::t;
use crate::local::pty::{detect_shells, spawn_local_pty};
use crate::local::wsl;
use crate::prefs::{self, AppSettings};
use crate::ssh::config::{AuthMethod, ConnectionConfig};
use crate::storage::store;
use crate::terminal::{TermCore, TermRenderer, TermTx, line_height_for, make_output_sink};
use crate::theme::UiColors;

pub use crate::dialogs::SettingsTab;

mod lifecycle;
mod scenes;
mod state;
mod state_actions;
mod state_connect;
mod state_core;
mod state_picker;
mod state_tabs;
#[cfg(test)]
mod tests;
mod types;
mod view;

pub(crate) use lifecycle::*;
pub(crate) use scenes::*;
pub(crate) use state::*;
pub(crate) use types::*;
pub(crate) use view::*;
