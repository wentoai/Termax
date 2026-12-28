//! 向导窗口过程与消息循环

use super::actions::*;
use super::paint::*;
use super::*;

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint(hwnd, hdc);
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLOREDIT => {
            let hdc = wparam as HDC;
            let brush = WIZARD.with(|cell| {
                cell.borrow().as_ref().map(|w| {
                    SetTextColor(hdc, C_TEXT);
                    SetBkColor(hdc, C_CARD);
                    w.edit_brush
                })
            });
            match brush {
                Some(b) => b as LRESULT,
                None => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
        WM_NCHITTEST => {
            let sx = (lparam & 0xffff) as i16 as i32;
            let sy = ((lparam >> 16) & 0xffff) as i16 as i32;
            let mut pt = POINT { x: sx, y: sy };
            ScreenToClient(hwnd, &mut pt);
            let over_header = WIZARD.with(|cell| {
                cell.borrow()
                    .as_ref()
                    .map(|w| {
                        let (lx, ly) = w.to_logical(pt.x, pt.y);
                        ly < HEADER_H && !in_rect(lx, ly, CLOSE_X, CLOSE_Y, CLOSE_SIZE, CLOSE_SIZE)
                    })
                    .unwrap_or(false)
            });
            if over_header {
                HTCAPTION as LRESULT
            } else {
                HTCLIENT as LRESULT
            }
        }
        WM_MOUSEMOVE => {
            let phys_x = (lparam & 0xffff) as i16 as i32;
            let phys_y = ((lparam >> 16) & 0xffff) as i16 as i32;
            let changed = WIZARD.with(|cell| {
                if let Some(w) = cell.borrow_mut().as_mut() {
                    let (x, y) = w.to_logical(phys_x, phys_y);
                    let hit = hit_test(w, x, y);
                    if hit != w.hover {
                        w.hover = hit;
                        return Some(hit);
                    }
                }
                None
            });
            if let Some(hit) = changed {
                let cursor = if hit.is_some() {
                    LoadCursorW(null_mut(), IDC_HAND)
                } else {
                    LoadCursorW(null_mut(), 32512u16 as _)
                };
                SetCursor(cursor);
                InvalidateRect(hwnd, null_mut(), 0);
            }
            0
        }
        WM_SETCURSOR => {
            let hover = WIZARD.with(|cell| cell.borrow().as_ref().and_then(|w| w.hover));
            let cursor = if hover.is_some() {
                LoadCursorW(null_mut(), IDC_HAND)
            } else {
                LoadCursorW(null_mut(), 32512u16 as _)
            };
            SetCursor(cursor);
            1
        }
        WM_LBUTTONDOWN => {
            let phys_x = (lparam & 0xffff) as i16 as i32;
            let phys_y = ((lparam >> 16) & 0xffff) as i16 as i32;
            let hit = WIZARD.with(|cell| {
                cell.borrow().as_ref().and_then(|w| {
                    let (x, y) = w.to_logical(phys_x, phys_y);
                    hit_test(w, x, y)
                })
            });
            if let Some(hit) = hit {
                handle_hit(hwnd, hit);
            }
            0
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam & 0xffff) as i32;
            let suggested = lparam as *const RECT;
            if !suggested.is_null() {
                let r = *suggested;
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            WIZARD.with(|cell| {
                if let Some(w) = cell.borrow_mut().as_mut() {
                    w.dpi = new_dpi.max(96);
                    let new_font = make_font_physical(14, 400, w.dpi);
                    if !w.edit_font.is_null() {
                        DeleteObject(w.edit_font as _);
                    }
                    w.edit_font = new_font;
                    let s = w.scale();
                    SetWindowPos(
                        w.edit,
                        null_mut(),
                        (42.0 * s).round() as i32,
                        (188.0 * s).round() as i32,
                        (398.0 * s).round() as i32,
                        (26.0 * s).round() as i32,
                        SWP_NOZORDER,
                    );
                    SendMessageW(w.edit, WM_SETFONT, new_font as usize, 1);
                    InvalidateRect(hwnd, null_mut(), 0);
                }
            });
            0
        }
        WM_KEYDOWN => {
            let key = wparam as u16;
            if key == VK_ESCAPE {
                let page = WIZARD.with(|cell| cell.borrow().as_ref().map(|w| w.page));
                if page != Some(Page::Installing) {
                    DestroyWindow(hwnd);
                }
            } else if key == VK_RETURN {
                let hit = WIZARD.with(|cell| {
                    cell.borrow().as_ref().and_then(|w| match w.page {
                        Page::Welcome => Some(Hit::Install),
                        Page::Done => Some(Hit::Finish),
                        Page::Failed => Some(Hit::Retry),
                        Page::Installing => None,
                    })
                });
                if let Some(hit) = hit {
                    handle_hit(hwnd, hit);
                }
            }
            0
        }
        WM_TIMER => {
            if wparam == TIMER_ID {
                WIZARD.with(|cell| {
                    if let Some(w) = cell.borrow_mut().as_mut() {
                        w.tick = w.tick.wrapping_add(3);
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                });
            }
            0
        }
        WM_APP_INSTALL_DONE => {
            KillTimer(hwnd, TIMER_ID);
            let result = INSTALL_RESULT
                .lock()
                .unwrap_or_else(|x| x.into_inner())
                .take();
            let (ok, msg) = match result {
                Some((0, _)) => (true, String::new()),
                Some((_, msg)) => (false, msg),
                None => (false, "安装进程异常退出".to_string()),
            };
            WIZARD.with(|cell| {
                if let Some(w) = cell.borrow_mut().as_mut() {
                    if ok {
                        w.page = Page::Done;
                        w.error = None;
                    } else {
                        w.page = Page::Failed;
                        w.error = Some(msg);
                    }
                    InvalidateRect(hwnd, null_mut(), 0);
                }
            });
            SetForegroundWindow(hwnd);
            0
        }
        WM_CLOSE => {
            let installing = WIZARD.with(|cell| {
                cell.borrow()
                    .as_ref()
                    .map(|w| w.page == Page::Installing)
                    .unwrap_or(false)
            });
            if installing {
                return 0;
            }
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            WIZARD.with(|cell| {
                if let Some(w) = cell.borrow_mut().take() {
                    unsafe {
                        for f in [
                            w.fonts.title,
                            w.fonts.heading,
                            w.fonts.body,
                            w.fonts.small,
                            w.fonts.button,
                            w.fonts.logo,
                        ] {
                            DeleteObject(f as _);
                        }
                        if !w.edit_font.is_null() {
                            DeleteObject(w.edit_font as _);
                        }
                        DeleteObject(w.edit_brush as _);
                        DeleteObject(w.bg_brush as _);
                    }
                }
            });
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub(crate) fn run_wizard() -> i32 {
    unsafe {
        // 在创建窗口前启用 Per-Monitor V2 DPI 感知，避免系统位图拉伸造成模糊
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let dpi = GetDpiForSystem().max(96) as i32;
        let scale = dpi as f32 / 96.0;

        let hinstance = GetModuleHandleW(null());
        let class_name = to_wide("TermaxSetupWizard");
        let icon_big = LoadImageW(
            hinstance,
            std::ptr::dangling::<u16>(),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        let icon_small = LoadImageW(
            hinstance,
            std::ptr::dangling::<u16>(),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DROPSHADOW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: icon_big,
            hCursor: LoadCursorW(null_mut(), 32512u16 as _),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: icon_small,
        };
        RegisterClassExW(&wc);

        // 无原生标题栏：使用 WS_POPUP 自绘标题栏（可拖拽 + 自绘关闭按钮）
        let style = WS_POPUP;
        let win_w = (CLIENT_W as f32 * scale).round() as i32;
        let win_h = (CLIENT_H as f32 * scale).round() as i32;
        let screen_w = GetSystemMetrics(0);
        let screen_h = GetSystemMetrics(1);
        let x = ((screen_w - win_w) / 2).max(0);
        let y = ((screen_h - win_h) / 2).max(0);
        let title = to_wide("Termax 安装程序");
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            win_w,
            win_h,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if hwnd.is_null() {
            return 1;
        }
        if !icon_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon_big as isize);
        }
        if !icon_small.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, icon_small as isize);
        }
        // Windows 11 圆角窗口（旧系统忽略失败）
        let corner: i32 = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        let fonts = Fonts {
            title: make_font(26, 600),
            heading: make_font(19, 600),
            body: make_font(14, 400),
            small: make_font(12, 400),
            button: make_font(13, 500),
            logo: make_font(24, 700),
        };
        let edit_font = make_font_physical(14, 400, dpi);
        let edit_brush = CreateSolidBrush(C_CARD);
        let bg_brush = CreateSolidBrush(C_BG);
        let dir = default_install_dir().to_string_lossy().to_string();
        let edit = CreateWindowExW(
            0,
            to_wide("EDIT").as_ptr(),
            to_wide(&dir).as_ptr(),
            WS_CHILD | WS_VISIBLE | (ES_LEFT | ES_AUTOHSCROLL) as u32,
            (42.0 * scale).round() as i32,
            (188.0 * scale).round() as i32,
            (398.0 * scale).round() as i32,
            (26.0 * scale).round() as i32,
            hwnd,
            null_mut(),
            hinstance,
            null(),
        );
        SendMessageW(edit, WM_SETFONT, edit_font as usize, 1);

        WIZARD.with(|cell| {
            *cell.borrow_mut() = Some(Wizard {
                hwnd,
                edit,
                dir,
                desktop_shortcut: false,
                launch_after: true,
                page: Page::Welcome,
                tick: 0,
                error: None,
                hover: None,
                fonts,
                edit_font,
                edit_brush,
                bg_brush,
                dpi,
            });
        });

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(edit);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        msg.wParam as i32
    }
}
