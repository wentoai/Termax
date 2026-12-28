//! 端口转发、监控与进程操作相关类型。

use super::*;

pub(crate) static MONITOR_GEN: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForwardStatus {
    Running,
    Stopped,
    Failed,
}

#[derive(Clone)]
pub struct ForwardView {
    pub id: String,
    pub direction: ForwardDirection,
    pub config_id: String,
    pub description: String,
    pub listen: String,
    pub target: String,
    pub listen_host: String,
    pub listen_port: u16,
    pub target_host: String,
    pub target_port: u16,
    pub status: ForwardStatus,
    pub error: Option<String>,
    pub config_name: String,
}

pub struct ForwardRuleForm {
    pub config_id: Option<String>,
    pub description: TextEdit,
    pub direction: ForwardDirection,
    pub listen_host: TextEdit,
    pub listen_port: TextEdit,
    pub target_host: TextEdit,
    pub target_port: TextEdit,
    pub error: Option<String>,
}

impl ForwardRuleForm {
    pub fn new() -> Self {
        Self {
            config_id: None,
            description: TextEdit::new(""),
            direction: ForwardDirection::Local,
            listen_host: TextEdit::new("127.0.0.1"),
            listen_port: TextEdit::new("8080"),
            target_host: TextEdit::new("127.0.0.1"),
            target_port: TextEdit::new("80"),
            error: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MonitorTab {
    Overview,
    Processes,
}

/// 进程右键菜单目标（保存必要字段，避免菜单打开期间数据刷新导致失效）
#[derive(Clone)]
pub struct ProcessTarget {
    pub pid: u32,
    pub command: String,
    pub state: String,
    pub nice: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProcessAction {
    Kill,
    Kill9,
    Suspend,
    Resume,
}

pub struct ReniceDraft {
    pub target: ProcessTarget,
    pub value: TextEdit,
    pub error: Option<String>,
}

pub(crate) fn now_hms() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hh = (secs / 3600) % 24;
    let mm = (secs % 3600) / 60;
    let ss = secs % 60;
    format!("{hh:02}:{mm:02}:{ss:02}")
}

/// 校验 renice 输入（原版范围 -20 ~ 19）
pub fn parse_renice_value(raw: &str) -> Result<i32, String> {
    match raw.trim().parse::<i32>() {
        Ok(v) if (-20..=19).contains(&v) => Ok(v),
        _ => Err("Nice 值需为 -20 到 19 的整数".into()),
    }
}
