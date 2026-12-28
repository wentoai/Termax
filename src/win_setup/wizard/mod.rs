//! Win32 自绘安装向导

#![allow(unsafe_code, unsafe_op_in_unsafe_fn)]

use super::*;

mod actions;
mod paint;
mod window;

pub(crate) use window::run_wizard;

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CLEARTYPE_QUALITY, CreateFontW, CreatePen, CreateSolidBrush, DEFAULT_CHARSET,
    DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK,
    DeleteObject, DrawTextW, EndPaint, FillRect, HBRUSH, HDC, HFONT, InvalidateRect, LineTo,
    MM_ANISOTROPIC, MM_TEXT, MoveToEx, PAINTSTRUCT, PS_SOLID, RoundRect, ScreenToClient,
    SelectObject, SetBkColor, SetBkMode, SetMapMode, SetTextColor, SetViewportExtEx,
    SetWindowExtEx, UpdateWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CS_DROPSHADOW, CreateWindowExW, DI_NORMAL, DefWindowProcW, DestroyIcon, DestroyWindow,
    DispatchMessageW, DrawIconEx, ES_AUTOHSCROLL, ES_LEFT, GetMessageW, GetSystemMetrics,
    GetWindowTextW, HICON, HTCAPTION, HTCLIENT, ICON_BIG, ICON_SMALL, IDC_HAND, IMAGE_ICON,
    KillTimer, LR_DEFAULTCOLOR, LoadCursorW, LoadImageW, MSG, PostMessageW, PostQuitMessage,
    RegisterClassExW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, SW_SHOW, SWP_NOACTIVATE,
    SWP_NOZORDER, SendMessageW, SetCursor, SetForegroundWindow, SetTimer, SetWindowPos,
    SetWindowTextW, ShowWindow, TranslateMessage, WM_APP, WM_CLOSE, WM_CTLCOLOREDIT, WM_DESTROY,
    WM_DPICHANGED, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NCHITTEST, WM_PAINT, WM_SETCURSOR,
    WM_SETFONT, WM_SETICON, WM_TIMER, WNDCLASSEXW, WS_CHILD, WS_EX_APPWINDOW, WS_POPUP, WS_VISIBLE,
};

pub(crate) const CLIENT_W: i32 = 580;
pub(crate) const CLIENT_H: i32 = 420;
pub(crate) const HEADER_H: i32 = 94;
pub(crate) const CLOSE_SIZE: i32 = 32;
pub(crate) const CLOSE_X: i32 = CLIENT_W - CLOSE_SIZE - 20;
pub(crate) const CLOSE_Y: i32 = 22;
pub(crate) const TIMER_ID: usize = 1;
pub(crate) const WM_APP_INSTALL_DONE: u32 = WM_APP + 10;

pub(crate) const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}
pub(crate) const C_BG: u32 = rgb(24, 26, 28);
pub(crate) const C_CARD: u32 = rgb(32, 34, 37);
pub(crate) const C_BORDER: u32 = rgb(58, 61, 66);
pub(crate) const C_TEXT: u32 = rgb(240, 241, 243);
pub(crate) const C_SECONDARY: u32 = rgb(166, 170, 176);
pub(crate) const C_TERTIARY: u32 = rgb(118, 122, 128);
pub(crate) const C_ACCENT: u32 = rgb(47, 129, 247);
pub(crate) const C_ACCENT_HOVER: u32 = rgb(74, 146, 248);
pub(crate) const C_RED: u32 = rgb(248, 113, 113);
pub(crate) const C_GREEN: u32 = rgb(74, 222, 128);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Welcome,
    Installing,
    Done,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hit {
    Install,
    Cancel,
    Browse,
    Desktop,
    Launch,
    Finish,
    Close,
    Retry,
    TitleClose,
}

pub(crate) struct Fonts {
    title: HFONT,
    heading: HFONT,
    body: HFONT,
    small: HFONT,
    button: HFONT,
    logo: HFONT,
}

pub(crate) struct Wizard {
    hwnd: HWND,
    edit: HWND,
    dir: String,
    desktop_shortcut: bool,
    launch_after: bool,
    page: Page,
    tick: u32,
    error: Option<String>,
    hover: Option<Hit>,
    fonts: Fonts,
    /// 子窗口 EDIT 使用独立物理像素字体（不经过 GDI 映射模式缩放）
    edit_font: HFONT,
    edit_brush: HBRUSH,
    bg_brush: HBRUSH,
    /// 当前窗口 DPI（96 = 100% 缩放）
    dpi: i32,
}

thread_local! {
    static WIZARD: RefCell<Option<Wizard>> = const { RefCell::new(None) };
}

impl Wizard {
    /// 物理像素坐标 → 96 DPI 逻辑坐标（用于命中测试）
    fn to_logical(&self, x: i32, y: i32) -> (i32, i32) {
        let factor = 96.0 / self.dpi.max(96) as f32;
        (
            (x as f32 * factor).round() as i32,
            (y as f32 * factor).round() as i32,
        )
    }

    fn scale(&self) -> f32 {
        self.dpi.max(96) as f32 / 96.0
    }
}

pub(super) fn make_font(height: i32, weight: i32) -> HFONT {
    let face = to_wide("Microsoft YaHei UI");
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            face.as_ptr(),
        )
    }
}

/// 创建按 DPI 缩放后的物理像素字体（用于原生 EDIT 子控件）
pub(super) fn make_font_physical(height: i32, weight: i32, dpi: i32) -> HFONT {
    let scaled = ((height as f32) * dpi.max(96) as f32 / 96.0).round() as i32;
    make_font(scaled, weight)
}

pub(super) fn in_rect(x: i32, y: i32, rx: i32, ry: i32, rw: i32, rh: i32) -> bool {
    x >= rx && x < rx + rw && y >= ry && y < ry + rh
}

pub(super) fn hit_test(w: &Wizard, x: i32, y: i32) -> Option<Hit> {
    if in_rect(x, y, CLOSE_X, CLOSE_Y, CLOSE_SIZE, CLOSE_SIZE) {
        return Some(Hit::TitleClose);
    }
    match w.page {
        Page::Welcome => {
            if in_rect(x, y, 420, 356, 128, 40) {
                Some(Hit::Install)
            } else if in_rect(x, y, 320, 356, 88, 40) {
                Some(Hit::Cancel)
            } else if in_rect(x, y, 460, 180, 88, 40) {
                Some(Hit::Browse)
            } else if in_rect(x, y, 32, 244, 360, 30) {
                Some(Hit::Desktop)
            } else if in_rect(x, y, 32, 280, 360, 30) {
                Some(Hit::Launch)
            } else {
                None
            }
        }
        Page::Installing => None,
        Page::Done => {
            if in_rect(x, y, 420, 356, 128, 40) {
                Some(Hit::Finish)
            } else if in_rect(x, y, 32, 254, 360, 30) {
                Some(Hit::Launch)
            } else {
                None
            }
        }
        Page::Failed => {
            if in_rect(x, y, 420, 356, 128, 40) {
                Some(Hit::Retry)
            } else if in_rect(x, y, 320, 356, 88, 40) {
                Some(Hit::Close)
            } else {
                None
            }
        }
    }
}
