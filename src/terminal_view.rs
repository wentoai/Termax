//! 终端区域视图与交互：键盘、鼠标选区/上报、滚轮、复制/粘贴、搜索、链接、布局 resize

use rune::tok::type_::LABEL;
use rune::{
    Color, Cursor, Cx, Drag, El, Key, KeyEvent, Mods, Phase, ScrollSpec, Tx, WheelEvent, col, el,
    grid, icon, row,
};

use crate::app::{State, TerminalTab};
use crate::i18n::t;
use crate::icons;
use crate::terminal::{Selection, TermModes, encode_key, encode_mouse};
use crate::theme::UiColors;
use crate::tokens;
use crate::ui::input::single_line;

mod area;
mod interaction;
mod toolbar;

pub(crate) use area::*;
pub(crate) use interaction::*;
pub(crate) use toolbar::*;
