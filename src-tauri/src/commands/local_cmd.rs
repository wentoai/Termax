use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri::Emitter;
use uuid::Uuid;

use crate::error::{AppError, CmdResult};
use crate::local::pty::{spawn_local_pty, LocalSessionCmd, LocalSessionHandle, ShellInfo};
use crate::local::pty;
use crate::local::wsl;

/// 本地文件条目
#[derive(Debug, Clone, Serialize)]
pub struct LocalFileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime: u64,
    pub permissions: u32,
}

/// 本地终端共享状态：管理所有本地 PTY 会话的句柄映射
pub struct LocalAppState {
    pub sessions: Mutex<HashMap<String, LocalSessionHandle>>,
}

/// 建立本地终端 PTY 会话，返回新生成的会话 ID
///
/// 前端触发场景：用户在快速面板中点击"本地终端"按钮。
/// 通过 portable-pty 启动本地 shell 进程，通过 mpsc channel 接收输入。
#[tauri::command]
pub async fn connect_local(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, LocalAppState>,
    shell_path: String,
) -> CmdResult<String> {
    let session_id = Uuid::new_v4().to_string();
    let sid = session_id.clone();

    let cmd_tx = spawn_local_pty(&shell_path, move |data| {
        let _ = app_handle.emit("term-output", serde_json::json!({
            "sessionId": &sid,
            "data": data,
        }));
    })
    .map_err(|e| AppError::Internal(format!("PTY 启动失败: {}", e)))?;

    let handle = LocalSessionHandle { cmd_tx };

    state
        .sessions
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?
        .insert(session_id.clone(), handle);

    Ok(session_id)
}

/// 检测系统已安装的可用 shell 列表
///
/// 前端触发场景：设置面板中加载本地 shell 下拉选项。
#[tauri::command]
pub fn detect_shells_list() -> CmdResult<Vec<ShellInfo>> {
    Ok(pty::detect_shells())
}

/// 断开本地终端 PTY 会话，关闭 shell 进程
///
/// 前端触发场景：用户关闭本地终端标签页。
#[tauri::command]
pub async fn disconnect_local(
    state: tauri::State<'_, LocalAppState>,
    id: String,
) -> CmdResult<()> {
    let handle = state
        .sessions
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?
        .remove(&id);

    if let Some(h) = handle {
        let _ = h.cmd_tx.send(LocalSessionCmd::Close);
    }

    Ok(())
}

/// 向本地终端 PTY 发送用户输入数据
#[tauri::command]
pub async fn send_local_input(
    state: tauri::State<'_, LocalAppState>,
    id: String,
    data: Vec<u8>,
) -> CmdResult<()> {
    let sessions = state.sessions.lock().map_err(|e| AppError::Internal(e.to_string()))?;
    let handle = sessions.get(&id).ok_or(AppError::SessionNotFound(id))?;
    handle
        .cmd_tx
        .send(LocalSessionCmd::Input(data))
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// 调整本地终端 PTY 窗口尺寸
#[tauri::command]
pub async fn resize_local(
    state: tauri::State<'_, LocalAppState>,
    id: String,
    cols: u16,
    rows: u16,
) -> CmdResult<()> {
    let sessions = state.sessions.lock().map_err(|e| AppError::Internal(e.to_string()))?;
    let handle = sessions.get(&id).ok_or(AppError::SessionNotFound(id))?;
    handle
        .cmd_tx
        .send(LocalSessionCmd::Resize { cols, rows })
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// 检测已安装的 WSL 发行版列表
///
/// 非 Windows 平台返回空列表。
#[tauri::command]
pub fn detect_wsl_distros() -> CmdResult<Vec<wsl::WslDistro>> {
    Ok(wsl::detect_distros())
}

/// Windows：读取资源管理器"显示隐藏文件"系统设置（注册表 Explorer\Advanced\Hidden）
/// 返回 true = 显示隐藏文件。读取失败或不存在的键按默认 false（不显示）。
#[cfg(windows)]
fn windows_show_hidden_setting() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let key = match RegKey::predef(HKEY_CURRENT_USER).open_subkey(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
    ) {
        Ok(k) => k,
        Err(_) => return false,
    };
    key.get_value::<u32, _>("Hidden").ok() == Some(1)
}

/// 列出本地文件系统中的目录内容
///
/// path 为空或 "/" 时在 Windows 上返回可用盘符列表，在 Linux/macOS 上返回根目录。
/// 隐藏文件策略遵循系统（Windows = 资源管理器"显示隐藏文件"设置；
/// Linux/macOS = 默认隐藏 dotfiles），隐藏项一律不外漏。
#[tauri::command]
pub fn local_list_files(path: String) -> CmdResult<Vec<LocalFileEntry>> {
    let mut entries: Vec<LocalFileEntry> = Vec::new();

    // 空路径或根路径 → 列出盘符（Windows）或根目录（Linux/macOS）
    let effective = if path.is_empty() || path == "/" {
        #[cfg(target_os = "windows")]
        {
            // 返回 Windows 可用盘符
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
        path
    };

    // 隐藏文件策略：Windows 遵循资源管理器设置，其它平台总是隐藏 dotfiles
    #[cfg(windows)]
    let show_hidden = windows_show_hidden_setting();
    #[cfg(not(windows))]
    let show_hidden = false;

    if !effective.is_empty() && effective != "/" || cfg!(not(target_os = "windows")) {
        let dir = std::fs::read_dir(&effective).map_err(|e| AppError::Io(e.to_string()))?;
        for entry in dir {
            let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
            let metadata = entry.metadata().map_err(|e| AppError::Io(e.to_string()))?;
            let name = entry.file_name().to_string_lossy().to_string();
            // 隐藏文件过滤：show_hidden=false 时
            // - Unix/dotfiles：以 . 开头
            // - Windows：文件属性含 Hidden bit（真正的 Windows 隐藏语义）
            // - 系统目录（$RECYCLE.BIN / System Volume Information）：类型为隐藏也不能例外
            if !show_hidden {
                if name.starts_with('.') { continue; }
                let lower = name.to_lowercase();
                if lower == "$recycle.bin" || lower == "system volume information" { continue; }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
                    if metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 { continue; }
                }
            }
            entries.push(LocalFileEntry {
                name,
                path: entry.path().to_string_lossy().to_string().replace('\\', "/"),
                is_dir: metadata.is_dir(),
                size: metadata.len(),
                mtime: metadata.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0),
                permissions: 0,
            });
        }
    }

    // 排序：目录在前，按名称排序
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

/// 计算本地目录的逻辑大小（递归累加子文件 size，类似 du -s）
///
/// 阻塞的目录遍历放在 spawn_blocking 中执行，避免卡顿 async 运行时。
/// Windows 上自动跳过符号链接与 junction，防止重解析点环路。
#[tauri::command]
pub async fn local_calc_dir_size(path: String) -> CmdResult<crate::dirsize::DirSizeResult> {
    tokio::task::spawn_blocking(move || crate::local::dirsize::calc_dir_size(&path))
        .await
        .map_err(|e| AppError::Internal(format!("目录大小计算任务失败: {}", e)))
}

/// 在本地文件系统创建目录（允许递归创建，与 sftp_create_dir 语义对齐）
#[tauri::command]
pub async fn local_create_dir(path: String) -> CmdResult<()> {
    std::fs::create_dir_all(&path).map_err(|e| AppError::Io(format!("创建目录失败: {}", e)))
}

/// 在本地文件系统创建空文件（IfNotExists 语义：已存在覆盖为空文件）
#[tauri::command]
pub async fn local_create_file(path: String) -> CmdResult<()> {
    std::fs::File::create(&path).map_err(|e| AppError::Io(format!("创建文件失败: {}", e)))?;
    Ok(())
}

/// 重命名/移动本地文件或目录
#[tauri::command]
pub async fn local_rename(old: String, new: String) -> CmdResult<()> {
    std::fs::rename(&old, &new).map_err(|e| AppError::Io(format!("重命名失败: {}", e)))
}

/// 删除本地文件或目录（目录递归删除，与 sftp_delete_entry 语义对齐）
/// 大目录递归删除可能耗时，放入 spawn_blocking 防止卡顿 async 运行时。
#[tauri::command]
pub async fn local_delete(path: String) -> CmdResult<()> {
    let p = std::path::PathBuf::from(&path);
    tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        if p.is_dir() {
            std::fs::remove_dir_all(&p)
        } else {
            std::fs::remove_file(&p)
        }
    })
    .await
    .map_err(|e| AppError::Internal(format!("删除任务失败: {}", e)))?
    .map_err(|e| AppError::Io(format!("删除失败: {}", e)))
}

/// 连接到指定 WSL 发行版
///
/// 通过 portable-pty 启动 `wsl.exe -d <distro>` 作为子进程，
/// 返回会话 ID，复用 LocalAppState 管理。
#[tauri::command]
pub async fn connect_wsl(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, LocalAppState>,
    distro: String,
) -> CmdResult<String> {
    let session_id = Uuid::new_v4().to_string();
    let sid = session_id.clone();

    let cmd_tx = wsl::spawn_wsl(&distro, move |data| {
        let _ = app_handle.emit("term-output", serde_json::json!({
            "sessionId": &sid,
            "data": data,
        }));
    })
    .map_err(|e| AppError::Internal(format!("WSL 启动失败: {}", e)))?;

    let handle = LocalSessionHandle { cmd_tx };

    state
        .sessions
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?
        .insert(session_id.clone(), handle);

    Ok(session_id)
}
