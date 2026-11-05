// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Intelligent Semantic Cruft Pruning Engine (Phase 2)
//!
//! Provides context-anchored identification of disposable, regenerated,
//! and OS/editor residue files to eliminate waste from archives.
//! Guaranteed 100% non-destructive: never modifies or deletes local files on disk.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CruftTier {
    /// Virtual environments and dependency trees (e.g. node_modules, .venv, target)
    VirtualEnvs,
    /// Build and compiler caches (e.g. __pycache__, .pytest_cache, .next, dist)
    BuildCaches,
    /// Operating system metadata residue (e.g. .DS_Store, Thumbs.db, desktop.ini)
    OsResidue,
    /// Editor artifacts and backup/temporary files (e.g. *.swp, *~, *.tmp, *.bak)
    EditorAndTemp,
    /// Development logs and coverage artifacts (e.g. npm-debug.log*, coverage/)
    DevArtifacts,
}

impl CruftTier {
    pub fn description(&self) -> &'static str {
        match self {
            CruftTier::VirtualEnvs => "Virtual Envs & Dependency Trees",
            CruftTier::BuildCaches => "Compiler & Build Caches",
            CruftTier::OsResidue => "OS System Residue & Metadata",
            CruftTier::EditorAndTemp => "Editor Swaps & Temporary Files",
            CruftTier::DevArtifacts => "Dev Logs & Coverage Artifacts",
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CruftCandidate {
    pub path: PathBuf,
    pub relative_path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub tier: CruftTier,
    pub reason: String,
    pub anchor_verified: bool,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct CruftReport {
    pub candidates: Vec<CruftCandidate>,
    pub total_bytes_pruned: u64,
    pub total_files_pruned: usize,
    pub total_dirs_pruned: usize,
}

impl CruftReport {
    pub fn is_empty(&self) -> bool {
        self.candidates.is_empty()
    }

    pub fn summary_by_tier(&self) -> Vec<(CruftTier, usize, u64)> {
        let mut map = std::collections::HashMap::new();
        for c in &self.candidates {
            let entry = map.entry(c.tier).or_insert((0usize, 0u64));
            entry.0 += 1;
            entry.1 += c.size_bytes;
        }

        let mut res = Vec::new();
        for &tier in &[
            CruftTier::VirtualEnvs,
            CruftTier::BuildCaches,
            CruftTier::OsResidue,
            CruftTier::EditorAndTemp,
            CruftTier::DevArtifacts,
        ] {
            if let Some(&(count, bytes)) = map.get(&tier) {
                res.push((tier, count, bytes));
            }
        }
        res
    }
}

pub struct CruftScanner;

impl CruftScanner {
    /// Scans a directory tree or file list and returns a CruftReport of disposable candidates
    pub fn scan_sources(sources: &[PathBuf], enabled_tiers: Option<&[CruftTier]>) -> CruftReport {
        let active_tiers: HashSet<CruftTier> = match enabled_tiers {
            Some(tiers) => tiers.iter().copied().collect(),
            None => [
                CruftTier::VirtualEnvs,
                CruftTier::BuildCaches,
                CruftTier::OsResidue,
                CruftTier::EditorAndTemp,
                CruftTier::DevArtifacts,
            ]
            .into_iter()
            .collect(),
        };

        let mut candidates = Vec::new();
        let mut total_bytes = 0u64;
        let mut total_files = 0usize;
        let mut total_dirs = 0usize;

        for src in sources {
            if src.is_file() {
                if let Some(candidate) = Self::evaluate_file(src, src, &active_tiers) {
                    total_bytes += candidate.size_bytes;
                    total_files += 1;
                    candidates.push(candidate);
                }
            } else if src.is_dir() {
                Self::scan_directory_recursive(
                    src,
                    src,
                    &active_tiers,
                    &mut candidates,
                    &mut total_bytes,
                    &mut total_files,
                    &mut total_dirs,
                );
            }
        }

        CruftReport {
            candidates,
            total_bytes_pruned: total_bytes,
            total_files_pruned: total_files,
            total_dirs_pruned: total_dirs,
        }
    }

    fn scan_directory_recursive(
        root_dir: &Path,
        current_dir: &Path,
        active_tiers: &HashSet<CruftTier>,
        candidates: &mut Vec<CruftCandidate>,
        total_bytes: &mut u64,
        total_files: &mut usize,
        total_dirs: &mut usize,
    ) {
        let read_dir = match std::fs::read_dir(current_dir) {
            Ok(rd) => rd,
            Err(_) => return,
        };

        for entry in read_dir.flatten() {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if path.is_dir() {
                // Check if the entire directory qualifies as cruft (e.g. node_modules, target, .venv)
                if let Some(candidate) =
                    Self::evaluate_directory(&path, &file_name, root_dir, active_tiers)
                {
                    let dir_size = Self::calculate_dir_size(&path);
                    let mut cand = candidate;
                    cand.size_bytes = dir_size;
                    *total_bytes += dir_size;
                    *total_dirs += 1;
                    candidates.push(cand);
                    // Do not recurse into pruned directories
                    continue;
                }

                // Otherwise, recurse inside
                Self::scan_directory_recursive(
                    root_dir,
                    &path,
                    active_tiers,
                    candidates,
                    total_bytes,
                    total_files,
                    total_dirs,
                );
            } else if path.is_file() {
                if let Some(candidate) = Self::evaluate_file(&path, root_dir, active_tiers) {
                    *total_bytes += candidate.size_bytes;
                    *total_files += 1;
                    candidates.push(candidate);
                }
            }
        }
    }

    /// Evaluates whether a directory is context-anchored cruft
    pub fn evaluate_directory(
        dir_path: &Path,
        dir_name: &str,
        root_dir: &Path,
        active_tiers: &HashSet<CruftTier>,
    ) -> Option<CruftCandidate> {
        let parent = dir_path.parent()?;
        let rel_path = dir_path
            .strip_prefix(root_dir)
            .unwrap_or(dir_path)
            .to_path_buf();

        // 1. Virtual Environments & Heavy Dependency Trees
        if active_tiers.contains(&CruftTier::VirtualEnvs) {
            // Node.js: node_modules
            if dir_name == "node_modules" {
                if Self::has_ancestor_file(parent, root_dir, "package.json") {
                    return Some(CruftCandidate {
                        path: dir_path.to_path_buf(),
                        relative_path: rel_path,
                        is_dir: true,
                        size_bytes: 0,
                        tier: CruftTier::VirtualEnvs,
                        reason: "Node.js dependency tree anchored by package.json".to_string(),
                        anchor_verified: true,
                    });
                }
            }

            // Rust: target directory
            if dir_name == "target" {
                if Self::has_ancestor_file(parent, root_dir, "Cargo.toml")
                    || Self::has_ancestor_file(parent, root_dir, "Cargo.lock")
                {
                    return Some(CruftCandidate {
                        path: dir_path.to_path_buf(),
                        relative_path: rel_path,
                        is_dir: true,
                        size_bytes: 0,
                        tier: CruftTier::VirtualEnvs,
                        reason: "Rust build output directory anchored by Cargo.toml".to_string(),
                        anchor_verified: true,
                    });
                }
            }

            // Python virtual environments: .venv, venv, env
            if dir_name == ".venv" || dir_name == "venv" || dir_name == "env" {
                let has_pyvenv_cfg = dir_path.join("pyvenv.cfg").exists();
                let has_python_bin = dir_path.join("bin/python").exists()
                    || dir_path.join("Scripts/python.exe").exists();
                let has_parent_python = Self::has_ancestor_file(parent, root_dir, "pyproject.toml")
                    || Self::has_ancestor_file(parent, root_dir, "requirements.txt")
                    || Self::has_ancestor_file(parent, root_dir, "setup.py");

                if has_pyvenv_cfg || has_python_bin || has_parent_python {
                    return Some(CruftCandidate {
                        path: dir_path.to_path_buf(),
                        relative_path: rel_path,
                        is_dir: true,
                        size_bytes: 0,
                        tier: CruftTier::VirtualEnvs,
                        reason:
                            "Python virtual environment verified via pyvenv.cfg / python runtime"
                                .to_string(),
                        anchor_verified: true,
                    });
                }
            }

            // PHP / Composer: vendor
            if dir_name == "vendor" {
                if Self::has_ancestor_file(parent, root_dir, "composer.json") {
                    return Some(CruftCandidate {
                        path: dir_path.to_path_buf(),
                        relative_path: rel_path,
                        is_dir: true,
                        size_bytes: 0,
                        tier: CruftTier::VirtualEnvs,
                        reason: "Composer PHP vendor directory anchored by composer.json"
                            .to_string(),
                        anchor_verified: true,
                    });
                }
            }

            // Gradle: .gradle
            if dir_name == ".gradle" {
                return Some(CruftCandidate {
                    path: dir_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: true,
                    size_bytes: 0,
                    tier: CruftTier::VirtualEnvs,
                    reason: "Gradle daemon and cache directory".to_string(),
                    anchor_verified: true,
                });
            }
        }

        // 2. Build Caches & Transient Outputs
        if active_tiers.contains(&CruftTier::BuildCaches) {
            if dir_name == "__pycache__" {
                return Some(CruftCandidate {
                    path: dir_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: true,
                    size_bytes: 0,
                    tier: CruftTier::BuildCaches,
                    reason: "Python bytecode cache directory".to_string(),
                    anchor_verified: true,
                });
            }

            if dir_name == ".pytest_cache"
                || dir_name == ".mypy_cache"
                || dir_name == ".ruff_cache"
                || dir_name == ".tox"
            {
                return Some(CruftCandidate {
                    path: dir_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: true,
                    size_bytes: 0,
                    tier: CruftTier::BuildCaches,
                    reason: format!("Python tool test/lint cache ({})", dir_name),
                    anchor_verified: true,
                });
            }

            if dir_name == ".next"
                || dir_name == ".nuxt"
                || dir_name == ".turbo"
                || dir_name == ".parcel-cache"
            {
                return Some(CruftCandidate {
                    path: dir_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: true,
                    size_bytes: 0,
                    tier: CruftTier::BuildCaches,
                    reason: format!("Frontend framework build cache ({})", dir_name),
                    anchor_verified: true,
                });
            }

            if (dir_name == "dist" || dir_name == "build")
                && (Self::has_ancestor_file(parent, root_dir, "package.json")
                    || Self::has_ancestor_file(parent, root_dir, "setup.py")
                    || Self::has_ancestor_file(parent, root_dir, "pyproject.toml"))
            {
                return Some(CruftCandidate {
                    path: dir_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: true,
                    size_bytes: 0,
                    tier: CruftTier::BuildCaches,
                    reason: format!(
                        "Compiled distribution directory ({}) anchored by project manifest",
                        dir_name
                    ),
                    anchor_verified: true,
                });
            }
        }

        // 5. Dev Artifacts
        if active_tiers.contains(&CruftTier::DevArtifacts) {
            if dir_name == "coverage" || dir_name == ".nyc_output" {
                return Some(CruftCandidate {
                    path: dir_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: true,
                    size_bytes: 0,
                    tier: CruftTier::DevArtifacts,
                    reason: "Code coverage test execution output".to_string(),
                    anchor_verified: true,
                });
            }
        }

        None
    }

    /// Evaluates whether an individual file is cruft
    pub fn evaluate_file(
        file_path: &Path,
        root_dir: &Path,
        active_tiers: &HashSet<CruftTier>,
    ) -> Option<CruftCandidate> {
        let file_name = file_path.file_name()?.to_string_lossy().to_string();
        let rel_path = file_path
            .strip_prefix(root_dir)
            .unwrap_or(file_path)
            .to_path_buf();
        let size_bytes = file_path.metadata().map(|m| m.len()).unwrap_or(0);

        // 3. OS System Residue
        if active_tiers.contains(&CruftTier::OsResidue) {
            if file_name == ".DS_Store"
                || file_name == "Thumbs.db"
                || file_name == "desktop.ini"
                || file_name == "ehthumbs.db"
            {
                return Some(CruftCandidate {
                    path: file_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: false,
                    size_bytes,
                    tier: CruftTier::OsResidue,
                    reason: "Operating system thumbnail or desktop display cache".to_string(),
                    anchor_verified: true,
                });
            }

            if file_name.starts_with("._") {
                return Some(CruftCandidate {
                    path: file_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: false,
                    size_bytes,
                    tier: CruftTier::OsResidue,
                    reason: "AppleDouble filesystem metadata fork".to_string(),
                    anchor_verified: true,
                });
            }
        }

        // 2. Python bytecode files
        if active_tiers.contains(&CruftTier::BuildCaches) {
            if file_name.ends_with(".pyc")
                || file_name.ends_with(".pyo")
                || file_name.ends_with(".pyd")
            {
                return Some(CruftCandidate {
                    path: file_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: false,
                    size_bytes,
                    tier: CruftTier::BuildCaches,
                    reason: "Precompiled Python bytecode file".to_string(),
                    anchor_verified: true,
                });
            }
        }

        // 4. Editor artifacts & temporary files
        if active_tiers.contains(&CruftTier::EditorAndTemp) {
            if file_name.ends_with(".swp")
                || file_name.ends_with(".swo")
                || file_name.ends_with('~')
                || (file_name.starts_with('#') && file_name.ends_with('#'))
            {
                return Some(CruftCandidate {
                    path: file_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: false,
                    size_bytes,
                    tier: CruftTier::EditorAndTemp,
                    reason: "Editor recovery or lock/swap file (Vim/Emacs)".to_string(),
                    anchor_verified: true,
                });
            }

            if file_name.ends_with(".tmp")
                || file_name.ends_with(".temp")
                || file_name.ends_with(".bak")
                || file_name.ends_with(".orig")
            {
                return Some(CruftCandidate {
                    path: file_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: false,
                    size_bytes,
                    tier: CruftTier::EditorAndTemp,
                    reason: "Temporary or patch backup file".to_string(),
                    anchor_verified: true,
                });
            }
        }

        // 5. Dev logs
        if active_tiers.contains(&CruftTier::DevArtifacts) {
            if file_name.starts_with("npm-debug.log")
                || file_name.starts_with("yarn-debug.log")
                || file_name.starts_with("yarn-error.log")
                || file_name.starts_with("pnpm-debug.log")
            {
                return Some(CruftCandidate {
                    path: file_path.to_path_buf(),
                    relative_path: rel_path,
                    is_dir: false,
                    size_bytes,
                    tier: CruftTier::DevArtifacts,
                    reason: "Package manager execution error/debug log".to_string(),
                    anchor_verified: true,
                });
            }
        }

        None
    }

    /// Checks if a file exists in the directory or any parent ancestor up to root_dir
    fn has_ancestor_file(mut current: &Path, root_dir: &Path, target_file: &str) -> bool {
        loop {
            if current.join(target_file).exists() {
                return true;
            }
            if current == root_dir {
                break;
            }
            match current.parent() {
                Some(p) => current = p,
                None => break,
            }
        }
        false
    }

    /// Evaluates an in-archive path using the full set of entry paths in the archive for context anchoring
    pub fn evaluate_archive_path(
        path_str: &str,
        is_dir: bool,
        all_archive_paths: &HashSet<String>,
        active_tiers: &HashSet<CruftTier>,
    ) -> Option<CruftCandidate> {
        let p = Path::new(path_str);
        let file_name = p.file_name()?.to_string_lossy().to_string();
        let rel_path = PathBuf::from(path_str);

        if is_dir {
            // Check direct directory cruft
            if active_tiers.contains(&CruftTier::VirtualEnvs) {
                if file_name == "node_modules" {
                    if Self::has_archive_ancestor(p, all_archive_paths, "package.json") {
                        return Some(CruftCandidate {
                            path: rel_path.clone(),
                            relative_path: rel_path,
                            is_dir: true,
                            size_bytes: 0,
                            tier: CruftTier::VirtualEnvs,
                            reason: "Node.js dependency tree anchored by package.json".to_string(),
                            anchor_verified: true,
                        });
                    }
                }

                if file_name == "target" {
                    if Self::has_archive_ancestor(p, all_archive_paths, "Cargo.toml")
                        || Self::has_archive_ancestor(p, all_archive_paths, "Cargo.lock")
                    {
                        return Some(CruftCandidate {
                            path: rel_path.clone(),
                            relative_path: rel_path,
                            is_dir: true,
                            size_bytes: 0,
                            tier: CruftTier::VirtualEnvs,
                            reason: "Rust target directory anchored by Cargo.toml".to_string(),
                            anchor_verified: true,
                        });
                    }
                }

                if file_name == ".venv" || file_name == "venv" || file_name == "env" {
                    if Self::has_archive_ancestor(p, all_archive_paths, "pyproject.toml")
                        || Self::has_archive_ancestor(p, all_archive_paths, "requirements.txt")
                        || Self::has_archive_ancestor(p, all_archive_paths, "setup.py")
                        || all_archive_paths.contains(&format!("{}/pyvenv.cfg", path_str))
                    {
                        return Some(CruftCandidate {
                            path: rel_path.clone(),
                            relative_path: rel_path,
                            is_dir: true,
                            size_bytes: 0,
                            tier: CruftTier::VirtualEnvs,
                            reason: "Python virtual environment verified via manifest".to_string(),
                            anchor_verified: true,
                        });
                    }
                }
            }

            if active_tiers.contains(&CruftTier::BuildCaches) {
                if file_name == "__pycache__"
                    || file_name == ".pytest_cache"
                    || file_name == ".mypy_cache"
                    || file_name == ".next"
                    || file_name == ".turbo"
                {
                    return Some(CruftCandidate {
                        path: rel_path.clone(),
                        relative_path: rel_path,
                        is_dir: true,
                        size_bytes: 0,
                        tier: CruftTier::BuildCaches,
                        reason: format!("Build/cache directory ({})", file_name),
                        anchor_verified: true,
                    });
                }
            }
        } else {
            // Check file cruft
            return Self::evaluate_file(p, Path::new(""), active_tiers);
        }

        None
    }

    fn has_archive_ancestor(path: &Path, all_paths: &HashSet<String>, target_file: &str) -> bool {
        let mut cur = path.parent();
        while let Some(parent) = cur {
            let parent_str = parent.to_string_lossy();
            let check = if parent_str.is_empty() {
                target_file.to_string()
            } else {
                format!("{}/{}", parent_str, target_file)
            };
            if all_paths.contains(&check) {
                return true;
            }
            cur = parent.parent();
        }
        false
    }

    /// Calculates total size of a directory recursively
    pub fn calculate_dir_size(dir_path: &Path) -> u64 {
        let mut total = 0u64;
        if let Ok(entries) = std::fs::read_dir(dir_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    total += p.metadata().map(|m| m.len()).unwrap_or(0);
                } else if p.is_dir() {
                    total += Self::calculate_dir_size(&p);
                }
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_os_residue_detection() {
        let path = PathBuf::from("/some/project/.DS_Store");
        let active = [CruftTier::OsResidue].into_iter().collect();
        let cand = CruftScanner::evaluate_file(&path, Path::new("/some/project"), &active);
        assert!(cand.is_some());
        assert_eq!(cand.unwrap().tier, CruftTier::OsResidue);
    }

    #[test]
    fn test_python_bytecode_detection() {
        let path = PathBuf::from("/some/project/module.pyc");
        let active = [CruftTier::BuildCaches].into_iter().collect();
        let cand = CruftScanner::evaluate_file(&path, Path::new("/some/project"), &active);
        assert!(cand.is_some());
        assert_eq!(cand.unwrap().tier, CruftTier::BuildCaches);
    }

    #[test]
    fn test_node_modules_anchoring() {
        let tmp = tempfile::tempdir().unwrap();
        let project_dir = tmp.path().join("my_app");
        let node_modules = project_dir.join("node_modules");
        std::fs::create_dir_all(&node_modules).unwrap();

        let active = [CruftTier::VirtualEnvs].into_iter().collect();

        // Without package.json: should NOT be recognized as cruft
        let cand_unanchored =
            CruftScanner::evaluate_directory(&node_modules, "node_modules", &project_dir, &active);
        assert!(cand_unanchored.is_none());

        // With package.json: recognized and verified
        std::fs::write(project_dir.join("package.json"), b"{}").unwrap();
        let cand_anchored =
            CruftScanner::evaluate_directory(&node_modules, "node_modules", &project_dir, &active);
        assert!(cand_anchored.is_some());
        assert_eq!(cand_anchored.unwrap().tier, CruftTier::VirtualEnvs);
    }

    #[test]
    fn test_rust_target_anchoring() {
        let tmp = tempfile::tempdir().unwrap();
        let project_dir = tmp.path().join("my_rust_crate");
        let target_dir = project_dir.join("target");
        std::fs::create_dir_all(&target_dir).unwrap();

        let active = [CruftTier::VirtualEnvs].into_iter().collect();

        // Without Cargo.toml: should NOT be recognized
        let cand_unanchored =
            CruftScanner::evaluate_directory(&target_dir, "target", &project_dir, &active);
        assert!(cand_unanchored.is_none());

        // With Cargo.toml: recognized and verified
        std::fs::write(
            project_dir.join("Cargo.toml"),
            b"[package]\nname = \"test\"",
        )
        .unwrap();
        let cand_anchored =
            CruftScanner::evaluate_directory(&target_dir, "target", &project_dir, &active);
        assert!(cand_anchored.is_some());
        assert_eq!(cand_anchored.unwrap().tier, CruftTier::VirtualEnvs);
    }
}
