//! SFTP 视图状态类型、路径与大小/时间格式化辅助。

use super::*;

pub fn transfer_registry() -> &'static TransferRegistry {
    static REGISTRY: OnceLock<TransferRegistry> = OnceLock::new();
    REGISTRY.get_or_init(TransferRegistry::new)
}

#[derive(Clone, PartialEq)]
pub enum TransferStatus {
    Running,
    Done,
    Failed(String),
    Cancelled,
}

pub struct TransferItem {
    pub id: String,
    pub file_name: String,
    pub direction: TransferDirection,
    pub bytes_written: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub status: TransferStatus,
    pub local_path: String,
    pub remote_path: String,
}

#[derive(Clone)]
pub struct HistoryItem {
    pub file_name: String,
    pub direction: TransferDirection,
    pub bytes: u64,
    pub success: bool,
    pub cancelled: bool,
    pub error: Option<String>,
    pub time: u64,
}

pub enum SftpPromptKind {
    NewFolder,
    NewFile,
    Rename(String),
}

pub struct SftpPrompt {
    pub kind: SftpPromptKind,
    pub input: TextEdit,
    pub error: Option<String>,
}

pub struct SftpState {
    pub config: ConnectionConfig,
    pub remote_path: String,
    pub remote_entries: Vec<FileEntry>,
    pub remote_loading: bool,
    pub remote_error: Option<String>,
    pub selected_remote: Option<String>,
    pub local_path: String,
    pub local_entries: Vec<LocalFileEntry>,
    pub selected_local: Option<String>,
    pub transfers: Vec<TransferItem>,
    pub prompt: Option<SftpPrompt>,
    pub show_history: bool,
    /// 面板搜索框状态（对齐原版 SftpPane showSearch/search）
    pub local_search: TextEdit,
    pub remote_search: TextEdit,
    pub show_local_search: bool,
    pub show_remote_search: bool,
    pub dir_sizes: HashMap<String, DirSizeResult>,
}

impl SftpState {
    pub fn selected_remote_entry(&self) -> Option<&FileEntry> {
        let sel = self.selected_remote.as_deref()?;
        self.remote_entries.iter().find(|e| e.path == sel)
    }

    pub fn selected_local_entry(&self) -> Option<&LocalFileEntry> {
        let sel = self.selected_local.as_deref()?;
        self.local_entries.iter().find(|e| e.path == sel)
    }
}

// ── 路径/格式化辅助 ──

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut idx = 0;
    while v >= 1024.0 && idx < UNITS.len() - 1 {
        v /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[idx])
    }
}

pub fn format_time(secs: u64) -> String {
    if secs == 0 {
        return "-".into();
    }
    // 简单的 UTC 日历换算（Howard Hinnant civil_from_days）
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}")
}

pub(crate) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn join_remote(base: &str, name: &str) -> String {
    let b = base.trim_end_matches('/');
    if b.is_empty() || b == "." {
        name.to_string()
    } else if b == "/" {
        format!("/{name}")
    } else {
        format!("{b}/{name}")
    }
}

pub(crate) fn parent_remote(path: &str) -> String {
    let p = path.trim_end_matches('/');
    if p.is_empty() {
        return "/".into();
    }
    match p.rfind('/') {
        Some(0) => "/".into(),
        Some(i) => p[..i].to_string(),
        None => ".".into(),
    }
}

pub(crate) fn parent_local(path: &str) -> String {
    let p = std::path::Path::new(path);
    match p.parent() {
        Some(parent) => {
            let s = parent.to_string_lossy().replace('\\', "/");
            if s.is_empty() || s == "." {
                String::new()
            } else if s.len() == 2 && s.as_bytes()[1] == b':' {
                // Windows 盘符根目录 -> 回到盘符列表
                String::new()
            } else {
                let mut out = s;
                if out.ends_with('/') {
                    out.pop();
                }
                out
            }
        }
        None => String::new(),
    }
}

pub(crate) fn resolve_download_path(dir: &std::path::Path, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = std::path::Path::new(filename)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let ext = std::path::Path::new(filename)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..100 {
        let renamed = dir.join(format!("{stem}({i}){ext}"));
        if !renamed.exists() {
            return renamed;
        }
    }
    dir.join(format!("{stem}_{}{ext}", now_secs()))
}
