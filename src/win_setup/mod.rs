//! Windows 自定义安装向导（Rune `win-setup` 覆盖安装器前端）
//!
//! 双击 `setup.exe` 或带 `--install-windows` 且未指定 `--root` / `--quiet` 时，
//! 启动原生 Win32 自绘向导：欢迎与安装目录选择、桌面快捷方式/安装后启动选项、
//! 安装进度动画、完成/失败页；实际解压与注册仍由 `rune-update` 的静默安装模式完成。

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

use rune_update::apply::{ApplyHostConfig, run_if_asked_with};
use rune_update::win_install::{ProductSpec, overlay};
use rune_update::windows::supervisor::SupervisorConfig;

static INSTALL_RESULT: Mutex<Option<(i32, String)>> = Mutex::new(None);

mod pick_dir;
mod wizard;

use pick_dir::*;

pub fn run() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    if should_show_wizard(&args) {
        std::process::exit(wizard::run_wizard());
    }

    let make_product = || {
        Some(
            ProductSpec::new(
                "Termax",
                "com.termax.desktop",
                "termax.exe",
                env!("CARGO_PKG_VERSION"),
            )
            .with_shortcut_basename("Termax")
            .with_app_artifact("termax", "desktop")
            .with_channels("stable", "stable")
            .with_publisher("Termax")
            .with_protected_data_dirs(vec![crate::storage::db::app_data_dir()]),
        )
    };
    let cfg =
        ApplyHostConfig::new(|| Some(crate::storage::db::app_data_dir())).with_windows(move || {
            SupervisorConfig {
                product: make_product(),
                ..SupervisorConfig::default()
            }
        });
    run_if_asked_with(cfg);
}
