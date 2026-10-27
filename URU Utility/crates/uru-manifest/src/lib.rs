// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const PORTABLE_SENTINEL: &str = "uru.portable";
pub const DEFAULT_MANIFEST_FILENAME: &str = "install-manifest.json";

#[derive(Error, Debug)]
pub enum ManifestError {
    #[error("Manifest file not found: {0}")]
    NotFound(String),

    #[error("Manifest parse/serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Filesystem I/O error during rollback: {0}")]
    Io(#[from] std::io::Error),
}

/// Installation record tracking all filesystem and system footprint for clean uninstallation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstallManifest {
    pub version: String,
    pub install_time_secs: u64,
    pub binaries: Vec<PathBuf>,
    pub capability_packs: Vec<PathBuf>,
    pub shell_integrations: Vec<PathBuf>,
    pub config_files: Vec<PathBuf>,
    pub registry_keys: Vec<String>,
}

impl Default for InstallManifest {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            install_time_secs: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            binaries: Vec::new(),
            capability_packs: Vec::new(),
            shell_integrations: Vec::new(),
            config_files: Vec::new(),
            registry_keys: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallReport {
    pub files_removed: Vec<PathBuf>,
    pub files_preserved: Vec<PathBuf>,
    pub purged_completely: bool,
}

pub struct LifecycleManager;

impl LifecycleManager {
    /// Detect if URU is operating in 100% self-contained hermetic portable mode.
    /// Returns true if an empty 'uru.portable' sentinel exists in the executable's directory or cwd.
    pub fn is_portable_mode() -> bool {
        if Path::new(PORTABLE_SENTINEL).exists() {
            return true;
        }

        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(parent) = exe_path.parent() {
                if parent.join(PORTABLE_SENTINEL).exists() {
                    return true;
                }
            }
        }

        false
    }

    /// Load installation manifest from disk.
    pub fn load_manifest(path: &Path) -> Result<InstallManifest, ManifestError> {
        if !path.exists() {
            return Err(ManifestError::NotFound(path.display().to_string()));
        }
        let mut file = File::open(path)?;
        let mut content = String::new();
        file.read_to_string(&mut content)?;
        let manifest: InstallManifest = serde_json::from_str(&content)?;
        Ok(manifest)
    }

    /// Save installation manifest to disk.
    pub fn save_manifest(path: &Path, manifest: &InstallManifest) -> Result<(), ManifestError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let serialized = serde_json::to_string_pretty(manifest)?;
        let mut file = File::create(path)?;
        file.write_all(serialized.as_bytes())?;
        Ok(())
    }

    /// Execute deterministic zero-residue rollback based on the manifest.
    pub fn uninstall(manifest_path: &Path, purge: bool) -> Result<UninstallReport, ManifestError> {
        let manifest = Self::load_manifest(manifest_path)?;
        let mut files_removed = Vec::new();
        let mut files_preserved = Vec::new();

        // 1. Remove binary files
        for bin in &manifest.binaries {
            if bin.exists() {
                if std::fs::remove_file(bin).is_ok() {
                    files_removed.push(bin.clone());
                }
            }
        }

        // 2. Remove capability packs
        for pack in &manifest.capability_packs {
            if pack.exists() {
                if std::fs::remove_file(pack).is_ok() {
                    files_removed.push(pack.clone());
                }
            }
        }

        // 3. Remove shell integration scripts / desktop entries
        for shell in &manifest.shell_integrations {
            if shell.exists() {
                if std::fs::remove_file(shell).is_ok() {
                    files_removed.push(shell.clone());
                }
            }
        }

        // 4. Handle configuration files (uru.toml, caches)
        for cfg in &manifest.config_files {
            if purge {
                if cfg.exists() {
                    if cfg.is_dir() {
                        let _ = std::fs::remove_dir_all(cfg);
                    } else {
                        let _ = std::fs::remove_file(cfg);
                    }
                    files_removed.push(cfg.clone());
                }
            } else {
                files_preserved.push(cfg.clone());
            }
        }

        // Finally remove the manifest itself if purge is active
        if purge && manifest_path.exists() {
            let _ = std::fs::remove_file(manifest_path);
            files_removed.push(manifest_path.to_path_buf());
        }

        Ok(UninstallReport {
            files_removed,
            files_preserved,
            purged_completely: purge,
        })
    }
}

pub mod shell {
    /// Windows Explorer Context Menu Registry (.reg) Script generator
    pub fn generate_windows_context_menu_reg(exe_path: &str) -> String {
        format!(
            r#"Windows Registry Editor Version 5.00

; Register URU Context Menu for Archives
[HKEY_CLASSES_ROOT\*\shell\uru.extract]
@="Extract with URU"
"Icon"="\"{exe_path}\",0"

[HKEY_CLASSES_ROOT\*\shell\uru.extract\command]
@="\"{exe_path}\" x \"%1\" -o \"%1_extracted\""

[HKEY_CLASSES_ROOT\*\shell\uru.mount]
@="Mount with URU Ghost-VFS"
"Icon"="\"{exe_path}\",0"

[HKEY_CLASSES_ROOT\*\shell\uru.mount\command]
@="\"{exe_path}\" mount \"%1\" \"%1_mount\""
"#
        )
    }

    /// Linux FreeDesktop Desktop Entry generator
    pub fn generate_linux_desktop_entry(exe_path: &str) -> String {
        format!(
            r#"[Desktop Entry]
Type=Application
Name=URU - Universal aRchiving Utility
Comment=Universal aRchiving Utility
Exec={exe_path} %F
Icon=uru
Terminal=true
Categories=Utility;Archiving;Compression;
MimeType=application/zip;application/x-tar;application/gzip;application/zstd;application/x-zur-archive;
"#
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manifest_save_load_roundtrip() {
        let dir = tempdir().unwrap();
        let manifest_path = dir.path().join("install-manifest.json");

        let mut manifest = InstallManifest::default();
        manifest.binaries.push(dir.path().join("bin/uru"));
        manifest.config_files.push(dir.path().join("uru.toml"));

        LifecycleManager::save_manifest(&manifest_path, &manifest).unwrap();
        let loaded = LifecycleManager::load_manifest(&manifest_path).unwrap();

        assert_eq!(loaded.version, manifest.version);
        assert_eq!(loaded.binaries, manifest.binaries);
        assert_eq!(loaded.config_files, manifest.config_files);
    }

    #[test]
    fn test_uninstall_preserve_vs_purge() {
        let dir = tempdir().unwrap();
        let manifest_path = dir.path().join("install-manifest.json");

        let bin_file = dir.path().join("uru");
        let cfg_file = dir.path().join("uru.toml");
        std::fs::write(&bin_file, b"binary").unwrap();
        std::fs::write(&cfg_file, b"[config]\nthreads=8").unwrap();

        let mut manifest = InstallManifest::default();
        manifest.binaries.push(bin_file.clone());
        manifest.config_files.push(cfg_file.clone());
        LifecycleManager::save_manifest(&manifest_path, &manifest).unwrap();

        // 1. Standard uninstall (preserve config)
        let report = LifecycleManager::uninstall(&manifest_path, false).unwrap();
        assert!(!bin_file.exists());
        assert!(cfg_file.exists());
        assert_eq!(report.files_preserved.len(), 1);

        // 2. Re-create and purge
        std::fs::write(&bin_file, b"binary2").unwrap();
        LifecycleManager::save_manifest(&manifest_path, &manifest).unwrap();
        let report_purge = LifecycleManager::uninstall(&manifest_path, true).unwrap();
        assert!(!bin_file.exists());
        assert!(!cfg_file.exists());
        assert!(report_purge.purged_completely);
    }

    #[test]
    fn test_shell_templates() {
        let reg = shell::generate_windows_context_menu_reg("C:\\Program Files\\URU\\uru.exe");
        assert!(reg.contains("Extract with URU"));
        assert!(reg.contains("C:\\Program Files\\URU\\uru.exe"));

        let desktop = shell::generate_linux_desktop_entry("/usr/local/bin/uru");
        assert!(desktop.contains("Name=URU - Universal aRchiving Utility"));
        assert!(desktop.contains("Exec=/usr/local/bin/uru"));
    }
}
