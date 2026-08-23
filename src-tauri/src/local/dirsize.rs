//! 本地文件系统目录大小计算
//! 与 SFTP 版本共享 DirSizeResult 语义：递归累加子文件 size（逻辑大小和）。
//!
//! Windows 注意事项：
//! - symlink / junction 均不跟随（junction 在 Rust 中 file_type 视为目录，
//!   但 reparse point 标记在 file_attributes 上，需单独检查）
//! - 权限错误跳过并计数，与 du 的行为一致

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::dirsize::{DirSizeResult, DIR_SIZE_MAX_ENTRIES, DIR_SIZE_TIMEOUT_MS};

/// Windows reparse point 属性（junction / symlink 均带此标记）
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// 计算本地目录的逻辑大小（递归累加子文件 size）。
///
/// 同步阻塞函数，命令层负责用 spawn_blocking 包装避免卡顿 async 运行时。
pub fn calc_dir_size(path: &str) -> DirSizeResult {
    let start = Instant::now();
    let deadline = start + std::time::Duration::from_millis(DIR_SIZE_TIMEOUT_MS);

    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrdering};
    let size = AtomicU64::new(0);
    let entries = AtomicU64::new(0);
    let cancelled = AtomicBool::new(false);

    // __iterate 使用迭代栈（DFS）避免深目录递归爆栈
    let root = Path::new(path);
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        if Instant::now() >= deadline {
            cancelled.store(true, AtomicOrdering::SeqCst);
            break;
        }
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            // 权限不足 / 临时消失 → 跳过该目录
            Err(_) => continue,
        };

        for entry in rd {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            entries.fetch_add(1, AtomicOrdering::Relaxed);
            if entries.load(AtomicOrdering::Relaxed) > DIR_SIZE_MAX_ENTRIES {
                cancelled.store(true, AtomicOrdering::SeqCst);
                break;
            }

            // file_type 基于 dirent 信息免费获取，不触发额外 stat；
            // 符号链接直接跳过（防环路）
            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            if ft.is_symlink() {
                continue;
            }

            if ft.is_dir() {
                // 跳过 junction（reparse point），同样防环路
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if let Ok(md) = entry.metadata() {
                        // DirEntry::metadata 不跟随符号链接；junction 视为目录但带 reparse 标记
                        if md.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                            continue;
                        }
                    }
                }
                stack.push(entry.path());
            } else {
                // 文件（含设备、管道等非常规类型）：统计逻辑大小
                size.fetch_add(
                    entry.metadata().map(|m| m.len()).unwrap_or(0),
                    AtomicOrdering::Relaxed,
                );
            }
        }
    }

    DirSizeResult {
        size: size.load(AtomicOrdering::Relaxed),
        incomplete: cancelled.load(AtomicOrdering::SeqCst) || Instant::now() >= deadline,
        entries_scanned: entries.load(AtomicOrdering::Relaxed),
        ms: start.elapsed().as_millis() as u64,
    }
}
