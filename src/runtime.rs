//! 全局 tokio 运行时
//!
//! Rune 的 UI 事件循环运行在主线程，SSH/SFTP 等异步任务交给独立的后台多线程
//! tokio runtime 执行，结果通过 [`crate::events`] 唤醒 UI 的 `poll`。

use std::future::Future;
use std::sync::OnceLock;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// 获取全局 tokio runtime（首次调用时创建）
pub fn rt() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .thread_name("termax-worker")
            .enable_all()
            .build()
            .expect("failed to build tokio runtime")
    })
}

/// 在后台 runtime 中 spawn 一个异步任务
pub fn spawn<F>(future: F) -> tokio::task::JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    rt().spawn(future)
}
