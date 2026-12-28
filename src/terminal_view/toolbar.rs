//! 终端悬浮工具栏与搜索栏视图。

use super::*;

pub(crate) fn toolbar_btn(
    key: &'static str,
    glyph: &'static rune::Icon,
    tip: String,
    active: bool,
    c: &UiColors,
) -> El {
    el().key(key)
        .role("button")
        .label(tip)
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .size(tokens::CONTROL_ICON, tokens::CONTROL_ICON)
        .center()
        .radius(tokens::RADIUS_MD)
        .fill(if active {
            c.bg_active
        } else {
            Color::TRANSPARENT
        })
        .hover_fill(c.bg_hover)
        .press_fill(c.bg_active)
        .child(icon(glyph, tokens::ICON_DEFAULT).color(if active {
            c.accent
        } else {
            c.text_tertiary
        }))
}

pub(crate) fn toolbar_small_btn(
    key: &'static str,
    glyph: &'static rune::Icon,
    tip: String,
    c: &UiColors,
) -> El {
    el().key(key)
        .role("button")
        .label(tip)
        .focusable(true)
        .press_on_return()
        .focus_on_press()
        .no_focus_ring()
        .cursor(Cursor::Pointer)
        .size(tokens::CONTROL_SM, tokens::CONTROL_SM)
        .center()
        .radius(tokens::RADIUS_MD)
        .fill(Color::TRANSPARENT)
        .hover_fill(c.bg_hover)
        .press_fill(c.bg_active)
        .child(icon(glyph, tokens::ICON_SM).color(c.text_tertiary))
}

pub(crate) fn render_toolbar(s: &State, c: &UiColors) -> El {
    let panel_shadow = Color::BLACK.alpha(tokens::shadow::TOOLBAR_ALPHA);
    let mut row_panel = row()
        .gap(tokens::SPACE_0_5)
        .padding(tokens::SPACE_0_5)
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .radius(tokens::RADIUS_MD)
        .shadow(
            tokens::shadow::TOOLBAR_Y,
            tokens::shadow::TOOLBAR_BLUR,
            panel_shadow,
        )
        .child(
            toolbar_btn(
                "tb-copy",
                &icons::COPY_LINEAR,
                s.tr("terminal.copy").to_string(),
                false,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| copy_selection(s, tx)),
        )
        .child(
            toolbar_btn(
                "tb-paste",
                &icons::CLIPBOARD_LINEAR,
                s.tr("terminal.paste").to_string(),
                false,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| paste_from_clipboard(s, tx)),
        )
        .child(
            toolbar_btn(
                "tb-select-all",
                &icons::CHECK_SQUARE_LINEAR,
                s.tr("terminal.selectAll").to_string(),
                false,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| select_all_terminal(s, tx)),
        )
        .child(
            toolbar_btn(
                "tb-clear",
                &icons::ERASER_LINEAR,
                s.tr("terminal.clear").to_string(),
                false,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| clear_terminal(s, tx)),
        )
        .child(
            toolbar_btn(
                "tb-search",
                &icons::MAGNIFIER_LINEAR,
                s.tr("terminal.search").to_string(),
                s.search_open,
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| s.toggle_search(tx)),
        );
    if let Some(id) = s.active_tab().map(|t| t.id.clone()) {
        row_panel = row_panel.child(
            toolbar_btn(
                "tb-reconnect",
                &icons::REFRESH_LINEAR,
                s.tr("titleBar.reconnect").to_string(),
                false,
                c,
            )
            .on_press(move |s: &mut State, tx: &mut Tx| s.reconnect_tab(&id, tx)),
        );
    }
    let pin_tip = if s.toolbar_pinned {
        s.tr("terminal.unpin")
    } else {
        s.tr("terminal.pin")
    };
    let pin_icon = if s.toolbar_pinned {
        &icons::PIN_BOLD
    } else {
        &icons::PIN_LINEAR
    };
    row_panel = row_panel.child(
        toolbar_btn("tb-pin", pin_icon, pin_tip.to_string(), s.toolbar_pinned, c).on_press(
            |s: &mut State, tx: &mut Tx| {
                s.toolbar_pinned = !s.toolbar_pinned;
                tx.instant();
            },
        ),
    );
    let mut panel = col()
        .key("term-toolbar-panel")
        .w(tokens::TERMINAL_TOOLBAR_W)
        .items_end()
        .gap(tokens::SPACE_1)
        .child(row_panel);
    if s.search_open {
        panel = panel.child(render_search_bar(s, c));
    }
    panel
}

pub(crate) fn render_search_bar(s: &State, c: &UiColors) -> El {
    let field = single_line(&s.search_text, tokens::text_sm())
        .key("terminal-search-input")
        .label(s.tr("terminal.search"))
        .placeholder(s.tr("terminal.searchPlaceholder"), c.text_tertiary)
        .color(c.text)
        .single_line()
        .autofocus()
        .grow(1.0)
        .min_w(0.0)
        .h(24.0)
        .px(tokens::SPACE_1)
        .fill(Color::TRANSPARENT)
        .border(0.0, Color::TRANSPARENT)
        .on_edit(|s: &mut State| &mut s.search_text)
        .on_submit(|s: &mut State, tx: &mut Tx| s.search_terminal(true, tx));
    row()
        .key("terminal-search-bar")
        .w_full()
        .px(tokens::SPACE_2)
        .py(tokens::SPACE_1)
        .gap(tokens::SPACE_1)
        .items_center()
        .fill(c.bg_elevated)
        .border(tokens::HAIRLINE, c.border)
        .radius(tokens::RADIUS_MD)
        .child(field)
        .child(
            toolbar_small_btn(
                "search-prev",
                &icons::ALT_ARROW_UP_LINEAR,
                s.tr("terminal.search").to_string(),
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.search_terminal(false, tx);
            }),
        )
        .child(
            toolbar_small_btn(
                "search-next",
                &icons::ALT_ARROW_DOWN_LINEAR,
                s.tr("terminal.search").to_string(),
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.search_terminal(true, tx);
            }),
        )
        .child(
            toolbar_small_btn(
                "search-close",
                &icons::CLOSE_CIRCLE_LINEAR,
                s.tr("common.close").to_string(),
                c,
            )
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.toggle_search(tx);
            }),
        )
}
