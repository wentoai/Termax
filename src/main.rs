#![forbid(unsafe_code)]
// 发布构建使用 Windows GUI 子系统，避免双击安装包或桌面应用时弹出控制台窗口；
// debug 构建保留控制台便于开发调试与 `--snap` / 日志输出。
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! Termax 可执行入口：Windows 先处理安装/更新 CLI，再启动桌面或 Android 应用。

fn main() {
    #[cfg(target_os = "windows")]
    termax::run_windows_install_cli();
    termax::start();
}
