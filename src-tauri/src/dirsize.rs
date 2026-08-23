//! 目录大小计算：共享结果类型与安全限制常量
//! 供 SFTP 远程与本地文件系统两个业务层复用，语义为"逻辑大小和"
//! （递归累加子文件的 st_size），与文件列表展示口径一致。

use serde::Serialize;

/// 目录大小计算结果
#[derive(Debug, Clone, Serialize)]
pub struct DirSizeResult {
    /// 递归累加的逻辑字节数（未完成时为当前累计值）
    pub size: u64,
    /// 是否因超时/条目上限/最大深度而部分完成
    pub incomplete: bool,
    /// 扫描到的条目数量（文件 + 目录）
    pub entries_scanned: u64,
    /// 计算耗时（毫秒）
    pub ms: u64,
}

/// 目录大小计算硬限制（防大目录卡死）
pub const DIR_SIZE_MAX_ENTRIES: u64 = 80_000;
pub const DIR_SIZE_MAX_DEPTH: u32 = 20;
pub const DIR_SIZE_TIMEOUT_MS: u64 = 15_000;
/// 远程 SFTP 单目录内 read_dir 并发上限
pub const DIR_SIZE_IO_CONCURRENCY: usize = 4;
