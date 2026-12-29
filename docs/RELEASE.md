# Termax Rune 发布与实机验证清单

本文记录发布流水线需要仓库维护者提供的配置（Secrets / Variables），以及需要在
macOS / Linux 主机上完成的验证步骤。本地已完成的部分见 `README.md`。

## 1. Rune 版本固定

`Cargo.toml` 已固定 Rune 提交：
`rev = "7aaba6d9a315a96c9e5dc25e360af728f40d3a34"`，`rune`、`rune-update` 与
`build-dependencies` 使用同一提交，保证本地与 CI 可复现构建。CI 工作流默认也使用
同一 rev（可在仓库 Variables 中设置 `RUNE_REV` 覆盖，但需与 `Cargo.toml` 保持一致）。

升级 Rune 时：更新 `Cargo.toml` 中所有 Rune 依赖的 `rev`，运行 `cargo update -p rune`，
并同步更新发布工作流的默认 rev 与 `docs/RELEASE.md`。

## 2. Windows 自动发布流水线（`.github/workflows/rune-release.yml`）

### 触发方式

- **推送 `main`**：读取 `Cargo.toml` 的 `version`，生成 `rune-v<version>` 标签；若该标签尚不存在，自动构建 Windows 安装包与便携包并发布 GitHub Release。
- **推送 `rune-v*` 标签**：按该标签构建并发布 Release。
- **`workflow_dispatch`**：可指定已有标签、`sequence` 与是否创建 Release。

### 更新日志

- 若存在 `docs/release-notes/<tag>.md`，直接作为 Release 说明使用；
- 否则由 `scripts/release-notes.sh <tag>` 根据上一个 `rune-v*` 标签以来的提交记录，按
  **新增 / 移除 / 优化 / 重写 / 修复 / 其他** 分类生成；
- 新版本发布前建议在 `docs/release-notes/rune-v<version>.md` 写入人工整理的结构化更新日志。

### 必需的 Secrets / Variables

| 名称 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `TERMAX_UPDATE_SIGNING_KEY` | Secret | 发布自更新时必填 | base64 编码的 32 字节 Ed25519 签名种子（`rune-update-sign keygen --out seed.txt` 生成文件内容）；未配置时跳过 `latest.json` 生成，安装包仍会发布 |
| `TERMAX_UPDATE_PUBLIC_KEY` | Variable | 是（随构建内嵌） | 对应的 base64 公钥（`keygen` 输出的 `public_key_base64`），随 `rune bundle` 构建内嵌到应用 |
| `RUNE_REV` | Variable | 可选 | 固定 Rune commit，默认与 `Cargo.toml` 固定 rev 一致 |
| `WINDOWS_SIGN_PFX` / `WINDOWS_SIGN_PFX_PASS` / `WINDOWS_SIGN_SHA1` | Secret | 可选 | Windows Authenticode 签名（未配置时生成未签名包） |
| `APPLE_SIGN_IDENTITY` / `APPLE_NOTARY_PROFILE`（或 `APPLE_NOTARY_KEY` + `APPLE_NOTARY_KEY_ID` + `APPLE_NOTARY_ISSUER_ID`） | Secret | 可选 | macOS codesign + notarization |

生成密钥：

```sh
rune-update-sign keygen --out seed.txt
# 把 seed.txt 内容配置为 TERMAX_UPDATE_SIGNING_KEY（Secret）
# 把 public_key_base64 配置为 TERMAX_UPDATE_PUBLIC_KEY（Variable）
```

流水线步骤：
1. `prepare`：解析标签、版本号与清单 sequence，决定是否自动发布；
2. `bundle`：Windows runner 运行 `rune bundle --format win-setup,win-zip`，上传 `.bundle.json` 回执、安装包与便携包；
3. `release`：汇总回执，通过 `rune-update-sign manifest --from-bundle ...` 生成签名 `latest.json`（配置签名密钥时），生成结构化更新日志并发布 GitHub Release。

> 当前自动 Release 只构建 Windows 产物；Linux / macOS / Android 可在对应平台本地构建，暂未纳入自动发布矩阵。

`sequence`：自动发布使用递增的 workflow run number；`workflow_dispatch` 可输入更大的 `sequence`
（防回滚校验）。应用内更新签名验证失败会直接拒绝更新。

## 3. Android 本地构建

### 必需的 Secrets

| 名称 | 必填 | 说明 |
| --- | --- | --- |
| `RUNE_ANDROID_KEYSTORE_BASE64` | 发布必填 | base64 编码的 `.jks` release keystore |
| `RUNE_ANDROID_STORE_PASS` | 发布必填 | keystore 密码 |
| `RUNE_ANDROID_KEY_ALIAS` | 发布必填 | key alias |
| `RUNE_ANDROID_KEY_PASS` | 可选 | key 密码（默认与 store 密码相同） |

缺少签名凭据时工作流回退为 debug 签名构建（仅测试用）。

生成 keystore 并转为 base64：

```sh
keytool -genkeypair -v -keystore android-release.jks -alias termax \
  -keyalg RSA -keysize 2048 -validity 10000 -storepass "<密码>" -keypass "<密码>" \
  -dname "CN=Termax, O=Termax, C=CN"
base64 -w0 android-release.jks > android-release.jks.b64
```

Android 可本地执行 `rune android build --abi arm64-v8a,x86_64` 构建通用 APK（当前未纳入自动 Release 流水线）。

本地已验证：
- `cargo check --target x86_64-linux-android`
- `rune android build --abi x86_64`（debug APK）
- `rune android build --abi arm64-v8a`（debug APK）
- `rune android build --release --abi x86_64`（使用临时测试 keystore，`apksigner verify --print-certs`
  确认 V3 签名证书为测试证书；生产仍须配置上面的 Secrets）
- debug APK 已在 Pixel_10_Pro 模拟器上验证启动、SQLite 初始化与本地 `sh` 终端

本地桌面发布链路已验证（Windows）：
- `rune bundle --bin-path target/debug/termax.exe --format win-zip --json` 生成安装包与 `.bundle.json` 回执
- `rune-update-sign manifest --from-bundle ...` 使用临时 Ed25519 种子生成签名 `latest.json`
- `.github/workflows/ci.yml`、`rune-release.yml` 已通过 YAML 解析校验

## 4. macOS / Linux 实机验证清单（尚未在本机执行）

当前开发环境为 Windows，以下步骤需要在对应主机（或 GitHub Actions 矩阵）执行：

### macOS

1. 安装 Xcode Command Line Tools、Rust stable（与 CI 一致）。
2. 准备固定 rev 的 Rune（`Cargo.toml` 已通过 git rev 自动拉取）。
3. 运行：
   ```sh
   cargo test
   cargo run -- --scene demo --snap /tmp/termax-macos.png
   cargo install --git https://github.com/anomalyco/rune --rev 7aaba6d9a315a96c9e5dc25e360af728f40d3a34 rune-cli
   rune bundle --format app,app-zip,dmg --json
   ```
4. 签名/公证（可选但发布必需）：配置 `APPLE_SIGN_IDENTITY`、`APPLE_NOTARY_PROFILE` 后
   使用 `--sign-identity <id> --notarize` 重新打包。
5. 自更新：提供已签名 `latest.json` 的静态地址，以
   `TERMAX_UPDATE_PUBLIC_KEY=<公钥> TERMAX_UPDATE_FEED_URL=<url> TERMAX_UPDATE_ALLOW_DEV=1`
   运行 `cargo run --release`，验证「设置 → 关于 → 检查更新 / 重启并更新」。
   注意 `rune-update` macOS 后端要求运行在 `.app` bundle 内且 bundle id 为
   `com.termax.desktop`。

### Linux

1. 安装系统依赖（Rune Linux 运行库，参考 Rune README / `rune doctor`）：
   `libxkbcommon0`、`libwayland-client0` 等。
2. 运行：
   ```sh
   cargo test
   cargo run -- --scene demo --snap /tmp/termax-linux.png
   cargo install --git https://github.com/anomalyco/rune --rev 7aaba6d9a315a96c9e5dc25e360af728f40d3a34 rune-cli
   rune bundle --format appimage,tar-gz,deb --json
   ```
3. AppImage 打包需要 `appimagetool`（或 `--appimagetool` / `APPIMAGE_RUNTIME_FILE`）。
4. 自更新：安装生成的 AppImage / `.deb` 后，用本地静态清单地址
   （`TERMAX_UPDATE_FEED_URL`）验证检查、下载、重启安装；未安装布局下可通过
   `TERMAX_UPDATE_ALLOW_DEV=1` 做开发联调。

## 5. 仍待完成的外部验证项

- 发布流水线首次真实执行并确认 Secrets / Variables 配置（需要仓库维护者提供）。
- Android 真机验证（当前开发机无真机；模拟器验证已完成）与生产 keystore 签名。
- Linux/macOS 实机与自更新平台回归（下载、验签、替换 bundle、重启）。
