//! SFTP 工作区：远程 / 本地双栏文件浏览、上传下载（分块进度/取消）、传输历史、远程编辑

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::time::{SystemTime, UNIX_EPOCH};

use rune::tok::type_::{BODY, LABEL};
use rune::{
    Color, Cursor, Cx, El, FileDialogOptions, ScrollSpec, TextEdit, Tx, col, el, icon, row, text,
};

use crate::app::State;
use crate::dirsize::DirSizeResult;
use crate::icons;
use crate::local::fs::{self as local_fs, LocalFileEntry};
use crate::sftp::client::{self, FileEntry, TransferDirection};
use crate::sftp::transfer::TransferRegistry;
use crate::ssh::config::ConnectionConfig;
use crate::theme::UiColors;
use crate::tokens;
use crate::ui::input::single_line;
use crate::ui::{dialog_title, icon_btn, ui_button};

mod browser_helpers;
mod browser_lists;
mod main_view;
mod state;
mod toolbar;
mod transfer;
mod types;

pub(crate) use browser_helpers::*;
pub(crate) use browser_lists::*;
pub(crate) use main_view::*;
pub(crate) use toolbar::*;
pub(crate) use transfer::*;
pub(crate) use types::*;
