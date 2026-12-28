#![deny(unsafe_code)]
#![allow(dead_code)]

//! Termax Rune 应用库入口：模块声明、启动流程与 Android JNI 入口。

mod app;
mod dialogs;
mod dirsize;
mod error;
mod events;
mod i18n;
mod icons;
mod local;
mod manager_views;
mod monitor;
mod prefs;
mod runtime;
mod sftp;
mod sftp_view;
mod ssh;
mod storage;
mod sysinfo;
mod terminal;
mod terminal_view;
mod theme;
mod tokens;
mod tools_views;
mod ui;
#[cfg(not(target_os = "android"))]
mod update;
#[cfg(target_os = "android")]
#[path = "update_android.rs"]
mod update;
#[cfg(target_os = "windows")]
mod win_setup;

use app::State;
use rune::AppSpec;

/// 数据目录（与 SQLite / 更新存储共用）
pub fn app_data_dir() -> std::path::PathBuf {
    storage::db::app_data_dir()
}

/// Windows 安装器 / 更新交接 CLI 入口（`--install-windows`、`--uninstall`、`--apply-update` 与
/// 自解压 `setup.exe`）。必须在 GUI 与存储初始化之前调用。
#[cfg(target_os = "windows")]
pub fn run_windows_install_cli() {
    win_setup::run();
}

/// 启动 Termax（桌面二进制与 Android `JNI_OnLoad` 共用入口）
pub fn start() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    // Windows：使用构建脚本嵌入到 exe 的资源图标（ID 1）作为窗口 / 任务栏 / Alt+Tab 图标
    #[cfg(target_os = "windows")]
    rune::set_app_icon_resource(1);

    // 沿用同一数据目录与 SQLite schema，保证已有配置/凭证可继续使用
    if let Err(e) = storage::db::init_db() {
        log::error!("[setup] 数据库初始化失败: {e}");
    }
    storage::migration::migrate_credentials();

    let prefs = prefs::open_prefs();
    let settings = {
        let guard = prefs.lock().unwrap_or_else(|e| e.into_inner());
        prefs::AppSettings::load(&guard)
    };
    #[cfg(not(target_os = "android"))]
    let saved_placement = if settings.remember_window_size {
        let guard = prefs.lock().unwrap_or_else(|e| e.into_inner());
        prefs::load_placement(&guard)
    } else {
        None
    };

    let initial_size = if cfg!(target_os = "android") {
        (390.0, 844.0)
    } else {
        (1100.0, 720.0)
    };
    let mut spec = AppSpec::new("Termax", initial_size, State::default, app::view);
    #[cfg(not(target_os = "android"))]
    {
        spec.min_size = Some((760.0, 480.0));
    }
    spec.scenes = &[
        ("demo", app::demo_scene),
        ("sftp", app::sftp_demo_scene),
        ("mobile", app::mobile_scene),
        ("mobile-terminal", app::mobile_terminal_scene),
        ("monitor", app::monitor_demo_scene),
        ("debug", app::debug_demo_scene),
    ];
    spec.setup = Some(|_s: &mut State, waker| {
        events::set_waker(waker);
    });
    spec.poll = Some(app::poll);

    #[allow(unused_mut)]
    let mut app = rune::App::new(spec)
        .on_ime(app::on_ime)
        .on_quit_request_with_reason(app::on_quit_request)
        .on_quit(app::on_quit);
    #[cfg(not(target_os = "android"))]
    {
        app = app
            .titlebar(rune::Titlebar::new(32.0).own_frame(true).controls(false))
            .on_placement(app::on_placement);
        if let Some(placement) = saved_placement {
            app = app.window_placement(placement);
        }
    }
    let handle = app.handle();
    let init_prefs = prefs.clone();
    let init_handle = handle.clone();
    let ready_handle = handle.clone();
    app.init(move || {
        let mut state = State::new(init_prefs, settings);
        state.app_handle = Some(init_handle.clone());
        state
    })
    .on_ready(move |_| {
        let handle = ready_handle.clone();
        handle.update(|s, tx| {
            // 启动首帧之后应用自定义终端字体，避免阻塞首帧
            s.apply_fonts(tx);
            // 启动时自动检查更新（仅真实窗口、已打包发布且配置了签名公钥时）
            if s.settings.auto_check_update
                && !rune::is_headless()
                && update::platform_enabled()
                && update::is_configured()
            {
                s.check_updates(tx);
            }
            tx.request_poll();
        });
    })
    .run();
}

// Android：导出 JNI_OnLoad，由 dev.rune.RuneView 加载 libtermax.so 后回调 `start`
rune::android_main!(start);
