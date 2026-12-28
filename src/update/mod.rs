//! 应用内更新：接入 `rune-update`（Ed25519 签名校验、断点分块下载、平台安装与重启交接）
//!
//! 发布形态：
//! - 签名清单 `latest.json` 由 CI 通过 `rune-update-sign manifest --from-bundle ...` 生成并上传到 GitHub Releases；
//! - 运行时公钥通过构建期环境变量 `TERMAX_UPDATE_PUBLIC_KEY`（base64 或 hex，多个用逗号分隔）嵌入，
//!   也可用运行时环境变量覆盖（便于本地联调）；
//! - 更新清单地址默认为 GitHub Releases 最新版本的 `latest.json`，可用 `TERMAX_UPDATE_FEED_URL` 覆盖；
//! - 开发构建默认禁用真实平台安装器，避免误替换 `target/debug` 下的开发二进制（`TERMAX_UPDATE_ALLOW_DEV=1` 可强制启用）。

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine as _;
use rune::{AppHandle, QuitReason, Tx, Waker};
use rune_update::config::UpdaterConfig;
use rune_update::feed::{Feed, GitHubReleasesFeed, StaticJsonFeed};
use rune_update::hooks::{DefaultHooks, UpdateHooks};
use rune_update::machine::View;
use rune_update::model::{
    BuildChannel, InstallKind, LinuxPkgKind, TargetArch, TargetOs, TargetPlatform,
};
use rune_update::platform::Platform;
use rune_update::service::{Answer, QuitDecision, QuitRequester, UpdaterService};
use rune_update::store::{FileUpdateStore, UpdateStore};
use rune_update::transport::{Transport, UreqTransport};
use rune_update::trust::{SignatureMode, TrustPolicy};

use crate::app::State;
use crate::i18n::t;

/// 应用标识（与 `rune bundle` 的 `id` 保持一致）
mod model;
mod platform;
mod state;
#[cfg(test)]
mod tests;

pub(crate) use model::*;
pub(crate) use platform::*;
