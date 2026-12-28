//! 弹窗：新建连接、设置、选择器、关闭标签确认

use rune::tok::type_::{BODY, LABEL, TITLE};
use rune::{Color, Cursor, El, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, icon, row, text};

use crate::app::{CloseRequest, ConnForm, ModalKind, PickerTarget, State};
use crate::icons;
use crate::theme::UiColors;
use crate::tokens;
use crate::ui::input::single_line;
use crate::ui::{choice_button, modal_drag_header, modal_shell, ui_button};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Terminal,
    About,
}

mod connection;
mod picker;
mod quick_panel;
mod settings_about;
mod settings_common;
mod settings_general;
mod settings_modal;
mod settings_terminal;

pub(crate) use connection::*;
pub(crate) use picker::*;
pub(crate) use quick_panel::*;
pub(crate) use settings_about::*;
pub(crate) use settings_common::*;
pub(crate) use settings_general::*;
pub(crate) use settings_modal::*;
pub(crate) use settings_terminal::*;

// 避免未使用导入告警
#[allow(dead_code)]
fn _unused_imports() {
    let _ = Key::Escape;
    fn _k(_: &KeyEvent) {}
    let _: fn() -> ConnForm = ConnForm::fresh;
}
