//! 向导绘制：背景、按钮、复选框与各页面

use super::*;

pub(super) unsafe fn fill_rect(hdc: HDC, x: i32, y: i32, w: i32, h: i32, color: u32) {
    let brush = CreateSolidBrush(color);
    let rc = RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    };
    FillRect(hdc, &rc, brush);
    DeleteObject(brush as _);
}

pub(super) unsafe fn round_rect(
    hdc: HDC,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    radius: i32,
    fill: u32,
    border: Option<u32>,
) {
    let brush = CreateSolidBrush(fill);
    let pen = match border {
        Some(color) => CreatePen(PS_SOLID, 1, color),
        None => CreatePen(PS_SOLID, 1, fill),
    };
    let old_brush = SelectObject(hdc, brush as _);
    let old_pen = SelectObject(hdc, pen as _);
    RoundRect(hdc, x, y, x + w, y + h, radius * 2, radius * 2);
    SelectObject(hdc, old_brush);
    SelectObject(hdc, old_pen);
    DeleteObject(brush as _);
    DeleteObject(pen as _);
}

pub(super) unsafe fn draw_text(
    hdc: HDC,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    font: HFONT,
    color: u32,
    flags: u32,
) {
    let old = SelectObject(hdc, font as _);
    SetTextColor(hdc, color);
    SetBkMode(hdc, 1); // TRANSPARENT
    let wide = to_wide(text);
    let mut rc = RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    };
    DrawTextW(hdc, wide.as_ptr(), -1, &mut rc, flags);
    SelectObject(hdc, old);
}

pub(super) unsafe fn draw_button(
    hdc: HDC,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    primary: bool,
    hovered: bool,
    font: HFONT,
) {
    let (fill, border, text_color) = if primary {
        (
            if hovered { C_ACCENT_HOVER } else { C_ACCENT },
            C_ACCENT,
            rgb(255, 255, 255),
        )
    } else {
        (
            if hovered {
                rgb(47, 50, 54)
            } else {
                rgb(38, 40, 43)
            },
            C_BORDER,
            C_TEXT,
        )
    };
    round_rect(hdc, x, y, w, h, 7, fill, Some(border));
    draw_text(
        hdc,
        label,
        x,
        y,
        w,
        h,
        font,
        text_color,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
}

pub(super) unsafe fn draw_checkbox(
    hdc: HDC,
    x: i32,
    y: i32,
    label: &str,
    checked: bool,
    hovered: bool,
    fonts: &Fonts,
) {
    let (fill, border) = if checked {
        (C_ACCENT, C_ACCENT)
    } else if hovered {
        (rgb(42, 45, 49), rgb(92, 96, 102))
    } else {
        (rgb(32, 34, 37), C_BORDER)
    };
    round_rect(hdc, x, y, 18, 18, 4, fill, Some(border));
    if checked {
        // 用两条线段绘制勾选标记，避免字体回退导致高分屏下发虚
        let pen = CreatePen(PS_SOLID, 2, rgb(255, 255, 255));
        let old_pen = SelectObject(hdc, pen as _);
        MoveToEx(hdc, x + 4, y + 9, null_mut());
        LineTo(hdc, x + 8, y + 13);
        LineTo(hdc, x + 14, y + 5);
        SelectObject(hdc, old_pen);
        DeleteObject(pen as _);
    }
    draw_text(
        hdc,
        label,
        x + 28,
        y - 2,
        360,
        22,
        fonts.body,
        C_TEXT,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
}

pub(super) unsafe fn paint(_hwnd: HWND, hdc: HDC) {
    WIZARD.with(|cell| {
        let borrow = cell.borrow();
        let Some(w) = borrow.as_ref() else {
            return;
        };
        // 使用 GDI 逻辑坐标映射：所有绘制代码继续按 96 DPI 逻辑尺寸编写，
        // 由 GDI 按当前 DPI 放大到位图/字体，避免系统 DPI 拉伸导致模糊。
        SetMapMode(hdc, MM_ANISOTROPIC);
        SetWindowExtEx(hdc, 96, 96, null_mut());
        SetViewportExtEx(hdc, w.dpi.max(96), w.dpi.max(96), null_mut());
        let cw = CLIENT_W;
        let ch = CLIENT_H;

        // 背景
        let bg = CreateSolidBrush(C_BG);
        let full = RECT {
            left: 0,
            top: 0,
            right: cw,
            bottom: ch,
        };
        FillRect(hdc, &full, bg);
        DeleteObject(bg as _);

        // 顶部品牌区：绘制嵌入的 Termax 应用图标（资源 ID 1）
        let scale = w.scale();
        let icon_px = (44.0 * scale).round() as i32;
        let icon_x = (32.0 * scale).round() as i32;
        let icon_y = (26.0 * scale).round() as i32;
        let hicon = LoadImageW(
            GetModuleHandleW(null()),
            std::ptr::dangling::<u16>(),
            IMAGE_ICON,
            icon_px,
            icon_px,
            LR_DEFAULTCOLOR,
        );
        if !hicon.is_null() {
            // 图标按物理像素绘制，临时切回 MM_TEXT 避免被映射模式二次缩放
            SetMapMode(hdc, MM_TEXT);
            DrawIconEx(
                hdc,
                icon_x,
                icon_y,
                hicon as HICON,
                icon_px,
                icon_px,
                0,
                null_mut(),
                DI_NORMAL,
            );
            DestroyIcon(hicon as HICON);
            SetMapMode(hdc, MM_ANISOTROPIC);
            SetWindowExtEx(hdc, 96, 96, null_mut());
            SetViewportExtEx(hdc, w.dpi.max(96), w.dpi.max(96), null_mut());
        } else {
            round_rect(hdc, 32, 26, 44, 44, 10, C_ACCENT, None);
            draw_text(
                hdc,
                "T",
                32,
                26,
                44,
                44,
                w.fonts.logo,
                rgb(255, 255, 255),
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }
        draw_text(
            hdc,
            "Termax",
            90,
            20,
            260,
            36,
            w.fonts.title,
            C_TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text(
            hdc,
            "SSH 终端客户端 · Rune 原生版",
            91,
            54,
            360,
            22,
            w.fonts.small,
            C_SECONDARY,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text(
            hdc,
            &format!("v{}", env!("CARGO_PKG_VERSION")),
            cw - 196,
            28,
            88,
            20,
            w.fonts.small,
            C_TERTIARY,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
        );
        // 自绘关闭按钮（无原生标题栏）
        let close_hover = w.hover == Some(Hit::TitleClose);
        if close_hover {
            round_rect(
                hdc,
                CLOSE_X,
                CLOSE_Y,
                CLOSE_SIZE,
                CLOSE_SIZE,
                7,
                rgb(58, 61, 66),
                None,
            );
        }
        let close_color = if close_hover { C_TEXT } else { C_SECONDARY };
        let close_pen = CreatePen(PS_SOLID, 2, close_color);
        let old_pen = SelectObject(hdc, close_pen as _);
        let cx = CLOSE_X + CLOSE_SIZE / 2;
        let cy = CLOSE_Y + CLOSE_SIZE / 2;
        MoveToEx(hdc, cx - 5, cy - 5, null_mut());
        LineTo(hdc, cx + 5, cy + 5);
        MoveToEx(hdc, cx + 5, cy - 5, null_mut());
        LineTo(hdc, cx - 5, cy + 5);
        SelectObject(hdc, old_pen);
        DeleteObject(close_pen as _);
        fill_rect(hdc, 0, HEADER_H, cw, 1, rgb(43, 46, 50));

        // 内容区
        match w.page {
            Page::Welcome => {
                draw_text(
                    hdc,
                    "选择安装位置",
                    32,
                    118,
                    420,
                    30,
                    w.fonts.heading,
                    C_TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                draw_text(
                    hdc,
                    "将 Termax 安装到以下文件夹，或点击“浏览”选择其它目录。",
                    32,
                    150,
                    516,
                    22,
                    w.fonts.body,
                    C_SECONDARY,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                // 路径输入框外框（内部 EDIT 子窗口覆盖）
                round_rect(
                    hdc,
                    32,
                    180,
                    418,
                    40,
                    7,
                    C_CARD,
                    Some(if w.error.is_some() { C_RED } else { C_BORDER }),
                );
                let browse_hover = w.hover == Some(Hit::Browse);
                draw_button(
                    hdc,
                    460,
                    180,
                    88,
                    40,
                    "浏览...",
                    false,
                    browse_hover,
                    w.fonts.button,
                );
                draw_checkbox(
                    hdc,
                    32,
                    249,
                    "创建桌面快捷方式",
                    w.desktop_shortcut,
                    w.hover == Some(Hit::Desktop),
                    &w.fonts,
                );
                draw_checkbox(
                    hdc,
                    32,
                    285,
                    "安装完成后启动 Termax",
                    w.launch_after,
                    w.hover == Some(Hit::Launch),
                    &w.fonts,
                );
                if let Some(err) = &w.error {
                    draw_text(
                        hdc,
                        err,
                        32,
                        316,
                        516,
                        20,
                        w.fonts.small,
                        C_RED,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                    );
                } else {
                    draw_text(
                        hdc,
                        "默认安装到当前用户目录，无需管理员权限；卸载时保留用户数据。",
                        32,
                        316,
                        516,
                        20,
                        w.fonts.small,
                        C_TERTIARY,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                    );
                }
                draw_button(
                    hdc,
                    320,
                    356,
                    88,
                    40,
                    "取消",
                    false,
                    w.hover == Some(Hit::Cancel),
                    w.fonts.button,
                );
                draw_button(
                    hdc,
                    420,
                    356,
                    128,
                    40,
                    "开始安装",
                    true,
                    w.hover == Some(Hit::Install),
                    w.fonts.button,
                );
            }
            Page::Installing => {
                draw_text(
                    hdc,
                    "正在安装 Termax...",
                    32,
                    130,
                    516,
                    32,
                    w.fonts.heading,
                    C_TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                draw_text(
                    hdc,
                    "正在解压文件并注册应用，请稍候，不要关闭此窗口。",
                    32,
                    168,
                    516,
                    22,
                    w.fonts.body,
                    C_SECONDARY,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                // 不确定进度条（来回滑动）
                round_rect(hdc, 32, 210, 516, 10, 5, rgb(42, 45, 49), None);
                let t = (w.tick % 180) as i32;
                let pos = if t < 90 { t } else { 180 - t };
                let bar_w = 150;
                let bar_x = 32 + ((516 - bar_w) * pos) / 90;
                round_rect(hdc, bar_x, 210, bar_w, 10, 5, C_ACCENT, None);
                draw_text(
                    hdc,
                    &format!("安装到：{}", w.dir),
                    32,
                    238,
                    516,
                    20,
                    w.fonts.small,
                    C_TERTIARY,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
            Page::Done => {
                draw_text(
                    hdc,
                    "安装完成",
                    32,
                    124,
                    516,
                    34,
                    w.fonts.heading,
                    C_GREEN,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                draw_text(
                    hdc,
                    "Termax 已成功安装到以下位置：",
                    32,
                    164,
                    516,
                    22,
                    w.fonts.body,
                    C_SECONDARY,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                round_rect(hdc, 32, 194, 516, 42, 7, C_CARD, Some(C_BORDER));
                draw_text(
                    hdc,
                    &w.dir,
                    46,
                    194,
                    488,
                    42,
                    w.fonts.body,
                    C_TEXT,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
                draw_checkbox(
                    hdc,
                    32,
                    259,
                    "立即启动 Termax",
                    w.launch_after,
                    w.hover == Some(Hit::Launch),
                    &w.fonts,
                );
                draw_button(
                    hdc,
                    420,
                    356,
                    128,
                    40,
                    if w.launch_after {
                        "完成并启动"
                    } else {
                        "完成"
                    },
                    true,
                    w.hover == Some(Hit::Finish),
                    w.fonts.button,
                );
            }
            Page::Failed => {
                draw_text(
                    hdc,
                    "安装失败",
                    32,
                    124,
                    516,
                    34,
                    w.fonts.heading,
                    C_RED,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                let msg = w
                    .error
                    .clone()
                    .unwrap_or_else(|| "安装程序返回未知错误，请重试。".to_string());
                draw_text(
                    hdc,
                    &msg,
                    32,
                    170,
                    516,
                    150,
                    w.fonts.body,
                    C_SECONDARY,
                    DT_LEFT | DT_WORDBREAK,
                );
                draw_button(
                    hdc,
                    320,
                    356,
                    88,
                    40,
                    "关闭",
                    false,
                    w.hover == Some(Hit::Close),
                    w.fonts.button,
                );
                draw_button(
                    hdc,
                    420,
                    356,
                    128,
                    40,
                    "重试",
                    true,
                    w.hover == Some(Hit::Retry),
                    w.fonts.button,
                );
            }
        }
    });
}
