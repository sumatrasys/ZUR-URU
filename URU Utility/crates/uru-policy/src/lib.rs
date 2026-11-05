// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::path::{Component, Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum PolicyError {
    #[error("Path traversal detected: {0}")]
    PathTraversal(String),

    #[error("Absolute path rejected: {0}")]
    AbsolutePath(String),

    #[error("Illegal character or null byte in path: {0}")]
    IllegalCharacter(String),

    #[error("Windows reserved device name: {0}")]
    WindowsReservedName(String),

    #[error("Alternate data stream (ADS) detected: {0}")]
    AlternateDataStream(String),

    #[error("Zip-bomb / extreme expansion ratio detected (Ratio {ratio:.1}:1 exceeds ceiling {max_ratio}:1)")]
    ZipBombRatio { ratio: f64, max_ratio: f64 },

    #[error("Uncompressed size {actual} exceeds declared limit {declared}")]
    SizeCeilingExceeded { actual: u64, declared: u64 },

    #[error("Target path {0} escapes extraction destination")]
    DestinationEscape(String),

    #[error("Cloaked executable attack detected: {0} masquerades as non-executable content")]
    CloakedExecutable(String),

    #[error("CDR document sanitization error: {0}")]
    SanitizationError(String),
}

pub mod dlp;
pub use dlp::{Confidence, DlpScanner, SecretFinding, SecretKind};

pub mod cdr;
pub use cdr::{CdrReport, CdrSanitizer, SanitizedThreat};

/// Tokenized canonical path representing an entry inside an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalPath {
    tokens: Vec<String>,
}

impl CanonicalPath {
    const WINDOWS_RESERVED: &'static [&'static str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];

    /// Parse a raw path string from an archive entry, validating against Zip Slip and hazards.
    pub fn parse(raw: &str) -> Result<Self, PolicyError> {
        if raw.contains('\0') {
            return Err(PolicyError::IllegalCharacter(
                "Null byte present in path".to_string(),
            ));
        }

        // Explicitly check for Windows drive prefixes (e.g. C:\ or C:/)
        let bytes = raw.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            return Err(PolicyError::AbsolutePath(raw.to_string()));
        }

        // Check for Alternate Data Streams
        if raw.contains(':') {
            return Err(PolicyError::AlternateDataStream(raw.to_string()));
        }

        // Check for absolute leading slashes
        if raw.starts_with('/') || raw.starts_with('\\') {
            return Err(PolicyError::AbsolutePath(raw.to_string()));
        }

        // Normalize backslashes to forward slashes for cross-platform archive consistency
        let normalized = raw.replace('\\', "/");
        let p = Path::new(&normalized);
        let mut tokens = Vec::new();

        for component in p.components() {
            match component {
                Component::Prefix(prefix) => {
                    return Err(PolicyError::AbsolutePath(format!("{:?}", prefix)));
                }
                Component::RootDir => {
                    return Err(PolicyError::AbsolutePath(raw.to_string()));
                }
                Component::ParentDir => {
                    return Err(PolicyError::PathTraversal(format!(
                        "Parent directory traversal ('..') in {}",
                        raw
                    )));
                }
                Component::CurDir => {
                    // Skip redundant '.'
                    continue;
                }
                Component::Normal(os_str) => {
                    let s = os_str.to_string_lossy();
                    let trimmed = s.trim_end_matches([' ', '.']);

                    if trimmed.is_empty() {
                        return Err(PolicyError::IllegalCharacter(format!(
                            "Empty or trailing-dot component in {}",
                            raw
                        )));
                    }

                    // Check Windows reserved names
                    let upper = trimmed.to_uppercase();
                    let base_name = upper.split('.').next().unwrap_or(&upper);
                    if Self::WINDOWS_RESERVED.contains(&base_name) {
                        return Err(PolicyError::WindowsReservedName(format!(
                            "Component '{}' uses reserved name '{}'",
                            s, base_name
                        )));
                    }

                    tokens.push(s.to_string());
                }
            }
        }

        if tokens.is_empty() {
            return Err(PolicyError::PathTraversal(
                "Empty path after normalization".to_string(),
            ));
        }

        Ok(Self { tokens })
    }

    /// Convert canonical tokens into a safe relative PathBuf.
    pub fn to_relative_path(&self) -> PathBuf {
        let mut pb = PathBuf::new();
        for t in &self.tokens {
            pb.push(t);
        }
        pb
    }

    /// Tokens accessor
    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }

    /// Resolve securely against a target root destination.
    pub fn resolve_beneath(&self, root: &Path) -> Result<PathBuf, PolicyError> {
        let rel = self.to_relative_path();
        let target = root.join(&rel);

        // Security check: ensure target starts with root path
        if !target.starts_with(root) {
            return Err(PolicyError::DestinationEscape(target.display().to_string()));
        }

        Ok(target)
    }
}

/// Safe-by-default extraction policy engine
#[derive(Debug, Clone)]
pub struct ExtractionPolicy {
    /// Maximum allowed expansion ratio before aborting (Default: 1000.0)
    pub max_expansion_ratio: f64,
    /// Absolute size ceiling for a single file (Default: 64 GiB)
    pub max_file_size: u64,
    /// Whether to strip setuid, setgid, and sticky bits (Default: true)
    pub strip_privileges: bool,
    /// Whether symlinks are permitted (Default: false in safe mode)
    pub allow_symlinks: bool,
    /// Whether to propagate Mark-of-the-Web (Zone.Identifier) (Default: true)
    pub propagate_motw: bool,
    /// Whether to quarantine or reject cloaked executable files (Default: true)
    pub quarantine_cloaked_files: bool,
    /// Whether to run Content Disarm & Reconstruction (CDR) on extracted documents (Default: false)
    pub sanitize_documents: bool,
}

impl Default for ExtractionPolicy {
    fn default() -> Self {
        Self {
            max_expansion_ratio: 1000.0,
            max_file_size: 64 * 1024 * 1024 * 1024, // 64 GiB
            strip_privileges: true,
            allow_symlinks: false,
            propagate_motw: true,
            quarantine_cloaked_files: true,
            sanitize_documents: false,
        }
    }
}

impl ExtractionPolicy {
    /// Check whether a compressed/uncompressed size pair violates zip-bomb safety thresholds.
    pub fn check_ratio(&self, compressed: u64, uncompressed: u64) -> Result<(), PolicyError> {
        if uncompressed > self.max_file_size {
            return Err(PolicyError::SizeCeilingExceeded {
                actual: uncompressed,
                declared: self.max_file_size,
            });
        }

        // For very small compressed sizes (< 64 bytes), avoid false positives on sparse headers
        if compressed >= 64 {
            let ratio = uncompressed as f64 / compressed as f64;
            if ratio > self.max_expansion_ratio {
                return Err(PolicyError::ZipBombRatio {
                    ratio,
                    max_ratio: self.max_expansion_ratio,
                });
            }
        }

        Ok(())
    }

    /// Sanitize POSIX permission mode flags by clamping dangerous bits.
    pub fn sanitize_mode(&self, raw_mode: u32) -> u32 {
        if self.strip_privileges {
            // Strip setuid (04000), setgid (02000), and sticky (01000) bits
            raw_mode & 0o0777
        } else {
            raw_mode
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_paths() {
        assert!(CanonicalPath::parse("hello/world.txt").is_ok());
        assert!(CanonicalPath::parse("docs/images/logo.png").is_ok());
        assert!(CanonicalPath::parse("./nested/file.rs").is_ok());
    }

    #[test]
    fn test_rejection_of_zip_slip() {
        assert!(matches!(
            CanonicalPath::parse("../../etc/passwd"),
            Err(PolicyError::PathTraversal(_))
        ));
        assert!(matches!(
            CanonicalPath::parse("foo/bar/../../../baz"),
            Err(PolicyError::PathTraversal(_))
        ));
    }

    #[test]
    fn test_rejection_of_absolute_paths() {
        assert!(matches!(
            CanonicalPath::parse("/etc/shadow"),
            Err(PolicyError::AbsolutePath(_))
        ));
        assert!(matches!(
            CanonicalPath::parse("C:\\Windows\\System32\\calc.exe"),
            Err(PolicyError::AbsolutePath(_))
        ));
    }

    #[test]
    fn test_rejection_of_windows_reserved() {
        assert!(matches!(
            CanonicalPath::parse("CON.txt"),
            Err(PolicyError::WindowsReservedName(_))
        ));
        assert!(matches!(
            CanonicalPath::parse("aux/file.txt"),
            Err(PolicyError::WindowsReservedName(_))
        ));
        assert!(matches!(
            CanonicalPath::parse("com1.json"),
            Err(PolicyError::WindowsReservedName(_))
        ));
    }

    #[test]
    fn test_rejection_of_alternate_data_streams() {
        assert!(matches!(
            CanonicalPath::parse("file.txt:hidden.exe"),
            Err(PolicyError::AlternateDataStream(_))
        ));
    }

    #[test]
    fn test_rejection_of_null_bytes() {
        assert!(matches!(
            CanonicalPath::parse("file\0name.txt"),
            Err(PolicyError::IllegalCharacter(_))
        ));
    }

    #[test]
    fn test_policy_ratio_check() {
        let policy = ExtractionPolicy::default();
        // 100 bytes expanding to 500,000 bytes is 5000:1 (exceeds 1000:1)
        assert!(policy.check_ratio(100, 500_000).is_err());
        // Normal 10:1 ratio is fine
        assert!(policy.check_ratio(1000, 10_000).is_ok());
    }

    #[test]
    fn test_sanitize_mode() {
        let policy = ExtractionPolicy::default();
        // 0o4755 (setuid + rwxr-xr-x) -> 0o0755
        assert_eq!(policy.sanitize_mode(0o4755), 0o0755);
        // 0o2777 (setgid + rwxrwxrwx) -> 0o0777
        assert_eq!(policy.sanitize_mode(0o2777), 0o0777);
    }
}
