//! 向导动作：读取输入、启动安装、完成与点击分发

use super::*;

pub(super) unsafe fn read_edit_text(hwnd: HWND) -> String {
    let mut buf = [0u16; 1024];
    let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

pub(super) fn start_install(hwnd: HWND) {
    let (dir, desktop) = WIZARD.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(w) = borrow.as_mut() else {
            return (String::new(), false);
        };
        let text = unsafe { read_edit_text(w.edit) };
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            w.error = Some("请输入或选择安装目录".to_string());
            unsafe {
                InvalidateRect(hwnd, null_mut(), 0);
            }
            return (String::new(), false);
        }
        w.dir = trimmed.clone();
        w.error = None;
        w.page = Page::Installing;
        w.tick = 0;
        (trimmed, w.desktop_shortcut)
    });
    if dir.is_empty() {
        return;
    }
    unsafe {
        WIZARD.with(|cell| {
            if let Some(w) = cell.borrow().as_ref() {
                ShowWindow(w.edit, 0); // SW_HIDE
            }
        });
        SetTimer(hwnd, TIMER_ID, 30, None);
        InvalidateRect(hwnd, null_mut(), 0);
    }
    let hwnd_val = hwnd as isize;
    std::thread::spawn(move || {
        let exe = match std::env::current_exe() {
            Ok(e) => e,
            Err(e) => {
                *INSTALL_RESULT.lock().unwrap_or_else(|x| x.into_inner()) =
                    Some((1, format!("无法定位安装程序: {e}")));
                unsafe {
                    PostMessageW(hwnd_val as HWND, WM_APP_INSTALL_DONE, 0, 0);
                }
                return;
            }
        };
        let mut cmd = Command::new(exe);
        cmd.arg("--install-windows")
            .arg("--root")
            .arg(&dir)
            .arg("--quiet")
            .arg("--no-launch");
        if desktop {
            cmd.arg("--desktop-shortcut");
        }
        let outcome = cmd.output();
        let (code, msg) = match outcome {
            Ok(o) if o.status.success() => (0, String::new()),
            Ok(o) => {
                let stderr = String::from_utf8_lossy(&o.stderr).trim().to_string();
                let code = o.status.code().unwrap_or(1);
                let msg = if stderr.is_empty() {
                    format!("安装程序返回错误代码 {code}")
                } else {
                    format!("安装程序返回错误代码 {code}：{stderr}")
                };
                (code, msg)
            }
            Err(e) => (1, format!("无法启动安装进程: {e}")),
        };
        *INSTALL_RESULT.lock().unwrap_or_else(|x| x.into_inner()) = Some((code, msg));
        unsafe {
            PostMessageW(hwnd_val as HWND, WM_APP_INSTALL_DONE, 0, 0);
        }
    });
}

pub(super) fn finish(hwnd: HWND) {
    let (dir, launch) = WIZARD.with(|cell| {
        let borrow = cell.borrow();
        let Some(w) = borrow.as_ref() else {
            return (String::new(), false);
        };
        (w.dir.clone(), w.launch_after)
    });
    if launch && !dir.is_empty() {
        let exe = PathBuf::from(&dir).join("termax.exe");
        if exe.exists() {
            let _ = Command::new(exe)
                .current_dir(
                    std::env::var_os("USERPROFILE")
                        .map(PathBuf::from)
                        .unwrap_or_else(|| PathBuf::from(".")),
                )
                .spawn();
        }
    }
    unsafe {
        DestroyWindow(hwnd);
    }
}

pub(super) fn handle_hit(hwnd: HWND, hit: Hit) {
    match hit {
        Hit::Install => start_install(hwnd),
        Hit::Cancel | Hit::Close => unsafe {
            DestroyWindow(hwnd);
        },
        Hit::TitleClose => {
            let installing = WIZARD.with(|cell| {
                cell.borrow()
                    .as_ref()
                    .map(|w| w.page == Page::Installing)
                    .unwrap_or(false)
            });
            if !installing {
                unsafe {
                    DestroyWindow(hwnd);
                }
            }
        }
        Hit::Retry => start_install(hwnd),
        Hit::Finish => finish(hwnd),
        Hit::Browse => {
            let initial = WIZARD.with(|cell| {
                cell.borrow()
                    .as_ref()
                    .map(|w| w.dir.clone())
                    .unwrap_or_default()
            });
            if let Some(dir) = pick_install_dir(&initial) {
                let text = dir.to_string_lossy().to_string();
                WIZARD.with(|cell| {
                    if let Some(w) = cell.borrow_mut().as_mut() {
                        w.dir = text.clone();
                        w.error = None;
                        unsafe {
                            SetWindowTextW(w.edit, to_wide(&text).as_ptr());
                            InvalidateRect(hwnd, null_mut(), 0);
                        }
                    }
                });
            }
        }
        Hit::Desktop => {
            WIZARD.with(|cell| {
                if let Some(w) = cell.borrow_mut().as_mut() {
                    w.desktop_shortcut = !w.desktop_shortcut;
                    unsafe {
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                }
            });
        }
        Hit::Launch => {
            WIZARD.with(|cell| {
                if let Some(w) = cell.borrow_mut().as_mut() {
                    w.launch_after = !w.launch_after;
                    unsafe {
                        InvalidateRect(hwnd, null_mut(), 0);
                    }
                }
            });
        }
    }
}
