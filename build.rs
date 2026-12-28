//! Windows 构建资源：嵌入应用图标、版本信息与 Per-Monitor V2 DPI 清单。
//!
//! `rune bundle --format win-setup` 以主程序 `termax.exe` 作为自解压安装器外壳，
//! 因此这里嵌入的图标会同时出现在 `setup.exe`、安装后的 `termax.exe`、
//! 开始菜单快捷方式以及任务栏/窗口图标中。

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/termax.manifest");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    use rune_update::win_install::resources::{Resources, embed};
    use std::path::PathBuf;

    let manifest_dir = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by Cargo"),
    );
    let icon = manifest_dir.join("assets").join("icon.ico");
    let manifest = manifest_dir.join("assets").join("termax.manifest");
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION is set by Cargo");
    let resources = Resources::new(&icon, &manifest, "termax.exe", &version).names(
        "Termax SSH 终端客户端",
        "Termax",
        "Termax",
    );
    if let Err(err) = embed(&resources) {
        panic!("嵌入 Windows 资源失败: {err}");
    }
}
