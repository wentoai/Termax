<p align="center">
  <img src="assets/icon.png" width="100" alt="Termax Logo">
</p>

<h1 align="center">Termax</h1>

<p align="center">
  A native SSH / local terminal client built with Rune
</p>

<p align="center">
  <a href="./README.md">中文</a> · English
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rune-native-2f81f7" alt="Rune">
  <img src="https://img.shields.io/badge/Rust-2024-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-blue" alt="Platform">
  <img src="https://img.shields.io/badge/License-MIT-green" alt="License">
</p>

<p align="center">
  <img src="assets/screenshot.png" width="720" alt="Termax Screenshot">
</p>

---

## Features

- **SSH Connections** — Password / key authentication, saved credentials, bastion chains, HTTP & SOCKS5 proxies
- **Native Terminal Rendering** — Single Rust process with Rune GPU rendering; full ANSI 16/256/TrueColor, CJK, emoji, IME, mouse reporting, bracketed paste, hyperlinks, search and scrollback
- **Tabs & Splits** — Drag-to-reorder tabs, context menus, one-click reconnect, horizontal/vertical split, broadcast input
- **SFTP Browser** — Local/remote dual-pane browsing, upload/download with chunked progress and cancel, transfer history, remote editing
- **Local Terminal** — Native shell on Windows / macOS / Linux plus WSL
- **Credential Management** — AES-256-GCM encrypted storage for passwords and keys
- **Port Forwarding** — Local (-L), remote (-R) and dynamic (-D, SOCKS5)
- **System Monitoring** — CPU / memory / disk / process list polling with process actions (kill / STOP / CONT / renice)
- **Debug Panel** — FPS / process memory metrics and structured log export
- **Themes** — Termax Dark / Light, One Dark, Dracula, custom theme and 16-color ANSI palette editor
- **Internationalization** — Runtime Chinese / English switching
- **In-App Updates** — Ed25519-signed manifests, resumable downloads and restart handoff
- **Android** — Responsive mobile layout with SSH, SFTP, local terminal and monitoring

## Tech Stack

| Layer | Technology |
|-------|------------|
| UI / Rendering | Rune (native GPU rendering, text layout, IME, terminal cell grid) |
| Language | Rust 2024 edition |
| Services | tokio + russh + russh-sftp + portable-pty + vt100 |
| Storage | SQLite (rusqlite) + AES-256-GCM credential encryption |
| Packaging | `rune bundle` + `rune-update` + GitHub Actions |

## Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/) stable (toolchain pinned in `rust-toolchain.toml`, with `rustfmt` / `clippy`)
- Windows / macOS / Linux desktop environment
- Optional: Android SDK, NDK, JDK and Kotlin compiler for Android builds

Rune is pinned to a fixed git commit in `Cargo.toml` and fetched automatically on first build.

### Run

```bash
git clone https://github.com/openmaxnet/Termax.git
cd Termax
cargo run
```

### Common Commands

| Command | Description |
|---------|-------------|
| `cargo run` | Launch the Termax desktop app |
| `cargo test` | Run unit tests |
| `cargo clippy --all-targets -- -D warnings` | Clippy checks (CI gate) |
| `cargo fmt --all -- --check` | Format check (CI gate) |
| `cargo run -- --scene demo --snap demo.png` | Headless snapshot: terminal demo |
| `cargo run -- --scene sftp --snap sftp.png` | Headless snapshot: SFTP demo |
| `rune bundle --format win-setup,win-zip --json` | Build Windows installer and portable zip |
| `rune android build --abi arm64-v8a,x86_64` | Build Android APKs |

### Packaging & Release

Install the pinned Rune CLI and bundle:

```bash
cargo install --git https://github.com/anomalyco/rune \
  --rev 7aaba6d9a315a96c9e5dc25e360af728f40d3a34 rune-cli
rune bundle --format win-setup,win-zip --json
```

See [docs/RELEASE.md](./docs/RELEASE.md) for release pipelines, signed manifests, update keys and required Secrets / Variables.

## Download

Download the latest release from [GitHub Releases](https://github.com/openmaxnet/Termax/releases):

| Platform | Format | Status |
|----------|--------|--------|
| Windows | `.exe` setup / portable `.zip` | ✅ Supported |
| macOS | `.dmg` / `.app.zip` | 🚧 Pipeline configured, pending signing/notarization verification |
| Linux | `.deb` / `.AppImage` / `.tar.gz` | 🚧 Pipeline configured, pending on-device verification |
| Android | `.apk` (arm64-v8a / x86_64) | 🧪 Verified on emulator, CI pipeline configured |

The Windows setup wizard supports custom install directory, desktop shortcut, launch-after-install and clean uninstall without administrator privileges.

## Project Structure

```
Termax/
├── src/
│   ├── main.rs / lib.rs      # Entry point, module declarations, startup, Android JNI
│   ├── app/                  # State, state actions, lifecycle, demo scenes, root view
│   ├── ui/                   # Title bar, sidebar, status bar, main area, menus, modals, widgets, inputs
│   ├── dialogs/              # Connection dialog, QuickPanel, pickers, settings
│   ├── manager_views/        # Connection / credential / bastion / proxy management
│   ├── sftp_view/            # SFTP dual-pane browser, transfer history and prompts
│   ├── terminal/             # VT parsing core, grid renderer, input encoding
│   ├── terminal_view/        # Terminal layout and interaction
│   ├── tools_views/          # Port forwarding, monitoring, debug panel, process menu
│   ├── update/               # rune-update integration and update state
│   ├── win_setup/            # Custom Windows setup wizard
│   ├── ssh/ sftp/ local/ monitor/ storage/  # Services and persistence
│   ├── theme.rs / tokens.rs / icons.rs / i18n.rs / prefs.rs
├── assets/                   # App icons, Windows manifest and screenshot
├── docs/                     # Architecture, design tokens and release docs
├── res/                      # Android resources
├── AndroidManifest.xml
├── Cargo.toml / Cargo.lock / build.rs / rune.toml
├── rustfmt.toml / clippy.toml / rust-toolchain.toml
└── .github/workflows/        # CI, desktop release and Android pipelines
```

## Development

- Architecture & layering: [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md)
- Design tokens: [docs/DESIGN_TOKENS.md](./docs/DESIGN_TOKENS.md)
- Release & verification checklist: [docs/RELEASE.md](./docs/RELEASE.md)
- Coding conventions: [AGENTS.md](./AGENTS.md)

Key conventions:

- Views build Rune elements from `State` and design tokens only; business logic lives in `ssh/`, `sftp/`, `local/`, `monitor/`, `storage/` services.
- All single-line inputs use `single_line()` from `src/ui/input.rs` for vertical centering and consistent placeholder fonts.
- Chinese comments explain “why” and constraints; module headers use `//!`.
- Before submitting, pass `fmt`, `clippy -D warnings` and `cargo test`.

Headless script example:

```bash
cargo run -- --script local-script.json --realtime --at 5 --snap local.png --size 1100x720
```

## License

[MIT License](./LICENSE)
