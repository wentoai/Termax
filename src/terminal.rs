//! 终端核心：VT 解析 + Rune 网格行渲染 + 键盘编码
//!
//! - 后台线程收到 SSH / PTY 字节后直接写入 [`TermCore`]（vt100 解析器），
//!   再向 UI 发一个轻量 `Output` 事件唤醒 `poll`；
//! - `view` 中把 vt100 的可见屏幕按行转换成 Rune 的 [`GridRow`]，行内容未变化时
//!   复用同一个 `Rc<GridRow>`，让 Rune 的终端网格缓存生效；
//! - 键盘输入由 [`encode_key`] 根据终端模式（应用光标键等）编码为字节流。

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use rune::{Color, GridRow, Key, KeyEvent, Mods, Span, TextStyle};
use tokio::sync::mpsc;
use unicode_width::UnicodeWidthChar;
use vt100::{Callbacks, Color as VtColor, MouseProtocolMode, Parser, Screen};

use crate::local::pty::LocalSessionCmd;
use crate::ssh::client::{OutputSink, SessionCmd};

/// 回滚缓冲区最大行数
mod core;
mod input;
mod render;
#[cfg(test)]
mod tests;

pub(crate) use core::*;
pub(crate) use input::*;
pub(crate) use render::*;
