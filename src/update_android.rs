//! Android 构建的更新模块占位：移动端由应用商店/APK 安装更新，不接入 `rune-update`
//! 桌面平台后端（`rune-update` 依赖在 Android 上不参与编译）。

use rune::Tx;

use crate::app::State;
use crate::i18n::t;

/// 当前版本（与 Cargo.toml 保持一致）
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 更新界面状态（与桌面端保持相同类型，供设置 → 关于复用）
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateUiState {
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
    },
    Downloading {
        version: String,
        downloaded: u64,
        total: u64,
    },
    Ready {
        version: String,
    },
    Installing {
        version: String,
    },
    Disabled,
    Error(String),
}

impl UpdateUiState {
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Checking | Self::Downloading { .. } | Self::Installing { .. }
        )
    }

    pub fn describe(&self, locale: &str) -> String {
        let fill = |key: &str, pairs: &[(&str, String)]| -> String {
            let mut out = t(locale, key).to_string();
            for (k, v) in pairs {
                out = out.replace(k, v);
            }
            out
        };
        match self {
            Self::Idle => t(locale, "update.idle").to_string(),
            Self::Checking => t(locale, "update.checking").to_string(),
            Self::UpToDate => t(locale, "update.upToDate").to_string(),
            Self::Available { version } => {
                fill("update.available", &[("{version}", version.clone())])
            }
            Self::Downloading {
                version,
                downloaded,
                total,
            } => {
                let total_u = (*total).max(1);
                let percent = ((*downloaded).min(total_u) as f64 / total_u as f64 * 100.0).round();
                let human = |bytes: u64| {
                    const KB: f64 = 1024.0;
                    let b = bytes as f64;
                    if b >= KB * KB {
                        format!("{:.1} MB", b / (KB * KB))
                    } else if b >= KB {
                        format!("{:.1} KB", b / KB)
                    } else {
                        format!("{bytes} B")
                    }
                };
                fill(
                    "update.downloading",
                    &[
                        ("{version}", version.clone()),
                        ("{percent}", format!("{percent:.0}")),
                        ("{done}", human(*downloaded)),
                        ("{total}", human(*total)),
                    ],
                )
            }
            Self::Ready { version } => fill("update.ready", &[("{version}", version.clone())]),
            Self::Installing { version } => {
                fill("update.installing", &[("{version}", version.clone())])
            }
            Self::Disabled => t(locale, "update.disabled").to_string(),
            Self::Error(msg) => fill("update.failed", &[("{error}", msg.clone())]),
        }
    }
}

/// Android 不支持桌面端自更新
pub fn platform_enabled() -> bool {
    false
}

pub fn is_configured() -> bool {
    false
}

impl State {
    pub fn check_updates(&mut self, _tx: &mut Tx) {
        self.update_state = UpdateUiState::Disabled;
    }

    pub fn install_update(&mut self, _tx: &mut Tx) {}

    pub fn poll_updater(&mut self, _tx: &mut Tx) -> bool {
        false
    }

    pub fn notify_updater_quit(&mut self) {}
}
