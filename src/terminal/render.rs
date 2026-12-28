//! 终端网格渲染器 `TermRenderer`：缓存 vt100 行并转换为 Rune `GridRow`。

use super::*;

/// UI 侧的终端渲染缓存：持有 `Rc<GridRow>` 行缓存（保持非 Send，只在 UI 线程使用）
#[derive(Default)]
pub struct TermRenderer {
    cache: Vec<Option<CachedRow>>,
    cols: u16,
    rows: u16,
}

impl TermRenderer {
    /// 把 `core` 的当前可见屏幕渲染为 Rune `GridRow` 列表（原地更新行缓存）
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        core: &mut TermCore,
        palette: &TermPalette,
        focused: bool,
        font_size: f32,
        line_height: f32,
        cell_w: f32,
        cursor_style: &str,
        cursor_visible: bool,
    ) -> Vec<Rc<GridRow>> {
        // 应用回滚偏移，并读取 vt100 钳制后的真实偏移
        core.parser.screen_mut().set_scrollback(core.scroll_offset);
        core.scroll_offset = core.parser.screen().scrollback();

        let cols = core.cols;
        let rows = core.rows;
        if self.cols != cols || self.rows != rows {
            self.cache.clear();
            self.cols = cols;
            self.rows = rows;
        }
        if self.cache.len() != rows as usize {
            self.cache.resize_with(rows as usize, || None);
        }

        let (cursor, cursor_shown) = core.cursor();
        let cursor_cell = if cursor_shown && focused && cursor_visible && core.scroll_offset == 0 {
            Some(cursor)
        } else {
            None
        };
        let block_cursor = cursor_style != "bar" && cursor_style != "underline";

        let base_style = TextStyle::new(font_size, 400.0).mono().lh(line_height);
        let bold_style = TextStyle {
            weight: 700.0,
            ..base_style
        };
        let italic_style = TextStyle { ..base_style }.italic();
        let bold_italic_style = TextStyle {
            weight: 700.0,
            ..base_style
        }
        .italic();

        let mut out = Vec::with_capacity(rows as usize);

        for row_idx in 0..rows {
            let screen = core.parser.screen();
            let wrapped = screen.row_wrapped(row_idx);

            let mut line = String::with_capacity(cols as usize);
            let mut spans: Vec<Span> = Vec::new();
            let mut fills: Vec<(u16, u16, Color)> = Vec::new();
            let mut pinned: Vec<(u16, u16, String, TextStyle, Color)> = Vec::new();

            let mut fill_start: u16 = 0;
            let mut fill_color: Option<Color> = None;
            let mut span_open: Option<(usize, SpanKey)> = None;

            // 行内容哈希：直接对原始屏幕单元格状态哈希，保证任何可见变化都会失效缓存
            let mut hasher = DefaultHasher::new();
            palette.version.hash(&mut hasher);
            cols.hash(&mut hasher);
            row_idx.hash(&mut hasher);
            wrapped.hash(&mut hasher);
            cursor_cell.hash(&mut hasher);
            focused.hash(&mut hasher);
            cursor_style.hash(&mut hasher);
            cursor_visible.hash(&mut hasher);
            core.selection.map(|s| s.normalized()).hash(&mut hasher);

            for col in 0..cols {
                let (content, is_wide, is_cont, fg, bg, bold, dim, italic, underline, inverse) =
                    if let Some(c) = screen.cell(row_idx, col) {
                        (
                            c.contents().to_string(),
                            c.is_wide(),
                            c.is_wide_continuation(),
                            c.fgcolor(),
                            c.bgcolor(),
                            c.bold(),
                            c.dim(),
                            c.italic(),
                            c.underline(),
                            c.inverse(),
                        )
                    } else {
                        (
                            String::new(),
                            false,
                            false,
                            VtColor::Default,
                            VtColor::Default,
                            false,
                            false,
                            false,
                            false,
                            false,
                        )
                    };

                let is_cursor = cursor_cell == Some((col, row_idx));
                let is_block_cursor = is_cursor && block_cursor;
                let is_selected = core
                    .selection
                    .map(|s| s.contains(row_idx, col))
                    .unwrap_or(false);

                // 解析前景/背景色
                let mut fg_c = palette.resolve(fg, palette.fg);
                let mut bg_c = palette.resolve(bg, palette.bg);
                if bold
                    && let VtColor::Idx(i) = fg
                    && i < 8
                {
                    fg_c = palette.ansi[(i + 8) as usize];
                }
                if dim {
                    fg_c = fg_c.alpha(0.6);
                }
                if inverse {
                    std::mem::swap(&mut fg_c, &mut bg_c);
                }
                if is_selected {
                    bg_c = palette.selection;
                }
                if is_block_cursor {
                    fg_c = palette.bg;
                    bg_c = palette.cursor;
                }

                // 哈希本单元格原始状态（含解析后的颜色和选区/光标影响）
                (
                    content.as_str(),
                    is_wide,
                    is_cont,
                    fg_c,
                    bg_c,
                    bold,
                    dim,
                    italic,
                    underline,
                    inverse,
                    is_block_cursor,
                    is_selected,
                )
                    .hash(&mut hasher);

                // 背景填充合并
                let want_fill = if bg_c == palette.bg && !is_block_cursor && !is_selected {
                    None
                } else {
                    Some(bg_c)
                };
                if want_fill != fill_color {
                    if let Some(prev) = fill_color
                        && prev != palette.bg
                        && col > fill_start
                    {
                        fills.push((fill_start, col, prev));
                    }
                    fill_start = col;
                    fill_color = want_fill;
                }

                let ch_count = content.chars().count();
                let single_narrow = !is_wide
                    && !is_cont
                    && ch_count == 1
                    && content
                        .chars()
                        .next()
                        .and_then(UnicodeWidthChar::width)
                        .is_some_and(|w| w == 1);
                let width: u16 = if is_wide { 2 } else { 1 };

                let key = SpanKey {
                    color: fg_c,
                    bold,
                    italic,
                    underline,
                    dim,
                };
                let is_default = !bold && !italic && !underline && !dim && fg_c == palette.fg;

                if is_cont {
                    line.push(' ');
                    close_span(&mut spans, &mut span_open, line.len());
                } else if single_narrow {
                    let start = line.len();
                    line.push(content.chars().next().unwrap_or(' '));
                    if is_default {
                        close_span(&mut spans, &mut span_open, start);
                    } else {
                        match &mut span_open {
                            Some((_, k)) if *k == key => {}
                            _ => {
                                close_span(&mut spans, &mut span_open, start);
                                span_open = Some((start, key));
                            }
                        }
                    }
                } else if ch_count > 0 {
                    // 宽字符 / 组合字符：钉在指定列上，行内留空格占位
                    line.push(' ');
                    close_span(&mut spans, &mut span_open, line.len());
                    let style = if bold && italic {
                        bold_italic_style
                    } else if bold {
                        bold_style
                    } else if italic {
                        italic_style
                    } else {
                        base_style
                    };
                    pinned.push((col, width, content, style, fg_c));
                } else {
                    line.push(' ');
                    close_span(&mut spans, &mut span_open, line.len());
                }
            }
            close_span(&mut spans, &mut span_open, line.len());
            if let Some(prev) = fill_color
                && prev != palette.bg
                && cols > fill_start
            {
                fills.push((fill_start, cols, prev));
            }

            let row_hash = hasher.finish();

            if let Some(Some(cached)) = self.cache.get(row_idx as usize)
                && cached.hash == row_hash
                && cached.cols == cols
            {
                out.push(Rc::clone(&cached.row));
                continue;
            }

            let mut grid_row = GridRow::new(line, spans, base_style)
                .color(palette.fg)
                .byte_order(true)
                .wraps(wrapped);
            for (col, width, text, style, color) in pinned {
                grid_row = grid_row.cell(col, width, text, style, color);
            }
            for (start, end, color) in fills {
                grid_row = grid_row.fill(start, end, color);
            }
            // 非方块光标（bar / underline）：用矢量 Shape 叠在行上
            if let Some((ccol, crow)) = cursor_cell
                && crow == row_idx
                && !block_cursor
            {
                let x = f32::from(ccol) * cell_w;
                let shape = if cursor_style == "underline" {
                    let y = line_height - 1.5;
                    rune::Shape::new().stroke([[x, y], [x + cell_w, y]], 1.5, palette.cursor)
                } else {
                    let x0 = x + 1.0;
                    rune::Shape::new().stroke(
                        [[x0, 0.5], [x0, line_height - 0.5]],
                        2.0,
                        palette.cursor,
                    )
                };
                grid_row = grid_row.shape(shape);
            }

            let rc = Rc::new(grid_row);
            if let Some(slot) = self.cache.get_mut(row_idx as usize) {
                *slot = Some(CachedRow {
                    hash: row_hash,
                    cols,
                    row: Rc::clone(&rc),
                });
            }
            out.push(rc);
        }

        out
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SpanKey {
    color: Color,
    bold: bool,
    italic: bool,
    underline: bool,
    dim: bool,
}

pub(crate) fn close_span(
    spans: &mut Vec<Span>,
    open: &mut Option<(usize, SpanKey)>,
    end_byte: usize,
) {
    if let Some((start, key)) = open.take()
        && end_byte > start
    {
        let mut sp = Span::new(start, end_byte).color(key.color);
        if key.bold {
            sp = sp.weight(700.0);
        }
        if key.italic {
            sp = sp.italic();
        }
        if key.underline {
            sp = sp.underline(key.color);
        }
        spans.push(sp);
    }
}
