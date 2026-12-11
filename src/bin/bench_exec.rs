use std::env;
use std::process::{Command, Stdio};

#[cfg(windows)]
fn wait_and_peak_memory(mut child: std::process::Child) -> Result<(i32, Option<u64>), String> {
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn K32GetProcessMemoryInfo(
            process: *mut core::ffi::c_void,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    let status = child.wait().map_err(|e| format!("wait failed: {}", e))?;
    let mut counters = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ..Default::default()
    };
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            child.as_raw_handle() as *mut core::ffi::c_void,
            &mut counters,
            counters.cb,
        )
    };
    let peak_bytes = if ok != 0 {
        Some(counters.peak_working_set_size as u64)
    } else {
        None
    };
    Ok((status.code().unwrap_or(1), peak_bytes))
}

#[cfg(not(windows))]
fn wait_and_peak_memory(mut child: std::process::Child) -> Result<(i32, Option<u64>), String> {
    let status = child.wait().map_err(|e| format!("wait failed: {}", e))?;
    Ok((status.code().unwrap_or(1), None))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: bench_exec <program> [args...]");
        std::process::exit(2);
    }

    let child = Command::new(&args[0])
        .args(&args[1..])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| {
            eprintln!("Failed to spawn {}: {}", args[0], e);
            std::process::exit(1);
        });

    match wait_and_peak_memory(child) {
        Ok((code, peak_bytes)) => {
            if let Some(bytes) = peak_bytes {
                eprintln!("BENCH_PEAK_MEM_BYTES={}", bytes);
            }
            std::process::exit(code);
        }
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}
