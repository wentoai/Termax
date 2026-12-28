//! 安装目录选择与路径辅助

use super::*;

pub(crate) fn has_embedded_overlay() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| overlay::peek_overlay_from_path(&exe).ok().flatten())
        .is_some()
}

pub(crate) fn should_show_wizard(args: &[OsString]) -> bool {
    if !has_embedded_overlay() {
        return false;
    }
    let mut has_root = false;
    let mut quiet = false;
    for arg in args {
        match arg.to_str() {
            Some("--root") => has_root = true,
            Some("--quiet") => quiet = true,
            Some("--install-windows")
            | Some("--uninstall")
            | Some("--uninstall-cleanup")
            | Some("--apply-update") => return false,
            _ => {}
        }
    }
    !has_root && !quiet
}

pub(super) fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn default_install_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Programs")
        .join("Termax")
}

#[allow(unsafe_code)]
pub(super) fn pick_install_dir(initial: &str) -> Option<PathBuf> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    };
    use windows_sys::Win32::UI::Shell::{
        BIF_EDITBOX, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, SHBrowseForFolderW,
        SHGetPathFromIDListW, SHParseDisplayName,
    };

    let mut candidates: Vec<PathBuf> = Vec::new();
    let current = PathBuf::from(initial.trim());
    candidates.push(current.clone());
    if let Some(parent) = current.parent()
        && !parent.as_os_str().is_empty()
    {
        candidates.push(parent.to_path_buf());
    }
    candidates.push(default_install_dir());

    unsafe {
        let hr = CoInitializeEx(
            null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        );
        let com_inited = hr >= 0;

        let mut root_pidl = null_mut();
        for candidate in &candidates {
            if !candidate.exists() {
                continue;
            }
            let wide = to_wide(&candidate.to_string_lossy());
            let parsed =
                SHParseDisplayName(wide.as_ptr(), null_mut(), &mut root_pidl, 0, null_mut());
            if parsed >= 0 && !root_pidl.is_null() {
                break;
            }
            root_pidl = null_mut();
        }

        let title_wide = to_wide("选择 Termax 安装目录");
        let mut display = [0u16; 260];
        let bi = BROWSEINFOW {
            hwndOwner: null_mut(),
            pidlRoot: root_pidl,
            pszDisplayName: display.as_mut_ptr(),
            lpszTitle: title_wide.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX,
            lpfn: None,
            lParam: 0,
            iImage: 0,
        };
        let pidl = SHBrowseForFolderW(&bi);
        let mut chosen = None;
        if !pidl.is_null() {
            let mut path_buf = [0u16; 260];
            if SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) != 0 {
                let len = path_buf
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(path_buf.len());
                if len > 0 {
                    chosen = Some(PathBuf::from(String::from_utf16_lossy(&path_buf[..len])));
                }
            }
            CoTaskMemFree(pidl as *const _);
        }
        if !root_pidl.is_null() {
            CoTaskMemFree(root_pidl as *const _);
        }
        if com_inited {
            CoUninitialize();
        }
        chosen
    }
}
