use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;
use tracing::{info, warn};

pub use uru_codec::{Algorithm, CodecParams};
pub use uru_crypto::{HashBundle, SimdMultiHashTee};
pub use uru_hardware::{HardwareTopology, MemoryGovernor};
pub use uru_policy::{CanonicalPath, ExtractionPolicy, PolicyError};

pub mod io;
pub use io::{AlignedBuffer, BatchIoWriter, IoEngineConfig};
pub use zur_core::Ed25519Keypair;

pub mod seal;
pub use seal::{RepairReport, SealReport, UruSealer};

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("I/O failure: {0}")]
    Io(#[from] std::io::Error),

    #[error("Security policy violation: {0}")]
    Policy(#[from] PolicyError),

    #[error("ZIP format error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Unsupported archive format: {0}")]
    UnsupportedFormat(String),

    #[error("Archive corruption detected: {0}")]
    Corruption(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Serialization failure: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFormat {
    Zip,
    Tar,
    TarGz,
    TarZst,
    Zur,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WorkloadProfile {
    /// NVMe-saturating everyday archiving: Zstandard level 1-2, fast streaming, zero parity.
    Fast,
    /// Balanced general-purpose archiving: Zstandard level 3, standard deduplication.
    Balanced,
    /// Cold/archival tier: maximum compression density (Zstandard level 19+), fine-grained CDC, tensor splitting.
    UltraDense,
}

impl Default for WorkloadProfile {
    fn default() -> Self {
        WorkloadProfile::Balanced
    }
}

impl std::str::FromStr for WorkloadProfile {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().trim() {
            "fast" | "nvme" | "1" => Ok(WorkloadProfile::Fast),
            "balanced" | "default" | "normal" | "2" => Ok(WorkloadProfile::Balanced),
            "ultra-dense" | "ultradense" | "cold" | "dense" | "3" => Ok(WorkloadProfile::UltraDense),
            _ => Err(format!("Unrecognized workload profile: '{}'. Choose fast, balanced, or ultra-dense.", s)),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ArchiveEntryInfo {
    pub name: String,
    pub uncompressed_size: u64,
    pub compressed_size: Option<u64>,
    pub is_dir: bool,
    pub mode: Option<u32>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ExtractionReport {
    pub files_extracted: usize,
    pub bytes_extracted: u64,
    pub hashes: HashBundle,
    pub skipped_hazards: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct GitVerificationReport {
    pub git_ref: String,
    pub archive_file_count: usize,
    pub git_file_count: usize,
    pub matching_files: Vec<String>,
    pub injected_files: Vec<String>,
    pub missing_files: Vec<String>,
    pub is_authentic: bool,
}

pub struct UruEngine;

impl UruEngine {
    /// Detect format from path extensions and magic header bytes
    pub fn detect_format(path: &Path) -> Result<ArchiveFormat, CoreError> {
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_lowercase();

        if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
            return Ok(ArchiveFormat::TarGz);
        }
        if name.ends_with(".tar.zst") || name.ends_with(".tzst") {
            return Ok(ArchiveFormat::TarZst);
        }
        if name.ends_with(".tar") {
            return Ok(ArchiveFormat::Tar);
        }
        if name.ends_with(".zip") {
            return Ok(ArchiveFormat::Zip);
        }
        if name.ends_with(".zur") {
            return Ok(ArchiveFormat::Zur);
        }

        // Header magic fallback
        let mut f = File::open(path)?;
        let mut magic = [0u8; 8];
        let bytes_read = f.read(&mut magic)?;

        if bytes_read >= 4 && &magic[0..4] == b"PK\x03\x04" {
            return Ok(ArchiveFormat::Zip);
        }
        if bytes_read >= 8 && &magic == b"\x89ZUR\r\n\x1a\n" {
            return Ok(ArchiveFormat::Zur);
        }
        if bytes_read >= 2 && &magic[0..2] == &[0x1f, 0x8b] {
            return Ok(ArchiveFormat::TarGz);
        }
        if bytes_read >= 4 && &magic[0..4] == &[0x28, 0xb5, 0x2f, 0xfd] {
            return Ok(ArchiveFormat::TarZst);
        }

        Err(CoreError::UnsupportedFormat(path.display().to_string()))
    }

    /// Extract an archive safely to the destination directory
    pub fn extract(
        archive_path: &Path,
        dest_dir: &Path,
        policy: &ExtractionPolicy,
    ) -> Result<ExtractionReport, CoreError> {
        Self::extract_with_password(archive_path, dest_dir, policy, None)
    }

    /// Extract an archive safely with optional password decryption
    pub fn extract_with_password(
        archive_path: &Path,
        dest_dir: &Path,
        policy: &ExtractionPolicy,
        password: Option<&str>,
    ) -> Result<ExtractionReport, CoreError> {
        Self::extract_with_options(archive_path, dest_dir, policy, password, None, None)
    }

    /// Extract an archive safely with optional password, dynamic memory governor, and high-throughput I/O engine
    pub fn extract_with_options(
        archive_path: &Path,
        dest_dir: &Path,
        policy: &ExtractionPolicy,
        password: Option<&str>,
        governor: Option<&MemoryGovernor>,
        io_config: Option<&IoEngineConfig>,
    ) -> Result<ExtractionReport, CoreError> {
        if let Some(gov) = governor {
            gov.check_rss_safety()
                .map_err(|e| CoreError::Corruption(format!("Memory governor safety ceiling exceeded: {}", e)))?;
        }

        let format = Self::detect_format(archive_path)?;
        std::fs::create_dir_all(dest_dir)?;

        let batch_writer = io_config.map(|c| BatchIoWriter::new(c.clone()));
        let mut hash_tee = SimdMultiHashTee::new();
        let mut skipped_hazards = Vec::new();
        let mut files_extracted = 0;
        let mut bytes_extracted = 0;

        match format {
            ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut reader = BufReader::new(file);

                // Tap raw archive stream into hash tee
                let mut raw_buf = Vec::new();
                reader.read_to_end(&mut raw_buf)?;
                hash_tee.update(&raw_buf);

                let cursor = std::io::Cursor::new(&raw_buf);
                let mut zip = zip::ZipArchive::new(cursor)?;

                struct SafeZipItem {
                    index: usize,
                    target_path: PathBuf,
                    mode: Option<u32>,
                }

                let mut valid_files = Vec::new();

                for i in 0..zip.len() {
                    let entry = zip.by_index(i)?;
                    let raw_name = entry.name().to_string();

                    // Security check 1: Parse and sanitize canonical path
                    let canonical = match CanonicalPath::parse(&raw_name) {
                        Ok(p) => p,
                        Err(e) => {
                            warn!("Blocked malicious path '{}': {}", raw_name, e);
                            skipped_hazards.push(format!("{}: {}", raw_name, e));
                            continue;
                        }
                    };

                    let target_path = match canonical.resolve_beneath(dest_dir) {
                        Ok(p) => p,
                        Err(e) => {
                            warn!("Blocked path escape '{}': {}", raw_name, e);
                            skipped_hazards.push(format!("{}: {}", raw_name, e));
                            continue;
                        }
                    };

                    // Security check 2: Expansion ratio and size ceilings
                    let uncomp_size = entry.size();
                    let comp_size = entry.compressed_size();
                    if let Err(e) = policy.check_ratio(comp_size, uncomp_size) {
                        warn!("Blocked zip bomb hazard '{}': {}", raw_name, e);
                        skipped_hazards.push(format!("{}: {}", raw_name, e));
                        continue;
                    }

                    if entry.is_dir() {
                        std::fs::create_dir_all(&target_path)?;
                    } else {
                        if let Some(parent) = target_path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        valid_files.push(SafeZipItem {
                            index: i,
                            target_path,
                            mode: entry.unix_mode(),
                        });
                    }
                }

                // Parallel decompression and extraction via Rayon
                use rayon::prelude::*;
                let raw_bytes_ref = &raw_buf[..];
                let num_threads = rayon::current_num_threads();
                let chunk_size = (valid_files.len() / num_threads).max(1);

                let par_results: Result<Vec<(usize, u64)>, std::io::Error> = valid_files
                    .par_chunks(chunk_size)
                    .map(|chunk| {
                        let cursor = std::io::Cursor::new(raw_bytes_ref);
                        let mut local_zip = zip::ZipArchive::new(cursor)
                            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
                        let mut local_count = 0;
                        let mut local_bytes = 0;

                        for item in chunk {
                            let mut entry = local_zip.by_index(item.index)
                                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
                            let mut out_file = File::create(&item.target_path)?;
                            let copied = std::io::copy(&mut entry, &mut out_file)?;
                            local_count += 1;
                            local_bytes += copied;

                            if let Some(mode) = item.mode {
                                #[cfg(unix)]
                                {
                                    use std::os::unix::fs::PermissionsExt;
                                    let safe_mode = policy.sanitize_mode(mode);
                                    let _ = std::fs::set_permissions(
                                        &item.target_path,
                                        std::fs::Permissions::from_mode(safe_mode),
                                    );
                                }
                            }
                        }

                        Ok((local_count, local_bytes))
                    })
                    .collect();

                for (count, bytes) in par_results? {
                    files_extracted += count;
                    bytes_extracted += bytes;
                }
            }
            ArchiveFormat::Tar | ArchiveFormat::TarGz | ArchiveFormat::TarZst => {
                let file = File::open(archive_path)?;
                let mut reader = BufReader::new(file);

                // Tap stream
                let mut raw_stream = Vec::new();
                reader.read_to_end(&mut raw_stream)?;
                hash_tee.update(&raw_stream);

                let cursor = std::io::Cursor::new(raw_stream);
                let decompressed_reader: Box<dyn Read> = match format {
                    ArchiveFormat::Tar => Box::new(cursor),
                    ArchiveFormat::TarGz => Box::new(GzDecoder::new(cursor)),
                    ArchiveFormat::TarZst => Box::new(zstd::stream::Decoder::new(cursor)?),
                    _ => unreachable!(),
                };

                let mut tar = tar::Archive::new(decompressed_reader);
                for entry_res in tar.entries()? {
                    let mut entry = entry_res?;
                    let raw_path = entry.path()?.to_string_lossy().to_string();

                    let canonical = match CanonicalPath::parse(&raw_path) {
                        Ok(p) => p,
                        Err(e) => {
                            warn!("Blocked dangerous tar entry '{}': {}", raw_path, e);
                            skipped_hazards.push(format!("{}: {}", raw_path, e));
                            continue;
                        }
                    };

                    let target_path = match canonical.resolve_beneath(dest_dir) {
                        Ok(p) => p,
                        Err(e) => {
                            skipped_hazards.push(format!("{}: {}", raw_path, e));
                            continue;
                        }
                    };

                    let size = entry.size();
                    if let Err(e) = policy.check_ratio(1, size) {
                        skipped_hazards.push(format!("{}: {}", raw_path, e));
                        continue;
                    }

                    if entry.header().entry_type().is_dir() {
                        std::fs::create_dir_all(&target_path)?;
                    } else if entry.header().entry_type().is_file() {
                        if let Some(parent) = target_path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        let mut out_file = File::create(&target_path)?;
                        let copied = std::io::copy(&mut entry, &mut out_file)?;
                        bytes_extracted += copied;
                        files_extracted += 1;
                    }
                }
            }
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let mut reader = if let Some(pwd) = password {
                    zur_core::ZurReader::open_with_password(file, pwd)
                        .map_err(|e| CoreError::Corruption(format!("Failed to unlock .zur archive: {}", e)))?
                } else {
                    zur_core::ZurReader::open(file)
                        .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?
                };

                let entries = reader.entries().to_vec();
                for entry in &entries {
                    let rel_path = match reader.get_path(entry.entry_id) {
                        Some(p) => p.to_string(),
                        None => continue,
                    };

                    let canonical = match CanonicalPath::parse(&rel_path) {
                        Ok(p) => p,
                        Err(e) => {
                            warn!("Blocked dangerous .zur entry '{}': {}", rel_path, e);
                            skipped_hazards.push(format!("{}: {}", rel_path, e));
                            continue;
                        }
                    };

                    let target_path = match canonical.resolve_beneath(dest_dir) {
                        Ok(p) => p,
                        Err(e) => {
                            skipped_hazards.push(format!("{}: {}", rel_path, e));
                            continue;
                        }
                    };

                    if let Err(e) = policy.check_ratio(1, entry.file_size) {
                        skipped_hazards.push(format!("{}: {}", rel_path, e));
                        continue;
                    }

                    if entry.entry_type == 1 {
                        std::fs::create_dir_all(&target_path)?;
                    } else if entry.entry_type == 0 {
                        if let Some(parent) = target_path.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        if let Some(ref writer) = batch_writer {
                            let mut buf = Vec::new();
                            let bytes = reader
                                .read_entry(entry, &mut buf)
                                .map_err(|e| CoreError::Corruption(format!("Failed to extract entry: {}", e)))?;
                            writer.write_file(&target_path, &buf)?;
                            bytes_extracted += bytes;
                            files_extracted += 1;
                        } else {
                            let mut out_file = File::create(&target_path)?;
                            let bytes = reader
                                .read_entry(entry, &mut out_file)
                                .map_err(|e| CoreError::Corruption(format!("Failed to extract entry: {}", e)))?;
                            bytes_extracted += bytes;
                            files_extracted += 1;
                        }
                    }
                }
            }
        }

        info!(
            "Extraction complete: {} files, {} bytes",
            files_extracted, bytes_extracted
        );

        Ok(ExtractionReport {
            files_extracted,
            bytes_extracted,
            hashes: hash_tee.finalize(),
            skipped_hazards,
        })
    }

    /// List entries in an archive
    pub fn list(archive_path: &Path) -> Result<Vec<ArchiveEntryInfo>, CoreError> {
        let format = Self::detect_format(archive_path)?;
        let mut list = Vec::new();

        match format {
            ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
                for i in 0..zip.len() {
                    let entry = zip.by_index(i)?;
                    list.push(ArchiveEntryInfo {
                        name: entry.name().to_string(),
                        uncompressed_size: entry.size(),
                        compressed_size: Some(entry.compressed_size()),
                        is_dir: entry.is_dir(),
                        mode: entry.unix_mode(),
                    });
                }
            }
            ArchiveFormat::Tar | ArchiveFormat::TarGz | ArchiveFormat::TarZst => {
                let file = File::open(archive_path)?;
                let decompressed: Box<dyn Read> = match format {
                    ArchiveFormat::Tar => Box::new(BufReader::new(file)),
                    ArchiveFormat::TarGz => Box::new(GzDecoder::new(BufReader::new(file))),
                    ArchiveFormat::TarZst => Box::new(zstd::stream::Decoder::new(BufReader::new(file))?),
                    _ => unreachable!(),
                };

                let mut tar = tar::Archive::new(decompressed);
                for entry in tar.entries()? {
                    let e = entry?;
                    let name = e.path()?.to_string_lossy().to_string();
                    let is_dir = e.header().entry_type().is_dir();
                    list.push(ArchiveEntryInfo {
                        name,
                        uncompressed_size: e.size(),
                        compressed_size: None,
                        is_dir,
                        mode: e.header().mode().ok(),
                    });
                }
            }
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let reader = zur_core::ZurReader::open(file)
                    .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;

                for entry in reader.entries() {
                    let rel_path = reader.get_path(entry.entry_id).unwrap_or(&entry.name).to_string();
                    list.push(ArchiveEntryInfo {
                        name: rel_path,
                        uncompressed_size: entry.file_size,
                        compressed_size: None,
                        is_dir: entry.entry_type == 1,
                        mode: Some(entry.mode),
                    });
                }
            }
        }

        Ok(list)
    }

    /// Create an archive from a list of source paths
    pub fn create(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_parity(archive_path, sources, format, level, 0)
    }

    pub fn create_with_parity(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_parity_and_password(archive_path, sources, format, level, parity_percent, None)
    }

    pub fn create_with_parity_and_password(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
        password: Option<&str>,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_options(archive_path, sources, format, level, parity_percent, password, None, None, None)
    }

    pub fn create_with_options(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
        password: Option<&str>,
        governor: Option<&MemoryGovernor>,
        _io_config: Option<&IoEngineConfig>,
        sign_key: Option<&[u8; 32]>,
    ) -> Result<HashBundle, CoreError> {
        if let Some(gov) = governor {
            gov.check_rss_safety()
                .map_err(|e| CoreError::Corruption(format!("Memory governor safety ceiling exceeded: {}", e)))?;
        }

        let mut hash_tee = SimdMultiHashTee::new();

        match format {
            ArchiveFormat::Zip => {
                let file = File::create(archive_path)?;
                let mut zip = zip::ZipWriter::new(BufWriter::new(file));
                let options = zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
                    .compression_level(Some(level.clamp(0, 9) as i64));

                for src in sources {
                    if src.is_file() {
                        let file_name = src.file_name().unwrap().to_string_lossy();
                        zip.start_file(file_name, options)?;
                        let mut f = File::open(src)?;
                        std::io::copy(&mut f, &mut zip)?;
                    } else if src.is_dir() {
                        for entry in walk_dir(src)? {
                            let rel = entry.strip_prefix(src).unwrap();
                            let rel_str = rel.to_string_lossy();
                            if entry.is_file() {
                                zip.start_file(rel_str, options)?;
                                let mut f = File::open(&entry)?;
                                std::io::copy(&mut f, &mut zip)?;
                            }
                        }
                    }
                }
                zip.finish()?;
            }
            ArchiveFormat::TarGz => {
                let file = File::create(archive_path)?;
                let enc = GzEncoder::new(BufWriter::new(file), Compression::new(level.clamp(0, 9)));
                let mut tar = tar::Builder::new(enc);

                for src in sources {
                    if src.is_file() {
                        let name = src.file_name().unwrap();
                        tar.append_path_with_name(src, name)?;
                    } else if src.is_dir() {
                        tar.append_dir_all(src.file_name().unwrap(), src)?;
                    }
                }
                tar.finish()?;
            }
            ArchiveFormat::TarZst => {
                let file = File::create(archive_path)?;
                let enc = zstd::stream::Encoder::new(BufWriter::new(file), level.clamp(1, 22) as i32)?.auto_finish();
                let mut tar = tar::Builder::new(enc);

                for src in sources {
                    if src.is_file() {
                        let name = src.file_name().unwrap();
                        tar.append_path_with_name(src, name)?;
                    } else if src.is_dir() {
                        tar.append_dir_all(src.file_name().unwrap(), src)?;
                    }
                }
                tar.finish()?;
            }
            ArchiveFormat::Zur => {
                let file = File::create(archive_path)?;
                let mut writer = zur_core::ZurWriter::with_options(file, parity_percent, password)
                    .map_err(|e| CoreError::Corruption(format!("Failed to initialize ZurWriter: {}", e)))?;

                if let Some(key) = sign_key {
                    writer.set_signing_key(ed25519_dalek::SigningKey::from_bytes(key));
                }

                for src in sources {
                    if src.is_file() {
                        let name = src.file_name().unwrap().to_string_lossy();
                        let mut f = File::open(src)?;
                        let meta = src.metadata()?;
                        let mode = {
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::PermissionsExt;
                                meta.permissions().mode()
                            }
                            #[cfg(not(unix))]
                            {
                                0o644
                            }
                        };
                        writer.add_file(0, &name, mode, 0, &mut f)
                            .map_err(|e| CoreError::Corruption(e.to_string()))?;
                    } else if src.is_dir() {
                        writer.add_tree(src)
                            .map_err(|e| CoreError::Corruption(e.to_string()))?;
                    }
                }
                writer.finalize()
                    .map_err(|e| CoreError::Corruption(format!("Failed to finalize Zur archive: {}", e)))?;
            }
            _ => return Err(CoreError::UnsupportedFormat("Tar uncompressed creation not implemented".to_string())),
        }

        // Compute hash of the created archive
        let mut created = File::open(archive_path)?;
        let mut buf = [0u8; 65536];
        loop {
            let n = created.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash_tee.update(&buf[..n]);
        }

        Ok(hash_tee.finalize())
    }

    /// Verify cryptographic Ed25519 signatures embedded in a .zur archive
    pub fn verify_signature(
        archive_path: &Path,
        expected_pubkey: Option<&[u8; 32]>,
    ) -> Result<bool, CoreError> {
        let format = Self::detect_format(archive_path)?;
        if format != ArchiveFormat::Zur {
            return Err(CoreError::UnsupportedFormat(
                "Signatures are currently supported on .zur container archives".to_string(),
            ));
        }

        let file = File::open(archive_path)?;
        let mut reader = zur_core::ZurReader::open(file)
            .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;

        let signatures = reader.read_signatures()
            .map_err(|e| CoreError::Corruption(format!("Failed to read signatures: {}", e)))?;

        if signatures.is_empty() {
            return Ok(false);
        }

        if let Some(expected) = expected_pubkey {
            let matched = signatures.iter().any(|s| &s.key_id == expected);
            if !matched {
                return Ok(false);
            }
        }

        reader.verify_signatures()
            .map_err(|e| CoreError::Corruption(format!("Signature verification error: {}", e)))
    }

    /// Verify an archive against a Git tree/commit (Supply chain verification)
    /// Discovers untracked or injected files (e.g., CVE-2024-3094 xz backdoor detection)
    pub fn verify_against_git(
        archive_path: &Path,
        git_commit: &str,
        repo_dir: &Path,
    ) -> Result<GitVerificationReport, CoreError> {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(repo_dir)
            .args(["ls-tree", "-r", "--name-only", git_commit])
            .output()?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(CoreError::Policy(PolicyError::IllegalCharacter(format!(
                "Git command failed: {}", err.trim()
            ))));
        }

        let git_files: std::collections::BTreeSet<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();

        let archive_entries = Self::list(archive_path)?;
        let mut raw_archive_files: Vec<String> = Vec::new();
        for entry in archive_entries {
            if !entry.is_dir {
                raw_archive_files.push(entry.name);
            }
        }

        let detected_prefix = Self::detect_common_prefix(&raw_archive_files);
        let normalized_archive_files: std::collections::BTreeSet<String> = raw_archive_files
            .iter()
            .map(|k| {
                if let Some(ref prefix) = detected_prefix {
                    k.strip_prefix(prefix).unwrap_or(k).to_string()
                } else {
                    k.clone()
                }
            })
            .collect();

        let mut injected_files = Vec::new();
        let mut matching_files = Vec::new();
        let mut missing_files = Vec::new();

        for file in &normalized_archive_files {
            if git_files.contains(file) {
                matching_files.push(file.clone());
            } else {
                injected_files.push(file.clone());
            }
        }

        for file in &git_files {
            if !normalized_archive_files.contains(file) {
                missing_files.push(file.clone());
            }
        }

        let is_authentic = injected_files.is_empty();

        Ok(GitVerificationReport {
            git_ref: git_commit.to_string(),
            archive_file_count: normalized_archive_files.len(),
            git_file_count: git_files.len(),
            matching_files,
            injected_files,
            missing_files,
            is_authentic,
        })
    }

    fn detect_common_prefix(paths: &[String]) -> Option<String> {
        if paths.is_empty() {
            return None;
        }
        let first = &paths[0];
        let top_dir = first.split('/').next()?;
        let candidate = format!("{}/", top_dir);
        if paths.iter().all(|p| p.starts_with(&candidate)) {
            Some(candidate)
        } else {
            None
        }
    }

    /// Package an archive into a self-extracting POSIX executable (SFX)
    pub fn create_sfx(archive_path: &Path, sfx_out_path: &Path) -> Result<(), CoreError> {
        let mut archive_bytes = Vec::new();
        let mut f = File::open(archive_path)?;
        f.read_to_end(&mut archive_bytes)?;

        let sfx_script = b"#!/bin/sh\n# URU Self-Extracting Archive (SFX)\nTARGET_DIR=\"${1:-.}\"\nmkdir -p \"$TARGET_DIR\"\nPAYLOAD_LINE=$(awk '/^__URU_SFX_PAYLOAD_BELOW__/ {print NR + 1; exit 0; }' \"$0\")\nif command -v uru >/dev/null 2>&1; then\n    tail -n +\"$PAYLOAD_LINE\" \"$0\" | uru x - -o \"$TARGET_DIR\"\nelif command -v python3 >/dev/null 2>&1; then\n    TMP_ZUR=\"/tmp/uru_sfx_$$.zur\"\n    tail -n +\"$PAYLOAD_LINE\" \"$0\" > \"$TMP_ZUR\"\n    python3 -c \"import uru; uru.extract('$TMP_ZUR', '$TARGET_DIR')\" 2>/dev/null || tar -xf \"$TMP_ZUR\" -C \"$TARGET_DIR\" 2>/dev/null\n    rm -f \"$TMP_ZUR\"\nelse\n    tail -n +\"$PAYLOAD_LINE\" \"$0\" | tar -xf - -C \"$TARGET_DIR\" 2>/dev/null || echo \"Please install URU or bsdtar to unpack.\"\nfi\nexit 0\n__URU_SFX_PAYLOAD_BELOW__\n";

        let mut out = File::create(sfx_out_path)?;
        out.write_all(sfx_script)?;
        out.write_all(&archive_bytes)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o755);
            let _ = std::fs::set_permissions(sfx_out_path, perms);
        }

        Ok(())
    }
}

fn walk_dir(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                files.extend(walk_dir(&path)?);
            } else {
                files.push(path);
            }
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zip_create_and_extract_roundtrip() {
        let temp_dir = std::env::temp_dir().join("uru_test_roundtrip");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let src_file = temp_dir.join("sample.txt");
        std::fs::write(&src_file, b"Hello URU systems archiver!").unwrap();

        let archive_path = temp_dir.join("test.zip");
        let hash = UruEngine::create(
            &archive_path,
            &[src_file.clone()],
            ArchiveFormat::Zip,
            6,
        ).unwrap();
        assert_eq!(hash.blake3.len(), 64);

        // List
        let list = UruEngine::list(&archive_path).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "sample.txt");

        // Extract
        let extract_dir = temp_dir.join("extracted");
        let report = UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();
        assert_eq!(report.files_extracted, 1);
        assert_eq!(std::fs::read(extract_dir.join("sample.txt")).unwrap(), b"Hello URU systems archiver!");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
