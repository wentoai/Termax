//! 更新器平台后端构造：Windows/Linux/macOS/Android 适配。

use super::*;

/// 构造 OS 平台更新后端
#[cfg(windows)]
pub(crate) fn platform_for_exe(
    exe: &Path,
    config: UpdaterConfig,
    feed: Arc<dyn Feed>,
    transport: Arc<dyn Transport>,
    store: Arc<dyn UpdateStore>,
    hooks: Arc<dyn UpdateHooks>,
) -> Option<Arc<dyn Platform>> {
    rune_update::windows::WindowsPlatform::build(
        exe,
        config,
        feed,
        transport,
        Some(store),
        Some(hooks),
        rune_update::windows::WindowsOptions::default(),
    )
    .map(|p| p as Arc<dyn Platform>)
}

#[cfg(target_os = "linux")]
pub(crate) fn platform_for_exe(
    exe: &Path,
    config: UpdaterConfig,
    feed: Arc<dyn Feed>,
    transport: Arc<dyn Transport>,
    store: Arc<dyn UpdateStore>,
    hooks: Arc<dyn UpdateHooks>,
) -> Option<Arc<dyn Platform>> {
    use rune_update::engine::UpdateEngine;
    let linux_cfg = rune_update::linux::LinuxUpdateConfig::from_updater(&config);
    let engine = Arc::new(UpdateEngine::new(config, feed, transport, store));
    rune_update::linux::Linux::with_engine(exe, linux_cfg, engine, hooks)
        .map(|p| Arc::new(p) as Arc<dyn Platform>)
}

#[cfg(target_os = "macos")]
pub(crate) fn platform_for_exe(
    exe: &Path,
    config: UpdaterConfig,
    feed: Arc<dyn Feed>,
    transport: Arc<dyn Transport>,
    store: Arc<dyn UpdateStore>,
    hooks: Arc<dyn UpdateHooks>,
) -> Option<Arc<dyn Platform>> {
    use rune_update::engine::UpdateEngine;
    let engine = Arc::new(UpdateEngine::new(
        config.clone(),
        feed,
        transport,
        store.clone(),
    ));
    rune_update::macos::MacPlatform::from_bundle(
        exe,
        config,
        rune_update::macos::MacUpdateConfig::default(),
        Some(engine),
        store,
        hooks,
    )
    .map(|p| Arc::new(p) as Arc<dyn Platform>)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub(crate) fn platform_for_exe(
    _exe: &Path,
    _config: UpdaterConfig,
    _feed: Arc<dyn Feed>,
    _transport: Arc<dyn Transport>,
    _store: Arc<dyn UpdateStore>,
    _hooks: Arc<dyn UpdateHooks>,
) -> Option<Arc<dyn Platform>> {
    None
}

/// 在后台工作线程中构造平台更新器（由 `UpdaterService` 调用）
pub fn build_platform() -> Option<Arc<dyn Platform>> {
    if !platform_enabled() {
        return None;
    }
    let keys = configured_public_keys();
    if keys.is_empty() {
        return None;
    }
    let config = updater_config(keys);
    let exe = std::env::current_exe().ok()?;
    let feed = make_feed();
    let transport: Arc<dyn Transport> = Arc::new(UreqTransport::new());
    let store = open_store(&config);
    let hooks: Arc<dyn UpdateHooks> = Arc::new(DefaultHooks);
    platform_for_exe(&exe, config, feed, transport, store, hooks)
}

pub(crate) fn start_service(handle: AppHandle<State>, tx_waker: &Tx) -> UpdaterService {
    let config = updater_config(configured_public_keys());
    let store = open_store(&config);

    let quit_handle = handle.clone();
    let quit_requester: QuitRequester = Arc::new(move |_attempt, reply| {
        let reply_slot = Arc::new(Mutex::new(Some(reply)));
        let wake_after = quit_handle.clone();
        quit_handle.request_quit_then(QuitReason::Update, move |approved| {
            let decision = if approved {
                QuitDecision::Approved
            } else {
                QuitDecision::Cancelled
            };
            if let Some(cb) = reply_slot.lock().unwrap_or_else(|e| e.into_inner()).take() {
                cb(decision);
            }
            wake_after.update(|s: &mut State, tx: &mut Tx| {
                s.poll_updater(tx);
            });
        });
    });

    let wake_handle = handle;
    let waker: Waker = Arc::new(move || {
        wake_handle.update(|s: &mut State, tx: &mut Tx| {
            s.poll_updater(tx);
        });
    });

    let _ = tx_waker;
    UpdaterService::start(
        &config,
        Box::new(build_platform),
        Some(store),
        Some(Arc::new(DefaultHooks)),
        Some(quit_requester),
        Some(waker),
    )
}
