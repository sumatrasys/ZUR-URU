// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use serde::{Deserialize, Serialize};

pub mod memory;
pub use memory::MemoryGovernor;

pub mod power;
pub use power::{PowerGovernor, PowerSource, ThermalStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareTopology {
    pub os: String,
    pub arch: String,
    pub cpu_model: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub simd_extensions: Vec<String>,
    pub gpu_detected: Option<String>,
    pub recommended_packs: Vec<RecommendedPack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedPack {
    pub name: String,
    pub size_estimate_mb: f32,
    pub benefit: String,
}

impl HardwareTopology {
    /// Probe the current host system to build the topology and suggest acceleration packs.
    pub fn probe() -> Self {
        let os = std::env::consts::OS.to_string();
        let arch = std::env::consts::ARCH.to_string();
        let logical_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let physical_cores = if logical_cores > 1 {
            logical_cores / 2
        } else {
            1
        };
        let (total_ram_bytes, available_ram_bytes) = MemoryGovernor::probe_system_ram();

        let cpu_model = Self::detect_cpu_model()
            .unwrap_or_else(|| format!("{} ({} Logic Cores)", arch, logical_cores));

        let mut simd_extensions = Vec::new();

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            if is_x86_feature_detected!("avx2") {
                simd_extensions.push("AVX2".to_string());
            }
            if is_x86_feature_detected!("avx512f") {
                simd_extensions.push("AVX-512".to_string());
            }
            if is_x86_feature_detected!("aes") {
                simd_extensions.push("AES-NI".to_string());
            }
            if is_x86_feature_detected!("sha") {
                simd_extensions.push("SHA-NI".to_string());
            }
        }

        #[cfg(target_arch = "aarch64")]
        {
            simd_extensions.push("NEON".to_string());
            #[cfg(target_os = "linux")]
            {
                if std::arch::is_aarch64_feature_detected!("sve") {
                    simd_extensions.push("SVE".to_string());
                }
            }
        }

        // Check for GPU (NVIDIA CUDA, AMD ROCm, Intel OneAPI, Apple Metal, Windows DirectX)
        let gpu_detected = Self::detect_gpu();

        let mut recommended_packs = Vec::new();

        if gpu_detected.is_some() {
            recommended_packs.push(RecommendedPack {
                name: "pack-accel-cuda".to_string(),
                size_estimate_mb: 85.0,
                benefit: "Parallel chunk deduplication & 10x faster password verification"
                    .to_string(),
            });
        }

        if logical_cores >= 8 {
            recommended_packs.push(RecommendedPack {
                name: "pack-ai-neural".to_string(),
                size_estimate_mb: 45.0,
                benefit: "Offline zero-extraction semantic search & neural inpainting".to_string(),
            });
        }

        Self {
            os,
            arch,
            cpu_model,
            physical_cores,
            logical_cores,
            total_ram_bytes,
            available_ram_bytes,
            simd_extensions,
            gpu_detected,
            recommended_packs,
        }
    }

    fn detect_cpu_model() -> Option<String> {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            #[cfg(target_arch = "x86")]
            use std::arch::x86::__cpuid;
            #[cfg(target_arch = "x86_64")]
            use std::arch::x86_64::__cpuid;

            let max_ext = __cpuid(0x80000000).eax;
            if max_ext >= 0x80000004 {
                let mut brand_bytes = [0u8; 48];
                for (i, leaf) in [0x80000002, 0x80000003, 0x80000004].iter().enumerate() {
                    let cpuid = __cpuid(*leaf);
                    let regs = [cpuid.eax, cpuid.ebx, cpuid.ecx, cpuid.edx];
                    for (j, reg) in regs.iter().enumerate() {
                        let bytes = reg.to_le_bytes();
                        let offset = i * 16 + j * 4;
                        brand_bytes[offset..offset + 4].copy_from_slice(&bytes);
                    }
                }
                let brand = String::from_utf8_lossy(&brand_bytes)
                    .trim_matches(char::from(0))
                    .trim()
                    .to_string();
                if !brand.is_empty() {
                    return Some(brand);
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
                for line in content.lines() {
                    if line.starts_with("model name") {
                        if let Some((_, model)) = line.split_once(':') {
                            return Some(model.trim().to_string());
                        }
                    }
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            if let Ok(output) = std::process::Command::new("sysctl")
                .args(["-n", "machdep.cpu.brand_string"])
                .output()
            {
                if output.status.success() {
                    let brand = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if !brand.is_empty() {
                        return Some(brand);
                    }
                }
            }
        }

        None
    }

    fn detect_gpu() -> Option<String> {
        // --- Windows Detection ---
        #[cfg(target_os = "windows")]
        {
            if let Ok(output) = std::process::Command::new("nvidia-smi")
                .arg("--query-gpu=name")
                .arg("--format=csv,noheader")
                .output()
            {
                if output.status.success() {
                    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if !name.is_empty() {
                        return Some(format!("NVIDIA GPU: {}", name));
                    }
                }
            }

            if let Ok(output) = std::process::Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name",
                ])
                .output()
            {
                if output.status.success() {
                    let s = String::from_utf8_lossy(&output.stdout);
                    let mut gpus = Vec::new();
                    for line in s.lines() {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() && !trimmed.contains("Remote") {
                            gpus.push(trimmed.to_string());
                        }
                    }
                    if !gpus.is_empty() {
                        return Some(gpus.join(" | "));
                    }
                }
            }
        }
        // --- NVIDIA ---
        #[cfg(target_os = "linux")]
        {
            if std::path::Path::new("/dev/nvidia0").exists()
                || std::path::Path::new("/dev/nvhost-ctrl").exists()
            {
                return Some("NVIDIA GPU (/dev/nvidia0)".to_string());
            }
        }
        if let Ok(output) = std::process::Command::new("nvidia-smi")
            .arg("--query-gpu=name")
            .arg("--format=csv,noheader")
            .output()
        {
            if output.status.success() {
                let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !name.is_empty() {
                    return Some(format!("NVIDIA GPU: {}", name));
                }
            }
        }

        // --- AMD ROCm ---
        #[cfg(target_os = "linux")]
        {
            // /dev/kfd is the AMD ROCm Kernel Fusion Driver device
            if std::path::Path::new("/dev/kfd").exists() {
                // Try to find a render node to get the GPU name
                if let Ok(rd) = std::fs::read_dir("/dev/dri") {
                    for entry in rd.flatten() {
                        let name = entry.file_name();
                        if name.to_string_lossy().starts_with("renderD") {
                            return Some(format!("AMD GPU (ROCm) — {}", name.to_string_lossy()));
                        }
                    }
                }
                return Some("AMD GPU (ROCm, /dev/kfd)".to_string());
            }
        }
        if let Ok(output) = std::process::Command::new("rocm-smi")
            .arg("--showproductname")
            .output()
        {
            if output.status.success() {
                let name = String::from_utf8_lossy(&output.stdout)
                    .trim()
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string();
                if !name.is_empty() {
                    return Some(format!("AMD GPU (ROCm): {}", name));
                }
            }
        }

        // --- Intel oneAPI / GPU compute ---
        #[cfg(target_os = "linux")]
        {
            if let Ok(rd) = std::fs::read_dir("/dev/dri") {
                for entry in rd.flatten() {
                    let fname = entry.file_name();
                    if fname.to_string_lossy().starts_with("renderD") {
                        // Could be Intel integrated GPU — check driver via sysfs
                        if std::path::Path::new("/sys/module/i915").exists() {
                            return Some("Intel GPU (i915 / OneAPI)".to_string());
                        }
                        if std::path::Path::new("/sys/module/xe").exists() {
                            return Some("Intel GPU (Xe / OneAPI)".to_string());
                        }
                    }
                }
            }
        }
        if let Ok(output) = std::process::Command::new("sycl-ls").output() {
            if output.status.success() {
                let out = String::from_utf8_lossy(&output.stdout);
                if out.contains("Intel") {
                    return Some("Intel GPU (SYCL/oneAPI)".to_string());
                }
            }
        }

        // --- Apple Metal ---
        #[cfg(target_os = "macos")]
        {
            // On macOS every Apple Silicon and AMD/NVIDIA Mac exposes Metal.
            // system_profiler SPDisplaysDataType provides GPU name.
            if let Ok(output) = std::process::Command::new("system_profiler")
                .arg("SPDisplaysDataType")
                .output()
            {
                let s = String::from_utf8_lossy(&output.stdout);
                for line in s.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("Chipset Model:") {
                        let gpu_name = trimmed.trim_start_matches("Chipset Model:").trim();
                        return Some(format!("Apple Metal GPU: {}", gpu_name));
                    }
                }
            }
            return Some("Apple Metal GPU (macOS)".to_string());
        }

        #[allow(unreachable_code)]
        None
    }
} // end impl HardwareTopology

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hardware_probe() {
        let topology = HardwareTopology::probe();
        assert!(topology.logical_cores >= 1);
        assert!(!topology.os.is_empty());
        assert!(!topology.arch.is_empty());
        assert!(topology.total_ram_bytes > 0);
        assert!(topology.available_ram_bytes > 0);
    }
}
