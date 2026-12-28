//! 运行时进程指标采集（调试面板使用）
//!
//! - Windows：`GetProcessMemoryInfo` 查询当前进程工作集
//! - Linux / Android：读取 `/proc/self/statm` 的常驻页数
//! - 其它平台：返回 `None`，调试面板显示 `—`

/// 当前进程占用内存（MB）
pub fn process_memory_mb() -> Option<f32> {
    #[cfg(windows)]
    {
        #[allow(unsafe_code)]
        unsafe {
            use windows_sys::Win32::System::ProcessStatus::{
                GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
            };
            use windows_sys::Win32::System::Threading::GetCurrentProcess;
            let mut counters: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            if GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) != 0 {
                Some(counters.WorkingSetSize as f32 / (1024.0 * 1024.0))
            } else {
                None
            }
        }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
        let rss_pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
        Some(rss_pages as f32 * 4096.0 / (1024.0 * 1024.0))
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "android")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(windows, target_os = "linux", target_os = "android"))]
    #[test]
    fn process_memory_is_positive() {
        let mb = process_memory_mb().expect("memory metric available on this platform");
        assert!(mb > 0.0 && mb < 100_000.0, "unexpected memory value: {mb}");
    }
}
