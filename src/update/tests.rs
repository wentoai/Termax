//! 更新器签名校验与配置解析单元测试。

use super::*;

use std::io::{Cursor, Read};

use rune_update::engine::UpdateEngine;
use rune_update::feed::FeedOutcome;
use rune_update::packaging::manifest::{
    ManifestBuildInput, TargetArtifactInput, build_and_sign_manifest, generate_keypair,
    sha256_checksum,
};
use rune_update::store::MemoryUpdateStore;
use rune_update::transport::{HttpRequest, HttpResponse, TransportError};

struct MemoryTransport {
    status: u16,
    body: Vec<u8>,
}

impl Transport for MemoryTransport {
    fn get(&self, _req: &HttpRequest) -> Result<HttpResponse, TransportError> {
        let body: Box<dyn Read + Send> = Box::new(Cursor::new(self.body.clone()));
        Ok(HttpResponse {
            status: self.status,
            headers: vec![("content-type".into(), "application/json".into())],
            body,
        })
    }
}

fn sample_manifest(secret: &[u8; 32], version: &str) -> String {
    let payload = b"termax-release-payload";
    let checksum = sha256_checksum(payload);
    let size = payload.len() as u64;
    let targets = [
        "windows-x86_64",
        "windows-x64-zst",
        "windows-x64-setup",
        "darwin-x86_64",
        "darwin-aarch64",
        "darwin-x86_64-dmg",
        "linux-x64-appimage",
        "linux-x86_64-appimage",
        "linux-x86_64",
        "linux-aarch64",
        "linux-arm64-appimage",
    ]
    .into_iter()
    .map(|key| TargetArtifactInput {
        target_key: key.to_owned(),
        url: format!("https://updates.termax.test/termax-{version}-{key}.zip"),
        size,
        checksum,
        patches: Vec::new(),
    })
    .collect();
    build_and_sign_manifest(
        &ManifestBuildInput {
            app: APP_SLUG.to_owned(),
            artifact: ARTIFACT.to_owned(),
            channel: CHANNEL.to_owned(),
            sequence: 7,
            version: version.to_owned(),
            rollout_percent: 100,
            required: false,
            notes: Some("Termax test release".into()),
            targets,
        },
        Some(secret),
    )
    .expect("manifest")
}

fn engine_for(manifest_json: String, public_keys: Vec<[u8; 32]>) -> UpdateEngine {
    let config = updater_config(public_keys);
    let feed = Arc::new(
        StaticJsonFeed::new("https://updates.termax.test/latest.json")
            .with_expected_identity(APP_SLUG, ARTIFACT, CHANNEL),
    );
    let transport = Arc::new(MemoryTransport {
        status: 200,
        body: manifest_json.into_bytes(),
    });
    UpdateEngine::new(
        config,
        feed,
        transport,
        Arc::new(MemoryUpdateStore::default()),
    )
}

#[test]
fn signed_manifest_is_verified_and_offered() {
    let kp = generate_keypair().expect("keypair");
    let manifest = sample_manifest(kp.secret_key(), "9.9.9");
    let engine = engine_for(manifest, vec![kp.public_key]);
    let outcome = engine
        .check_feed(current_target_platform(), &[])
        .expect("feed check");
    match outcome {
        FeedOutcome::Available(cand) => {
            assert_eq!(cand.offer.version, "9.9.9");
            assert_eq!(cand.app, APP_SLUG);
            assert_eq!(cand.artifact, ARTIFACT);
            assert_eq!(cand.channel, CHANNEL);
            assert!(cand.offer.notes.as_deref().unwrap_or("").contains("Termax"));
        }
        other => panic!("expected Available, got {other:?}"),
    }
}

#[test]
fn tampered_manifest_is_rejected() {
    let kp = generate_keypair().expect("keypair");
    let manifest = sample_manifest(kp.secret_key(), "9.9.9");
    // 不重新签名，直接篡改版本号应被 Ed25519 校验拒绝
    let tampered = manifest.replace("9.9.9", "9.9.8");
    assert_ne!(tampered, manifest);
    let engine = engine_for(tampered, vec![kp.public_key]);
    let err = engine
        .check_feed(current_target_platform(), &[])
        .expect_err("tampered manifest must fail verification");
    let text = err.to_string();
    assert!(
        text.contains("signature") || text.contains("verification") || text.contains("签名"),
        "unexpected error: {text}"
    );
}

#[test]
fn wrong_public_key_is_rejected() {
    let signer = generate_keypair().expect("keypair");
    let other = generate_keypair().expect("keypair");
    let manifest = sample_manifest(signer.secret_key(), "9.9.9");
    let engine = engine_for(manifest, vec![other.public_key]);
    assert!(engine.check_feed(current_target_platform(), &[]).is_err());
}

#[test]
fn public_keys_parse_base64_and_hex() {
    let kp = generate_keypair().expect("keypair");
    let b64 = kp.public_key_base64();
    let hex = kp.public_key_hex();
    let parsed = parse_public_keys(&format!("{b64}, {hex};invalid"));
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0], kp.public_key);
    assert_eq!(parsed[1], kp.public_key);
}

#[test]
fn update_state_describes_in_zh_and_en() {
    let st = UpdateUiState::Downloading {
        version: "0.2.0".into(),
        downloaded: 1024 * 1024,
        total: 2 * 1024 * 1024,
    };
    let zh = st.describe("zh-CN");
    assert!(zh.contains("0.2.0") && zh.contains("50%"), "{zh}");
    let en = st.describe("en-US");
    assert!(en.contains("0.2.0") && en.contains("50%"), "{en}");
    let ready = UpdateUiState::Ready {
        version: "0.2.0".into(),
    };
    assert!(ready.describe("en-US").contains("0.2.0"));
    assert!(UpdateUiState::Checking.is_busy());
    assert!(!UpdateUiState::Idle.is_busy());
}
