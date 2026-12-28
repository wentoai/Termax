//! 端口转发 / 系统监控 / 调试面板

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rune::tok::type_::{BODY, LABEL, TITLE};
use rune::{Color, Cx, El, FileDialogOptions, ScrollSpec, TextEdit, Tx, col, el, icon, row, text};
use tokio::sync::watch;

use crate::app::{PickerTarget, State};
use crate::icons;
use crate::monitor::parser::SystemInfo;
use crate::ssh::config::{ConnectionConfig, ForwardDirection, PortForwardRule};
use crate::theme::UiColors;
use crate::tokens;
use crate::ui::input::single_line;
use crate::ui::{choice_button, dialog_title, ui_button};

mod debug;
mod forwards;
mod monitor_overview;
mod monitor_processes;
mod monitor_ui;
mod process_menu;
mod state;
#[cfg(test)]
mod tests;
mod types;

pub(crate) use debug::*;
pub(crate) use forwards::*;
pub(crate) use monitor_overview::*;
pub(crate) use monitor_processes::*;
pub(crate) use monitor_ui::*;
pub(crate) use process_menu::*;
pub(crate) use types::*;
