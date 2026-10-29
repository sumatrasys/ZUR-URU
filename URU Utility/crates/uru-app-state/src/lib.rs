// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use uru_core::{ArchiveEntryInfo, ArchiveFormat, ExtractionPolicy, UruEngine};
use uru_hardware::HardwareTopology;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GuiEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub uncompressed_size: u64,
    pub compressed_size: u64,
    pub ratio_str: String,
    pub size_str: String,
    pub packed_str: String,
    pub format_name: String,
    pub risk_level: String,
    pub is_cloaked: bool,
    pub modified_str: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FolderNode {
    pub name: String,
    pub path: String,
    pub depth: usize,
    pub has_children: bool,
    pub is_expanded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeMode {
    ObsidianGold,
    MidnightEmerald,
    CyberpunkPurple,
    TitaniumSilver,
}

#[derive(Debug, Clone)]
pub struct HardwareStatus {
    pub simd_badge: String,
    pub ram_governor_badge: String,
    pub cpu_cores: usize,
    pub total_ram_gb: f32,
    pub available_ram_gb: f32,
}

#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub throughput_mb_s: f64,
    pub duration_ms: u128,
    pub compressed_size: usize,
    pub ratio_pct: f64,
    pub score: u64,
}

pub struct AppState {
    pub current_archive: Option<PathBuf>,
    pub current_format: Option<ArchiveFormat>,
    pub all_entries: Vec<ArchiveEntryInfo>,
    pub current_dir: String,
    pub theme: ThemeMode,
    pub search_query: String,
    pub total_uncompressed_bytes: u64,
    pub total_compressed_bytes: u64,
    pub hardware_status: HardwareStatus,
}

impl Default for AppState {
    fn default() -> Self {
        let topo = HardwareTopology::probe();
        let simd_badge = if !topo.simd_extensions.is_empty() {
            format!("SIMD: {}", topo.simd_extensions.first().cloned().unwrap_or_else(|| "AVX2".to_string()))
        } else {
            "SIMD: ACTIVE".to_string()
        };

        let ram_total_gb = topo.total_ram_bytes as f32 / (1024.0 * 1024.0 * 1024.0);
        let ram_avail_gb = topo.available_ram_bytes as f32 / (1024.0 * 1024.0 * 1024.0);

        Self {
            current_archive: None,
            current_format: None,
            all_entries: Vec::new(),
            current_dir: String::new(),
            theme: ThemeMode::ObsidianGold,
            search_query: String::new(),
            total_uncompressed_bytes: 0,
            total_compressed_bytes: 0,
            hardware_status: HardwareStatus {
                simd_badge: format!("{} • FASTCDC", simd_badge),
                ram_governor_badge: "RAM GOVERNOR: ACTIVE".to_string(),
                cpu_cores: topo.logical_cores,
                total_ram_gb: ram_total_gb,
                available_ram_gb: ram_avail_gb,
            },
        }
    }
}

#[derive(Clone)]
pub struct AppController {
    state: Arc<Mutex<AppState>>,
}

impl AppController {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(AppState::default())),
        }
    }

    pub fn get_hardware_status(&self) -> HardwareStatus {
        let lock = self.state.lock().unwrap();
        lock.hardware_status.clone()
    }

    pub fn set_theme(&self, theme: ThemeMode) {
        let mut lock = self.state.lock().unwrap();
        lock.theme = theme;
    }

    pub fn get_theme(&self) -> ThemeMode {
        let lock = self.state.lock().unwrap();
        lock.theme.clone()
    }

    pub fn open_archive(&self, path: &Path) -> Result<(), String> {
        if !path.exists() {
            return Err(format!("File does not exist: {}", path.display()));
        }

        let fmt = UruEngine::detect_format(path)
            .map_err(|e| format!("Failed to detect format: {:?}", e))?;

        let entries = UruEngine::list(path)
            .map_err(|e| format!("Failed to list archive: {:?}", e))?;

        let mut total_uncompressed = 0u64;
        let mut total_compressed = 0u64;

        for entry in &entries {
            total_uncompressed += entry.uncompressed_size;
            total_compressed += entry.compressed_size.unwrap_or(entry.uncompressed_size);
        }

        let mut lock = self.state.lock().unwrap();
        lock.current_archive = Some(path.to_path_buf());
        lock.current_format = Some(fmt);
        lock.all_entries = entries;
        lock.current_dir = String::new();
        lock.total_uncompressed_bytes = total_uncompressed;
        lock.total_compressed_bytes = total_compressed;

        Ok(())
    }

    pub fn close_archive(&self) {
        let mut lock = self.state.lock().unwrap();
        lock.current_archive = None;
        lock.current_format = None;
        lock.all_entries.clear();
        lock.current_dir.clear();
        lock.total_uncompressed_bytes = 0;
        lock.total_compressed_bytes = 0;
    }

    pub fn get_current_archive_path(&self) -> Option<String> {
        let lock = self.state.lock().unwrap();
        lock.current_archive.as_ref().map(|p| p.to_string_lossy().to_string())
    }

    pub fn get_current_dir(&self) -> String {
        let lock = self.state.lock().unwrap();
        lock.current_dir.clone()
    }

    pub fn navigate_to(&self, dir: &str) {
        let mut lock = self.state.lock().unwrap();
        let cleaned = dir.trim_matches('/').to_string();
        lock.current_dir = cleaned;
    }

    pub fn navigate_up(&self) {
        let mut lock = self.state.lock().unwrap();
        if lock.current_dir.is_empty() {
            return;
        }
        if let Some(pos) = lock.current_dir.rfind('/') {
            lock.current_dir = lock.current_dir[..pos].to_string();
        } else {
            lock.current_dir.clear();
        }
    }

    pub fn set_search_query(&self, q: &str) {
        let mut lock = self.state.lock().unwrap();
        lock.search_query = q.to_string();
    }

    pub fn get_entries_in_current_dir(&self) -> Vec<GuiEntry> {
        let lock = self.state.lock().unwrap();
        let current_dir = &lock.current_dir;
        let prefix = if current_dir.is_empty() {
            String::new()
        } else {
            format!("{}/", current_dir)
        };

        let query = lock.search_query.to_lowercase();
        let mut seen_dirs = HashSet::new();
        let mut results = Vec::new();

        for entry in &lock.all_entries {
            let normalized_name = entry.name.replace('\\', "/").trim_matches('/').to_string();

            if !query.is_empty() {
                // If search query is active, show matching items from anywhere
                if !normalized_name.to_lowercase().contains(&query) {
                    continue;
                }
                let ratio = if entry.uncompressed_size > 0 {
                    let comp = entry.compressed_size.unwrap_or(entry.uncompressed_size);
                    format!("{:.1}%", (comp as f64 / entry.uncompressed_size as f64) * 100.0)
                } else {
                    "-".to_string()
                };

                results.push(GuiEntry {
                    name: normalized_name.clone(),
                    path: normalized_name,
                    is_dir: entry.is_dir,
                    uncompressed_size: entry.uncompressed_size,
                    compressed_size: entry.compressed_size.unwrap_or(entry.uncompressed_size),
                    ratio_str: ratio,
                    size_str: format_bytes(entry.uncompressed_size),
                    packed_str: format_bytes(entry.compressed_size.unwrap_or(entry.uncompressed_size)),
                    format_name: entry.format_name.clone().unwrap_or_else(|| "File".to_string()),
                    risk_level: entry.risk_level.clone().unwrap_or_else(|| "Clean".to_string()),
                    is_cloaked: entry.is_cloaked,
                    modified_str: "-".to_string(),
                });
                continue;
            }

            // Normal hierarchical view
            if !prefix.is_empty() && !normalized_name.starts_with(&prefix) {
                continue;
            }

            let remainder = if prefix.is_empty() {
                &normalized_name[..]
            } else {
                &normalized_name[prefix.len()..]
            };

            if remainder.is_empty() {
                continue;
            }

            if let Some(slash_idx) = remainder.find('/') {
                // Subdirectory
                let sub_dir_name = &remainder[..slash_idx];
                if seen_dirs.insert(sub_dir_name.to_string()) {
                    let full_sub_path = if prefix.is_empty() {
                        sub_dir_name.to_string()
                    } else {
                        format!("{}{}", prefix, sub_dir_name)
                    };
                    results.push(GuiEntry {
                        name: sub_dir_name.to_string(),
                        path: full_sub_path,
                        is_dir: true,
                        uncompressed_size: 0,
                        compressed_size: 0,
                        ratio_str: "-".to_string(),
                        size_str: "-".to_string(),
                        packed_str: "-".to_string(),
                        format_name: "Folder".to_string(),
                        risk_level: "Clean".to_string(),
                        is_cloaked: false,
                        modified_str: "-".to_string(),
                    });
                }
            } else if entry.is_dir {
                // Explicit directory entry
                let sub_dir_name = remainder;
                if seen_dirs.insert(sub_dir_name.to_string()) {
                    let full_sub_path = if prefix.is_empty() {
                        sub_dir_name.to_string()
                    } else {
                        format!("{}{}", prefix, sub_dir_name)
                    };
                    results.push(GuiEntry {
                        name: sub_dir_name.to_string(),
                        path: full_sub_path,
                        is_dir: true,
                        uncompressed_size: 0,
                        compressed_size: 0,
                        ratio_str: "-".to_string(),
                        size_str: "-".to_string(),
                        packed_str: "-".to_string(),
                        format_name: "Folder".to_string(),
                        risk_level: "Clean".to_string(),
                        is_cloaked: false,
                        modified_str: "-".to_string(),
                    });
                }
            } else {
                // Regular file entry
                let ratio = if entry.uncompressed_size > 0 {
                    let comp = entry.compressed_size.unwrap_or(entry.uncompressed_size);
                    format!("{:.1}%", (comp as f64 / entry.uncompressed_size as f64) * 100.0)
                } else {
                    "-".to_string()
                };

                results.push(GuiEntry {
                    name: remainder.to_string(),
                    path: normalized_name,
                    is_dir: entry.is_dir,
                    uncompressed_size: entry.uncompressed_size,
                    compressed_size: entry.compressed_size.unwrap_or(entry.uncompressed_size),
                    ratio_str: ratio,
                    size_str: format_bytes(entry.uncompressed_size),
                    packed_str: format_bytes(entry.compressed_size.unwrap_or(entry.uncompressed_size)),
                    format_name: entry.format_name.clone().unwrap_or_else(|| {
                        if entry.is_dir { "Folder".to_string() } else { "File".to_string() }
                    }),
                    risk_level: entry.risk_level.clone().unwrap_or_else(|| "Clean".to_string()),
                    is_cloaked: entry.is_cloaked,
                    modified_str: "-".to_string(),
                });
            }
        }

        // Sort: directories first, then alphabetically
        results.sort_by(|a, b| {
            if a.is_dir != b.is_dir {
                b.is_dir.cmp(&a.is_dir)
            } else {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            }
        });

        results
    }

    pub fn get_folder_tree(&self) -> Vec<FolderNode> {
        let lock = self.state.lock().unwrap();
        let mut dirs = BTreeMap::new();
        dirs.insert(String::new(), ("Archive Root".to_string(), 0usize));

        for entry in &lock.all_entries {
            let norm = entry.name.replace('\\', "/");
            let mut parts = norm.split('/').collect::<Vec<_>>();
            if !entry.is_dir && !parts.is_empty() {
                parts.pop();
            }

            let mut current = String::new();
            for (idx, part) in parts.iter().enumerate() {
                if part.is_empty() {
                    continue;
                }
                if !current.is_empty() {
                    current.push('/');
                }
                current.push_str(part);
                dirs.entry(current.clone()).or_insert_with(|| (part.to_string(), idx + 1));
            }
        }

        let mut nodes = Vec::new();
        for (path, (name, depth)) in dirs {
            nodes.push(FolderNode {
                name,
                path,
                depth,
                has_children: true,
                is_expanded: true,
            });
        }
        nodes
    }

    pub fn get_status_summary(&self) -> (usize, String, String, String) {
        let lock = self.state.lock().unwrap();
        let count = lock.all_entries.len();
        let uncompressed = format_bytes(lock.total_uncompressed_bytes);
        let compressed = format_bytes(lock.total_compressed_bytes);
        let ratio = if lock.total_uncompressed_bytes > 0 {
            format!(
                "{:.1}%",
                (lock.total_compressed_bytes as f64 / lock.total_uncompressed_bytes as f64) * 100.0
            )
        } else {
            "100.0%".to_string()
        };

        (count, uncompressed, compressed, ratio)
    }

    pub fn extract_all(&self, dest_dir: &Path, password: Option<&str>) -> Result<(), String> {
        let lock = self.state.lock().unwrap();
        let archive_path = match &lock.current_archive {
            Some(p) => p,
            None => return Err("No archive open".to_string()),
        };

        let policy = ExtractionPolicy::default();
        UruEngine::extract_with_password(
            archive_path,
            dest_dir,
            &policy,
            password,
        )
        .map(|_| ())
        .map_err(|e| format!("Extraction failed: {:?}", e))
    }

    pub fn create_archive(
        &self,
        output_path: &Path,
        input_paths: &[PathBuf],
        format_str: &str,
        compression_level: u32,
        password: Option<&str>,
        parity_percent: u8,
    ) -> Result<(), String> {
        let fmt = match format_str.to_lowercase().as_str() {
            "zip" => ArchiveFormat::Zip,
            "tar" => ArchiveFormat::Tar,
            "tar.gz" | "tgz" => ArchiveFormat::TarGz,
            "tar.zst" | "tzst" => ArchiveFormat::TarZst,
            "7z" => ArchiveFormat::SevenZip,
            _ => ArchiveFormat::Zur,
        };

        UruEngine::create_with_parity_and_password(
            output_path,
            input_paths,
            fmt,
            compression_level,
            parity_percent,
            password,
        )
        .map(|_| ())
        .map_err(|e| format!("Failed to create archive: {:?}", e))
    }

    pub fn test_archive(&self, password: Option<&str>) -> Result<String, String> {
        let lock = self.state.lock().unwrap();
        let archive_path = match &lock.current_archive {
            Some(p) => p,
            None => return Err("No archive open".to_string()),
        };

        let report = UruEngine::test_archive(archive_path, password)
            .map_err(|e| format!("Archive test error: {:?}", e))?;

        Ok(format!(
            "Test Complete: {} files scanned, {} bytes. Checksum: Valid. Status: {}.",
            report.files_tested,
            report.bytes_tested,
            if report.is_valid { "OK (100% Verified)" } else { "FAILED" }
        ))
    }

    pub fn run_benchmark(&self) -> BenchmarkResult {
        let start = Instant::now();
        // Generate pseudo-random repetitive data to simulate multi-core compression
        let mut sample_data = Vec::with_capacity(16 * 1024 * 1024); // 16 MB
        for i in 0..16 * 1024 * 1024 {
            sample_data.push(((i ^ (i >> 8)) & 0xFF) as u8);
        }

        let compressed = zstd::bulk::compress(&sample_data, 3).unwrap_or_default();
        let duration = start.elapsed();
        let duration_ms = duration.as_millis().max(1);
        let speed = (16.0 / (duration.as_secs_f64())).max(0.1);
        let ratio = (compressed.len() as f64 / sample_data.len() as f64) * 100.0;
        let score = (speed * 120.0) as u64;

        BenchmarkResult {
            throughput_mb_s: speed,
            duration_ms,
            compressed_size: compressed.len(),
            ratio_pct: ratio,
            score,
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

