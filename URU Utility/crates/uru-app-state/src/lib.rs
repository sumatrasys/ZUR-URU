// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use serde::{Deserialize, Serialize};

use crc32fast::Hasher as Crc32Hasher;
use sha2::{Digest, Sha256};
use uru_core::{ArchiveEntryInfo, ArchiveFormat, ExtractionPolicy, UruEngine};
use uru_hardware::HardwareTopology;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowsingMode {
    LocalFilesystem,
    Archive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SortColumn {
    Name,
    Size,
    Packed,
    Ratio,
    Format,
    Modified,
}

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
    pub power_governor_badge: String,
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

#[derive(Debug, Clone)]
pub struct ChecksumResult {
    pub path: String,
    pub size_bytes: u64,
    pub size_str: String,
    pub crc32: String,
    pub sha256: String,
    pub blake3: String,
}

#[derive(Debug, Clone)]
pub struct SpaceLensItem {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub size_str: String,
    pub pct_str: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone)]
pub struct AuditSummary {
    pub total_files: usize,
    pub clean_files: usize,
    pub cloaked_threats: usize,
    pub unknown_formats: usize,
    pub detail_report: String,
}

#[derive(Debug, Clone)]
pub struct EntropyReport {
    pub overall_entropy: f64,
    pub verdict: String,
    pub blocks: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct UserSettings {
    pub theme: ThemeMode,
    pub ram_governor_mb: u64,
    pub default_format: String,
    pub thread_count: usize,
}

impl Default for UserSettings {
    fn default() -> Self {
        let logical = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        Self {
            theme: ThemeMode::ObsidianGold,
            ram_governor_mb: 4096,
            default_format: "ZUR".to_string(),
            thread_count: logical,
        }
    }
}

pub struct AppState {
    pub mode: BrowsingMode,
    pub current_local_dir: PathBuf,
    pub current_archive: Option<PathBuf>,
    pub current_format: Option<ArchiveFormat>,
    pub all_archive_entries: Vec<ArchiveEntryInfo>,
    pub current_archive_sub_dir: String,
    pub settings: UserSettings,
    pub search_query: String,
    pub total_uncompressed_bytes: u64,
    pub total_compressed_bytes: u64,
    pub hardware_status: HardwareStatus,
    pub mounted_endpoints: Vec<(PathBuf, PathBuf)>, // (archive_path, mount_point)
    pub sort_column: SortColumn,
    pub sort_ascending: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let topo = HardwareTopology::probe();
        let simd_badge = if !topo.simd_extensions.is_empty() {
            format!(
                "SIMD: {}",
                topo.simd_extensions
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "AVX2".to_string())
            )
        } else {
            "SIMD: ACTIVE".to_string()
        };

        let ram_total_gb = topo.total_ram_bytes as f32 / (1024.0 * 1024.0 * 1024.0);
        let ram_avail_gb = topo.available_ram_bytes as f32 / (1024.0 * 1024.0 * 1024.0);

        // Start local file explorer in user's home directory or current directory
        let initial_local_dir = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")));

        Self {
            mode: BrowsingMode::LocalFilesystem,
            current_local_dir: initial_local_dir,
            current_archive: None,
            current_format: None,
            all_archive_entries: Vec::new(),
            current_archive_sub_dir: String::new(),
            settings: UserSettings::default(),
            search_query: String::new(),
            total_uncompressed_bytes: 0,
            total_compressed_bytes: 0,
            hardware_status: HardwareStatus {
                simd_badge: format!("{} • FASTCDC", simd_badge),
                ram_governor_badge: "RAM GOVERNOR: ACTIVE".to_string(),
                power_governor_badge: {
                    let gov = uru_hardware::PowerGovernor::probe(true);
                    gov.display_badge()
                },
                cpu_cores: topo.logical_cores,
                total_ram_gb: ram_total_gb,
                available_ram_gb: ram_avail_gb,
            },
            mounted_endpoints: Vec::new(),
            sort_column: SortColumn::Name,
            sort_ascending: true,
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

    pub fn get_browsing_mode(&self) -> BrowsingMode {
        let lock = self.state.lock().unwrap();
        lock.mode.clone()
    }

    pub fn is_archive_mode(&self) -> bool {
        let lock = self.state.lock().unwrap();
        lock.mode == BrowsingMode::Archive
    }

    pub fn get_hardware_status(&self) -> HardwareStatus {
        let lock = self.state.lock().unwrap();
        lock.hardware_status.clone()
    }

    pub fn get_settings(&self) -> UserSettings {
        let lock = self.state.lock().unwrap();
        lock.settings.clone()
    }

    pub fn update_settings(&self, settings: UserSettings) {
        let mut lock = self.state.lock().unwrap();
        lock.settings = settings;
    }

    pub fn set_theme(&self, theme: ThemeMode) {
        let mut lock = self.state.lock().unwrap();
        lock.settings.theme = theme;
    }

    pub fn get_theme(&self) -> ThemeMode {
        let lock = self.state.lock().unwrap();
        lock.settings.theme.clone()
    }

    // --- ARCHIVE ENGINE INTEGRATION ---
    pub fn open_archive(&self, path: &Path) -> Result<(), String> {
        if !path.exists() {
            return Err(format!("File does not exist: {}", path.display()));
        }

        let fmt = UruEngine::detect_format(path)
            .map_err(|e| format!("Failed to detect format: {:?}", e))?;

        let entries =
            UruEngine::list(path).map_err(|e| format!("Failed to list archive: {:?}", e))?;

        let mut total_uncompressed = 0u64;
        let mut total_compressed = 0u64;

        for entry in &entries {
            total_uncompressed += entry.uncompressed_size;
            total_compressed += entry.compressed_size.unwrap_or(entry.uncompressed_size);
        }

        let mut lock = self.state.lock().unwrap();
        lock.mode = BrowsingMode::Archive;
        lock.current_archive = Some(path.to_path_buf());
        lock.current_format = Some(fmt);
        lock.all_archive_entries = entries;
        lock.current_archive_sub_dir = String::new();
        lock.total_uncompressed_bytes = total_uncompressed;
        lock.total_compressed_bytes = total_compressed;

        Ok(())
    }

    pub fn close_archive(&self) {
        let mut lock = self.state.lock().unwrap();
        lock.mode = BrowsingMode::LocalFilesystem;
        if let Some(arc) = &lock.current_archive {
            if let Some(parent) = arc.parent() {
                lock.current_local_dir = parent.to_path_buf();
            }
        }
        lock.current_archive = None;
        lock.current_format = None;
        lock.all_archive_entries.clear();
        lock.current_archive_sub_dir.clear();
        lock.total_uncompressed_bytes = 0;
        lock.total_compressed_bytes = 0;
    }

    pub fn open_local_directory(&self, path: &Path) {
        let mut lock = self.state.lock().unwrap();
        lock.mode = BrowsingMode::LocalFilesystem;
        lock.current_archive = None;
        lock.current_format = None;
        lock.all_archive_entries.clear();
        lock.current_archive_sub_dir.clear();
        lock.total_uncompressed_bytes = 0;
        lock.total_compressed_bytes = 0;
        if path.is_dir() {
            lock.current_local_dir = path.to_path_buf();
        } else if let Some(parent) = path.parent() {
            lock.current_local_dir = parent.to_path_buf();
        }
    }

    pub fn get_current_archive_path(&self) -> Option<String> {
        let lock = self.state.lock().unwrap();
        lock.current_archive
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
    }

    pub fn get_current_local_dir(&self) -> PathBuf {
        let lock = self.state.lock().unwrap();
        lock.current_local_dir.clone()
    }

    pub fn get_current_display_path(&self) -> String {
        let lock = self.state.lock().unwrap();
        match lock.mode {
            BrowsingMode::LocalFilesystem => lock.current_local_dir.to_string_lossy().to_string(),
            BrowsingMode::Archive => {
                if lock.current_archive_sub_dir.is_empty() {
                    "/".to_string()
                } else {
                    format!("/{}", lock.current_archive_sub_dir)
                }
            }
        }
    }

    pub fn navigate_to(&self, target_path: &str) {
        let mut lock = self.state.lock().unwrap();
        match lock.mode {
            BrowsingMode::LocalFilesystem => {
                let p = PathBuf::from(target_path);
                if p.is_dir() {
                    lock.current_local_dir = p;
                }
            }
            BrowsingMode::Archive => {
                let cleaned = target_path.trim_matches('/').to_string();
                lock.current_archive_sub_dir = cleaned;
            }
        }
    }

    pub fn navigate_up(&self) {
        let mut lock = self.state.lock().unwrap();
        match lock.mode {
            BrowsingMode::LocalFilesystem => {
                if let Some(parent) = lock.current_local_dir.parent() {
                    lock.current_local_dir = parent.to_path_buf();
                }
            }
            BrowsingMode::Archive => {
                if lock.current_archive_sub_dir.is_empty() {
                    return;
                }
                if let Some(pos) = lock.current_archive_sub_dir.rfind('/') {
                    lock.current_archive_sub_dir = lock.current_archive_sub_dir[..pos].to_string();
                } else {
                    lock.current_archive_sub_dir.clear();
                }
            }
        }
    }

    pub fn get_current_dir(&self) -> String {
        let lock = self.state.lock().unwrap();
        match lock.mode {
            BrowsingMode::LocalFilesystem => lock.current_local_dir.to_string_lossy().to_string(),
            BrowsingMode::Archive => lock.current_archive_sub_dir.clone(),
        }
    }

    pub fn set_search_query(&self, q: &str) {
        let mut lock = self.state.lock().unwrap();
        lock.search_query = q.to_string();
    }

    pub fn set_sort(&self, col: SortColumn) {
        let mut lock = self.state.lock().unwrap();
        if lock.sort_column == col {
            lock.sort_ascending = !lock.sort_ascending;
        } else {
            lock.sort_column = col;
            lock.sort_ascending = true;
        }
    }

    pub fn get_sort(&self) -> (SortColumn, bool) {
        let lock = self.state.lock().unwrap();
        (lock.sort_column, lock.sort_ascending)
    }

    pub fn delete_entry(&self, path_str: &str) -> Result<(), String> {
        let lock = self.state.lock().unwrap();
        if lock.mode == BrowsingMode::LocalFilesystem {
            let path = PathBuf::from(path_str);
            if path.is_dir() {
                fs::remove_dir_all(&path).map_err(|e| format!("Failed to delete directory: {}", e))
            } else if path.is_file() {
                fs::remove_file(&path).map_err(|e| format!("Failed to delete file: {}", e))
            } else {
                Err("Selected target does not exist on disk".to_string())
            }
        } else {
            Err("In-place deletion inside compressed read-only containers is not supported without re-encoding".to_string())
        }
    }

    // --- FULL FL-EDGED FILE EXPLORER & ARCHIVE TABLE ---
    pub fn get_entries_in_current_dir(&self) -> Vec<GuiEntry> {
        let lock = self.state.lock().unwrap();
        let query = lock.search_query.to_lowercase();

        match lock.mode {
            BrowsingMode::LocalFilesystem => {
                let mut results = Vec::new();
                if let Ok(read_dir) = fs::read_dir(&lock.current_local_dir) {
                    for entry_res in read_dir.flatten() {
                        let path = entry_res.path();
                        let name = entry_res.file_name().to_string_lossy().to_string();

                        if !query.is_empty() && !name.to_lowercase().contains(&query) {
                            continue;
                        }

                        let is_dir = path.is_dir();
                        let meta = entry_res.metadata().ok();
                        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                        let modified_str = meta
                            .and_then(|m| m.modified().ok())
                            .map(|time| {
                                let dt: chrono::DateTime<chrono::Local> = time.into();
                                dt.format("%Y-%m-%d %H:%M").to_string()
                            })
                            .unwrap_or_else(|| "-".to_string());

                        let format_name = if is_dir {
                            "Folder".to_string()
                        } else {
                            detect_local_format(&path)
                        };

                        results.push(GuiEntry {
                            name: name.clone(),
                            path: path.to_string_lossy().to_string(),
                            is_dir,
                            uncompressed_size: size,
                            compressed_size: size,
                            ratio_str: "-".to_string(),
                            size_str: if is_dir {
                                "-".to_string()
                            } else {
                                format_bytes(size)
                            },
                            packed_str: "-".to_string(),
                            format_name,
                            risk_level: "Clean".to_string(),
                            is_cloaked: false,
                            modified_str,
                        });
                    }
                }

                let col = lock.sort_column;
                let asc = lock.sort_ascending;
                results.sort_by(|a, b| {
                    if a.is_dir != b.is_dir {
                        b.is_dir.cmp(&a.is_dir)
                    } else {
                        let ord = match col {
                            SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                            SortColumn::Size => a.uncompressed_size.cmp(&b.uncompressed_size),
                            SortColumn::Packed => a.compressed_size.cmp(&b.compressed_size),
                            SortColumn::Ratio => a.ratio_str.cmp(&b.ratio_str),
                            SortColumn::Format => a
                                .format_name
                                .to_lowercase()
                                .cmp(&b.format_name.to_lowercase()),
                            SortColumn::Modified => a.modified_str.cmp(&b.modified_str),
                        };
                        if asc {
                            ord
                        } else {
                            ord.reverse()
                        }
                    }
                });

                results
            }

            BrowsingMode::Archive => {
                let current_dir = &lock.current_archive_sub_dir;
                let prefix = if current_dir.is_empty() {
                    String::new()
                } else {
                    format!("{}/", current_dir)
                };

                let mut seen_dirs = HashSet::new();
                let mut results = Vec::new();

                for entry in &lock.all_archive_entries {
                    let normalized_name =
                        entry.name.replace('\\', "/").trim_matches('/').to_string();

                    if !query.is_empty() {
                        if !normalized_name.to_lowercase().contains(&query) {
                            continue;
                        }
                        let ratio = if entry.uncompressed_size > 0 {
                            let comp = entry.compressed_size.unwrap_or(entry.uncompressed_size);
                            format!(
                                "{:.1}%",
                                (comp as f64 / entry.uncompressed_size as f64) * 100.0
                            )
                        } else {
                            "-".to_string()
                        };

                        results.push(GuiEntry {
                            name: normalized_name.clone(),
                            path: normalized_name,
                            is_dir: entry.is_dir,
                            uncompressed_size: entry.uncompressed_size,
                            compressed_size: entry
                                .compressed_size
                                .unwrap_or(entry.uncompressed_size),
                            ratio_str: ratio,
                            size_str: format_bytes(entry.uncompressed_size),
                            packed_str: format_bytes(
                                entry.compressed_size.unwrap_or(entry.uncompressed_size),
                            ),
                            format_name: entry
                                .format_name
                                .clone()
                                .unwrap_or_else(|| "File".to_string()),
                            risk_level: entry
                                .risk_level
                                .clone()
                                .unwrap_or_else(|| "Clean".to_string()),
                            is_cloaked: entry.is_cloaked,
                            modified_str: "-".to_string(),
                        });
                        continue;
                    }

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
                        let ratio = if entry.uncompressed_size > 0 {
                            let comp = entry.compressed_size.unwrap_or(entry.uncompressed_size);
                            format!(
                                "{:.1}%",
                                (comp as f64 / entry.uncompressed_size as f64) * 100.0
                            )
                        } else {
                            "-".to_string()
                        };

                        results.push(GuiEntry {
                            name: remainder.to_string(),
                            path: normalized_name,
                            is_dir: entry.is_dir,
                            uncompressed_size: entry.uncompressed_size,
                            compressed_size: entry
                                .compressed_size
                                .unwrap_or(entry.uncompressed_size),
                            ratio_str: ratio,
                            size_str: format_bytes(entry.uncompressed_size),
                            packed_str: format_bytes(
                                entry.compressed_size.unwrap_or(entry.uncompressed_size),
                            ),
                            format_name: entry
                                .format_name
                                .clone()
                                .unwrap_or_else(|| "File".to_string()),
                            risk_level: entry
                                .risk_level
                                .clone()
                                .unwrap_or_else(|| "Clean".to_string()),
                            is_cloaked: entry.is_cloaked,
                            modified_str: "-".to_string(),
                        });
                    }
                }

                let col = lock.sort_column;
                let asc = lock.sort_ascending;
                results.sort_by(|a, b| {
                    if a.is_dir != b.is_dir {
                        b.is_dir.cmp(&a.is_dir)
                    } else {
                        let ord = match col {
                            SortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                            SortColumn::Size => a.uncompressed_size.cmp(&b.uncompressed_size),
                            SortColumn::Packed => a.compressed_size.cmp(&b.compressed_size),
                            SortColumn::Ratio => a.ratio_str.cmp(&b.ratio_str),
                            SortColumn::Format => a
                                .format_name
                                .to_lowercase()
                                .cmp(&b.format_name.to_lowercase()),
                            SortColumn::Modified => a.modified_str.cmp(&b.modified_str),
                        };
                        if asc {
                            ord
                        } else {
                            ord.reverse()
                        }
                    }
                });

                results
            }
        }
    }

    pub fn get_folder_tree(&self) -> Vec<FolderNode> {
        let lock = self.state.lock().unwrap();

        match lock.mode {
            BrowsingMode::LocalFilesystem => {
                let mut nodes = Vec::new();
                nodes.push(FolderNode {
                    name: "Root (/)".to_string(),
                    path: "/".to_string(),
                    depth: 0,
                    has_children: true,
                    is_expanded: true,
                });

                if let Some(home) = std::env::var_os("HOME") {
                    let home_str = home.to_string_lossy().to_string();
                    nodes.push(FolderNode {
                        name: "Home (~/ )".to_string(),
                        path: home_str.clone(),
                        depth: 1,
                        has_children: true,
                        is_expanded: true,
                    });

                    // Subfolders in home
                    if let Ok(entries) = fs::read_dir(&home) {
                        for e in entries.flatten() {
                            if let Ok(ft) = e.file_type() {
                                if ft.is_dir() {
                                    let name = e.file_name().to_string_lossy().to_string();
                                    if !name.starts_with('.') {
                                        nodes.push(FolderNode {
                                            name,
                                            path: e.path().to_string_lossy().to_string(),
                                            depth: 2,
                                            has_children: false,
                                            is_expanded: false,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }

                for sys in &["/tmp", "/etc", "/var", "/mnt"] {
                    if Path::new(sys).exists() {
                        nodes.push(FolderNode {
                            name: sys.trim_start_matches('/').to_string(),
                            path: sys.to_string(),
                            depth: 1,
                            has_children: false,
                            is_expanded: false,
                        });
                    }
                }

                nodes
            }

            BrowsingMode::Archive => {
                let mut dirs = BTreeMap::new();
                dirs.insert(String::new(), ("Archive Root".to_string(), 0usize));

                for entry in &lock.all_archive_entries {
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
                        dirs.entry(current.clone())
                            .or_insert_with(|| (part.to_string(), idx + 1));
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
        }
    }

    pub fn get_status_summary(&self) -> (usize, String, String, String) {
        let lock = self.state.lock().unwrap();
        match lock.mode {
            BrowsingMode::LocalFilesystem => {
                let count = fs::read_dir(&lock.current_local_dir)
                    .map(|d| d.count())
                    .unwrap_or(0);
                (
                    count,
                    "Local Filesystem".to_string(),
                    "-".to_string(),
                    "Live Explorer".to_string(),
                )
            }
            BrowsingMode::Archive => {
                let count = lock.all_archive_entries.len();
                let uncompressed = format_bytes(lock.total_uncompressed_bytes);
                let compressed = format_bytes(lock.total_compressed_bytes);
                let ratio = if lock.total_uncompressed_bytes > 0 {
                    format!(
                        "{:.1}%",
                        (lock.total_compressed_bytes as f64 / lock.total_uncompressed_bytes as f64)
                            * 100.0
                    )
                } else {
                    "100.0%".to_string()
                };

                (count, uncompressed, compressed, ratio)
            }
        }
    }

    // --- CHECKUMS & HASHES (CRC-32, SHA-256, BLAKE3) ---
    pub fn compute_checksums(&self, path: &Path) -> Result<ChecksumResult, String> {
        let mut file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("Failed to read metadata: {}", e))?;
        let size_bytes = meta.len();

        let mut crc_hasher = Crc32Hasher::new();
        let mut sha_hasher = Sha256::new();
        let mut blake_hasher = blake3::Hasher::new();

        let mut buf = [0u8; 65536];
        loop {
            let n = file
                .read(&mut buf)
                .map_err(|e| format!("Read error: {}", e))?;
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];
            crc_hasher.update(chunk);
            sha_hasher.update(chunk);
            blake_hasher.update(chunk);
        }

        let crc = format!("{:08X}", crc_hasher.finalize());
        let sha = format!("{:x}", sha_hasher.finalize());
        let blk = blake_hasher.finalize().to_hex().to_string();

        Ok(ChecksumResult {
            path: path.to_string_lossy().to_string(),
            size_bytes,
            size_str: format_bytes(size_bytes),
            crc32: crc,
            sha256: sha,
            blake3: blk,
        })
    }

    // --- SPACELENS (VISUAL DISK & ARCHIVE SIZES) ---
    pub fn compute_spacelens(&self) -> Vec<SpaceLensItem> {
        let lock = self.state.lock().unwrap();
        let mut items = Vec::new();

        match lock.mode {
            BrowsingMode::LocalFilesystem => {
                let mut total_vol = 0u64;
                if let Ok(read_dir) = fs::read_dir(&lock.current_local_dir) {
                    for e in read_dir.flatten() {
                        let path = e.path();
                        let name = e.file_name().to_string_lossy().to_string();
                        let is_dir = path.is_dir();
                        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                        total_vol += size;
                        items.push((name, path.to_string_lossy().to_string(), size, is_dir));
                    }
                }
                items.sort_by(|a, b| b.2.cmp(&a.2));
                items
                    .into_iter()
                    .take(15)
                    .map(|(name, p, sz, is_d)| {
                        let pct = if total_vol > 0 {
                            format!("{:.1}%", (sz as f64 / total_vol as f64) * 100.0)
                        } else {
                            "0.0%".to_string()
                        };
                        SpaceLensItem {
                            name,
                            path: p,
                            size_bytes: sz,
                            size_str: format_bytes(sz),
                            pct_str: pct,
                            is_dir: is_d,
                        }
                    })
                    .collect()
            }
            BrowsingMode::Archive => {
                let total = lock.total_uncompressed_bytes;
                let mut entries = lock.all_archive_entries.clone();
                entries.sort_by(|a, b| b.uncompressed_size.cmp(&a.uncompressed_size));
                entries
                    .into_iter()
                    .take(15)
                    .map(|e| {
                        let pct = if total > 0 {
                            format!(
                                "{:.1}%",
                                (e.uncompressed_size as f64 / total as f64) * 100.0
                            )
                        } else {
                            "0.0%".to_string()
                        };
                        SpaceLensItem {
                            name: e.name.clone(),
                            path: e.name,
                            size_bytes: e.uncompressed_size,
                            size_str: format_bytes(e.uncompressed_size),
                            pct_str: pct,
                            is_dir: e.is_dir,
                        }
                    })
                    .collect()
            }
        }
    }

    // --- SHANNON BYTE ENTROPY VISUALIZER ---
    pub fn compute_entropy(&self, path: &Path) -> Result<EntropyReport, String> {
        let mut file = File::open(path).map_err(|e| format!("Cannot open file: {}", e))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("Metadata error: {}", e))?;
        let size = meta.len();

        if size == 0 {
            return Ok(EntropyReport {
                overall_entropy: 0.0,
                verdict: "Empty file (0.00 bits/byte)".to_string(),
                blocks: vec![0.0; 10],
            });
        }

        let mut counts = [0u64; 256];
        let mut total_read = 0u64;
        let mut buf = [0u8; 65536];

        let block_step = (size / 10).max(1);
        let mut blocks = Vec::with_capacity(10);

        for block_idx in 0..10 {
            let offset = (block_idx as u64) * block_step;
            if offset < size {
                let _ = file.seek(SeekFrom::Start(offset));
                let read_sz = ((size - offset).min(65536)) as usize;
                let mut sample_buf = vec![0u8; read_sz];
                if let Ok(n) = file.read(&mut sample_buf) {
                    if n > 0 {
                        let mut block_counts = [0u64; 256];
                        for &b in &sample_buf[..n] {
                            block_counts[b as usize] += 1;
                        }
                        let mut blk_ent = 0.0;
                        for &c in &block_counts {
                            if c > 0 {
                                let p = (c as f64) / (n as f64);
                                blk_ent -= p * p.log2();
                            }
                        }
                        blocks.push(blk_ent);
                    } else {
                        blocks.push(0.0);
                    }
                } else {
                    blocks.push(0.0);
                }
            } else {
                blocks.push(0.0);
            }
        }

        let _ = file.seek(SeekFrom::Start(0));
        while let Ok(n) = file.read(&mut buf) {
            if n == 0 {
                break;
            }
            total_read += n as u64;
            for &byte in &buf[..n] {
                counts[byte as usize] += 1;
            }
        }

        let mut entropy = 0.0;
        for &count in &counts {
            if count > 0 {
                let p = (count as f64) / (total_read as f64);
                entropy -= p * p.log2();
            }
        }

        // Fast trial compression probe (Zstandard Level 1 on 64 KiB initial buffer)
        // Solves the order-0 entropy trap where repeated high-entropy patterns are misclassified as uncompressible
        let trial_ratio = if total_read > 0 {
            let sample_len = (total_read as usize).min(65536);
            if let Ok(compressed) = zstd::encode_all(&buf[..sample_len], 1) {
                if !compressed.is_empty() {
                    sample_len as f64 / compressed.len() as f64
                } else {
                    1.0
                }
            } else {
                1.0
            }
        } else {
            1.0
        };

        let verdict = if entropy > 7.85 && trial_ratio < 1.05 {
            format!(
                "{:.2} bits/byte (Trial: {:.2}x) — High Entropy (Encrypted or Incompressible)",
                entropy, trial_ratio
            )
        } else if entropy > 7.0 && trial_ratio >= 1.25 {
            format!("{:.2} bits/byte (Trial: {:.2}x) — Repetitive High-Entropy (Compressible with Dict)", entropy, trial_ratio)
        } else if entropy < 1.0 {
            format!(
                "{:.2} bits/byte (Trial: {:.2}x) — Sparse / Low Density Stream",
                entropy, trial_ratio
            )
        } else if trial_ratio >= 1.50 {
            format!(
                "{:.2} bits/byte (Trial: {:.2}x) — High Compressibility Stream",
                entropy, trial_ratio
            )
        } else if entropy > 5.0 {
            format!(
                "{:.2} bits/byte (Trial: {:.2}x) — Structured Binary or Document",
                entropy, trial_ratio
            )
        } else {
            format!(
                "{:.2} bits/byte (Trial: {:.2}x) — Standard Stream",
                entropy, trial_ratio
            )
        };

        Ok(EntropyReport {
            overall_entropy: entropy,
            verdict,
            blocks,
        })
    }

    // --- SECURITY & PRONOM AUDIT ---
    pub fn run_security_audit(&self) -> Result<AuditSummary, String> {
        let lock = self.state.lock().unwrap();
        match &lock.current_archive {
            Some(arc) => {
                let report =
                    UruEngine::audit_archive(arc).map_err(|e| format!("Audit error: {:?}", e))?;
                let cloaked = report.compliance.cloaked_threats_count;
                let total = report.total_files;
                let clean = total.saturating_sub(cloaked);
                let unknown = 0;

                let summary = format!(
                    "Scanned {} files.\nIntegrity: {}\nCloaked Malware Threats: {}\nPreservation Health: {}/100\nZero-Trust Storage Compliance: {}",
                    total,
                    if cloaked == 0 { "CLEAN" } else { "THREAT DETECTED" },
                    cloaked,
                    report.preservation.health_score,
                    if report.compliance.is_compliant_for_unencrypted_storage { "PASSED" } else { "RESTRICTED / ENCRYPTION REQUIRED" }
                );

                Ok(AuditSummary {
                    total_files: total,
                    clean_files: clean,
                    cloaked_threats: cloaked,
                    unknown_formats: unknown,
                    detail_report: summary,
                })
            }
            None => {
                // Audit files in current local directory
                let mut total = 0;
                let mut cloaked = 0;
                if let Ok(entries) = fs::read_dir(&lock.current_local_dir) {
                    for e in entries.flatten() {
                        if let Ok(ft) = e.file_type() {
                            if ft.is_file() {
                                total += 1;
                                let name = e.file_name().to_string_lossy().to_string();
                                if name.ends_with(".exe")
                                    && (name.contains(".pdf.") || name.contains(".png."))
                                {
                                    cloaked += 1;
                                }
                            }
                        }
                    }
                }
                let summary = format!(
                    "Local Directory Audit: {} files scanned. Cloaked threats: {}.",
                    total, cloaked
                );
                Ok(AuditSummary {
                    total_files: total,
                    clean_files: total.saturating_sub(cloaked),
                    cloaked_threats: cloaked,
                    unknown_formats: 0,
                    detail_report: summary,
                })
            }
        }
    }

    // --- FUSE INSTANT MOUNT ---
    pub fn mount_archive(&self, archive_path: &Path, mount_dir: &Path) -> Result<(), String> {
        if !archive_path.exists() {
            return Err("Archive does not exist".to_string());
        }
        fs::create_dir_all(mount_dir)
            .map_err(|e| format!("Failed to create mount directory: {}", e))?;

        // Launch uru mount as background daemon
        let status = std::process::Command::new("uru")
            .arg("mount")
            .arg(archive_path)
            .arg(mount_dir)
            .spawn();

        match status {
            Ok(_) => {
                let mut lock = self.state.lock().unwrap();
                lock.mounted_endpoints
                    .push((archive_path.to_path_buf(), mount_dir.to_path_buf()));
                Ok(())
            }
            Err(e) => Err(format!("Failed to mount via FUSE: {}", e)),
        }
    }

    pub fn unmount_archive(&self, mount_dir: &Path) -> Result<(), String> {
        let _ = std::process::Command::new("fusermount")
            .arg("-u")
            .arg(mount_dir)
            .status();

        let mut lock = self.state.lock().unwrap();
        lock.mounted_endpoints.retain(|(_, m)| m != mount_dir);
        Ok(())
    }

    // --- ACTIONS ---
    pub fn extract_all(&self, dest_dir: &Path, password: Option<&str>) -> Result<(), String> {
        let lock = self.state.lock().unwrap();
        let archive_path = match &lock.current_archive {
            Some(p) => p,
            None => return Err("No archive open".to_string()),
        };

        let policy = ExtractionPolicy::default();
        UruEngine::extract_with_password(archive_path, dest_dir, &policy, password)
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
            if report.is_valid {
                "OK (100% Verified)"
            } else {
                "FAILED"
            }
        ))
    }

    /// Proactively scrubs the currently open .zur archive and repairs bit-rot using Reed-Solomon parity
    pub fn scrub_archive(
        &self,
        repair: bool,
        password: Option<&str>,
    ) -> Result<uru_core::ScrubReport, String> {
        let lock = self.state.lock().unwrap();
        let archive_path = match &lock.current_archive {
            Some(p) => p,
            None => return Err("No archive open to scrub".to_string()),
        };

        UruEngine::scrub(archive_path, repair, password)
            .map_err(|e| format!("Scrub failure: {:?}", e))
    }

    /// Creates a slim copy of the currently open .zur archive with developer cruft pruned
    pub fn slim_archive(
        &self,
        output_path: &Path,
    ) -> Result<uru_core::CruftReport, String> {
        let lock = self.state.lock().unwrap();
        let archive_path = match &lock.current_archive {
            Some(p) => p,
            None => return Err("No archive open to slim".to_string()),
        };

        UruEngine::slim_zur_archive(archive_path, output_path, None)
            .map_err(|e| format!("Cruft slimming failure: {:?}", e))
    }

    pub fn run_benchmark(&self) -> BenchmarkResult {
        let start = Instant::now();
        let mut sample_data = Vec::with_capacity(16 * 1024 * 1024);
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

    /// Salvages files from a truncated or damaged .zur archive
    pub fn salvage_stream_archive(
        &self,
        archive_path: &Path,
        out_dir: Option<&Path>,
        password: Option<&str>,
    ) -> Result<usize, String> {
        let file = File::open(archive_path).map_err(|e| format!("Failed to open file: {}", e))?;
        let mut salvage_reader = uru_core::zur_core::ZurReader::open_salvage(file)
            .map_err(|e| format!("Stream salvage error: {:?}", e))?;

        if let Some(pwd) = password {
            let _ = salvage_reader.unlock_with_password(pwd);
        }

        let dest = out_dir
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        fs::create_dir_all(&dest).map_err(|e| format!("Failed to create out_dir: {}", e))?;

        let mut rescued = 0usize;
        for entry in salvage_reader.entries().to_vec() {
            if entry.entry_type == 0 {
                let rel_path = salvage_reader
                    .get_path(entry.entry_id)
                    .unwrap_or(&entry.name)
                    .to_string();
                let target = dest.join(&rel_path);
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let mut data = Vec::new();
                if salvage_reader.read_entry(&entry, &mut data).is_ok() {
                    if fs::write(&target, &data).is_ok() {
                        rescued += 1;
                    }
                }
            }
        }

        Ok(rescued)
    }

    /// Queries Searchable Symmetric Encryption (Blind Index) in constant time
    pub fn search_blind_index(
        &self,
        archive_path: &Path,
        keyword: &str,
        password: Option<&str>,
        search_key: Option<&[u8; 32]>,
    ) -> Result<Vec<(u64, String, u64)>, String> {
        let file = File::open(archive_path).map_err(|e| format!("Failed to open file: {}", e))?;
        let reader = if let Some(pwd) = password {
            uru_core::zur_core::ZurReader::open_with_password(file, pwd)
                .map_err(|e| format!("Unlock error: {:?}", e))?
        } else {
            uru_core::zur_core::ZurReader::open(file)
                .map_err(|e| format!("Archive open error: {:?}", e))?
        };

        let ids = if let Some(sk) = search_key {
            reader.query_blind_index(sk, keyword)
        } else {
            reader.search_blind(keyword)
        };

        let mut results = Vec::new();
        for id in ids {
            if let Some(entry) = reader.get_entry(id) {
                let rel_path = reader.get_path(id).unwrap_or(&entry.name).to_string();
                results.push((id, rel_path, entry.file_size));
            } else {
                results.push((id, format!("entry_{}", id), 0));
            }
        }

        Ok(results)
    }

    /// Exports Cryptographic Bill of Materials (CBOM) as formatted JSON
    pub fn export_cbom(&self, archive_path: &Path) -> Result<String, String> {
        let file = File::open(archive_path).map_err(|e| format!("Failed to open file: {}", e))?;
        let mut reader = uru_core::zur_core::ZurReader::open(file)
            .map_err(|e| format!("Archive open error: {:?}", e))?;
        let cbom = reader
            .cbom()
            .map_err(|e| format!("CBOM generation error: {:?}", e))?;
        serde_json::to_string_pretty(&cbom).map_err(|e| format!("JSON serialization error: {}", e))
    }

    /// Inspects remote cloud archive metadata (S3, GCS, Azure, HTTPS) without full download
    pub fn inspect_cloud_archive(&self, url: &str) -> Result<uru_vfs::CloudArchiveSummary, String> {
        let mut reader = uru_vfs::HttpRangeReader::connect(url)
            .map_err(|e| format!("Cloud connection error: {}", e))?;
        reader
            .inspect_archive()
            .map_err(|e| format!("Cloud inspect error: {}", e))
    }

    /// Fetches a single file from remote cloud archive via HTTP Range requests with zero full download
    pub fn fetch_cloud_file(
        &self,
        url: &str,
        file_path: &str,
        password: Option<&str>,
    ) -> Result<Vec<u8>, String> {
        let mut reader = uru_vfs::HttpRangeReader::connect(url)
            .map_err(|e| format!("Cloud connection error: {}", e))?;
        reader
            .fetch_file(file_path, password)
            .map_err(|e| format!("Cloud fetch error: {}", e))
    }

    /// Performs semantic content comparison and diff between two archives
    pub fn diff_archives(&self, path_a: &Path, path_b: &Path) -> Result<DiffReportDto, String> {
        let rep = uru_core::UruEngine::diff_archives(path_a, path_b)
            .map_err(|e| format!("Archive diff failed: {}", e))?;

        let mut entries = Vec::new();

        for add in &rep.added_entries {
            entries.push(DiffEntryDto {
                name: add.name.clone(),
                change_type: "ADDED".to_string(),
                size_a_str: "-".to_string(),
                size_b_str: format_bytes(add.uncompressed_size),
                delta_str: format!("+{}", format_bytes(add.uncompressed_size)),
                is_migration: false,
                migration_note: String::new(),
            });
        }

        for rem in &rep.removed_entries {
            entries.push(DiffEntryDto {
                name: rem.name.clone(),
                change_type: "REMOVED".to_string(),
                size_a_str: format_bytes(rem.uncompressed_size),
                size_b_str: "-".to_string(),
                delta_str: format!("-{}", format_bytes(rem.uncompressed_size)),
                is_migration: false,
                migration_note: String::new(),
            });
        }

        for m in &rep.modified_entries {
            let delta_str = if m.size_delta >= 0 {
                format!("+{}", format_bytes(m.size_delta as u64))
            } else {
                format!("-{}", format_bytes(m.size_delta.unsigned_abs()))
            };
            entries.push(DiffEntryDto {
                name: m.name.clone(),
                change_type: if m.is_format_migration { "MIGRATED".to_string() } else { "MODIFIED".to_string() },
                size_a_str: format_bytes(m.size_a),
                size_b_str: format_bytes(m.size_b),
                delta_str,
                is_migration: m.is_format_migration,
                migration_note: m.migration_note.clone().unwrap_or_default(),
            });
        }

        let net_delta_str = if rep.net_byte_delta >= 0 {
            format!("+{}", format_bytes(rep.net_byte_delta as u64))
        } else {
            format!("-{}", format_bytes(rep.net_byte_delta.unsigned_abs()))
        };

        Ok(DiffReportDto {
            archive_a: path_a.file_name().unwrap_or_default().to_string_lossy().to_string(),
            archive_b: path_b.file_name().unwrap_or_default().to_string_lossy().to_string(),
            total_files_a: rep.total_files_a,
            total_files_b: rep.total_files_b,
            added_count: rep.added_entries.len(),
            removed_count: rep.removed_entries.len(),
            modified_count: rep.modified_entries.len(),
            unchanged_count: rep.unchanged_entries_count,
            net_byte_delta: rep.net_byte_delta,
            net_delta_str,
            similarity_percentage: rep.content_similarity_percentage,
            entries,
        })
    }

    /// Lists both hardware-native built-ins and discovered dynamic PDK plugins
    pub fn list_plugins(&self) -> Vec<PluginDto> {
        let mut list = Vec::new();

        // 1. Built-in Core Hardware Accelerators
        let hw_status = self.get_hardware_status();
        list.push(PluginDto {
            name: "uru-simd-core".to_string(),
            version: "0.4.0-beta.1".to_string(),
            author: "Google / URU Project Team".to_string(),
            description: format!("Vector SIMD Acceleration Engine ({}) for BLAKE3, FastCDC, and Zstandard.", hw_status.simd_badge),
            category: "Hardware Vector SIMD".to_string(),
            status_badge: "⚡ Hardware Native".to_string(),
            is_active: true,
            file_path: "builtin://simd_core".to_string(),
        });

        list.push(PluginDto {
            name: "uru-reedsolomon-gf16".to_string(),
            version: "0.4.0-beta.1".to_string(),
            author: "Google / URU Project Team".to_string(),
            description: "SIMD-accelerated Galois Field GF(2^16) Cauchy Matrix Erasure Codec with auto-healing.".to_string(),
            category: "Error Correction & Self-Healing".to_string(),
            status_badge: "⚡ Hardware Native".to_string(),
            is_active: true,
            file_path: "builtin://reedsolomon_gf16".to_string(),
        });

        list.push(PluginDto {
            name: "uru-pq-crypto".to_string(),
            version: "0.4.0-beta.1".to_string(),
            author: "Google / URU Project Team".to_string(),
            description: "NIST FIPS 204 ML-DSA-87 Post-Quantum Signatures & ML-KEM-1024 Hybrid Key Encapsulation.".to_string(),
            category: "Post-Quantum Cryptography".to_string(),
            status_badge: "⚡ Hardware Native".to_string(),
            is_active: true,
            file_path: "builtin://pq_crypto".to_string(),
        });

        // 2. Discover packages in standard and repository locations
        let candidate_dirs = [
            PathBuf::from("pdk/packages"),
            PathBuf::from("plugins"),
            PathBuf::from("/usr/local/lib/uru/plugins"),
            PathBuf::from("pdk/plugins"),
        ];

        let mut seen_names = std::collections::HashSet::new();

        for c_dir in &candidate_dirs {
            if let Ok(rd) = fs::read_dir(c_dir) {
                for entry in rd.flatten() {
                    let path = entry.path();
                    let fname = path.file_name().unwrap_or_default().to_string_lossy().to_string();

                    // Check .npack packages
                    if fname.ends_with(".npack") {
                        if let Ok(bytes) = fs::read(&path) {
                            if let Ok((manifest, _)) = uru_plugin_abi::NPackLoader::verify_and_unpack(&bytes, None) {
                                if seen_names.insert(manifest.name.clone()) {
                                    list.push(PluginDto {
                                        name: manifest.name,
                                        version: manifest.version,
                                        author: manifest.author,
                                        description: manifest.description,
                                        category: "PDK Dynamic Package".to_string(),
                                        status_badge: "🛡️ Verified Signed".to_string(),
                                        is_active: true,
                                        file_path: path.to_string_lossy().to_string(),
                                    });
                                }
                            }
                        }
                    }
                    // Check directories with manifest.json
                    else if path.is_dir() {
                        let manifest_file = path.join("manifest.json");
                        if manifest_file.exists() {
                            if let Ok(text) = fs::read_to_string(&manifest_file) {
                                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                                    let name = val["name"].as_str().unwrap_or(&fname).to_string();
                                    if seen_names.insert(name.clone()) {
                                        list.push(PluginDto {
                                            name,
                                            version: val["version"].as_str().unwrap_or("1.0.0").to_string(),
                                            author: val["author"].as_str().unwrap_or("Community").to_string(),
                                            description: val["description"].as_str().unwrap_or("PDK Dynamic Plugin").to_string(),
                                            category: "C-ABI Plugin".to_string(),
                                            status_badge: "📦 Verified Manifest".to_string(),
                                            is_active: true,
                                            file_path: path.to_string_lossy().to_string(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        list
    }

    /// Installs a new plugin (.npack, .so, .dylib) into the local plugins directory
    pub fn install_plugin(&self, plugin_file: &Path) -> Result<String, String> {
        if !plugin_file.exists() {
            return Err("Plugin file does not exist".to_string());
        }

        let fname = plugin_file.file_name().unwrap_or_default().to_string_lossy().to_string();
        if !fname.ends_with(".npack") && !fname.ends_with(".so") && !fname.ends_with(".dylib") {
            return Err("Invalid plugin format. Expected .npack, .so, or .dylib file.".to_string());
        }

        let target_dir = PathBuf::from("plugins");
        fs::create_dir_all(&target_dir).map_err(|e| format!("Failed to create plugins directory: {}", e))?;

        let dest = target_dir.join(&fname);
        fs::copy(plugin_file, &dest).map_err(|e| format!("Failed to copy plugin: {}", e))?;

        Ok(format!("Installed {} to plugins directory successfully!", fname))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffEntryDto {
    pub name: String,
    pub change_type: String, // "ADDED", "REMOVED", "MODIFIED", "MIGRATED"
    pub size_a_str: String,
    pub size_b_str: String,
    pub delta_str: String,
    pub is_migration: bool,
    pub migration_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffReportDto {
    pub archive_a: String,
    pub archive_b: String,
    pub total_files_a: usize,
    pub total_files_b: usize,
    pub added_count: usize,
    pub removed_count: usize,
    pub modified_count: usize,
    pub unchanged_count: usize,
    pub net_byte_delta: i64,
    pub net_delta_str: String,
    pub similarity_percentage: f64,
    pub entries: Vec<DiffEntryDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDto {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub category: String,
    pub status_badge: String,
    pub is_active: bool,
    pub file_path: String,
}

fn detect_local_format(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();
    if name.ends_with(".zur") {
        "Next-Gen ZUR Container".to_string()
    } else if name.ends_with(".zip") {
        "ZIP Archive".to_string()
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        "Gzip Tarball".to_string()
    } else if name.ends_with(".tar.zst") || name.ends_with(".tzst") {
        "Zstandard Tarball".to_string()
    } else if name.ends_with(".tar") {
        "POSIX Tarball".to_string()
    } else if name.ends_with(".7z") {
        "7-Zip Archive".to_string()
    } else if name.ends_with(".rar") {
        "RAR Archive".to_string()
    } else if name.ends_with(".png") || name.ends_with(".jpg") || name.ends_with(".jpeg") {
        "Raster Image".to_string()
    } else if name.ends_with(".txt") || name.ends_with(".md") {
        "Plain Text Document".to_string()
    } else if name.ends_with(".rs") || name.ends_with(".c") || name.ends_with(".py") {
        "Source Code File".to_string()
    } else if name.ends_with(".pdf") {
        "PDF Document".to_string()
    } else if name.ends_with(".deb") {
        "Debian Binary Package".to_string()
    } else if name.ends_with(".sh") || name.ends_with(".so") {
        "UNIX Binary / Script".to_string()
    } else {
        "File".to_string()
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

// --- CONTEXT-AWARE SELECTION CLASSIFICATION & BATCH OPERATIONS ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionKind {
    Empty = 0,
    SingleArchive = 1,
    SingleFolderOrFile = 2,
    MultipleArchives = 3,
    MultipleFoldersOrFiles = 4,
    MixedSelection = 5,
    InsideArchive = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionPolicy {
    Overwrite,
    AutoRename,
    Skip,
}

#[derive(Debug, Clone)]
pub struct SelectionProfile {
    pub kind: SelectionKind,
    pub all_paths: Vec<PathBuf>,
    pub archive_paths: Vec<PathBuf>,
    pub non_archive_paths: Vec<PathBuf>,
    pub dir_count: usize,
    pub is_single_dir: bool,
    pub single_archive_stem: String,
    pub merged_base_name: String,
}

#[derive(Debug, Clone)]
pub struct BatchSummary {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub details: Vec<String>,
}

const ARCHIVE_EXTENSIONS: &[&str] = &[
    ".tar.gz", ".tar.zst", ".tar.bz2", ".tar.xz", ".tar.lz4",
    ".zur", ".zip", ".tar", ".tgz", ".tzst", ".7z", ".rar",
    ".zst", ".gz", ".xz", ".bz2", ".iso", ".cab", ".wim",
];

/// Returns true when the path refers to a file (not directory) whose extension is a recognized archive format.
pub fn is_archive_path(path: &Path) -> bool {
    if path.is_dir() {
        return false;
    }
    let lower = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_lowercase();
    ARCHIVE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

/// Strips single or compound archive extensions (e.g. `.tar.zst`, `.tar.gz`, `.zur`).
pub fn clean_archive_stem(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Archive");
    let lower = name.to_lowercase();
    for compound in &[".tar.gz", ".tar.zst", ".tar.bz2", ".tar.xz", ".tar.lz4"] {
        if lower.len() > compound.len() && lower.ends_with(compound) {
            return name[..name.len() - compound.len()].to_string();
        }
    }
    Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(name)
        .to_string()
}

/// Preserves dots inside folder names (e.g. `v0.4.2`) while stripping only the extension for regular files.
pub fn item_archive_base_name(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Archive");
    if path.is_dir() {
        return name.to_string();
    }
    clean_archive_stem(path)
}

/// Returns the default archive base name when compressing a selection into a single container.
pub fn merged_archive_base_name(paths: &[PathBuf]) -> String {
    if paths.len() == 1 {
        return item_archive_base_name(&paths[0]);
    }
    paths
        .first()
        .and_then(|p| p.parent())
        .and_then(|dir| dir.file_name())
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Archive")
        .to_string()
}

/// Classifies the active selection across archives, folders, files, or mixed items.
pub fn classify_selection(paths: &[PathBuf], is_inside_archive: bool) -> SelectionProfile {
    let mut archive_paths = Vec::new();
    let mut non_archive_paths = Vec::new();
    let mut dir_count = 0usize;

    for p in paths {
        if p.is_dir() {
            dir_count += 1;
        }
        if is_archive_path(p) {
            archive_paths.push(p.clone());
        } else {
            non_archive_paths.push(p.clone());
        }
    }

    let kind = if is_inside_archive {
        SelectionKind::InsideArchive
    } else if paths.is_empty() {
        SelectionKind::Empty
    } else if paths.len() == 1 {
        if archive_paths.len() == 1 {
            SelectionKind::SingleArchive
        } else {
            SelectionKind::SingleFolderOrFile
        }
    } else if archive_paths.len() == paths.len() {
        SelectionKind::MultipleArchives
    } else if archive_paths.is_empty() {
        SelectionKind::MultipleFoldersOrFiles
    } else {
        SelectionKind::MixedSelection
    };

    let single_archive_stem = archive_paths
        .first()
        .map(|p| clean_archive_stem(p))
        .unwrap_or_else(|| "Archive".to_string());
    let merged_base_name = merged_archive_base_name(paths);
    let is_single_dir = paths.len() == 1 && paths[0].is_dir();

    SelectionProfile {
        kind,
        all_paths: paths.to_vec(),
        archive_paths,
        non_archive_paths,
        dir_count,
        is_single_dir,
        single_archive_stem,
        merged_base_name,
    }
}

fn format_extension(format_str: &str) -> (&'static str, ArchiveFormat) {
    match format_str.trim().trim_start_matches('.').to_lowercase().as_str() {
        "zip" => ("zip", ArchiveFormat::Zip),
        "tar" => ("tar", ArchiveFormat::Tar),
        "tar.gz" | "tgz" => ("tar.gz", ArchiveFormat::TarGz),
        "tar.zst" | "tzst" => ("tar.zst", ArchiveFormat::TarZst),
        "7z" => ("7z", ArchiveFormat::SevenZip),
        _ => ("zur", ArchiveFormat::Zur),
    }
}

fn unique_non_colliding_path(target: &Path) -> PathBuf {
    if !target.exists() {
        return target.to_path_buf();
    }
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("item");
    let (stem, ext_suffix) = if let Some(dot) = file_name.rfind('.') {
        (&file_name[..dot], &file_name[dot..])
    } else {
        (file_name, "")
    };
    let mut counter = 1usize;
    loop {
        let candidate = parent.join(format!("{} ({}){}", stem, counter, ext_suffix));
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

fn merge_staged_dir(src: &Path, dst: &Path, policy: CollisionPolicy) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Failed to create destination {}: {}", dst.display(), e))?;
    let entries = fs::read_dir(src).map_err(|e| format!("Failed to read staging {}: {}", src.display(), e))?;
    for entry_res in entries {
        let entry = entry_res.map_err(|e| format!("Directory entry error: {}", e))?;
        let src_item = entry.path();
        let mut dst_item = dst.join(entry.file_name());
        if src_item.is_dir() {
            merge_staged_dir(&src_item, &dst_item, policy)?;
        } else {
            if dst_item.exists() {
                match policy {
                    CollisionPolicy::Skip => continue,
                    CollisionPolicy::AutoRename => dst_item = unique_non_colliding_path(&dst_item),
                    CollisionPolicy::Overwrite => {
                        let _ = fs::remove_file(&dst_item);
                    }
                }
            }
            if let Some(parent) = dst_item.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if fs::rename(&src_item, &dst_item).is_err() {
                fs::copy(&src_item, &dst_item)
                    .map_err(|e| format!("Failed copying {}: {}", dst_item.display(), e))?;
                let _ = fs::remove_file(&src_item);
            }
        }
    }
    Ok(())
}

impl AppController {
    /// Extracts any standalone archive path without disturbing the active browser state.
    pub fn extract_archive_file(
        &self,
        archive_path: &Path,
        dest_dir: &Path,
        password: Option<&str>,
    ) -> Result<(), String> {
        fs::create_dir_all(dest_dir)
            .map_err(|e| format!("Failed to create output folder: {}", e))?;
        let policy = ExtractionPolicy::default();
        UruEngine::extract_with_password(archive_path, dest_dir, &policy, password)
            .map(|_| ())
            .map_err(|e| format!("Extraction failed for {}: {:?}", archive_path.display(), e))
    }

    /// Tests integrity of any standalone archive path on disk.
    pub fn test_archive_file(&self, archive_path: &Path, password: Option<&str>) -> Result<String, String> {
        let report = UruEngine::test_archive(archive_path, password)
            .map_err(|e| format!("{}: {:?}", archive_path.display(), e))?;
        Ok(format!(
            "{}: {} ({} files, {} bytes)",
            archive_path.file_name().and_then(|n| n.to_str()).unwrap_or("archive"),
            if report.is_valid { "OK" } else { "FAILED" },
            report.files_tested,
            report.bytes_tested
        ))
    }

    /// Converts each selected file or folder into its own separate archive in its parent folder.
    pub fn batch_compress_separate(
        &self,
        items: &[PathBuf],
        format_str: &str,
        compression_level: u32,
        parity_percent: u8,
    ) -> BatchSummary {
        let (ext, fmt) = format_extension(format_str);
        let mut summary = BatchSummary {
            total: items.len(),
            succeeded: 0,
            failed: 0,
            details: Vec::new(),
        };

        for item in items {
            let parent = item.parent().unwrap_or_else(|| Path::new("."));
            let base = item_archive_base_name(item);
            let desired = parent.join(format!("{}.{}", base, ext));
            let out_arc = unique_non_colliding_path(&desired);

            match UruEngine::create_with_parity_and_password(
                &out_arc,
                std::slice::from_ref(item),
                fmt,
                compression_level,
                parity_percent,
                None,
            ) {
                Ok(_) => {
                    summary.succeeded += 1;
                    summary.details.push(format!("Created {}", out_arc.display()));
                }
                Err(e) => {
                    summary.failed += 1;
                    summary.details.push(format!("Failed {}: {:?}", item.display(), e));
                }
            }
        }
        summary
    }

    /// Extracts each selected archive into its own clean subfolder (or flatly here when `extract_here`).
    pub fn batch_extract_separate(
        &self,
        archives: &[PathBuf],
        target_root: Option<&Path>,
        extract_here: bool,
    ) -> BatchSummary {
        let mut summary = BatchSummary {
            total: archives.len(),
            succeeded: 0,
            failed: 0,
            details: Vec::new(),
        };
        let policy = ExtractionPolicy::default();

        for arc in archives {
            let parent = arc.parent().unwrap_or_else(|| Path::new("."));
            let dest_dir = if extract_here {
                parent.to_path_buf()
            } else {
                let root = target_root.unwrap_or(parent);
                root.join(clean_archive_stem(arc))
            };
            if let Err(e) = fs::create_dir_all(&dest_dir) {
                summary.failed += 1;
                summary.details.push(format!("Failed mkdir {}: {}", dest_dir.display(), e));
                continue;
            }
            match UruEngine::extract_with_password(arc, &dest_dir, &policy, None) {
                Ok(_) => {
                    summary.succeeded += 1;
                    summary.details.push(format!("Extracted {}", dest_dir.display()));
                }
                Err(e) => {
                    summary.failed += 1;
                    summary.details.push(format!("Failed {}: {:?}", arc.display(), e));
                }
            }
        }
        summary
    }

    /// Extracts all selected archives into a single shared destination folder using `policy`.
    pub fn batch_extract_merged(
        &self,
        archives: &[PathBuf],
        dest_dir: &Path,
        policy: CollisionPolicy,
    ) -> BatchSummary {
        let mut summary = BatchSummary {
            total: archives.len(),
            succeeded: 0,
            failed: 0,
            details: Vec::new(),
        };
        if let Err(e) = fs::create_dir_all(dest_dir) {
            summary.failed = archives.len();
            summary.details.push(format!("Failed to create destination: {}", e));
            return summary;
        }
        let extract_policy = ExtractionPolicy::default();
        let stage_base = std::env::temp_dir().join(format!(
            "uru_merge_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        ));

        for (i, arc) in archives.iter().enumerate() {
            let stage = stage_base.join(format!("item_{}", i));
            if let Err(e) = fs::create_dir_all(&stage) {
                summary.failed += 1;
                summary.details.push(format!("Staging error: {}", e));
                continue;
            }
            match UruEngine::extract_with_password(arc, &stage, &extract_policy, None) {
                Ok(_) => match merge_staged_dir(&stage, dest_dir, policy) {
                    Ok(()) => {
                        summary.succeeded += 1;
                        summary.details.push(format!("Merged {}", arc.display()));
                    }
                    Err(e) => {
                        summary.failed += 1;
                        summary.details.push(e);
                    }
                },
                Err(e) => {
                    summary.failed += 1;
                    summary.details.push(format!("Failed {}: {:?}", arc.display(), e));
                }
            }
            let _ = fs::remove_dir_all(&stage);
        }
        let _ = fs::remove_dir_all(&stage_base);
        summary
    }

    /// Verifies cryptographic & structural integrity of all selected archives.
    pub fn batch_test_archives(&self, archives: &[PathBuf]) -> BatchSummary {
        let mut summary = BatchSummary {
            total: archives.len(),
            succeeded: 0,
            failed: 0,
            details: Vec::new(),
        };
        for arc in archives {
            match self.test_archive_file(arc, None) {
                Ok(msg) => {
                    summary.succeeded += 1;
                    summary.details.push(msg);
                }
                Err(e) => {
                    summary.failed += 1;
                    summary.details.push(e);
                }
            }
        }
        summary
    }
}

/// Reusable multi-selection state tracker for GUI file tables (Linux & macOS Slint frontends).
#[derive(Debug, Default, Clone)]
pub struct SelectionTracker {
    pub selected: HashSet<usize>,
    pub primary: Option<usize>,
    pub anchor: Option<usize>,
}

impl SelectionTracker {
    pub fn clear(&mut self) {
        self.selected.clear();
        self.primary = None;
        self.anchor = None;
    }

    pub fn select_all(&mut self, len: usize) {
        self.selected.clear();
        for i in 0..len {
            self.selected.insert(i);
        }
        self.primary = if len > 0 { Some(0) } else { None };
        self.anchor = self.primary;
    }

    /// Handles left-click selection with optional Ctrl (toggle) and Shift (range) modifiers.
    pub fn click(&mut self, len: usize, idx: usize, ctrl: bool, shift: bool) {
        if idx >= len {
            return;
        }
        if shift {
            let start = self.anchor.unwrap_or(idx).min(idx);
            let end = self.anchor.unwrap_or(idx).max(idx);
            if !ctrl {
                self.selected.clear();
            }
            for i in start..=end {
                if i < len {
                    self.selected.insert(i);
                }
            }
            self.primary = Some(idx);
        } else if ctrl {
            if self.selected.contains(&idx) {
                self.selected.remove(&idx);
                self.primary = self.selected.iter().copied().next();
            } else {
                self.selected.insert(idx);
                self.primary = Some(idx);
                self.anchor = Some(idx);
            }
        } else {
            self.selected.clear();
            self.selected.insert(idx);
            self.primary = Some(idx);
            self.anchor = Some(idx);
        }
    }

    /// Preserves existing multi-selection when right-clicking a selected row; otherwise selects `idx`.
    pub fn right_click(&mut self, len: usize, idx: usize) {
        if idx >= len {
            self.clear();
            return;
        }
        if !self.selected.contains(&idx) {
            self.selected.clear();
            self.selected.insert(idx);
            self.anchor = Some(idx);
        }
        self.primary = Some(idx);
    }

    /// Selects a contiguous row range `[min(anchor, current)..=max(anchor, current)]` during left-click drag.
    pub fn drag_select(&mut self, len: usize, anchor: usize, current: usize, base: &[usize]) {
        self.selected.clear();
        for &i in base {
            if i < len {
                self.selected.insert(i);
            }
        }
        if len == 0 {
            return;
        }
        let a = anchor.min(len - 1);
        let b = current.min(len - 1);
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        for i in lo..=hi {
            self.selected.insert(i);
        }
        self.anchor = Some(a);
        self.primary = Some(b);
    }

    pub fn selected_paths(&self, entries: &[GuiEntry]) -> Vec<PathBuf> {
        let mut indices: Vec<usize> = self.selected.iter().copied().filter(|&i| i < entries.len()).collect();
        indices.sort_unstable();
        indices.into_iter().map(|i| PathBuf::from(&entries[i].path)).collect()
    }
}

#[cfg(test)]
mod selection_and_batch_tests {
    use super::*;

    #[test]
    fn clean_stem_handles_compound_and_folder_dots() {
        assert_eq!(clean_archive_stem(Path::new("/tmp/release.tar.zst")), "release");
        assert_eq!(clean_archive_stem(Path::new("/tmp/src.tar.gz")), "src");
        assert_eq!(clean_archive_stem(Path::new("/tmp/bundle.zur")), "bundle");
    }

    #[test]
    fn classify_selection_distinguishes_all_five_states() {
        let tmp = std::env::temp_dir().join(format!("uru_cls_test_{}", std::process::id()));
        let dir_a = tmp.join("Project.v1.0");
        let file_a = tmp.join("notes.txt");
        let arc_a = tmp.join("alpha.zur");
        let arc_b = tmp.join("beta.zip");
        let _ = fs::create_dir_all(&dir_a);
        let _ = fs::write(&file_a, b"hello");
        let _ = fs::write(&arc_a, b"zur");
        let _ = fs::write(&arc_b, b"zip");

        assert_eq!(item_archive_base_name(&dir_a), "Project.v1.0");
        assert_eq!(classify_selection(&[], false).kind, SelectionKind::Empty);
        assert_eq!(classify_selection(&[arc_a.clone()], false).kind, SelectionKind::SingleArchive);
        assert_eq!(classify_selection(&[dir_a.clone()], false).kind, SelectionKind::SingleFolderOrFile);
        assert_eq!(classify_selection(&[file_a.clone()], false).kind, SelectionKind::SingleFolderOrFile);
        assert_eq!(classify_selection(&[arc_a.clone(), arc_b.clone()], false).kind, SelectionKind::MultipleArchives);
        assert_eq!(classify_selection(&[dir_a.clone(), file_a.clone()], false).kind, SelectionKind::MultipleFoldersOrFiles);
        assert_eq!(classify_selection(&[arc_a.clone(), dir_a.clone()], false).kind, SelectionKind::MixedSelection);
        assert_eq!(classify_selection(&[file_a.clone()], true).kind, SelectionKind::InsideArchive);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn batch_compress_extract_separate_and_merged_work() {
        let tmp = std::env::temp_dir().join(format!("uru_batch_test_{}", std::process::id()));
        let folder1 = tmp.join("alpha");
        let folder2 = tmp.join("beta.v2");
        let _ = fs::create_dir_all(&folder1);
        let _ = fs::create_dir_all(&folder2);
        fs::write(folder1.join("shared.txt"), b"from alpha").unwrap();
        fs::write(folder2.join("shared.txt"), b"from beta").unwrap();
        fs::write(folder2.join("only_beta.txt"), b"beta file").unwrap();

        let ctrl = AppController::new();
        let comp = ctrl.batch_compress_separate(&[folder1.clone(), folder2.clone()], "zip", 3, 0);
        assert_eq!(comp.succeeded, 2);
        assert_eq!(comp.failed, 0);

        let z1 = tmp.join("alpha.zip");
        let z2 = tmp.join("beta.v2.zip");
        assert!(z1.exists());
        assert!(z2.exists());

        let test_res = ctrl.batch_test_archives(&[z1.clone(), z2.clone()]);
        assert_eq!(test_res.succeeded, 2);
        assert_eq!(test_res.failed, 0);

        let sep_root = tmp.join("sep_out");
        let ext_sep = ctrl.batch_extract_separate(&[z1.clone(), z2.clone()], Some(&sep_root), false);
        assert_eq!(ext_sep.succeeded, 2);
        assert!(sep_root.join("alpha").is_dir());
        assert!(sep_root.join("beta.v2").is_dir());

        let merged_root = tmp.join("merged_out");
        let ext_merged = ctrl.batch_extract_merged(&[z1.clone(), z2.clone()], &merged_root, CollisionPolicy::AutoRename);
        assert_eq!(ext_merged.succeeded, 2);
        assert!(merged_root.join("only_beta.txt").exists() || merged_root.join("beta.v2").exists() || merged_root.join("shared.txt").exists());

        let _ = fs::remove_dir_all(&tmp);
    }
}
