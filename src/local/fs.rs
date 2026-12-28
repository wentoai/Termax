//! 本地文件系统操作（复用于 SFTP 本地面板）

use serde::Serialize;

use crate::dirsize::DirSizeResult;
use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct LocalFileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime: u64,
    pub permissions: u32,
}

#[cfg(windows)]
fn windows_show_hidden_setting() -> bool {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let key = match RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced")
    {
        Ok(k) => k,
        Err(_) => return false,
    };
    key.get_value::<u32, _>("Hidden").ok() == Some(1)
}

/// 列出本地目录内容；空路径或 `/` 在 Windows 上返回盘符列表
pub fn list_files(path: &str) -> Result<Vec<LocalFileEntry>, AppError> {
    let mut entries: Vec<LocalFileEntry> = Vec::new();

    let effective = if path.is_empty() || path == "/" {
        #[cfg(target_os = "windows")]
        {
            for letter in b'A'..=b'Z' {
                let drive = format!("{}:\\", letter as char);
                if std::path::Path::new(&drive).exists() {
                    entries.push(LocalFileEntry {
                        name: format!("{}:", letter as char),
                        path: format!("{}:/", letter as char),
                        is_dir: true,
                        size: 0,
                        mtime: 0,
                        permissions: 0,
                    });
                }
            }
            return Ok(entries);
        }
        #[cfg(not(target_os = "windows"))]
        {
            "/".to_string()
        }
    } else {
        path.to_string()
    };

    #[cfg(windows)]
    let show_hidden = windows_show_hidden_setting();
    #[cfg(not(windows))]
    let show_hidden = false;

    if (!effective.is_empty() && effective != "/") || cfg!(not(target_os = "windows")) {
        let dir = std::fs::read_dir(&effective).map_err(|e| AppError::Io(e.to_string()))?;
        for entry in dir {
            let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
            let metadata = entry.metadata().map_err(|e| AppError::Io(e.to_string()))?;
            let name = entry.file_name().to_string_lossy().to_string();
            if !show_hidden {
                if name.starts_with('.') {
                    continue;
                }
                let lower = name.to_lowercase();
                if lower == "$recycle.bin" || lower == "system volume information" {
                    continue;
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
                    if metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 {
                        continue;
                    }
                }
            }
            entries.push(LocalFileEntry {
                name,
                path: entry
                    .path()
                    .to_string_lossy()
                    .to_string()
                    .replace('\\', "/"),
                is_dir: metadata.is_dir(),
                size: metadata.len(),
                mtime: metadata
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
                permissions: 0,
            });
        }
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

pub fn calc_dir_size(path: &str) -> DirSizeResult {
    crate::local::dirsize::calc_dir_size(path)
}

pub fn create_dir(path: &str) -> Result<(), AppError> {
    std::fs::create_dir_all(path).map_err(|e| AppError::Io(format!("创建目录失败: {e}")))
}

pub fn create_file(path: &str) -> Result<(), AppError> {
    std::fs::File::create(path).map_err(|e| AppError::Io(format!("创建文件失败: {e}")))?;
    Ok(())
}

pub fn rename(old: &str, new: &str) -> Result<(), AppError> {
    std::fs::rename(old, new).map_err(|e| AppError::Io(format!("重命名失败: {e}")))
}

pub fn delete(path: &str) -> Result<(), AppError> {
    let p = std::path::PathBuf::from(path);
    let result = if p.is_dir() {
        std::fs::remove_dir_all(&p)
    } else {
        std::fs::remove_file(&p)
    };
    result.map_err(|e| AppError::Io(format!("删除失败: {e}")))
}

/// 本地下载目录（设置项为空时使用系统下载目录）
pub fn default_download_dir() -> Option<std::path::PathBuf> {
    dirs::download_dir().or_else(|| dirs::home_dir().map(|h| h.join("Downloads")))
}
