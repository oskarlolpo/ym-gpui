//! Живые метрики процесса (RAM, Private Bytes, Handles) для сравнения со старой версией 5.84.1.

#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessMetrics {
    pub working_set_mb: f64,
    pub private_mb: f64,
    pub handles: u32,
}

#[cfg(windows)]
pub fn sample() -> ProcessMetrics {
    use std::mem::size_of;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};

    let proc = unsafe { GetCurrentProcess() };
    let mut mem: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    mem.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            proc,
            (&mut mem as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            mem.cb,
        )
    };
    let mut handles: u32 = 0;
    unsafe {
        GetProcessHandleCount(proc, &mut handles);
    }
    if ok != 0 {
        ProcessMetrics {
            working_set_mb: mem.WorkingSetSize as f64 / (1024.0 * 1024.0),
            private_mb: mem.PrivateUsage as f64 / (1024.0 * 1024.0),
            handles,
        }
    } else {
        ProcessMetrics {
            handles,
            ..Default::default()
        }
    }
}

#[cfg(not(windows))]
pub fn sample() -> ProcessMetrics {
    ProcessMetrics::default()
}

/// Зафиксированный базовый замер старой Яндекс Музыки 5.84.1 (Electron) на этом ПК.
pub struct OldBaseline {
    pub processes: u32,
    pub working_set_mb: f64,
    pub private_commit_mb: f64,
    pub taskmgr_private_ws_mb: f64,
    pub handles: u32,
    pub threads: u32,
}

pub const OLD_5841_BASELINE: OldBaseline = OldBaseline {
    processes: 6,
    working_set_mb: 885.06,
    private_commit_mb: 770.09,
    taskmgr_private_ws_mb: 354.89,
    handles: 3800,
    threads: 175,
};
