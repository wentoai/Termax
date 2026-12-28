//! 终端核心 `TermCore`：VT 解析、回滚、选区、搜索与调色板解析。

use super::*;

pub const SCROLLBACK_LINES: usize = 5000;
/// 默认终端字体大小（pt）/ 字号到行高的换算
pub const DEFAULT_FONT_SIZE: f32 = 14.0;

/// 由字号计算终端行高
pub fn line_height_for(font_size: f32) -> f32 {
    (font_size * 1.36).max(12.0).ceil()
}

/// 终端 16 色 + 默认前景/背景/光标/选区配色（对齐 Termax Dark 主题）
#[derive(Clone, Copy)]
pub struct TermPalette {
    pub fg: Color,
    pub bg: Color,
    pub cursor: Color,
    pub selection: Color,
    pub ansi: [Color; 16],
    pub version: u64,
}

impl TermPalette {
    pub(crate) fn resolve(&self, color: VtColor, default: Color) -> Color {
        match color {
            VtColor::Default => default,
            VtColor::Idx(i) => self.resolve_idx(i),
            VtColor::Rgb(r, g, b) => Color::srgb_u8(r, g, b),
        }
    }

    pub(crate) fn resolve_idx(&self, idx: u8) -> Color {
        match idx {
            0..=15 => self.ansi[idx as usize],
            16..=231 => {
                let i = idx - 16;
                let r = i / 36;
                let g = (i / 6) % 6;
                let b = i % 6;
                let level = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
                Color::srgb_u8(level(r), level(g), level(b))
            }
            232..=255 => {
                let v = 8 + (idx - 232) * 10;
                Color::srgb_u8(v, v, v)
            }
        }
    }
}

/// 终端回调：记录窗口标题、OSC 52 剪贴板请求，并回复终端查询（DSR/DA/窗口大小等）
#[derive(Default)]
pub struct TermCallbacks {
    pub title: Option<String>,
    pub pending_clipboard: Option<String>,
    /// 需要写回 PTY/SSH 的终端查询应答（由 UI 线程取出并发送）
    pub pending_input: Vec<u8>,
}

impl TermCallbacks {
    fn reply(&mut self, bytes: &str) {
        self.pending_input.extend_from_slice(bytes.as_bytes());
    }
}

impl Callbacks for TermCallbacks {
    fn set_window_title(&mut self, _: &mut Screen, title: &[u8]) {
        self.title = Some(String::from_utf8_lossy(title).into_owned());
    }

    fn copy_to_clipboard(&mut self, _: &mut Screen, _ty: &[u8], data: &[u8]) {
        use base64::Engine;
        if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) {
            self.pending_clipboard = Some(String::from_utf8_lossy(&bytes).into_owned());
        }
    }

    fn unhandled_escape(&mut self, _: &mut Screen, _i1: Option<u8>, _i2: Option<u8>, b: u8) {
        // DECID: ESC Z -> 上报 VT100 标识
        if b == b'Z' {
            self.reply("\x1b[?1;2c");
        }
    }

    fn unhandled_csi(
        &mut self,
        screen: &mut Screen,
        i1: Option<u8>,
        i2: Option<u8>,
        params: &[&[u16]],
        c: char,
    ) {
        let first = params.first().and_then(|p| p.first().copied()).unwrap_or(0);
        match (i1, i2, c) {
            // DSR: CSI 5 n / CSI 6 n
            (None, None, 'n') => match first {
                5 => self.reply("\x1b[0n"),
                6 => {
                    let (row, col) = screen.cursor_position();
                    self.reply(&format!("\x1b[{};{}R", row + 1, col + 1));
                }
                _ => {}
            },
            // DA1: CSI c / CSI 0 c
            (None, None, 'c') => {
                if params.is_empty() || first == 0 {
                    self.reply("\x1b[?1;2c");
                }
            }
            // DA2: CSI > c
            (Some(b'>'), None, 'c') => {
                self.reply("\x1b[>0;276;0c");
            }
            // XTVERSION: CSI > q
            (Some(b'>'), None, 'q') => {
                self.reply("\x1bP>|termax 0.1.5 (rune)\x1b\\");
            }
            // 窗口操作：CSI 18 t（字符尺寸）/ CSI 14 t（像素尺寸）
            (None, None, 't') => match first {
                18 => {
                    let (rows, cols) = screen.size();
                    self.reply(&format!("\x1b[8;{rows};{cols}t"));
                }
                14 => {
                    let (rows, cols) = screen.size();
                    // 像素尺寸按 8x16 估算
                    self.reply(&format!("\x1b[4;{};{}t", rows * 16, cols * 8));
                }
                _ => {}
            },
            // DECRQM: CSI ? Ps $ p
            (Some(b'?'), Some(b'$'), 'p') => {
                let val = match first {
                    1 | 7 | 12 | 25 | 1000 | 1002 | 1003 | 1005 | 1006 | 1049 | 2004 => 2,
                    _ => 0,
                };
                self.reply(&format!("\x1b[?{first};{val}$y"));
            }
            _ => {}
        }
    }

    fn unhandled_osc(&mut self, _: &mut Screen, params: &[&[u8]]) {
        // 颜色查询：OSC 10/11/12 ... ? ST -> 返回 Termax 配色
        if params.len() >= 2 && params[1] == b"?" {
            let rgb = match params[0] {
                b"10" => "bfbf/bfbf/bfbf",
                b"11" => "2021/2021/2222",
                b"12" => "2f81/f7f7/f7f7",
                _ => return,
            };
            let code = String::from_utf8_lossy(params[0]);
            self.reply(&format!("\x1b]{code};rgb:{rgb}\x1b\\"));
        }
    }
}

pub(crate) struct CachedRow {
    pub(crate) hash: u64,
    pub(crate) cols: u16,
    pub(crate) row: Rc<GridRow>,
}

/// 终端选区：起止位置均为当前显示屏幕坐标（已包含回滚偏移）
#[derive(Clone, Copy, Debug)]
pub struct Selection {
    pub start: (u16, u16), // (row, col)
    pub end: (u16, u16),
}

impl Selection {
    pub(crate) fn normalized(&self) -> ((u16, u16), (u16, u16)) {
        if self.start <= self.end {
            (self.start, self.end)
        } else {
            (self.end, self.start)
        }
    }

    pub(crate) fn contains(&self, row: u16, col: u16) -> bool {
        let (s, e) = self.normalized();
        if row < s.0 || row > e.0 {
            return false;
        }
        if s.0 == e.0 {
            return col >= s.1 && col <= e.1;
        }
        if row == s.0 {
            return col >= s.1;
        }
        if row == e.0 {
            return col <= e.1;
        }
        true
    }
}

/// 终端核心状态（被后台输出线程和 UI 共享；必须保持 `Send`，行缓存不放在这里）
pub struct TermCore {
    pub(crate) parser: Parser<TermCallbacks>,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
    pub(crate) scroll_offset: usize,
    pub(crate) scrollback_lines: usize,
    pub(crate) selection: Option<Selection>,
    pub revision: u64,
    pub(crate) last_title: String,
}

impl TermCore {
    pub fn new(rows: u16, cols: u16) -> Self {
        Self::new_with_scrollback(rows, cols, SCROLLBACK_LINES)
    }

    /// 按设置的回滚行数创建终端核心
    pub fn new_with_scrollback(rows: u16, cols: u16, scrollback_lines: usize) -> Self {
        let scrollback_lines = scrollback_lines.clamp(500, 50_000);
        Self {
            parser: Parser::new_with_callbacks(
                rows,
                cols,
                scrollback_lines,
                TermCallbacks::default(),
            ),
            cols,
            rows,
            scroll_offset: 0,
            scrollback_lines,
            selection: None,
            revision: 0,
            last_title: String::new(),
        }
    }

    /// 写入终端输出字节
    pub fn process(&mut self, bytes: &[u8]) {
        self.parser.process(bytes);
        self.revision = self.revision.wrapping_add(1);
    }

    /// 调整终端行列数（同时同步 vt100 网格与本地缓存）
    pub fn resize(&mut self, rows: u16, cols: u16) {
        let rows = rows.max(1);
        let cols = cols.max(1);
        if rows == self.rows && cols == self.cols {
            return;
        }
        self.rows = rows;
        self.cols = cols;
        self.parser.screen_mut().set_size(rows, cols);
        self.parser.screen_mut().set_scrollback(0);
        self.scroll_offset = 0;
        self.selection = None;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn size(&self) -> (u16, u16) {
        (self.rows, self.cols)
    }

    pub fn scrollback(&self) -> usize {
        self.scroll_offset
    }

    /// 当前终端实际可回滚的最大行数（探测后恢复当前偏移）
    pub fn scrollback_max(&mut self) -> usize {
        let saved = self.scroll_offset;
        self.parser.screen_mut().set_scrollback(usize::MAX);
        let max = self.parser.screen().scrollback();
        self.parser.screen_mut().set_scrollback(saved);
        max
    }

    pub fn scroll(&mut self, delta_lines: i32) {
        let target = if delta_lines >= 0 {
            self.scroll_offset.saturating_add(delta_lines as usize)
        } else {
            self.scroll_offset.saturating_sub((-delta_lines) as usize)
        };
        self.scroll_to(target);
    }

    /// 直接设置回滚偏移（供滚动条拖拽使用），由 vt100 钳制到实际历史长度
    pub fn scroll_to(&mut self, offset: usize) {
        self.parser.screen_mut().set_scrollback(offset);
        self.scroll_offset = self.parser.screen().scrollback();
        self.selection = None;
    }

    pub fn scroll_to_bottom(&mut self) {
        if self.scroll_offset != 0 {
            self.scroll_offset = 0;
            self.parser.screen_mut().set_scrollback(0);
        }
    }

    pub fn set_selection(&mut self, selection: Option<Selection>) {
        self.selection = selection;
    }

    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }

    /// 读取当前选区对应的纯文本
    /// 全选当前屏幕（含可见区域所有行列）
    pub fn select_all(&mut self) {
        let end_row = self.rows.saturating_sub(1);
        let end_col = self.cols.saturating_sub(1);
        self.selection = Some(Selection {
            start: (0, 0),
            end: (end_row, end_col),
        });
    }

    /// 清屏并清空回滚历史（对应 xterm.js 的 term.clear()）
    pub fn clear(&mut self) {
        let callbacks = std::mem::take(self.parser.callbacks_mut());
        self.parser =
            Parser::new_with_callbacks(self.rows, self.cols, self.scrollback_lines, callbacks);
        self.scroll_offset = 0;
        self.selection = None;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn selected_text(&mut self) -> String {
        let Some(sel) = self.selection else {
            return String::new();
        };
        let (s, e) = sel.normalized();
        let cols = self.cols;
        let screen = self.parser.screen();
        let mut out = String::new();
        for row in s.0..=e.0 {
            let c0 = if row == s.0 { s.1 } else { 0 };
            let c1 = if row == e.0 {
                e.1
            } else {
                cols.saturating_sub(1)
            };
            let mut line = String::new();
            for col in c0..=c1 {
                if let Some(cell) = screen.cell(row, col) {
                    if cell.is_wide_continuation() {
                        continue;
                    }
                    let text = cell.contents();
                    if text.is_empty() {
                        line.push(' ');
                    } else {
                        line.push_str(text);
                    }
                }
            }
            out.push_str(line.trim_end());
            if row != e.0 {
                out.push('\n');
            }
        }
        out
    }

    pub fn title(&self) -> String {
        self.parser
            .callbacks()
            .title
            .clone()
            .unwrap_or_else(|| String::from("终端"))
    }

    pub fn take_title_change(&mut self) -> Option<String> {
        let title = self.title();
        if title != self.last_title {
            self.last_title = title.clone();
            Some(title)
        } else {
            None
        }
    }

    pub fn take_clipboard_request(&mut self) -> Option<String> {
        self.parser.callbacks_mut().pending_clipboard.take()
    }

    /// 取出终端查询应答字节（DSR / DA / 颜色查询等）
    pub fn take_pending_input(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.parser.callbacks_mut().pending_input)
    }

    /// 括号粘贴模式
    pub fn bracketed_paste(&self) -> bool {
        self.parser.screen().bracketed_paste()
    }

    /// 鼠标上报模式（供后续实现鼠标事件编码）
    pub fn mouse_mode(&self) -> MouseProtocolMode {
        self.parser.screen().mouse_protocol_mode()
    }

    pub fn mouse_sgr(&self) -> bool {
        matches!(
            self.parser.screen().mouse_protocol_encoding(),
            vt100::MouseProtocolEncoding::Sgr
        )
    }

    /// 在指定单元格查找 URL（用于 Ctrl+Click 打开超链接）
    pub fn url_at(&self, row: u16, col: u16) -> Option<String> {
        let cols = self.cols;
        let screen = self.parser.screen();
        let mut line = String::with_capacity(cols as usize);
        for c in 0..cols {
            if let Some(cell) = screen.cell(row, c) {
                let text = cell.contents();
                if let Some(ch) = text.chars().next() {
                    line.push(if cell.is_wide_continuation() { ' ' } else { ch });
                } else {
                    line.push(' ');
                }
            } else {
                line.push(' ');
            }
        }
        let lower = line.to_ascii_lowercase();
        for scheme in ["https://", "http://"] {
            let mut search_from = 0;
            while let Some(pos) = lower[search_from..].find(scheme) {
                let start = search_from + pos;
                let rest = &line[start..];
                let end_rel = rest
                    .find(|ch: char| {
                        ch.is_whitespace()
                            || matches!(ch, '"' | '\'' | '<' | '>' | '`' | ')' | ']' | '}')
                    })
                    .unwrap_or(rest.len());
                let mut url = &rest[..end_rel];
                // 去掉末尾常见标点
                while url.ends_with(['.', ',', ';', ':', '!', '?']) {
                    url = &url[..url.len() - 1];
                }
                // 按字符列映射（line 每列一个 char）
                let start_col = line[..start].chars().count() as u16;
                let end_col = start_col + url.chars().count().saturating_sub(1) as u16;
                if col >= start_col && col <= end_col {
                    return Some(url.to_string());
                }
                search_from = start + scheme.len();
            }
        }
        None
    }

    /// 在回滚缓冲区 + 当前屏幕中搜索文本；找到后选中并滚动到对应位置
    pub fn search(&mut self, query: &str, forward: bool) -> bool {
        let q = query.to_lowercase();
        if q.is_empty() {
            return false;
        }
        let saved = self.scroll_offset;
        let mut max = saved;
        loop {
            self.parser.screen_mut().set_scrollback(max + 1);
            let got = self.parser.screen().scrollback();
            if got == max {
                break;
            }
            max = got;
        }
        let rows = self.rows;
        let cols = self.cols;
        let total = max + 1;
        let order: Vec<usize> = if forward {
            (1..=total).map(|k| (saved + k) % total).collect()
        } else {
            (1..=total).map(|k| (saved + total - k) % total).collect()
        };
        for offset in order {
            self.parser.screen_mut().set_scrollback(offset);
            let screen = self.parser.screen();
            for row in 0..rows {
                let mut line = String::with_capacity(cols as usize);
                for c in 0..cols {
                    if let Some(cell) = screen.cell(row, c) {
                        if cell.is_wide_continuation() {
                            line.push(' ');
                            continue;
                        }
                        if let Some(ch) = cell.contents().chars().next() {
                            line.push(ch);
                        } else {
                            line.push(' ');
                        }
                    } else {
                        line.push(' ');
                    }
                }
                let lower = line.to_lowercase();
                if let Some(byte_pos) = lower.find(&q) {
                    let char_start = line[..byte_pos].chars().count() as u16;
                    let char_len = query.chars().count() as u16;
                    let end = (char_start + char_len.saturating_sub(1)).min(cols.saturating_sub(1));
                    self.scroll_offset = offset;
                    self.selection = Some(Selection {
                        start: (row, char_start),
                        end: (row, end),
                    });
                    return true;
                }
            }
        }
        self.parser.screen_mut().set_scrollback(saved);
        false
    }

    pub fn application_cursor(&self) -> bool {
        self.parser.screen().application_cursor()
    }

    /// 当前光标位置（col, row）与是否可见
    pub fn cursor(&self) -> ((u16, u16), bool) {
        let screen = self.parser.screen();
        let (row, col) = screen.cursor_position();
        ((col, row), !screen.hide_cursor())
    }
}
