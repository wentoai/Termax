//! 更新器配置、清单解析、平台判断与 UI 状态模型。

use super::*;

pub const APP_ID: &str = "com.termax.desktop";
/// 清单中的 app slug
pub const APP_SLUG: &str = "termax";
/// 清单中的 artifact 名称
pub const ARTIFACT: &str = "desktop";
/// 发布通道
pub const CHANNEL: &str = "stable";
/// 当前版本（与 Cargo.toml 保持一致）
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) const DEFAULT_FEED_URL: &str =
    "https://github.com/openmaxnet/Termax/releases/latest/download/latest.json";

/// 更新界面状态
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateUiState {
    /// 尚未检查
    Idle,
    /// 正在检查版本信息
    Checking,
    /// 已是最新版本
    UpToDate,
    /// 发现新版本但当前平台不执行自动安装（如外部安装包）
    Available { version: String },
    /// 正在下载并校验更新包
    Downloading {
        version: String,
        downloaded: u64,
        total: u64,
    },
    /// 已下载并通过签名校验，等待重启安装
    Ready { version: String },
    /// 正在安装
    Installing { version: String },
    /// 当前构建不支持应用内更新
    Disabled,
    /// 失败信息
    Error(String),
}

impl UpdateUiState {
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Checking | Self::Downloading { .. } | Self::Installing { .. }
        )
    }

    /// 生成本地化状态描述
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
                fill(
                    "update.downloading",
                    &[
                        ("{version}", version.clone()),
                        ("{percent}", format!("{percent:.0}")),
                        ("{done}", human_size(*downloaded)),
                        ("{total}", human_size(*total)),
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

pub(crate) fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= KB * KB {
        format!("{:.1} MB", b / (KB * KB))
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

/// 当前运行平台描述（用于清单目标匹配；Windows 走捆绑包，Linux 走 AppImage 候选）
pub fn current_target_platform() -> TargetPlatform {
    let os = TargetOs::current().unwrap_or(TargetOs::Linux);
    let arch = TargetArch::current().unwrap_or(TargetArch::X86_64);
    let install = match os {
        TargetOs::Macos => InstallKind::MacosApp,
        TargetOs::Windows => InstallKind::WindowsBundle,
        TargetOs::Linux => InstallKind::Linux(LinuxPkgKind::Unknown),
    };
    TargetPlatform { os, arch, install }
}

/// 解析公钥列表（支持标准 base64 或 64 位十六进制，逗号/分号/空白分隔）
pub fn parse_public_keys(raw: &str) -> Vec<[u8; 32]> {
    let mut keys = Vec::new();
    for token in raw.split(|c: char| c == ',' || c == ';' || c.is_whitespace()) {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        if let Some(key) = decode_key_token(token) {
            keys.push(key);
        }
    }
    keys
}

pub(crate) fn decode_key_token(token: &str) -> Option<[u8; 32]> {
    if token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut out = [0u8; 32];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = u8::from_str_radix(&token[i * 2..i * 2 + 2], 16).ok()?;
        }
        return Some(out);
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(token)
        .ok()?;
    let arr: [u8; 32] = bytes.try_into().ok()?;
    Some(arr)
}

/// 读取构建期/运行时配置的更新签名公钥
pub fn configured_public_keys() -> Vec<[u8; 32]> {
    let runtime = std::env::var("TERMAX_UPDATE_PUBLIC_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let raw = runtime
        .or_else(|| option_env!("TERMAX_UPDATE_PUBLIC_KEY").map(str::to_owned))
        .unwrap_or_default();
    parse_public_keys(&raw)
}

/// 更新清单地址
pub fn feed_url_override() -> Option<String> {
    std::env::var("TERMAX_UPDATE_FEED_URL")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

/// 根据环境构造默认 feed（GitHub Releases CDN 或自定义静态清单）
pub fn make_feed() -> Arc<dyn Feed> {
    match feed_url_override() {
        Some(url) => {
            Arc::new(StaticJsonFeed::new(url).with_expected_identity(APP_SLUG, ARTIFACT, CHANNEL))
        }
        None => Arc::new(GitHubReleasesFeed::latest_download("openmaxnet", "Termax")),
    }
}

/// 更新缓存与状态目录（沿用 Termax 数据目录）
pub fn updates_dir() -> Option<std::path::PathBuf> {
    Some(crate::storage::db::app_data_dir().join("updates"))
}

/// 构造更新器配置
pub fn updater_config(public_keys: Vec<[u8; 32]>) -> UpdaterConfig {
    let mut cfg = UpdaterConfig::new("Termax", VERSION);
    cfg.app_slug = APP_SLUG.to_owned();
    cfg.bundle_id = APP_ID.to_owned();
    cfg.build_channel = BuildChannel::Stable;
    cfg.feed_channel = CHANNEL.to_owned();
    cfg.auto_check = false;
    cfg.initial_delay = Duration::from_secs(3600);
    cfg.check_interval = Duration::from_secs(3600);
    cfg.trust = TrustPolicy {
        ed25519_public_keys: public_keys,
        signature_mode: SignatureMode::Required,
        enforce_monotonic_sequence: true,
        ..TrustPolicy::default()
    };
    if let Some(dir) = updates_dir() {
        cfg.updates_dir = Some(dir);
    }
    cfg
}

pub(crate) fn open_store(config: &UpdaterConfig) -> Arc<dyn UpdateStore> {
    let dir = config
        .updates_dir
        .clone()
        .or_else(updates_dir)
        .unwrap_or_else(|| std::env::temp_dir().join("termax-updates"));
    let _ = std::fs::create_dir_all(&dir);
    Arc::new(FileUpdateStore::new(dir.join("updater-store.json")))
}

/// 是否允许在当前构建启用真实平台安装器
pub fn platform_enabled() -> bool {
    if cfg!(debug_assertions) {
        return std::env::var("TERMAX_UPDATE_ALLOW_DEV")
            .ok()
            .is_some_and(|v| v == "1");
    }
    true
}

/// 是否已配置更新签名公钥
pub fn is_configured() -> bool {
    !configured_public_keys().is_empty()
}
