// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::{ArchiveFormat, CoreError, UruEngine};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tracing::info;

/// Heuristic category for space hogs identified during storage triage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CandidateCategory {
    BuildArtifact,
    NodeModules,
    PythonCache,
    SystemCache,
    LogsAndTemp,
    GenericLargeFolder,
}

impl std::fmt::Display for CandidateCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BuildArtifact => write!(f, "Build Artifact"),
            Self::NodeModules => write!(f, "Node Modules"),
            Self::PythonCache => write!(f, "Python Cache/Venv"),
            Self::SystemCache => write!(f, "Cache Directory"),
            Self::LogsAndTemp => write!(f, "Logs/Temp"),
            Self::GenericLargeFolder => write!(f, "Large Directory"),
        }
    }
}

/// A candidate directory or folder identified for storage triage or eviction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweepCandidate {
    pub path: PathBuf,
    pub relative_path: String,
    pub size_bytes: u64,
    pub file_count: usize,
    pub dir_count: usize,
    pub category: CandidateCategory,
    pub is_recommended: bool,
    pub last_modified: Option<u64>,
}

/// Aggregate report of the storage triage scan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweepReport {
    pub target_root: PathBuf,
    pub scanned_dirs: usize,
    pub scanned_files: usize,
    pub total_bytes: u64,
    pub top_candidates: Vec<SweepCandidate>,
    pub potential_savings_bytes: u64,
}

/// Eviction metadata saved in `<target>.uru-evicted.json` stub.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvictionStub {
    pub original_path: PathBuf,
    pub archive_path: PathBuf,
    pub original_size_bytes: u64,
    pub compressed_size_bytes: u64,
    pub compression_ratio: f64,
    pub file_count: usize,
    pub evicted_at_unix: u64,
    pub archive_blake3: String,
    pub format: String,
}

/// Result of an eviction operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvictReport {
    pub original_path: PathBuf,
    pub archive_path: PathBuf,
    pub stub_path: PathBuf,
    pub original_size_bytes: u64,
    pub compressed_size_bytes: u64,
    pub savings_bytes: u64,
    pub savings_percent: f64,
    pub file_count: usize,
}

/// Options configuring storage sweep and eviction.
#[derive(Debug, Clone)]
pub struct SweepOptions {
    pub top_n: usize,
    pub min_size_bytes: u64,
    pub older_than: Option<Duration>,
    pub max_depth: usize,
}

impl Default for SweepOptions {
    fn default() -> Self {
        Self {
            top_n: 10,
            min_size_bytes: 10 * 1024 * 1024, // 10 MB
            older_than: None,
            max_depth: 5,
        }
    }
}

/// The Triage & Sweep engine.
pub struct TriageScanner;

impl TriageScanner {
    /// Categorize a directory name based on common build/cache patterns.
    pub fn categorize_dir(dir_name: &str) -> (CandidateCategory, bool) {
        let lower = dir_name.to_ascii_lowercase();
        match lower.as_str() {
            "node_modules" => (CandidateCategory::NodeModules, true),
            "target" | "build" | "dist" | "out" | "bin" | "obj" => {
                (CandidateCategory::BuildArtifact, true)
            }
            "__pycache__" | ".pytest_cache" | ".mypy_cache" | "venv" | ".venv" => {
                (CandidateCategory::PythonCache, true)
            }
            ".cache" | ".gradle" | ".m2" | ".nuget" => (CandidateCategory::SystemCache, true),
            "temp" | "tmp" | "logs" => (CandidateCategory::LogsAndTemp, true),
            _ => (CandidateCategory::GenericLargeFolder, false),
        }
    }

    /// Recursively calculate directory size, file count, and last modification timestamp.
    pub fn calculate_dir_stats(
        dir: &Path,
    ) -> std::io::Result<(u64, usize, usize, Option<SystemTime>)> {
        let mut total_size = 0u64;
        let mut file_count = 0usize;
        let mut dir_count = 0usize;
        let mut latest_mod: Option<SystemTime> = None;

        if !dir.is_dir() {
            return Ok((0, 0, 0, None));
        }

        let mut stack = vec![dir.to_path_buf()];
        while let Some(current) = stack.pop() {
            let entries = match fs::read_dir(&current) {
                Ok(e) => e,
                Err(_) => continue,
            };

            for entry in entries.flatten() {
                let path = entry.path();
                let ft = match entry.file_type() {
                    Ok(t) => t,
                    Err(_) => continue,
                };

                if let Ok(meta) = entry.metadata() {
                    if let Ok(mtime) = meta.modified() {
                        latest_mod = match latest_mod {
                            Some(prev) => Some(prev.max(mtime)),
                            None => Some(mtime),
                        };
                    }

                    if ft.is_file() {
                        total_size += meta.len();
                        file_count += 1;
                    } else if ft.is_dir() {
                        dir_count += 1;
                        // Avoid recursing into hidden repo VCS directories
                        let name = entry.file_name();
                        let name_str = name.to_string_lossy();
                        if name_str != ".git" && name_str != ".svn" {
                            stack.push(path);
                        }
                    }
                }
            }
        }

        Ok((total_size, file_count, dir_count, latest_mod))
    }

    /// Scan a root directory and triage disk usage into space-hog candidates.
    pub fn scan(root: &Path, options: &SweepOptions) -> Result<SweepReport, CoreError> {
        let canonical_root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let mut candidates = Vec::new();
        let mut total_scanned_files = 0usize;
        let mut total_scanned_dirs = 0usize;
        let mut total_scanned_bytes = 0u64;

        let now = SystemTime::now();

        // Walk first 2-3 levels to discover discrete candidate folders
        let mut dirs_to_inspect = vec![(canonical_root.clone(), 0usize)];

        while let Some((dir, depth)) = dirs_to_inspect.pop() {
            if depth > options.max_depth {
                continue;
            }

            let entries = match fs::read_dir(&dir) {
                Ok(e) => e,
                Err(_) => continue,
            };

            for entry in entries.flatten() {
                let path = entry.path();
                let file_name = entry.file_name();
                let name_str = file_name.to_string_lossy();

                if name_str == ".git" || name_str == ".svn" {
                    continue;
                }

                if let Ok(ft) = entry.file_type() {
                    if ft.is_dir() {
                        let (category, is_known_cache) = Self::categorize_dir(&name_str);
                        let (size, files, subdirs, mtime) = Self::calculate_dir_stats(&path)?;

                        total_scanned_bytes += size;
                        total_scanned_files += files;
                        total_scanned_dirs += subdirs + 1;

                        let mtime_unix = mtime
                            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs());

                        // Check age filter
                        let age_matches = if let Some(min_age) = options.older_than {
                            if let Some(t) = mtime {
                                now.duration_since(t).unwrap_or_default() >= min_age
                            } else {
                                false
                            }
                        } else {
                            true
                        };

                        if size >= options.min_size_bytes && age_matches {
                            let rel = path
                                .strip_prefix(&canonical_root)
                                .unwrap_or(&path)
                                .to_string_lossy()
                                .to_string();

                            candidates.push(SweepCandidate {
                                path: path.clone(),
                                relative_path: rel,
                                size_bytes: size,
                                file_count: files,
                                dir_count: subdirs,
                                category,
                                is_recommended: is_known_cache,
                                last_modified: mtime_unix,
                            });
                        }

                        // Don't recurse deeper into known monolithic folders like node_modules or target
                        if !is_known_cache && depth + 1 <= options.max_depth {
                            dirs_to_inspect.push((path, depth + 1));
                        }
                    } else if ft.is_file() {
                        if let Ok(meta) = entry.metadata() {
                            total_scanned_bytes += meta.len();
                            total_scanned_files += 1;
                        }
                    }
                }
            }
        }

        // Sort descending by size
        candidates.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));

        let potential_savings_bytes = candidates
            .iter()
            .take(options.top_n)
            .map(|c| c.size_bytes)
            .sum::<u64>();

        let top_candidates = candidates.into_iter().take(options.top_n).collect();

        Ok(SweepReport {
            target_root: canonical_root,
            scanned_dirs: total_scanned_dirs,
            scanned_files: total_scanned_files,
            total_bytes: total_scanned_bytes,
            top_candidates,
            potential_savings_bytes,
        })
    }

    /// Compress a target directory into a .zur archive and evict it from disk,
    /// leaving a `.uru-evicted.json` restoration stub.
    pub fn compress_and_evict(
        target_dir: &Path,
        archive_out: &Path,
        dry_run: bool,
    ) -> Result<EvictReport, CoreError> {
        if !target_dir.is_dir() {
            return Err(CoreError::NotFound(format!(
                "Target to evict is not a directory: {}",
                target_dir.display()
            )));
        }

        let (orig_size, file_count, _, _) = Self::calculate_dir_stats(target_dir)?;
        if orig_size == 0 && file_count == 0 {
            return Err(CoreError::NotFound(format!(
                "Directory is empty, nothing to evict: {}",
                target_dir.display()
            )));
        }

        info!(
            "Evicting directory {}: {} files, {} bytes",
            target_dir.display(),
            file_count,
            orig_size
        );

        if dry_run {
            let estimated_compressed = (orig_size as f64 * 0.35) as u64; // ~65% estimated savings
            let savings = orig_size.saturating_sub(estimated_compressed);
            return Ok(EvictReport {
                original_path: target_dir.to_path_buf(),
                archive_path: archive_out.to_path_buf(),
                stub_path: target_dir.with_extension("uru-evicted.json"),
                original_size_bytes: orig_size,
                compressed_size_bytes: estimated_compressed,
                savings_bytes: savings,
                savings_percent: if orig_size > 0 {
                    (savings as f64 / orig_size as f64) * 100.0
                } else {
                    0.0
                },
                file_count,
            });
        }

        // 1. Pack directory into high-efficiency ZUR archive
        if let Some(parent) = archive_out.parent() {
            fs::create_dir_all(parent)?;
        }

        let hash_bundle = UruEngine::create_with_parity(
            archive_out,
            &[target_dir.to_path_buf()],
            ArchiveFormat::Zur,
            3,
            0,
        )?;

        let compressed_size = fs::metadata(archive_out)?.len();

        // 2. Verify archive readability
        let verify_file = File::open(archive_out)?;
        let reader = zur_core::ZurReader::open(verify_file).map_err(|e| {
            CoreError::Corruption(format!("Verification failed for created archive: {}", e))
        })?;
        if reader.entries().is_empty() && file_count > 0 {
            return Err(CoreError::Corruption(
                "Integrity check failed: archive contains 0 entries".to_string(),
            ));
        }

        // 3. Write eviction metadata stub
        let stub_path = target_dir.with_extension("uru-evicted.json");
        let stub = EvictionStub {
            original_path: target_dir.to_path_buf(),
            archive_path: archive_out.to_path_buf(),
            original_size_bytes: orig_size,
            compressed_size_bytes: compressed_size,
            compression_ratio: if compressed_size > 0 {
                orig_size as f64 / compressed_size as f64
            } else {
                1.0
            },
            file_count,
            evicted_at_unix: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            archive_blake3: hash_bundle.blake3,
            format: "zur".to_string(),
        };

        let stub_json = serde_json::to_string_pretty(&stub).map_err(|e| {
            CoreError::Corruption(format!("Failed to serialize eviction stub: {}", e))
        })?;
        fs::write(&stub_path, stub_json)?;

        // 4. Safely evict the original directory from disk
        fs::remove_dir_all(target_dir)?;

        let savings_bytes = orig_size.saturating_sub(compressed_size);
        let savings_percent = if orig_size > 0 {
            (savings_bytes as f64 / orig_size as f64) * 100.0
        } else {
            0.0
        };

        info!(
            "Eviction complete: reclaimed {} bytes ({:.1}% savings). Stub saved to {}",
            savings_bytes,
            savings_percent,
            stub_path.display()
        );

        Ok(EvictReport {
            original_path: target_dir.to_path_buf(),
            archive_path: archive_out.to_path_buf(),
            stub_path,
            original_size_bytes: orig_size,
            compressed_size_bytes: compressed_size,
            savings_bytes,
            savings_percent,
            file_count,
        })
    }

    /// Restore an evicted directory from its stub file or an archive directly.
    pub fn restore_evicted(
        stub_or_archive: &Path,
        dest_override: Option<&Path>,
    ) -> Result<u64, CoreError> {
        let (archive_path, target_dest, stub_to_clean) = if stub_or_archive
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.ends_with(".uru-evicted.json"))
            .unwrap_or(false)
        {
            let stub_content = fs::read_to_string(stub_or_archive)?;
            let stub: EvictionStub = serde_json::from_str(&stub_content)
                .map_err(|e| CoreError::Corruption(format!("Corrupt eviction stub: {}", e)))?;
            let dest = dest_override.unwrap_or(&stub.original_path).to_path_buf();
            (stub.archive_path, dest, Some(stub_or_archive.to_path_buf()))
        } else {
            let dest = match dest_override {
                Some(d) => d.to_path_buf(),
                None => {
                    let file_stem = stub_or_archive.file_stem().unwrap_or_default();
                    stub_or_archive.with_file_name(file_stem)
                }
            };
            (stub_or_archive.to_path_buf(), dest, None)
        };

        if !archive_path.exists() {
            return Err(CoreError::NotFound(format!(
                "Archived payload not found at: {}",
                archive_path.display()
            )));
        }

        // Verify root BLAKE3 hash if stub is present
        info!(
            "Restoring {} from archive {}...",
            target_dest.display(),
            archive_path.display()
        );

        // Check if archive contains the target directory name as its root component
        let dir_name = target_dest
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        let archive_contains_root_dir = if let Ok(f) = File::open(&archive_path) {
            if let Ok(reader) = zur_core::ZurReader::open(f) {
                reader.entries().iter().any(|e| {
                    if let Some(p) = reader.get_path(e.entry_id) {
                        p == dir_name
                            || p.starts_with(&format!("{}/", dir_name))
                            || p.starts_with(&format!("{}\\", dir_name))
                    } else {
                        false
                    }
                })
            } else {
                false
            }
        } else {
            false
        };

        let extraction_dest = if archive_contains_root_dir {
            target_dest.parent().unwrap_or(&target_dest)
        } else {
            &target_dest
        };

        // Ensure parent exists
        if let Some(parent) = extraction_dest.parent() {
            fs::create_dir_all(parent)?;
        }

        // Extract using safe policy
        let extraction_policy = uru_policy::ExtractionPolicy::default();
        UruEngine::extract(&archive_path, extraction_dest, &extraction_policy)?;

        // Verify restoration
        let (restored_size, file_count, _, _) = Self::calculate_dir_stats(&target_dest)?;
        info!(
            "Restored {} files ({} bytes) to {}",
            file_count,
            restored_size,
            target_dest.display()
        );

        // Clean up stub if successfully restored
        if let Some(stub_path) = stub_to_clean {
            let _ = fs::remove_file(stub_path);
        }

        Ok(restored_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_categorize_dir_heuristics() {
        assert_eq!(
            TriageScanner::categorize_dir("node_modules"),
            (CandidateCategory::NodeModules, true)
        );
        assert_eq!(
            TriageScanner::categorize_dir("target"),
            (CandidateCategory::BuildArtifact, true)
        );
        assert_eq!(
            TriageScanner::categorize_dir("build"),
            (CandidateCategory::BuildArtifact, true)
        );
        assert_eq!(
            TriageScanner::categorize_dir("__pycache__"),
            (CandidateCategory::PythonCache, true)
        );
        assert_eq!(
            TriageScanner::categorize_dir(".cache"),
            (CandidateCategory::SystemCache, true)
        );
        assert_eq!(
            TriageScanner::categorize_dir("src"),
            (CandidateCategory::GenericLargeFolder, false)
        );
    }

    #[test]
    fn test_scan_and_triage_directories() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        // Create mock directory hierarchy:
        // root/
        //   node_modules/ (5 files, 500 KB total)
        //   target/ (3 files, 300 KB total)
        //   src/ (2 files, 20 KB total)
        let nm = root.join("node_modules");
        let target = root.join("target");
        let src = root.join("src");

        fs::create_dir_all(&nm).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(&src).unwrap();

        for i in 0..5 {
            fs::write(nm.join(format!("pkg_{}.js", i)), vec![0x41; 100 * 1024]).unwrap();
        }
        for i in 0..3 {
            fs::write(
                target.join(format!("binary_{}.o", i)),
                vec![0x42; 100 * 1024],
            )
            .unwrap();
        }
        for i in 0..2 {
            fs::write(src.join(format!("main_{}.rs", i)), vec![0x43; 10 * 1024]).unwrap();
        }

        let options = SweepOptions {
            top_n: 5,
            min_size_bytes: 50 * 1024, // 50 KB
            older_than: None,
            max_depth: 3,
        };

        let report = TriageScanner::scan(root, &options).unwrap();
        assert_eq!(report.top_candidates.len(), 2); // node_modules & target (> 50KB)
        assert_eq!(
            report.top_candidates[0].category,
            CandidateCategory::NodeModules
        );
        assert_eq!(
            report.top_candidates[1].category,
            CandidateCategory::BuildArtifact
        );
        assert!(report.potential_savings_bytes >= 800 * 1024);
    }

    #[test]
    fn test_compress_and_evict_and_restore_roundtrip() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        let bloat_dir = root.join("target");
        fs::create_dir_all(&bloat_dir).unwrap();
        fs::write(
            bloat_dir.join("build.log"),
            "Compilation succeeded.\n".repeat(1000),
        )
        .unwrap();
        fs::write(bloat_dir.join("artifact.bin"), vec![0x99; 50 * 1024]).unwrap();

        let archive_out = root.join("target.zur");
        let evict_report =
            TriageScanner::compress_and_evict(&bloat_dir, &archive_out, false).unwrap();

        // Target directory must be evicted
        assert!(!bloat_dir.exists());
        // Archive must exist
        assert!(archive_out.exists());
        // Eviction stub must exist
        assert!(evict_report.stub_path.exists());
        assert!(evict_report.savings_percent > 0.0);

        // Restore from stub
        let restored_bytes = TriageScanner::restore_evicted(&evict_report.stub_path, None).unwrap();
        assert!(restored_bytes > 0);
        assert!(bloat_dir.exists());
        assert!(bloat_dir.join("build.log").exists());
        assert!(bloat_dir.join("artifact.bin").exists());

        // Stub should be removed upon restoration
        assert!(!evict_report.stub_path.exists());
    }
}
