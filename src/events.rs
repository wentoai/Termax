//! 后台任务 → UI 事件队列
//!
//! 后台线程（SSH 会话、本地 PTY 等）只把轻量事件推入队列并唤醒 Rune 的 `poll`，
//! 不在后台线程里直接操作 UI 状态；`poll` 在主线程统一消费事件、更新 `State`。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use rune::Waker;

/// 后台事件类型
#[derive(Debug, Clone)]
pub enum BackendEvent {
    /// 会话有新的终端输出（内容已写入对应的 `TermCore`）
    Output { session_id: String },
    /// 会话认证/Shell 启动完成
    Ready { session_id: String },
    /// 会话出错或断开
    Error { session_id: String, error: String },
    /// SFTP 远程编辑自动上传完成
    SftpEditUploaded {
        session_id: String,
        remote_path: String,
        success: bool,
        error: Option<String>,
    },
}

static QUEUE: Mutex<Vec<BackendEvent>> = Mutex::new(Vec::new());
static NOTIFIED: AtomicBool = AtomicBool::new(false);
static WAKER: OnceLock<Waker> = OnceLock::new();

/// 注册 Rune 的唤醒函数（在 `AppSpec::setup` 中调用一次）
pub fn set_waker(waker: Waker) {
    let _ = WAKER.set(waker);
}

fn wake() {
    if let Some(w) = WAKER.get() {
        w();
    }
}

/// 后台线程投递事件，并唤醒 UI 线程
pub fn emit(event: BackendEvent) {
    if let Ok(mut q) = QUEUE.lock() {
        q.push(event);
    }
    // 合并同一批通知：只有从 false → true 的那次才真正唤醒 UI
    if !NOTIFIED.swap(true, Ordering::AcqRel) {
        wake();
    }
}

/// UI 线程消费全部待处理事件
pub fn drain() -> Vec<BackendEvent> {
    let events = match QUEUE.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    };
    NOTIFIED.store(false, Ordering::Release);
    // 防止在 take 与 store(false) 之间又有新事件被丢弃唤醒
    let has_more = QUEUE.lock().map(|q| !q.is_empty()).unwrap_or(false);
    if has_more && !NOTIFIED.swap(true, Ordering::AcqRel) {
        wake();
    }
    events
}
