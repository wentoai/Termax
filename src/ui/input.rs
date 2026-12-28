//! 统一输入控件基础样式
//!
//! 所有单行输入框统一通过 [`single_line`] 构建：
//! - `single_line()` 禁止换行，保持 `<input>` 语义；
//! - `align_y(Align::Center)` 让输入文字、placeholder、光标、选区、IME 候选框在输入框高度内垂直居中；
//! - `placeholder_font(style)` 让预设提示与输入文字使用同一字体/行高，避免提示偏移。
//!
//! 具体边框、填充、高度由调用方按场景追加，保持各弹窗原有视觉差异。

use rune::{Align, El, TextEdit, TextStyle, text_input};

/// 单行输入框：强制垂直居中并统一 placeholder 字体。
pub fn single_line(edit: &TextEdit, style: TextStyle) -> El {
    text_input(edit, style)
        .single_line()
        .align_y(Align::Center)
        .placeholder_font(style)
}

/// 多行输入框：保持顶部对齐，仅统一 placeholder 字体。
pub fn multi_line(edit: &TextEdit, style: TextStyle) -> El {
    text_input(edit, style).placeholder_font(style)
}
