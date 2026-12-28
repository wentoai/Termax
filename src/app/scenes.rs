//! 无头/演示场景：终端、SFTP、监控、调试与移动端静态样例，用于截图回归。

use super::*;

/// 演示场景：移动端会话页（底部导航）
pub fn mobile_scene(s: &mut State) {
    s.mobile = true;
    s.mobile_page = MobilePage::Sessions;
}

/// 演示场景：移动端终端页（底部导航 + 紧凑标签栏）
pub fn mobile_terminal_scene(s: &mut State) {
    demo_scene(s);
    s.mobile = true;
    s.mobile_page = MobilePage::Terminal;
}

/// 演示场景：用一个带 ANSI 颜色/宽字符/框线的示例屏幕验证终端网格渲染。
pub fn demo_scene(s: &mut State) {
    let mut core = TermCore::new(30, 100);
    let sample = concat!(
        "\x1b]0;PowerShell 7 — demo\x07",
        "\x1b[1;32mTermax\x1b[0m on \x1b[1;34mRune\x1b[0m — native GPU terminal\r\n",
        "\r\n",
        "\x1b[1;33mWindows PowerShell\x1b[0m\r\n",
        "Copyright (C) Microsoft Corporation. All rights reserved.\r\n",
        "\r\n",
        "\x1b[38;2;255;128;64mTrueColor 24-bit\x1b[0m  ",
        "\x1b[38;5;39m256-color\x1b[0m  ",
        "\x1b[4munderlined\x1b[0m  ",
        "\x1b[7m inverse \x1b[0m  \x1b[2mdim\x1b[0m  ",
        "\x1b[41;97m red bg \x1b[0m\r\n",
        "\r\n",
        "中文输入与宽字符测试：你好，世界！ 🚀 ✨\r\n",
        "日本語のテスト / 한국어 테스트 / emoji 👍🏽\r\n",
        "\r\n",
        "\x1b[36m┌──────────────┬──────────────┐\x1b[0m\r\n",
        "\x1b[36m│\x1b[0m name         \x1b[36m│\x1b[0m status       \x1b[36m│\x1b[0m\r\n",
        "\x1b[36m├──────────────┼──────────────┤\x1b[0m\r\n",
        "\x1b[36m│\x1b[0m ssh-prod     \x1b[36m│\x1b[0m \x1b[32mconnected\x1b[0m    \x1b[36m│\x1b[0m\r\n",
        "\x1b[36m└──────────────┴──────────────┘\x1b[0m\r\n",
        "\r\n",
        "\x1b[32mPS\x1b[0m C:\\Users\\termax> \x1b[1mget-childitem\x1b[0m\r\n",
        "\r\n",
        "    Directory: C:\\Users\\termax\r\n",
        "\r\n",
        "Mode   LastWriteTime      Length Name\r\n",
        "----   -------------      ------ ----\r\n",
        "d----  2026/12/20 10:00       .config\r\n",
        "-a---  2026/12/20 09:12       1024 .gitconfig\r\n",
    );
    core.process(sample.as_bytes());
    core.resize(30, 100);
    let tab = TerminalTab {
        id: "demo".into(),
        title: "PowerShell 7 — demo".into(),
        status: ConnStatus::Connected,
        config: None,
        core: Arc::new(Mutex::new(core)),
        renderer: RefCell::new(TermRenderer::default()),
        tx: None,
        cols: 100,
        rows: 30,
        sel_anchor: None,
        last_w: 0.0,
        last_h: 0.0,
        local_path: None,
        wsl_distro: None,
    };
    s.tabs = vec![tab];
    s.active = 0;
    s.status = s.tr("status.scriptDemo").into();
}

/// SFTP 演示场景：静态样例数据，验证双栏布局/传输面板渲染
pub fn sftp_demo_scene(s: &mut State) {
    use crate::local::fs::LocalFileEntry;
    use crate::sftp::client::{FileEntry, TransferDirection};
    use crate::sftp_view::{HistoryItem, SftpPrompt, SftpState, TransferItem, TransferStatus};
    let config = ConnectionConfig {
        id: "demo".into(),
        name: "demo-server".into(),
        host: "192.168.1.10".into(),
        port: 22,
        username: "root".into(),
        auth_method: AuthMethod::Password(String::new()),
        group: None,
        bastion: Vec::new(),
        proxy: None,
    };
    let file = |name: &str, path: &str, is_dir: bool, size: u64| FileEntry {
        name: name.into(),
        path: path.into(),
        is_dir,
        size,
        mtime: 1_766_000_000,
        permissions: Some(if is_dir { 0o755 } else { 0o644 }),
        uid: Some(0),
        gid: Some(0),
        user: Some("root".into()),
        group: Some("root".into()),
    };
    let lfile = |name: &str, path: &str, is_dir: bool, size: u64| LocalFileEntry {
        name: name.into(),
        path: path.into(),
        is_dir,
        size,
        mtime: 1_766_000_000,
        permissions: 0,
    };
    s.sftp = Some(SftpState {
        config,
        remote_path: "/var/www/app".into(),
        remote_entries: vec![
            file("..", "/var/www", true, 0),
            file("src", "/var/www/app/src", true, 0),
            file("dist", "/var/www/app/dist", true, 0),
            file("package.json", "/var/www/app/package.json", false, 1824),
            file("README.md", "/var/www/app/README.md", false, 4312),
            file("server.log", "/var/www/app/server.log", false, 1_048_576),
        ],
        remote_loading: false,
        remote_error: None,
        selected_remote: Some("/var/www/app/package.json".into()),
        local_path: "C:/Users/termax".into(),
        local_entries: vec![
            lfile("Desktop", "C:/Users/termax/Desktop", true, 0),
            lfile("Documents", "C:/Users/termax/Documents", true, 0),
            lfile("Downloads", "C:/Users/termax/Downloads", true, 0),
            lfile("deploy.sh", "C:/Users/termax/deploy.sh", false, 2048),
            lfile("notes.txt", "C:/Users/termax/notes.txt", false, 512),
        ],
        selected_local: Some("C:/Users/termax/deploy.sh".into()),
        transfers: vec![
            TransferItem {
                id: "t1".into(),
                file_name: "deploy.sh".into(),
                direction: TransferDirection::Upload,
                bytes_written: 1_400_000,
                total_bytes: 2_000_000,
                speed_bps: 340_000,
                status: TransferStatus::Running,
                local_path: "C:/Users/termax/deploy.sh".into(),
                remote_path: "/var/www/app/deploy.sh".into(),
            },
            TransferItem {
                id: "t2".into(),
                file_name: "backup.tar.gz".into(),
                direction: TransferDirection::Download,
                bytes_written: 5_242_880,
                total_bytes: 5_242_880,
                speed_bps: 0,
                status: TransferStatus::Done,
                local_path: "C:/Users/termax/Downloads/backup.tar.gz".into(),
                remote_path: "/var/www/app/backup.tar.gz".into(),
            },
        ],
        prompt: None,
        show_history: false,
        local_search: TextEdit::new(""),
        remote_search: TextEdit::new(""),
        show_local_search: false,
        show_remote_search: false,
        dir_sizes: std::collections::HashMap::new(),
    });
    s.transfer_history = vec![HistoryItem {
        file_name: "old-release.zip".into(),
        direction: TransferDirection::Download,
        bytes: 12_345_678,
        success: true,
        cancelled: false,
        error: None,
        time: 1_766_000_120,
    }];
    s.status = "SFTP 演示".into();
    let _ = std::mem::size_of::<SftpPrompt>();
}

/// 监控面板演示场景：静态样例数据，验证概览卡片 / 进程列表渲染
pub fn monitor_demo_scene(s: &mut State) {
    use crate::monitor::parser::{
        CpuInfo, DiskInfo, LoadAvgInfo, MemoryInfo, OsInfo, ProcessInfo, SystemInfo, UptimeInfo,
    };
    let proc = |pid: u32,
                user: &str,
                state: &str,
                nice: i64,
                vsize: u64,
                cpu: f64,
                mem: f64,
                cmd: &str| ProcessInfo {
        pid,
        user: user.into(),
        state: state.into(),
        priority: 20,
        nice,
        vsize,
        threads: 1,
        cpu_percent: cpu,
        mem_percent: mem,
        rss_kb: 1024,
        command: cmd.into(),
    };
    s.monitor_loading = false;
    s.monitor_data = Some(SystemInfo {
        hostname: "prod-web-01".into(),
        os: OsInfo {
            name: "Ubuntu".into(),
            version: "24.04 LTS".into(),
        },
        cpu: CpuInfo {
            model: "AMD EPYC 7B13 64-Core Processor".into(),
            cores: 16,
            usage_percent: 36.4,
        },
        memory: MemoryInfo {
            total_bytes: 32 * 1024 * 1024 * 1024,
            used_bytes: 14 * 1024 * 1024 * 1024,
            free_bytes: 6 * 1024 * 1024 * 1024,
            available_bytes: 18 * 1024 * 1024 * 1024,
            usage_percent: 44.0,
        },
        load_avg: LoadAvgInfo {
            one_min: 0.42,
            five_min: 0.58,
            fifteen_min: 0.61,
        },
        uptime: UptimeInfo {
            seconds: 453_600,
            raw: "5 days, 6:00".into(),
        },
        disks: vec![
            DiskInfo {
                filesystem: "/dev/sda1".into(),
                total_bytes: 100 * 1024 * 1024 * 1024,
                used_bytes: 62 * 1024 * 1024 * 1024,
                free_bytes: 38 * 1024 * 1024 * 1024,
                usage_percent: 62.0,
                mount_point: "/".into(),
            },
            DiskInfo {
                filesystem: "/dev/sdb1".into(),
                total_bytes: 500 * 1024 * 1024 * 1024,
                used_bytes: 430 * 1024 * 1024 * 1024,
                free_bytes: 70 * 1024 * 1024 * 1024,
                usage_percent: 86.0,
                mount_point: "/var/lib/data".into(),
            },
        ],
        processes: vec![
            proc(1, "root", "S", 0, 168_000, 0.1, 0.1, "/sbin/init"),
            proc(842, "root", "S", 0, 120_000, 0.3, 0.2, "/usr/sbin/sshd -D"),
            proc(
                1203,
                "www-data",
                "R",
                0,
                1_200_000,
                12.4,
                3.1,
                "nginx: worker process",
            ),
            proc(
                2311,
                "postgres",
                "S",
                0,
                2_400_000,
                4.5,
                8.2,
                "postgres: checkpointer",
            ),
            proc(
                4002,
                "root",
                "T",
                5,
                80_000,
                0.0,
                0.0,
                "rsync --daemon --config=/etc/rsyncd.conf",
            ),
            proc(5120, "deploy", "Z", 0, 0, 0.0, 0.0, "[backup.sh] <defunct>"),
        ],
        fetched_at: 1_766_000_000,
    });
    s.monitor_tab = crate::tools_views::MonitorTab::Overview;
    s.monitor_interval_ms = 5000;
    s.show_monitor = true;
}

/// 调试面板演示场景：静态日志样例
pub fn debug_demo_scene(s: &mut State) {
    s.debug_logs = vec![
        "12:31:02	startup: runtime initialized".into(),
        "12:31:05	event: ready (sess-1)".into(),
        "12:31:07	event: output (sess-1) 128 bytes".into(),
        "12:31:20	forward start: web (127.0.0.1:8080)".into(),
        "12:31:44	event: error (sess-1): connection reset".into(),
        "12:32:01	memory: baseline 48 MB".into(),
    ];
    s.settings.debug_mode = true;
    s.show_debug = true;
    s.debug_fps = 60.0;
    s.debug_mem_mb = Some(96.4);
}
