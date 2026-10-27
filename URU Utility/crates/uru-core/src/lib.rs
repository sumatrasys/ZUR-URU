// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::{self, File};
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
pub use zur_core;
pub use zur_core::{AppIdentityRecord, Ed25519Keypair};
pub use uru_pronom;

pub mod seal;
pub use seal::{RepairReport, SealReport, UruSealer};

pub mod cockpit;
pub use cockpit::{calculate_shannon_entropy, render_entropy_blocks, run_cockpit_server};

/// ANSI-colored authentic ASCII/text art representation of the official URU ship logo
pub fn get_uru_cli_banner() -> &'static str {
    "\x1b[36m                 ▲\x1b[0m\n\
     \x1b[36m                /│\x1b[0m\n\
     \x1b[36m        ▲      / │  ▲\x1b[0m\n\
     \x1b[36m       /│\x1b[33m     /  │\x1b[36m /│\x1b[0m\n\
     \x1b[36m      / │\x1b[33m    /   │\x1b[36m/ │\x1b[0m\n\
     \x1b[36m     /  │\x1b[33m   /    /\x1b[36m  │\x1b[0m\n\
     \x1b[36m    /___│\x1b[33m  /____/\x1b[36m___│\x1b[0m\n\
     \x1b[33m    ───────┴────┴───┴──────┐\x1b[0m\n\
     \x1b[33m      ■ ■  ■ ■ ■ ■ ■       │\x1b[0m\n\
     \x1b[33m      ■ ■ ■ ■ ■ ■ ■ ■ ─────┘\x1b[0m\n\
     \x1b[33m      └────────────────────┘\x1b[0m\n\
     \x1b[1;36m         █   █  ████   █   █\x1b[0m\n\
     \x1b[1;36m         █   █  █   █  █   █\x1b[0m\n\
     \x1b[1;36m         █   █  ████   █   █\x1b[0m\n\
     \x1b[1;36m         █   █  █  █   █   █\x1b[0m\n\
     \x1b[1;36m          ███   █   █   ███ \x1b[0m\n"
}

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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArchiveEntryInfo {
    pub name: String,
    pub uncompressed_size: u64,
    pub compressed_size: Option<u64>,
    pub is_dir: bool,
    pub mode: Option<u32>,
    pub attributes: Vec<(String, String)>,
    #[serde(default)]
    pub puid: Option<String>,
    #[serde(default)]
    pub format_name: Option<String>,
    #[serde(default)]
    pub risk_level: Option<String>,
    #[serde(default)]
    pub is_cloaked: bool,
    #[serde(default)]
    pub is_polyglot: bool,
    #[serde(default)]
    pub compliance_notice: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArchiveIntelligenceReport {
    pub archive_path: String,
    pub total_files: usize,
    pub total_uncompressed_bytes: u64,
    pub preservation: uru_pronom::PreservationReport,
    pub compliance: uru_pronom::ComplianceReport,
    pub entries: Vec<ArchiveEntryInfo>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ExtractionReport {
    pub files_extracted: usize,
    pub bytes_extracted: u64,
    pub hashes: HashBundle,
    pub skipped_hazards: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GitVerificationReport {
    pub git_ref: String,
    pub archive_file_count: usize,
    pub git_file_count: usize,
    pub matching_files: Vec<String>,
    pub injected_files: Vec<String>,
    pub missing_files: Vec<String>,
    pub is_authentic: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArchiveEntryPreview {
    pub name: String,
    pub size: u64,
    pub puid: Option<String>,
    pub format_name: Option<String>,
    pub mime_type: Option<String>,
    pub risk_level: Option<String>,
    pub is_cloaked: bool,
    pub is_text: bool,
    pub is_image: bool,
    pub is_truncated: bool,
    pub data_base64: String,
    pub text_content: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModifiedEntryDiff {
    pub name: String,
    pub size_a: u64,
    pub size_b: u64,
    pub size_delta: i64,
    pub puid_a: Option<String>,
    pub puid_b: Option<String>,
    pub is_format_migration: bool,
    pub migration_note: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArchiveDiffReport {
    pub archive_a: String,
    pub archive_b: String,
    pub total_files_a: usize,
    pub total_files_b: usize,
    pub added_entries: Vec<ArchiveEntryInfo>,
    pub removed_entries: Vec<ArchiveEntryInfo>,
    pub modified_entries: Vec<ModifiedEntryDiff>,
    pub unchanged_entries_count: usize,
    pub total_bytes_a: u64,
    pub total_bytes_b: u64,
    pub net_byte_delta: i64,
    pub content_similarity_percentage: f64,
}

fn get_pe_overlay_offset(data: &[u8]) -> Option<usize> {
    if data.len() < 0x40 || &data[0..2] != b"MZ" {
        return None;
    }
    let e_lfanew = u32::from_le_bytes(data[0x3c..0x40].try_into().ok()?) as usize;
    if data.len() < e_lfanew + 24 || &data[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return None;
    }
    let num_sections = u16::from_le_bytes(data[e_lfanew + 6..e_lfanew + 8].try_into().ok()?) as usize;
    let opt_hdr_size = u16::from_le_bytes(data[e_lfanew + 20..e_lfanew + 22].try_into().ok()?) as usize;
    let sec_offset = e_lfanew + 24 + opt_hdr_size;

    let mut max_end = 0usize;
    for i in 0..num_sections {
        let sec = sec_offset + i * 40;
        if data.len() < sec + 24 {
            return None;
        }
        let raw_size = u32::from_le_bytes(data[sec + 16..sec + 20].try_into().ok()?) as usize;
        let raw_ptr = u32::from_le_bytes(data[sec + 20..sec + 24].try_into().ok()?) as usize;
        let sec_end = raw_ptr.saturating_add(raw_size);
        if sec_end > max_end {
            max_end = sec_end;
        }
    }
    if max_end > 0 && max_end < data.len() {
        Some(max_end)
    } else {
        None
    }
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
        if name.ends_with(".exe") {
            if let Ok(mut f) = File::open(path) {
                let mut data = Vec::new();
                if f.read_to_end(&mut data).is_ok() {
                    let overlay_start = get_pe_overlay_offset(&data).unwrap_or(0);
                    let overlay = &data[overlay_start..];
                    let zur_marker = b"\x89ZUR\r\n\x1a\n";
                    let zip_marker = b"PK\x03\x04";
                    if overlay.starts_with(zur_marker) {
                        return Ok(ArchiveFormat::Zur);
                    }
                    if overlay.starts_with(zip_marker) {
                        return Ok(ArchiveFormat::Zip);
                    }
                    if overlay.windows(zur_marker.len()).any(|w| w == zur_marker) {
                        return Ok(ArchiveFormat::Zur);
                    }
                    if overlay.windows(zip_marker.len()).any(|w| w == zip_marker) {
                        return Ok(ArchiveFormat::Zip);
                    }
                }
            }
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
                // Phase 1: stream the raw archive bytes once to feed the hash tee
                // and collect safe item metadata — avoids full-file heap allocation.
                struct SafeZipItem {
                    index: usize,
                    target_path: PathBuf,
                    mode: Option<u32>,
                }

                let mut valid_files: Vec<SafeZipItem> = Vec::new();

                {
                    let file = File::open(archive_path)?;
                    let mut reader = BufReader::new(file);
                    let mut chunk = [0u8; 65536];
                    loop {
                        let n = reader.read(&mut chunk)?;
                        if n == 0 { break; }
                        hash_tee.update(&chunk[..n]);
                    }
                }

                // Phase 2: re-open for ZIP metadata scan (no extra heap buffer)
                let file2 = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file2))?;

                for i in 0..zip.len() {
                    let entry = zip.by_index(i)?;
                    let raw_name = entry.name().to_string();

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

                // Phase 3: parallel extraction by re-opening the archive file per Rayon thread
                use rayon::prelude::*;
                let arc_path_ref = archive_path;
                let num_threads = rayon::current_num_threads();
                let chunk_size = (valid_files.len() / num_threads).max(1);

                let par_results: Result<Vec<(usize, u64)>, std::io::Error> = valid_files
                    .par_chunks(chunk_size)
                    .map(|chunk| {
                        let f = File::open(arc_path_ref)?;
                        let mut local_zip = zip::ZipArchive::new(BufReader::new(f))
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

                    if policy.quarantine_cloaked_files {
                        let is_cloaked = entry.attributes.iter().any(|(k, v)| k == "security.cloaked" && v == b"true");
                        if is_cloaked {
                            warn!("Blocked cloaked executable hazard '{}'", rel_path);
                            skipped_hazards.push(format!("{}: Blocked cloaked executable masquerading as document", rel_path));
                            continue;
                        }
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
                    let name = entry.name().to_string();
                    let is_dir = entry.is_dir();
                    let (puid, format_name, risk_level, is_cloaked) = if !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(&[], None, entry.size(), Some(&name));
                        (Some(id_res.puid), Some(id_res.format_name), Some(format!("{:?}", id_res.risk_level)), id_res.is_cloaked)
                    } else {
                        (None, None, None, false)
                    };
                    list.push(ArchiveEntryInfo {
                        name,
                        uncompressed_size: entry.size(),
                        compressed_size: Some(entry.compressed_size()),
                        is_dir,
                        mode: entry.unix_mode(),
                        attributes: Vec::new(),
                        puid,
                        format_name,
                        risk_level,
                        is_cloaked,
                        is_polyglot: false,
                        compliance_notice: None,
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
                    let (puid, format_name, risk_level, is_cloaked) = if !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(&[], None, e.size(), Some(&name));
                        (Some(id_res.puid), Some(id_res.format_name), Some(format!("{:?}", id_res.risk_level)), id_res.is_cloaked)
                    } else {
                        (None, None, None, false)
                    };
                    list.push(ArchiveEntryInfo {
                        name,
                        uncompressed_size: e.size(),
                        compressed_size: None,
                        is_dir,
                        mode: e.header().mode().ok(),
                        attributes: Vec::new(),
                        puid,
                        format_name,
                        risk_level,
                        is_cloaked,
                        is_polyglot: false,
                        compliance_notice: None,
                    });
                }
            }
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let reader = zur_core::ZurReader::open(file)
                    .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;

                for entry in reader.entries() {
                    let rel_path = reader.get_path(entry.entry_id).unwrap_or(&entry.name).to_string();
                    let is_dir = entry.entry_type == 1;
                    let mut puid = None;
                    let mut format_name = None;
                    let mut risk_level = None;
                    let mut is_cloaked = false;
                    let mut compliance_notice = None;

                    let attrs: Vec<(String, String)> = entry.attributes.iter().map(|(k, v)| {
                        let val_str = String::from_utf8(v.clone()).unwrap_or_else(|_| format!("<{} bytes>", v.len()));
                        if k == "pronom.puid" { puid = Some(val_str.clone()); }
                        else if k == "pronom.name" { format_name = Some(val_str.clone()); }
                        else if k == "pronom.risk" { risk_level = Some(val_str.clone()); }
                        else if k == "security.cloaked" { is_cloaked = val_str == "true"; }
                        else if k == "compliance.tags" { compliance_notice = Some(val_str.clone()); }
                        (k.clone(), val_str)
                    }).collect();

                    if puid.is_none() && !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(&[], None, entry.file_size, Some(&rel_path));
                        puid = Some(id_res.puid);
                        format_name = Some(id_res.format_name);
                        risk_level = Some(format!("{:?}", id_res.risk_level));
                        is_cloaked = id_res.is_cloaked;
                    }

                    list.push(ArchiveEntryInfo {
                        name: rel_path,
                        uncompressed_size: entry.file_size,
                        compressed_size: None,
                        is_dir,
                        mode: Some(entry.mode),
                        attributes: attrs,
                        puid,
                        format_name,
                        risk_level,
                        is_cloaked,
                        is_polyglot: false,
                        compliance_notice,
                    });
                }
            }
        }

        Ok(list)
    }

    /// Read container brand identity if the archive is a ZUR container
    pub fn read_app_identity(archive_path: &Path) -> Result<Option<zur_core::AppIdentityRecord>, CoreError> {
        let fmt = Self::detect_format(archive_path)?;
        if fmt == ArchiveFormat::Zur {
            let file = File::open(archive_path)?;
            let reader = zur_core::ZurReader::open(file)
                .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;
            Ok(reader.app_identity().cloned())
        } else {
            Ok(None)
        }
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
        io_config: Option<&IoEngineConfig>,
        sign_key: Option<&[u8; 32]>,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_brand(
            archive_path,
            sources,
            format,
            level,
            parity_percent,
            password,
            governor,
            io_config,
            sign_key,
            None,
        )
    }

    pub fn create_with_brand(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
        password: Option<&str>,
        governor: Option<&MemoryGovernor>,
        _io_config: Option<&IoEngineConfig>,
        sign_key: Option<&[u8; 32]>,
        app_identity: Option<zur_core::AppIdentityRecord>,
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
                let mut writer = zur_core::ZurWriter::with_full_options(file, parity_percent, password, app_identity)
                    .map_err(|e| CoreError::Corruption(format!("Failed to initialize ZurWriter: {}", e)))?;

                // Map level to optimal Zstd level and solid block size for superior archival ratio
                let (zstd_level, block_size_mb) = match level {
                    0 => (0, 16),
                    1 => (3, 16),       // Level 1 (Fastest): Zstd 3, 16 MB macro-block
                    2..=3 => (9, 32),   // Level 2..3 (Balanced Default): Zstd 9, 32 MB macro-block
                    4..=6 => (16, 64),  // Level 4..6 (Normal Archival): Zstd 16, 64 MB macro-block
                    7..=12 => (19, 64), // Level 7..12 (Maximum): Zstd 19, 64 MB macro-block
                    _ => (22, 128),     // Level 13..22 (Ultra / Extreme): Zstd 22, 128 MB macro-block
                };
                writer.set_solid_block_size(block_size_mb * 1024 * 1024);
                writer.set_compression_level(zstd_level);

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
                        let pronom_info = uru_pronom::PronomMatcher::identify_file(src).unwrap_or_default();
                        let mut attrs = vec![
                            ("pronom.puid".to_string(), pronom_info.puid.into_bytes()),
                            ("pronom.name".to_string(), pronom_info.format_name.into_bytes()),
                            ("pronom.risk".to_string(), format!("{:?}", pronom_info.risk_level).into_bytes()),
                            ("security.cloaked".to_string(), pronom_info.is_cloaked.to_string().into_bytes()),
                        ];
                        if !pronom_info.compliance_tags.is_empty() {
                            let tags_str = pronom_info.compliance_tags.iter().map(|t| format!("{:?}", t)).collect::<Vec<_>>().join(",");
                            attrs.push(("compliance.tags".to_string(), tags_str.into_bytes()));
                        }
                        writer.add_file_with_attributes(0, &name, mode, 0, &mut f, attrs)
                            .map_err(|e| CoreError::Corruption(e.to_string()))?;
                    } else if src.is_dir() {
                        Self::add_dir_pronom(&mut writer, src, 0)?;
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

    /// Convert an existing archive (.zur or .zip) into a standalone self-extracting executable (.exe)
    pub fn convert_to_sfx(archive_path: &Path, sfx_output_path: &Path) -> Result<u64, CoreError> {
        if !archive_path.exists() {
            return Err(CoreError::NotFound(archive_path.display().to_string()));
        }

        const SFX_STUB: &[u8] = include_bytes!("../assets/uru-sfx.exe");

        let mut archive_file = File::open(archive_path)?;
        let mut archive_data = Vec::new();
        archive_file.read_to_end(&mut archive_data)?;

        if let Some(parent) = sfx_output_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let mut sfx_file = File::create(sfx_output_path)?;
        sfx_file.write_all(SFX_STUB)?;
        sfx_file.write_all(&archive_data)?;
        sfx_file.flush()?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(metadata) = fs::metadata(sfx_output_path) {
                let mut perms = metadata.permissions();
                perms.set_mode(0o755);
                let _ = fs::set_permissions(sfx_output_path, perms);
            }
        }

        let total_size = SFX_STUB.len() as u64 + archive_data.len() as u64;
        Ok(total_size)
    }

    /// Create an archive from sources and directly pack it as a self-extracting executable (.exe)
    pub fn create_sfx(
        sfx_output_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
    ) -> Result<HashBundle, CoreError> {
        let temp_archive = sfx_output_path.with_extension(match format {
            ArchiveFormat::Zur => "zur.tmp",
            _ => "zip.tmp",
        });

        let hash_bundle = Self::create(&temp_archive, sources, format, level)?;
        Self::convert_to_sfx(&temp_archive, sfx_output_path)?;
        let _ = fs::remove_file(&temp_archive);
        Ok(hash_bundle)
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
    pub fn create_posix_sfx(archive_path: &Path, sfx_out_path: &Path) -> Result<(), CoreError> {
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

    fn add_dir_pronom<W: Write + std::io::Seek>(
        writer: &mut zur_core::ZurWriter<W>,
        dir: &Path,
        parent_id: u64,
    ) -> Result<(), CoreError> {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let dir_id = writer
            .add_directory(parent_id, &name, 0o755, 0)
            .map_err(|e| CoreError::Corruption(e.to_string()))?;

        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                Self::add_dir_pronom(writer, &path, dir_id)?;
            } else if path.is_file() {
                let file_name = path.file_name().unwrap().to_string_lossy();
                let mut f = File::open(&path)?;
                let meta = path.metadata()?;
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
                let pronom_info = uru_pronom::PronomMatcher::identify_file(&path).unwrap_or_default();
                let mut attrs = vec![
                    ("pronom.puid".to_string(), pronom_info.puid.into_bytes()),
                    ("pronom.name".to_string(), pronom_info.format_name.into_bytes()),
                    ("pronom.risk".to_string(), format!("{:?}", pronom_info.risk_level).into_bytes()),
                    ("security.cloaked".to_string(), pronom_info.is_cloaked.to_string().into_bytes()),
                ];
                if !pronom_info.compliance_tags.is_empty() {
                    let tags_str = pronom_info.compliance_tags.iter().map(|t| format!("{:?}", t)).collect::<Vec<_>>().join(",");
                    attrs.push(("compliance.tags".to_string(), tags_str.into_bytes()));
                }
                writer
                    .add_file_with_attributes(dir_id, &file_name, mode, 0, &mut f, attrs)
                    .map_err(|e| CoreError::Corruption(e.to_string()))?;
            }
        }
        Ok(())
    }

    /// Audit archive using PRONOM technical registry: calculates digital preservation health score
    /// and flags regulatory compliance concerns (HIPAA, PII, Litigation Hold, Cloaked Files).
    pub fn audit_archive(archive_path: &Path) -> Result<ArchiveIntelligenceReport, CoreError> {
        let entries = Self::list(archive_path)?;
        let total_files = entries.iter().filter(|e| !e.is_dir).count();
        let total_uncompressed_bytes: u64 = entries.iter().filter(|e| !e.is_dir).map(|e| e.uncompressed_size).sum();

        let mut pronom_items = Vec::new();
        for entry in &entries {
            if entry.is_dir { continue; }
            let mut id_res = uru_pronom::PronomMatcher::identify_buffers(&[], None, entry.uncompressed_size, Some(&entry.name));
            if let Some(ref p) = entry.puid {
                id_res.puid = p.clone();
            }
            if let Some(ref f) = entry.format_name {
                id_res.format_name = f.clone();
            }
            if entry.is_cloaked {
                id_res.is_cloaked = true;
                id_res.risk_level = uru_pronom::RiskLevel::Critical;
            }
            pronom_items.push((entry.name.clone(), id_res));
        }

        let pres_report = uru_pronom::PreservationAuditor::audit(pronom_items.iter().map(|(n, r)| (n.as_str(), r)));
        let comp_report = uru_pronom::ComplianceAuditor::audit(pronom_items.iter().map(|(n, r)| (n.as_str(), r)));

        Ok(ArchiveIntelligenceReport {
            archive_path: archive_path.display().to_string(),
            total_files,
            total_uncompressed_bytes,
            preservation: pres_report,
            compliance: comp_report,
            entries,
        })
    }

    /// Forensic carving: scans damaged or corrupted archives with missing/destroyed indexes
    /// and salvages recognized files based on PRONOM binary signatures.
    pub fn salvage_corrupt_archive(archive_path: &Path, salvage_dest: &Path) -> Result<Vec<uru_pronom::CarvedFile>, CoreError> {
        let mut f = File::open(archive_path)?;
        let mut raw_data = Vec::new();
        f.read_to_end(&mut raw_data)?;

        let carved_files = uru_pronom::ForensicCarver::carve_stream(&raw_data, 0);
        std::fs::create_dir_all(salvage_dest)?;

        for file in &carved_files {
            let cat_dir = salvage_dest.join(format!("{:?}", file.category));
            let _ = std::fs::create_dir_all(&cat_dir);
            let out_file_path = cat_dir.join(&file.suggested_filename);
            let start = file.offset as usize;
            let end = (start + file.length as usize).min(raw_data.len());
            if start < raw_data.len() && start < end {
                let _ = std::fs::write(&out_file_path, &raw_data[start..end]);
            }
        }

        Ok(carved_files)
    }

    /// Read raw entry bytes directly into memory with an optional maximum byte cap
    pub fn read_entry_bytes(
        archive_path: &Path,
        entry_name: &str,
        max_bytes: usize,
    ) -> Result<Vec<u8>, CoreError> {
        let format = Self::detect_format(archive_path)?;
        let norm_target = entry_name.replace('\\', "/").trim_start_matches('/').to_string();

        match format {
            ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
                for i in 0..zip.len() {
                    let mut entry = zip.by_index(i)?;
                    let name = entry.name().replace('\\', "/").trim_start_matches('/').to_string();
                    if name == norm_target {
                        if entry.is_dir() {
                            return Err(CoreError::Io(std::io::Error::new(
                                std::io::ErrorKind::Other,
                                "Entry is a directory",
                            )));
                        }
                        let mut buf = Vec::new();
                        let mut take = (&mut entry).take(max_bytes as u64);
                        take.read_to_end(&mut buf)?;
                        return Ok(buf);
                    }
                }
                Err(CoreError::NotFound(format!("Entry '{}' not found in ZIP", entry_name)))
            }
            ArchiveFormat::Tar | ArchiveFormat::TarGz | ArchiveFormat::TarZst => {
                let file = File::open(archive_path)?;
                let decompressed: Box<dyn Read> = match format {
                    ArchiveFormat::Tar => Box::new(BufReader::new(file)),
                    ArchiveFormat::TarGz => Box::new(flate2::read::GzDecoder::new(BufReader::new(file))),
                    ArchiveFormat::TarZst => Box::new(zstd::stream::Decoder::new(BufReader::new(file))?),
                    _ => unreachable!(),
                };
                let mut tar = tar::Archive::new(decompressed);
                for entry_res in tar.entries()? {
                    let mut entry = entry_res?;
                    let name = entry.path()?.to_string_lossy().replace('\\', "/").trim_start_matches('/').to_string();
                    if name == norm_target {
                        if entry.header().entry_type().is_dir() {
                            return Err(CoreError::Io(std::io::Error::new(
                                std::io::ErrorKind::Other,
                                "Entry is a directory",
                            )));
                        }
                        let mut buf = Vec::new();
                        let mut take = (&mut entry).take(max_bytes as u64);
                        take.read_to_end(&mut buf)?;
                        return Ok(buf);
                    }
                }
                Err(CoreError::NotFound(format!("Entry '{}' not found in TAR", entry_name)))
            }
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let mut reader = zur_core::ZurReader::open(file)
                    .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;
                let entries = reader.entries().to_vec();
                for entry in &entries {
                    if let Some(path) = reader.get_path(entry.entry_id) {
                        let name = path.replace('\\', "/").trim_start_matches('/').to_string();
                        if name == norm_target {
                            if entry.entry_type == 1 {
                                return Err(CoreError::Io(std::io::Error::new(
                                    std::io::ErrorKind::Other,
                                    "Entry is a directory",
                                )));
                            }
                            let mut buf = Vec::new();
                            reader.read_entry(entry, &mut buf)
                                .map_err(|e| CoreError::Corruption(format!("Failed to read entry: {}", e)))?;
                            if buf.len() > max_bytes {
                                buf.truncate(max_bytes);
                            }
                            return Ok(buf);
                        }
                    }
                }
                Err(CoreError::NotFound(format!("Entry '{}' not found in ZUR", entry_name)))
            }
        }
    }

    /// Generate rich in-archive preview metadata, thumbnail base64 data, and decoded text
    pub fn get_entry_preview(
        archive_path: &Path,
        entry_name: &str,
        max_bytes: usize,
    ) -> Result<ArchiveEntryPreview, CoreError> {
        let bytes = Self::read_entry_bytes(archive_path, entry_name, max_bytes)?;
        let is_truncated = bytes.len() >= max_bytes;

        let bof = if bytes.len() > 8192 { &bytes[..8192] } else { &bytes[..] };
        let eof = if bytes.len() > 8192 { &bytes[bytes.len() - 8192..] } else { &bytes[..] };
        let id_res = uru_pronom::PronomMatcher::identify_buffers(bof, Some(eof), bytes.len() as u64, Some(entry_name));

        let ext = Path::new(entry_name)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let is_image = id_res.mime_type.starts_with("image/")
            || matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "svg");

        let text_extensions = [
            "txt", "md", "markdown", "json", "xml", "html", "htm", "css", "js", "jsx",
            "ts", "tsx", "rs", "cs", "c", "cpp", "h", "hpp", "py", "sh", "bat", "cmd",
            "ps1", "toml", "yaml", "yml", "ini", "cfg", "conf", "log", "csv", "tsv", "sql",
        ];

        let mut is_text = id_res.mime_type.starts_with("text/") || text_extensions.contains(&ext.as_str());
        let mut text_content = None;

        if let Ok(valid_str) = std::str::from_utf8(&bytes) {
            let null_count = bytes.iter().filter(|&&b| b == 0).count();
            if null_count == 0 {
                is_text = true;
                text_content = Some(valid_str.to_string());
            }
        }

        let data_base64 = base64_encode(&bytes);

        Ok(ArchiveEntryPreview {
            name: entry_name.to_string(),
            size: bytes.len() as u64,
            puid: Some(id_res.puid),
            format_name: Some(id_res.format_name),
            mime_type: Some(id_res.mime_type),
            risk_level: Some(format!("{:?}", id_res.risk_level)),
            is_cloaked: id_res.is_cloaked,
            is_text,
            is_image,
            is_truncated,
            data_base64,
            text_content,
        })
    }

    /// Semantic diff and delta comparison between two archive packages
    pub fn diff_archives(archive_a: &Path, archive_b: &Path) -> Result<ArchiveDiffReport, CoreError> {
        let entries_a = Self::list(archive_a)?;
        let entries_b = Self::list(archive_b)?;

        let mut map_a = std::collections::BTreeMap::new();
        for e in &entries_a {
            if !e.is_dir {
                let norm = e.name.replace('\\', "/").trim_start_matches('/').to_string();
                map_a.insert(norm, e.clone());
            }
        }

        let mut map_b = std::collections::BTreeMap::new();
        for e in &entries_b {
            if !e.is_dir {
                let norm = e.name.replace('\\', "/").trim_start_matches('/').to_string();
                map_b.insert(norm, e.clone());
            }
        }

        let mut added_entries = Vec::new();
        let mut removed_entries = Vec::new();
        let mut modified_entries = Vec::new();
        let mut unchanged_count = 0usize;
        let mut unchanged_bytes = 0u64;

        let total_bytes_a: u64 = map_a.values().map(|e| e.uncompressed_size).sum();
        let total_bytes_b: u64 = map_b.values().map(|e| e.uncompressed_size).sum();

        for (name, entry_b) in &map_b {
            if let Some(entry_a) = map_a.get(name) {
                let same_size = entry_a.uncompressed_size == entry_b.uncompressed_size;
                let same_mode = entry_a.mode == entry_b.mode;
                let same_puid = entry_a.puid == entry_b.puid;

                if same_size && same_mode && same_puid {
                    unchanged_count += 1;
                    unchanged_bytes += entry_b.uncompressed_size;
                } else {
                    let is_migration = entry_a.puid.is_some()
                        && entry_b.puid.is_some()
                        && entry_a.puid != entry_b.puid;

                    let migration_note = if is_migration {
                        Some(format!(
                            "Format migrated from {} ({}) to {} ({})",
                            entry_a.format_name.as_deref().unwrap_or("Unknown"),
                            entry_a.puid.as_deref().unwrap_or("?"),
                            entry_b.format_name.as_deref().unwrap_or("Unknown"),
                            entry_b.puid.as_deref().unwrap_or("?")
                        ))
                    } else {
                        None
                    };

                    modified_entries.push(ModifiedEntryDiff {
                        name: name.clone(),
                        size_a: entry_a.uncompressed_size,
                        size_b: entry_b.uncompressed_size,
                        size_delta: entry_b.uncompressed_size as i64 - entry_a.uncompressed_size as i64,
                        puid_a: entry_a.puid.clone(),
                        puid_b: entry_b.puid.clone(),
                        is_format_migration: is_migration,
                        migration_note,
                    });
                }
            } else {
                added_entries.push(entry_b.clone());
            }
        }

        for (name, entry_a) in &map_a {
            if !map_b.contains_key(name) {
                removed_entries.push(entry_a.clone());
            }
        }

        let net_byte_delta = total_bytes_b as i64 - total_bytes_a as i64;
        let content_similarity_percentage = if total_bytes_b > 0 {
            (unchanged_bytes as f64 / total_bytes_b as f64 * 100.0).clamp(0.0, 100.0)
        } else if total_bytes_a == 0 {
            100.0
        } else {
            0.0
        };

        Ok(ArchiveDiffReport {
            archive_a: archive_a.display().to_string(),
            archive_b: archive_b.display().to_string(),
            total_files_a: map_a.len(),
            total_files_b: map_b.len(),
            added_entries,
            removed_entries,
            modified_entries,
            unchanged_entries_count: unchanged_count,
            total_bytes_a,
            total_bytes_b,
            net_byte_delta,
            content_similarity_percentage,
        })
    }
}

fn base64_encode(bytes: &[u8]) -> String {
    const CHARSET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };
        out.push(CHARSET[(b0 >> 2) as usize] as char);
        out.push(CHARSET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(CHARSET[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(CHARSET[(b2 & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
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
    // Sort for deterministic, reproducible archive byte order across OS/filesystems
    files.sort();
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

    #[test]
    fn test_sfx_convert_and_detect_roundtrip() {
        let temp_dir = std::env::temp_dir().join("uru_test_sfx_roundtrip");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let src_file = temp_dir.join("readme.md");
        std::fs::write(&src_file, b"# Standalone SFX payload test").unwrap();

        let archive_path = temp_dir.join("archive.zip");
        UruEngine::create(
            &archive_path,
            &[src_file.clone()],
            ArchiveFormat::Zip,
            6,
        ).unwrap();

        let sfx_path = temp_dir.join("installer.exe");
        let total_size = UruEngine::convert_to_sfx(&archive_path, &sfx_path).unwrap();
        assert!(total_size > 0);
        assert!(sfx_path.exists());

        // Verify that the file starts with the PE DOS stub magic "MZ"
        let mut sfx_bytes = vec![0u8; 2];
        let mut f = File::open(&sfx_path).unwrap();
        f.read_exact(&mut sfx_bytes).unwrap();
        assert_eq!(&sfx_bytes, b"MZ");

        // Verify format detection recognizes embedded ZIP payload
        let detected = UruEngine::detect_format(&sfx_path).unwrap();
        assert_eq!(detected, ArchiveFormat::Zip);

        // Also verify ZUR format conversion and detection
        let zur_archive_path = temp_dir.join("archive.zur");
        UruEngine::create(
            &zur_archive_path,
            &[src_file],
            ArchiveFormat::Zur,
            3,
        ).unwrap();

        let zur_sfx_path = temp_dir.join("installer_zur.exe");
        let zur_total_size = UruEngine::convert_to_sfx(&zur_archive_path, &zur_sfx_path).unwrap();
        assert!(zur_total_size > 0);
        assert!(zur_sfx_path.exists());

        let detected_zur = UruEngine::detect_format(&zur_sfx_path).unwrap();
        assert_eq!(detected_zur, ArchiveFormat::Zur);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}

