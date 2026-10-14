use serde::{Deserialize, Serialize};

pub mod memory;
pub use memory::MemoryGovernor;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareTopology {
    pub os: String,
    pub arch: String,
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
        let (total_ram_bytes, available_ram_bytes) = MemoryGovernor::probe_system_ram();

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

        // Check for discrete GPU (NVIDIA CUDA or Vulkan)
        let gpu_detected = Self::detect_nvidia_gpu();

        let mut recommended_packs = Vec::new();

        if gpu_detected.is_some() {
            recommended_packs.push(RecommendedPack {
                name: "pack-accel-cuda".to_string(),
                size_estimate_mb: 85.0,
                benefit: "Parallel chunk deduplication & 10x faster password verification".to_string(),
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
            logical_cores,
            total_ram_bytes,
            available_ram_bytes,
            simd_extensions,
            gpu_detected,
            recommended_packs,
        }
    }

    fn detect_nvidia_gpu() -> Option<String> {
        // Quick check on Linux for nvidia character devices
        #[cfg(target_os = "linux")]
        {
            if std::path::Path::new("/dev/nvidia0").exists()
                || std::path::Path::new("/dev/nvhost-ctrl").exists()
            {
                return Some("NVIDIA GPU detected (/dev/nvidia)".to_string());
            }
        }

        // Check if nvidia-smi exists on PATH
        if let Ok(output) = std::process::Command::new("which")
            .arg("nvidia-smi")
            .output()
        {
            if output.status.success() {
                return Some("NVIDIA GPU detected (nvidia-smi available)".to_string());
            }
        }

        None
    }
}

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
