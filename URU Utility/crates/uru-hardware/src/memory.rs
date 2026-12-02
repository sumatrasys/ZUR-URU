// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use serde::{Deserialize, Serialize};
#[cfg(target_os = "linux")]
use std::fs::File;
#[cfg(target_os = "linux")]
use std::io::{BufRead, BufReader};

/// Dynamic memory governor that controls dictionary sizes, I/O ring buffers,
/// and worker thread pool allocations to prevent Out-Of-Memory (OOM) crashes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryGovernor {
    /// Strict user-configured or host-determined maximum memory limit in bytes.
    pub max_memory_bytes: u64,
    /// Memory allocation budget reserved for compression/decompression dictionaries.
    pub codec_dict_bytes: usize,
    /// Memory allocation budget reserved for asynchronous I/O write buffers.
    pub io_buffer_bytes: usize,
    /// Calculated number of Rayon worker threads allowed without exceeding RAM budget.
    pub rayon_worker_threads: usize,
    /// Reserved safety headroom buffer to protect the OS and critical processes.
    pub headroom_bytes: u64,
}

impl MemoryGovernor {
    /// Parse human-readable memory ceiling strings like "512MB", "4GB", "2GiB", "1024K", "16G".
    pub fn parse_size(s: &str) -> Result<u64, String> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("Empty memory specification".to_string());
        }

        let num_end = trimmed
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(trimmed.len());

        let (num_str, unit_str) = trimmed.split_at(num_end);
        let val: f64 = num_str
            .parse()
            .map_err(|_| format!("Invalid memory number: '{}'", num_str))?;

        if val < 0.0 {
            return Err("Memory limit cannot be negative".to_string());
        }

        let unit = unit_str.trim().to_lowercase();
        let multiplier: u64 = match unit.as_str() {
            "" | "b" | "bytes" => 1,
            "k" | "kb" | "kib" => 1024,
            "m" | "mb" | "mib" => 1024 * 1024,
            "g" | "gb" | "gib" => 1024 * 1024 * 1024,
            "t" | "tb" | "tib" => 1024 * 1024 * 1024 * 1024,
            _ => return Err(format!("Unrecognized memory unit '{}' in '{}'", unit, s)),
        };

        Ok((val * (multiplier as f64)) as u64)
    }

    /// Construct a memory governor tailored to a target memory ceiling and hardware topology.
    pub fn new(max_memory_bytes: u64, logical_cores: usize) -> Self {
        // Minimum viable memory ceiling: 64 MiB
        let ceiling = max_memory_bytes.max(64 * 1024 * 1024);

        // 15% safety headroom (min 16 MiB, max 1 GiB)
        let headroom = ((ceiling as f64 * 0.15) as u64).clamp(16 * 1024 * 1024, 1024 * 1024 * 1024);

        let operational_budget = ceiling.saturating_sub(headroom);

        // Codec dictionary budget: ~35% of operational budget, clamped between 512 KiB and 256 MiB
        let codec_dict =
            ((operational_budget as f64 * 0.35) as usize).clamp(512 * 1024, 256 * 1024 * 1024);

        // I/O ring buffer budget: ~15% of operational budget, clamped between 512 KiB and 128 MiB
        let io_buffer =
            ((operational_budget as f64 * 0.15) as usize).clamp(512 * 1024, 128 * 1024 * 1024);

        // Thread pool scaling: estimate 32 MiB per concurrent compression worker thread
        let remaining_for_workers = operational_budget
            .saturating_sub(codec_dict as u64)
            .saturating_sub(io_buffer as u64);

        let max_workers_by_ram = (remaining_for_workers / (32 * 1024 * 1024)).max(1) as usize;
        let rayon_worker_threads = logical_cores.min(max_workers_by_ram).max(1);

        Self {
            max_memory_bytes: ceiling,
            codec_dict_bytes: codec_dict,
            io_buffer_bytes: io_buffer,
            rayon_worker_threads,
            headroom_bytes: headroom,
        }
    }

    /// Automatically create a governor by detecting current host system physical RAM.
    pub fn auto_detect(logical_cores: usize) -> Self {
        let (total_ram, available_ram) = Self::probe_system_ram();
        // Use 75% of available RAM or 50% of total RAM, whichever is smaller, default 2 GiB
        let default_target = if available_ram > 0 {
            (available_ram as f64 * 0.75) as u64
        } else if total_ram > 0 {
            (total_ram as f64 * 0.50) as u64
        } else {
            2 * 1024 * 1024 * 1024 // 2 GiB fallback
        };

        Self::new(default_target, logical_cores)
    }

    /// Probe host physical RAM (total and available) in bytes.
    pub fn probe_system_ram() -> (u64, u64) {
        #[cfg(target_os = "windows")]
        {
            #[repr(C)]
            #[allow(non_snake_case)]
            struct MEMORYSTATUSEX {
                dwLength: u32,
                dwMemoryLoad: u32,
                ullTotalPhys: u64,
                ullAvailPhys: u64,
                ullTotalPageFile: u64,
                ullAvailPageFile: u64,
                ullTotalVirtual: u64,
                ullAvailVirtual: u64,
                ullAvailExtendedVirtual: u64,
            }
            extern "system" {
                fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> i32;
            }
            let mut mem = MEMORYSTATUSEX {
                dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
                dwMemoryLoad: 0,
                ullTotalPhys: 0,
                ullAvailPhys: 0,
                ullTotalPageFile: 0,
                ullAvailPageFile: 0,
                ullTotalVirtual: 0,
                ullAvailVirtual: 0,
                ullAvailExtendedVirtual: 0,
            };
            unsafe {
                if GlobalMemoryStatusEx(&mut mem) != 0 {
                    return (mem.ullTotalPhys, mem.ullAvailPhys);
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            if let Ok(file) = File::open("/proc/meminfo") {
                let reader = BufReader::new(file);
                let mut total_kb = 0u64;
                let mut avail_kb = 0u64;

                for line in reader.lines().flatten() {
                    if line.starts_with("MemTotal:") {
                        total_kb = parse_meminfo_kb(&line);
                    } else if line.starts_with("MemAvailable:") {
                        avail_kb = parse_meminfo_kb(&line);
                    }
                    if total_kb > 0 && avail_kb > 0 {
                        break;
                    }
                }

                if total_kb > 0 {
                    let mut total_bytes = total_kb * 1024;
                    let mut avail_bytes = avail_kb * 1024;

                    // Check cgroups v2 memory.max
                    if let Ok(cgroup_max_str) = std::fs::read_to_string("/sys/fs/cgroup/memory.max") {
                        if let Ok(cgroup_max) = cgroup_max_str.trim().parse::<u64>() {
                            if cgroup_max > 0 && cgroup_max < total_bytes {
                                total_bytes = cgroup_max;
                                avail_bytes = avail_bytes.min(cgroup_max);
                            }
                        }
                    } else if let Ok(cgroup_v1_str) =
                        std::fs::read_to_string("/sys/fs/cgroup/memory/memory.limit_in_bytes")
                    {
                        if let Ok(cgroup_v1) = cgroup_v1_str.trim().parse::<u64>() {
                            if cgroup_v1 > 0 && cgroup_v1 < total_bytes {
                                total_bytes = cgroup_v1;
                                avail_bytes = avail_bytes.min(cgroup_v1);
                            }
                        }
                    }

                    return (total_bytes, avail_bytes);
                }
            }
        }

        // Cross-platform fallback if OS-specific calls fail
        (8 * 1024 * 1024 * 1024, 4 * 1024 * 1024 * 1024)
    }

    /// Read the current process Resident Set Size (RSS) in bytes.
    pub fn current_rss_bytes() -> Option<u64> {
        #[cfg(target_os = "windows")]
        {
            #[repr(C)]
            #[allow(non_snake_case)]
            struct PROCESS_MEMORY_COUNTERS {
                cb: u32,
                PageFaultCount: u32,
                PeakWorkingSetSize: usize,
                WorkingSetSize: usize,
                QuotaPeakPagedPoolUsage: usize,
                QuotaPagedPoolUsage: usize,
                QuotaPeakNonPagedPoolUsage: usize,
                QuotaNonPagedPoolUsage: usize,
                PagefileUsage: usize,
                PeakPagefileUsage: usize,
            }
            extern "system" {
                fn GetCurrentProcess() -> isize;
                fn K32GetProcessMemoryInfo(
                    hProcess: isize,
                    ppsmemCounters: *mut PROCESS_MEMORY_COUNTERS,
                    cb: u32,
                ) -> i32;
            }
            let mut pmc = PROCESS_MEMORY_COUNTERS {
                cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                PageFaultCount: 0,
                PeakWorkingSetSize: 0,
                WorkingSetSize: 0,
                QuotaPeakPagedPoolUsage: 0,
                QuotaPagedPoolUsage: 0,
                QuotaPeakNonPagedPoolUsage: 0,
                QuotaNonPagedPoolUsage: 0,
                PagefileUsage: 0,
                PeakPagefileUsage: 0,
            };
            unsafe {
                if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
                    return Some(pmc.WorkingSetSize as u64);
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            if let Ok(file) = File::open("/proc/self/statm") {
                let mut reader = BufReader::new(file);
                let mut line = String::new();
                if reader.read_line(&mut line).is_ok() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        if let Ok(pages) = parts[1].parse::<u64>() {
                            let page_size = 4096u64; // Standard 4 KiB Linux page
                            return Some(pages * page_size);
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(output) = std::process::Command::new("ps")
                .args(["-o", "rss=", "-p", &std::process::id().to_string()])
                .output()
            {
                if output.status.success() {
                    if let Ok(kb_str) = String::from_utf8(output.stdout) {
                        if let Ok(kb) = kb_str.trim().parse::<u64>() {
                            return Some(kb * 1024);
                        }
                    }
                }
            }
        }

        None
    }

    /// Check if current process memory usage exceeds the configured ceiling.
    pub fn check_rss_safety(&self) -> Result<(), String> {
        if let Some(rss) = Self::current_rss_bytes() {
            if rss > self.max_memory_bytes {
                return Err(format!(
                    "Process RSS ({} MB) has exceeded configured limit ({} MB)",
                    rss / (1024 * 1024),
                    self.max_memory_bytes / (1024 * 1024)
                ));
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn parse_meminfo_kb(line: &str) -> u64 {
    line.split_whitespace()
        .nth(1)
        .and_then(|val| val.parse::<u64>().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_size_variations() {
        assert_eq!(
            MemoryGovernor::parse_size("512MB").unwrap(),
            512 * 1024 * 1024
        );
        assert_eq!(
            MemoryGovernor::parse_size("4GB").unwrap(),
            4 * 1024 * 1024 * 1024
        );
        assert_eq!(
            MemoryGovernor::parse_size("2GiB").unwrap(),
            2 * 1024 * 1024 * 1024
        );
        assert_eq!(MemoryGovernor::parse_size("1024K").unwrap(), 1024 * 1024);
        assert_eq!(
            MemoryGovernor::parse_size("16G").unwrap(),
            16 * 1024 * 1024 * 1024
        );
        assert_eq!(MemoryGovernor::parse_size("1048576").unwrap(), 1048576);
    }

    #[test]
    fn test_governor_budget_allocation() {
        let gov = MemoryGovernor::new(4 * 1024 * 1024 * 1024, 16);
        assert_eq!(gov.max_memory_bytes, 4 * 1024 * 1024 * 1024);
        assert!(gov.codec_dict_bytes >= 4 * 1024 * 1024);
        assert!(gov.io_buffer_bytes >= 1024 * 1024);
        assert!(gov.rayon_worker_threads >= 1);
        assert!(gov.headroom_bytes >= 16 * 1024 * 1024);
    }

    #[test]
    fn test_tight_memory_clamps_threads() {
        // Tight memory: 128 MB on a 32-core machine
        let gov = MemoryGovernor::new(128 * 1024 * 1024, 32);
        assert!(gov.rayon_worker_threads < 32);
        assert!(gov.rayon_worker_threads >= 1);
    }

    #[test]
    fn test_ram_probe_and_rss() {
        let (total, avail) = MemoryGovernor::probe_system_ram();
        assert!(total > 0);
        assert!(avail > 0);

        let rss = MemoryGovernor::current_rss_bytes();
        assert!(rss.is_some());
        let gov = MemoryGovernor::auto_detect(8);
        assert!(gov.check_rss_safety().is_ok());
    }
}
