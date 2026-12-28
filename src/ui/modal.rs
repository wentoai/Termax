//! 模态窗口共享外壳：拖拽标题栏、八方向缩放手柄与移动端适配。

use super::*;

// ── 模态窗口拖拽 / 缩放（对齐原版 SettingsDialog / ConnectionManager / CredentialManager） ──

/// 给模态窗口标题栏附加拖拽移动能力
pub fn modal_drag_header(kind: ModalKind, header: El) -> El {
    header
        .key(format!("modal-header-{}", kind.key_prefix()))
        .hit()
        .cursor(Cursor::Grab)
        .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| {
            let vw = s.viewport_w.max(320.0);
            let vh = s.viewport_h.max(320.0);
            let frame = *s.modal_frame(kind);
            match d.phase {
                Phase::Down => {
                    let (ox, oy) = frame.clamped_origin(vw, vh);
                    d.data_xy = [ox, oy];
                }
                Phase::Move | Phase::Up => {
                    if d.cancelled() {
                        return;
                    }
                    let [sx, sy] = d.data_xy;
                    let max_x = (vw - frame.w).max(0.0);
                    let max_y = (vh - frame.h).max(0.0);
                    let nx = (sx + d.dx).clamp(0.0, max_x);
                    let ny = (sy + d.dy).clamp(0.0, max_y);
                    let f = s.modal_frame_mut(kind);
                    f.left = Some(nx);
                    f.top = Some(ny);
                    tx.instant();
                }
            }
        })
}

pub(crate) fn modal_resize_handle(kind: ModalKind, dir: &'static str, _c: &UiColors) -> El {
    let (cursor, left, top, right, bottom, w, h) = match dir {
        "n" => (
            Cursor::ResizeNs,
            Some(0.0),
            Some(0.0),
            Some(0.0),
            None,
            None,
            Some(4.0),
        ),
        "s" => (
            Cursor::ResizeNs,
            Some(0.0),
            None,
            Some(0.0),
            Some(0.0),
            None,
            Some(4.0),
        ),
        "e" => (
            Cursor::ResizeEw,
            None,
            Some(0.0),
            Some(0.0),
            Some(0.0),
            Some(4.0),
            None,
        ),
        "w" => (
            Cursor::ResizeEw,
            Some(0.0),
            Some(0.0),
            None,
            Some(0.0),
            Some(4.0),
            None,
        ),
        "ne" => (
            Cursor::ResizeNesw,
            None,
            Some(0.0),
            Some(0.0),
            None,
            Some(8.0),
            Some(8.0),
        ),
        "nw" => (
            Cursor::ResizeNwse,
            Some(0.0),
            Some(0.0),
            None,
            None,
            Some(8.0),
            Some(8.0),
        ),
        "se" => (
            Cursor::ResizeNwse,
            None,
            None,
            Some(0.0),
            Some(0.0),
            Some(8.0),
            Some(8.0),
        ),
        _ => (
            Cursor::ResizeNesw,
            Some(0.0),
            None,
            None,
            Some(0.0),
            Some(8.0),
            Some(8.0),
        ),
    };
    let mut handle = el()
        .key(format!("modal-resize-{}-{dir}", kind.key_prefix()))
        .pin(left, top, right, bottom)
        .hit()
        .cursor(cursor)
        .fill(Color::TRANSPARENT)
        .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| {
            let vw = s.viewport_w.max(320.0);
            let vh = s.viewport_h.max(320.0);
            let (min_w, min_h) = kind.min_size();
            let rect = if d.phase == Phase::Down {
                let f = *s.modal_frame(kind);
                let (ox, oy) = f.clamped_origin(vw, vh);
                let r = [ox, oy, f.w, f.h];
                d.data_rect = r;
                r
            } else {
                d.data_rect
            };
            if matches!(d.phase, Phase::Move | Phase::Up) {
                if d.cancelled() {
                    return;
                }
                let [sx, sy, sw, sh] = rect;
                let mut nx = sx;
                let mut ny = sy;
                let mut nw = sw;
                let mut nh = sh;
                if dir.contains('e') {
                    nw = (sw + d.dx).max(min_w);
                }
                if dir.contains('s') {
                    nh = (sh + d.dy).max(min_h);
                }
                if dir.contains('w') {
                    nw = (sw - d.dx).max(min_w);
                    nx = sx + (sw - nw);
                }
                if dir.contains('n') {
                    nh = (sh - d.dy).max(min_h);
                    ny = sy + (sh - nh);
                }
                let f = s.modal_frame_mut(kind);
                f.left = Some(nx);
                f.top = Some(ny);
                f.w = (nw + nx).min(vw).max(nx + min_w) - nx;
                f.h = (nh + ny).min(vh).max(ny + min_h) - ny;
                tx.instant();
            }
        });
    if let Some(w) = w {
        handle = handle.w(w);
    }
    if let Some(h) = h {
        handle = handle.h(h);
    }
    handle
}

/// 模态窗口外壳：桌面端支持拖拽定位与 8 方向缩放，移动端保持居中固定尺寸
pub fn modal_shell(
    s: &State,
    c: &UiColors,
    kind: ModalKind,
    overlay_key: &'static str,
    dialog: El,
    mobile_w: f32,
    mobile_h: f32,
) -> El {
    let overlay = el()
        .key(overlay_key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(c.bg_overlay);
    if s.mobile {
        return overlay.center().child(dialog.w(mobile_w).h(mobile_h));
    }
    let frame = *s.modal_frame(kind);
    let vw = s.viewport_w.max(320.0);
    let vh = s.viewport_h.max(320.0);
    let (ox, oy) = frame.clamped_origin(vw, vh);
    let mut dialog = dialog.w(frame.w).h(frame.h).absolute(ox, oy);
    for dir in ["n", "s", "e", "w", "ne", "nw", "se", "sw"] {
        dialog = dialog.child(modal_resize_handle(kind, dir, c));
    }
    overlay.child(dialog)
}
