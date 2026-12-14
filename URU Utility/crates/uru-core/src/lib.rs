// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;
use tracing::{info, warn};

pub use uru_codec::{
    detect_executable_arch, prefilter_decode, prefilter_encode, Algorithm, CodecParams,
    PrefilterArch,
};
pub use uru_crypto::{HashBundle, SimdMultiHashTee};
pub use uru_hardware::{
    HardwareTopology, MemoryGovernor, PowerGovernor, PowerSource, ThermalStatus,
};
pub use uru_policy::{CanonicalPath, ExtractionPolicy, PolicyError};

pub mod io;
pub use io::{AlignedBuffer, BatchIoWriter, IoEngineConfig};
pub use uru_pronom;
pub use zur_core;
pub use zur_core::vectorcdc::{VectorCdc, VectorCdcArch};
pub use zur_core::vortex::{AlpFloatColumn, FsstTable, VortexCodec, VortexError};
pub use zur_core::{AppIdentityRecord, Ed25519Keypair};

pub mod seal;
pub use seal::{RepairReport, SealReport, UruSealer};

pub mod lsh;
pub use lsh::{
    FileClusterItem, LshClusterer, LshFingerprint, NearDuplicatePair, OdessSuperFeatureIndex,
};

pub mod patch;
pub use patch::{PatchApplyReport, PatchManifest, PatchReport, UruPatcher, PATCH_MAGIC};

pub mod triage;
pub use triage::{
    CandidateCategory, EvictReport, EvictionStub, SweepCandidate, SweepOptions, SweepReport,
    TriageScanner,
};

pub mod cruft;
pub use cruft::{CruftCandidate, CruftReport, CruftScanner, CruftTier};
pub use zur_core::ScrubReport;
pub use zur_core::zur_spec;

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
    SevenZip,
    Rar,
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
            "ultra-dense" | "ultradense" | "cold" | "dense" | "3" => {
                Ok(WorkloadProfile::UltraDense)
            }
            _ => Err(format!(
                "Unrecognized workload profile: '{}'. Choose fast, balanced, or ultra-dense.",
                s
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum SortOrder {
    #[default]
    SimHash,
    Natural,
    Extension,
}

impl std::str::FromStr for SortOrder {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().trim() {
            "simhash" | "cluster" | "similarity" => Ok(SortOrder::SimHash),
            "natural" | "path" | "alpha" => Ok(SortOrder::Natural),
            "ext" | "extension" => Ok(SortOrder::Extension),
            _ => Err(format!(
                "Unrecognized sort order: '{}'. Choose simhash, natural, or ext.",
                s
            )),
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ArchivalKnobs {
    pub solid_block_size: Option<usize>,
    pub cdc_profile: Option<u8>,
    pub chunk_size: Option<usize>,
    pub sort_order: Option<SortOrder>,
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
pub struct ArchiveTestReport {
    pub files_tested: usize,
    pub bytes_tested: u64,
    pub errors: Vec<String>,
    pub is_valid: bool,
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

/// Multi-page in-memory block cache over `std::fs::File` implementing `Read + Seek`.
///
/// Solid `.7z` archives using multi-stream filters such as `BCJ2` issue interleaved
/// small reads across four concurrent sub-streams at different file offsets. A single
/// `BufReader` discards its buffer on every `seek()`, whereas `PagedFileReader` keeps
/// the active 256 KiB pages for all sub-streams resident in memory with zero syscalls.
struct PagedFileReader {
    file: File,
    len: u64,
    pos: u64,
    tick: u64,
    last_page_idx: u64,
    last_page_slot: usize,
    pages: Vec<(u64, u64, Vec<u8>)>,
}

impl PagedFileReader {
    const PAGE_SIZE: usize = 256 * 1024;
    const MAX_CACHED_PAGES: usize = 32;

    fn open(path: &Path) -> std::io::Result<(Self, u64)> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        Ok((
            Self {
                file,
                len,
                pos: 0,
                tick: 0,
                last_page_idx: u64::MAX,
                last_page_slot: 0,
                pages: Vec::with_capacity(Self::MAX_CACHED_PAGES),
            },
            len,
        ))
    }

    #[inline]
    fn get_or_load_page(&mut self, page_idx: u64) -> std::io::Result<usize> {
        if page_idx == self.last_page_idx {
            return Ok(self.last_page_slot);
        }

        self.tick = self.tick.wrapping_add(1);
        let now = self.tick;
        if let Some(slot) = self.pages.iter().position(|(idx, _, _)| *idx == page_idx) {
            self.pages[slot].1 = now;
            self.last_page_idx = page_idx;
            self.last_page_slot = slot;
            return Ok(slot);
        }

        let page_start = page_idx * Self::PAGE_SIZE as u64;
        self.file.seek(SeekFrom::Start(page_start))?;
        let remaining = self.len.saturating_sub(page_start) as usize;
        let target_len = remaining.min(Self::PAGE_SIZE);
        let mut data = vec![0u8; target_len];
        let mut filled = 0;
        while filled < target_len {
            let n = self.file.read(&mut data[filled..])?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        data.truncate(filled);

        let slot = if self.pages.len() < Self::MAX_CACHED_PAGES {
            self.pages.push((page_idx, now, data));
            self.pages.len() - 1
        } else {
            let evict_slot = self
                .pages
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, last_tick, _))| *last_tick)
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.pages[evict_slot] = (page_idx, now, data);
            evict_slot
        };
        self.last_page_idx = page_idx;
        self.last_page_slot = slot;
        Ok(slot)
    }
}

impl Read for PagedFileReader {
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() || self.pos >= self.len {
            return Ok(0);
        }

        let page_idx = self.pos / Self::PAGE_SIZE as u64;
        let in_page = (self.pos % Self::PAGE_SIZE as u64) as usize;
        let slot = self.get_or_load_page(page_idx)?;
        let page_data = &self.pages[slot].2;
        if in_page >= page_data.len() {
            return Ok(0);
        }

        let to_copy = buf.len().min(page_data.len() - in_page);
        if to_copy == 1 {
            buf[0] = page_data[in_page];
        } else {
            buf[..to_copy].copy_from_slice(&page_data[in_page..in_page + to_copy]);
        }
        self.pos += to_copy as u64;
        Ok(to_copy)
    }
}

impl Seek for PagedFileReader {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        let next: Option<u64> = match pos {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::End(delta) => self.len.checked_add_signed(delta),
            SeekFrom::Current(delta) => self.pos.checked_add_signed(delta),
        };
        match next {
            Some(new_pos) => {
                self.pos = new_pos;
                Ok(self.pos)
            }
            None => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid seek to a negative or overflowing position",
            )),
        }
    }
}

fn get_pe_overlay_offset(data: &[u8]) -> Option<usize> {
    if data.len() < 0x40 || &data[0..2] != b"MZ" {
        return None;
    }
    let e_lfanew = u32::from_le_bytes(data[0x3c..0x40].try_into().ok()?) as usize;
    if data.len() < e_lfanew + 24 || &data[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return None;
    }
    let num_sections =
        u16::from_le_bytes(data[e_lfanew + 6..e_lfanew + 8].try_into().ok()?) as usize;
    let opt_hdr_size =
        u16::from_le_bytes(data[e_lfanew + 20..e_lfanew + 22].try_into().ok()?) as usize;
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
        let name = path
            .file_name()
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
        if name.ends_with(".7z") {
            return Ok(ArchiveFormat::SevenZip);
        }
        if name.ends_with(".rar") {
            return Ok(ArchiveFormat::Rar);
        }
        if name.ends_with(".exe") {
            if let Ok(mut f) = File::open(path) {
                let mut data = Vec::new();
                if f.read_to_end(&mut data).is_ok() {
                    let overlay_start = get_pe_overlay_offset(&data).unwrap_or(0);
                    let overlay = &data[overlay_start..];
                    let zur_marker = b"\x89ZUR\r\n\x1a\n";
                    let zip_marker = b"PK\x03\x04";
                    let sevenz_marker = b"7z\xbc\xaf\x27\x1c";
                    let rar_marker = b"Rar!\x1a\x07";
                    if overlay.starts_with(zur_marker) {
                        return Ok(ArchiveFormat::Zur);
                    }
                    if overlay.starts_with(zip_marker) {
                        return Ok(ArchiveFormat::Zip);
                    }
                    if overlay.starts_with(sevenz_marker) {
                        return Ok(ArchiveFormat::SevenZip);
                    }
                    if overlay.starts_with(rar_marker) {
                        return Ok(ArchiveFormat::Rar);
                    }
                    if overlay.windows(zur_marker.len()).any(|w| w == zur_marker) {
                        return Ok(ArchiveFormat::Zur);
                    }
                    if overlay.windows(zip_marker.len()).any(|w| w == zip_marker) {
                        return Ok(ArchiveFormat::Zip);
                    }
                    if overlay
                        .windows(sevenz_marker.len())
                        .any(|w| w == sevenz_marker)
                    {
                        return Ok(ArchiveFormat::SevenZip);
                    }
                    if overlay.windows(rar_marker.len()).any(|w| w == rar_marker) {
                        return Ok(ArchiveFormat::Rar);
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
        if bytes_read >= 6 && &magic[0..6] == b"7z\xbc\xaf\x27\x1c" {
            return Ok(ArchiveFormat::SevenZip);
        }
        if bytes_read >= 4 && &magic[0..4] == b"Rar!" {
            return Ok(ArchiveFormat::Rar);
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
            gov.check_rss_safety().map_err(|e| {
                CoreError::Corruption(format!("Memory governor safety ceiling exceeded: {}", e))
            })?;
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
                #[allow(dead_code)]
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
                        if n == 0 {
                            break;
                        }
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
                        let mut local_zip =
                            zip::ZipArchive::new(BufReader::new(f)).map_err(|e| {
                                std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                            })?;
                        let mut local_count = 0;
                        let mut local_bytes = 0;

                        for item in chunk {
                            let mut entry = local_zip.by_index(item.index).map_err(|e| {
                                std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                            })?;
                            if policy.sanitize_documents {
                                let mut buf = Vec::new();
                                entry.read_to_end(&mut buf)?;
                                let file_name = item
                                    .target_path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy();
                                let (clean_bytes, report) =
                                    uru_policy::CdrSanitizer::sanitize_document(&file_name, &buf)
                                        .unwrap_or_else(|_| {
                                            (
                                                buf,
                                                uru_policy::CdrReport {
                                                    file_name: file_name.to_string(),
                                                    original_size: 0,
                                                    sanitized_size: 0,
                                                    disarmed: false,
                                                    threats: Vec::new(),
                                                },
                                            )
                                        });
                                if report.disarmed {
                                    info!(
                                        "CDR Sanitizer disarmed {} threat(s) in '{}'",
                                        report.threats.len(),
                                        item.target_path.display()
                                    );
                                }
                                std::fs::write(&item.target_path, &clean_bytes)?;
                                local_count += 1;
                                local_bytes += clean_bytes.len() as u64;
                            } else {
                                let mut out_file = File::create(&item.target_path)?;
                                let copied = std::io::copy(&mut entry, &mut out_file)?;
                                local_count += 1;
                                local_bytes += copied;
                            }

                            #[cfg(unix)]
                            if let Some(mode) = item.mode {
                                use std::os::unix::fs::PermissionsExt;
                                let safe_mode = policy.sanitize_mode(mode);
                                let _ = std::fs::set_permissions(
                                    &item.target_path,
                                    std::fs::Permissions::from_mode(safe_mode),
                                );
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
                        if policy.sanitize_documents {
                            let mut buf = Vec::new();
                            entry.read_to_end(&mut buf)?;
                            let file_name = target_path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy();
                            let (clean_bytes, report) =
                                uru_policy::CdrSanitizer::sanitize_document(&file_name, &buf)
                                    .unwrap_or_else(|_| {
                                        (
                                            buf,
                                            uru_policy::CdrReport {
                                                file_name: file_name.to_string(),
                                                original_size: 0,
                                                sanitized_size: 0,
                                                disarmed: false,
                                                threats: Vec::new(),
                                            },
                                        )
                                    });
                            if report.disarmed {
                                info!(
                                    "CDR Sanitizer disarmed {} threat(s) in '{}'",
                                    report.threats.len(),
                                    target_path.display()
                                );
                            }
                            std::fs::write(&target_path, &clean_bytes)?;
                            bytes_extracted += clean_bytes.len() as u64;
                            files_extracted += 1;
                        } else {
                            let mut out_file = File::create(&target_path)?;
                            let copied = std::io::copy(&mut entry, &mut out_file)?;
                            bytes_extracted += copied;
                            files_extracted += 1;
                        }
                    }
                }
            }
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let mut reader = if let Some(pwd) = password {
                    zur_core::ZurReader::open_with_password(file, pwd).map_err(|e| {
                        CoreError::Corruption(format!("Failed to unlock .zur archive: {}", e))
                    })?
                } else {
                    zur_core::ZurReader::open(file).map_err(|e| {
                        CoreError::Corruption(format!("Failed to open .zur archive: {}", e))
                    })?
                };

                if !policy.sanitize_documents
                    && batch_writer.is_none()
                    && reader.flight_plan().is_some()
                {
                    let plan = reader.flight_plan().unwrap().clone();
                    let extracted = reader
                        .extract_all_with_flight_plan(dest_dir, &plan)
                        .map_err(|e| {
                            CoreError::Corruption(format!("Flight plan extraction failed: {}", e))
                        })?;
                    files_extracted = extracted;

                    let entries = reader.entries().to_vec();
                    for entry in &entries {
                        if entry.entry_type == 0 {
                            bytes_extracted += entry.file_size;
                        }

                        // Post-extraction prefilter decoding (e.g. x86_64, arm64, riscv)
                        if let Some((_, arch_val)) =
                            entry.attributes.iter().find(|(k, _)| k == "filter.arch")
                        {
                            let arch = match arch_val.as_slice() {
                                b"x86_64" => Some(uru_codec::PrefilterArch::X86_64),
                                b"arm64" => Some(uru_codec::PrefilterArch::Arm64),
                                b"riscv" => Some(uru_codec::PrefilterArch::RiscV),
                                _ => None,
                            };
                            if let Some(arch) = arch {
                                if let Some(rel) = reader.get_path(entry.entry_id) {
                                    let target = dest_dir.join(rel);
                                    if target.is_file() {
                                        if let Ok(mut bytes) = std::fs::read(&target) {
                                            uru_codec::prefilter_decode(arch, &mut bytes);
                                            let _ = std::fs::write(&target, &bytes);
                                            if entry.mtime_nanos > 0 {
                                                let secs = entry.mtime_nanos / 1_000_000_000;
                                                let nsecs = entry.mtime_nanos.rem_euclid(1_000_000_000) as u32;
                                                let ft = filetime::FileTime::from_unix_time(secs, nsecs);
                                                let _ = filetime::set_file_times(&target, ft, ft);
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Apply sanitized permissions if needed
                        #[cfg(unix)]
                        if policy.strip_privileges {
                            if let Some(rel) = reader.get_path(entry.entry_id) {
                                let target = dest_dir.join(rel);
                                use std::os::unix::fs::PermissionsExt;
                                let safe_mode = policy.sanitize_mode(entry.mode);
                                let _ = std::fs::set_permissions(
                                    &target,
                                    std::fs::Permissions::from_mode(safe_mode),
                                );
                            }
                        }
                    }
                } else {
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
                            let is_cloaked = entry
                                .attributes
                                .iter()
                                .any(|(k, v)| k == "security.cloaked" && v == b"true");
                            if is_cloaked {
                                warn!("Blocked cloaked executable hazard '{}'", rel_path);
                                skipped_hazards.push(format!(
                                    "{}: Blocked cloaked executable masquerading as document",
                                    rel_path
                                ));
                                continue;
                            }
                        }

                        if entry.entry_type == 1 {
                            std::fs::create_dir_all(&target_path)?;
                        } else if entry.entry_type == 0 {
                            if let Some(parent) = target_path.parent() {
                                std::fs::create_dir_all(parent)?;
                            }

                            let prefilter_arch = entry
                                .attributes
                                .iter()
                                .find(|(k, _)| k == "filter.arch")
                                .and_then(|(_, v)| match v.as_slice() {
                                    b"x86_64" => Some(uru_codec::PrefilterArch::X86_64),
                                    b"arm64" => Some(uru_codec::PrefilterArch::Arm64),
                                    b"riscv" => Some(uru_codec::PrefilterArch::RiscV),
                                    _ => None,
                                });

                            if policy.sanitize_documents {
                                let mut buf = Vec::new();
                                reader.read_entry(entry, &mut buf).map_err(|e| {
                                    CoreError::Corruption(format!("Failed to extract entry: {}", e))
                                })?;
                                if let Some(arch) = prefilter_arch {
                                    uru_codec::prefilter_decode(arch, &mut buf);
                                }
                                let file_name = target_path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy();
                                let (clean_bytes, report) =
                                    uru_policy::CdrSanitizer::sanitize_document(&file_name, &buf)
                                        .unwrap_or_else(|_| {
                                            (
                                                buf,
                                                uru_policy::CdrReport {
                                                    file_name: file_name.to_string(),
                                                    original_size: 0,
                                                    sanitized_size: 0,
                                                    disarmed: false,
                                                    threats: Vec::new(),
                                                },
                                            )
                                        });
                                if report.disarmed {
                                    info!(
                                        "CDR Sanitizer disarmed {} threat(s) in '{}'",
                                        report.threats.len(),
                                        target_path.display()
                                    );
                                }
                                if let Some(ref writer) = batch_writer {
                                    writer.write_file(&target_path, &clean_bytes)?;
                                } else {
                                    std::fs::write(&target_path, &clean_bytes)?;
                                }
                                bytes_extracted += clean_bytes.len() as u64;
                                files_extracted += 1;
                            } else if let Some(ref writer) = batch_writer {
                                let mut buf = Vec::new();
                                let _bytes = reader.read_entry(entry, &mut buf).map_err(|e| {
                                    CoreError::Corruption(format!("Failed to extract entry: {}", e))
                                })?;
                                if let Some(arch) = prefilter_arch {
                                    uru_codec::prefilter_decode(arch, &mut buf);
                                }
                                writer.write_file(&target_path, &buf)?;
                                bytes_extracted += buf.len() as u64;
                                files_extracted += 1;
                            } else if let Some(arch) = prefilter_arch {
                                let mut buf = Vec::new();
                                let _bytes = reader.read_entry(entry, &mut buf).map_err(|e| {
                                    CoreError::Corruption(format!("Failed to extract entry: {}", e))
                                })?;
                                uru_codec::prefilter_decode(arch, &mut buf);
                                let mut out_file = File::create(&target_path)?;
                                out_file.write_all(&buf)?;
                                bytes_extracted += buf.len() as u64;
                                files_extracted += 1;
                            } else {
                                let mut out_file = File::create(&target_path)?;
                                let bytes =
                                    reader.read_entry(entry, &mut out_file).map_err(|e| {
                                        CoreError::Corruption(format!(
                                            "Failed to extract entry: {}",
                                            e
                                        ))
                                    })?;
                                drop(out_file);
                                bytes_extracted += bytes;
                                files_extracted += 1;
                            }

                            if entry.mtime_nanos > 0 {
                                let secs = entry.mtime_nanos / 1_000_000_000;
                                let nsecs = entry.mtime_nanos.rem_euclid(1_000_000_000) as u32;
                                let ft = filetime::FileTime::from_unix_time(secs, nsecs);
                                let _ = filetime::set_file_times(&target_path, ft, ft);
                            }
                            #[cfg(unix)]
                            if entry.mode > 0 {
                                use std::os::unix::fs::PermissionsExt;
                                let _ = std::fs::set_permissions(
                                    &target_path,
                                    std::fs::Permissions::from_mode(policy.sanitize_mode(entry.mode)),
                                );
                            }
                        }
                    }
                }
            }
            ArchiveFormat::SevenZip => {
                let pwd = match password {
                    Some(p) => sevenz_rust::Password::from(p),
                    None => sevenz_rust::Password::empty(),
                };
                let (paged_reader, arc_len) = PagedFileReader::open(archive_path)?;
                let mut reader = sevenz_rust::SevenZReader::new(paged_reader, arc_len, pwd)
                    .map_err(|e| {
                        CoreError::Corruption(format!("Failed to open .7z archive: {}", e))
                    })?;

                let mut stream_chunk = vec![0u8; 256 * 1024];
                reader
                    .for_each_entries(|entry, entry_reader| {
                        let rel_path = entry.name.replace('\\', "/");
                        let canonical = match CanonicalPath::parse(&rel_path) {
                            Ok(p) => p,
                            Err(e) => {
                                warn!("Blocked dangerous .7z entry '{}': {}", rel_path, e);
                                skipped_hazards.push(format!("{}: {}", rel_path, e));
                                return Ok(true);
                            }
                        };

                        let target_path = match canonical.resolve_beneath(dest_dir) {
                            Ok(p) => p,
                            Err(e) => {
                                skipped_hazards.push(format!("{}: {}", rel_path, e));
                                return Ok(true);
                            }
                        };

                        if entry.is_directory {
                            let _ = std::fs::create_dir_all(&target_path);
                        } else {
                            if let Some(parent) = target_path.parent() {
                                let _ = std::fs::create_dir_all(parent);
                            }
                            if let Err(e) = policy.check_ratio(1, entry.size) {
                                skipped_hazards.push(format!("{}: {}", rel_path, e));
                                return Ok(true);
                            }

                            // Peek BOF header (up to 8 KiB) for cloaked executable detection without buffering multi-hundred-MB files.
                            let mut bof = [0u8; uru_pronom::matcher::BOF_SAMPLE_LEN];
                            let mut bof_len = 0usize;
                            while bof_len < bof.len() {
                                let n = entry_reader.read(&mut bof[bof_len..]).map_err(|e| {
                                    sevenz_rust::Error::other(format!(
                                        "Failed to read .7z entry: {}",
                                        e
                                    ))
                                })?;
                                if n == 0 {
                                    break;
                                }
                                bof_len += n;
                            }

                            if policy.quarantine_cloaked_files {
                                let id_res = uru_pronom::PronomMatcher::identify_buffers(
                                    &bof[..bof_len],
                                    None,
                                    entry.size.max(bof_len as u64),
                                    Some(&rel_path),
                                );
                                if id_res.is_cloaked {
                                    warn!(
                                        "Blocked cloaked executable hazard in .7z '{}'",
                                        rel_path
                                    );
                                    skipped_hazards.push(format!(
                                        "{}: Blocked cloaked executable masquerading as document",
                                        rel_path
                                    ));
                                    return Ok(true);
                                }
                            }

                            if policy.sanitize_documents {
                                let prealloc = (entry.size as usize).min(64 * 1024 * 1024);
                                let mut buf = Vec::with_capacity(prealloc.max(bof_len));
                                buf.extend_from_slice(&bof[..bof_len]);
                                entry_reader.read_to_end(&mut buf).map_err(|e| {
                                    sevenz_rust::Error::other(format!(
                                        "Failed to read .7z entry: {}",
                                        e
                                    ))
                                })?;

                                let file_name = target_path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy();
                                let (clean_bytes, report) =
                                    uru_policy::CdrSanitizer::sanitize_document(&file_name, &buf)
                                        .unwrap_or_else(|_| {
                                            (
                                                buf,
                                                uru_policy::CdrReport {
                                                    file_name: file_name.to_string(),
                                                    original_size: 0,
                                                    sanitized_size: 0,
                                                    disarmed: false,
                                                    threats: Vec::new(),
                                                },
                                            )
                                        });
                                if report.disarmed {
                                    info!(
                                        "CDR Sanitizer disarmed {} threat(s) in '{}'",
                                        report.threats.len(),
                                        target_path.display()
                                    );
                                }
                                if let Some(ref writer) = batch_writer {
                                    let _ = writer.write_file(&target_path, &clean_bytes);
                                } else {
                                    let _ = std::fs::write(&target_path, &clean_bytes);
                                }
                                bytes_extracted += clean_bytes.len() as u64;
                                files_extracted += 1;
                            } else if batch_writer.is_some() && entry.size <= 4 * 1024 * 1024 {
                                let mut buf = Vec::with_capacity(entry.size as usize);
                                buf.extend_from_slice(&bof[..bof_len]);
                                entry_reader.read_to_end(&mut buf).map_err(|e| {
                                    sevenz_rust::Error::other(format!(
                                        "Failed to read .7z entry: {}",
                                        e
                                    ))
                                })?;
                                if let Some(ref writer) = batch_writer {
                                    let _ = writer.write_file(&target_path, &buf);
                                }
                                bytes_extracted += buf.len() as u64;
                                files_extracted += 1;
                            } else {
                                let out_file = File::create(&target_path).map_err(|e| {
                                    sevenz_rust::Error::other(format!(
                                        "Failed to create '{}': {}",
                                        target_path.display(),
                                        e
                                    ))
                                })?;
                                let mut out = BufWriter::with_capacity(256 * 1024, out_file);
                                out.write_all(&bof[..bof_len]).map_err(|e| {
                                    sevenz_rust::Error::other(format!(
                                        "Failed to write '{}': {}",
                                        target_path.display(),
                                        e
                                    ))
                                })?;
                                let mut written = bof_len as u64;
                                loop {
                                    let n = entry_reader.read(&mut stream_chunk).map_err(|e| {
                                        sevenz_rust::Error::other(format!(
                                            "Failed to read .7z entry: {}",
                                            e
                                        ))
                                    })?;
                                    if n == 0 {
                                        break;
                                    }
                                    out.write_all(&stream_chunk[..n]).map_err(|e| {
                                        sevenz_rust::Error::other(format!(
                                            "Failed to write '{}': {}",
                                            target_path.display(),
                                            e
                                        ))
                                    })?;
                                    written += n as u64;
                                }
                                out.flush().map_err(|e| {
                                    sevenz_rust::Error::other(format!(
                                        "Failed to flush '{}': {}",
                                        target_path.display(),
                                        e
                                    ))
                                })?;
                                bytes_extracted += written;
                                files_extracted += 1;
                            }
                        }
                        Ok(true)
                    })
                    .map_err(|e| {
                        CoreError::Corruption(format!("Failed to extract .7z archive: {}", e))
                    })?;
            }
            ArchiveFormat::Rar => {
                let archive = rars::ArchiveReader::read_path(archive_path).map_err(|e| {
                    CoreError::Corruption(format!("Failed to parse RAR archive: {}", e))
                })?;

                let raw_pwd = password.map(|s| s.as_bytes());
                let total_members = archive.members().count();
                let indices: Vec<usize> = (0..total_members).collect();

                let payloads = archive.read_members_at(&indices, raw_pwd).map_err(|e| {
                    CoreError::Corruption(format!("Failed to decode RAR archive members: {}", e))
                })?;

                for (member, payload_opt) in archive.members().zip(payloads.into_iter()) {
                    let rel_path = member.meta.name_lossy().replace('\\', "/");
                    let canonical = match CanonicalPath::parse(&rel_path) {
                        Ok(p) => p,
                        Err(e) => {
                            warn!("Blocked dangerous RAR entry '{}': {}", rel_path, e);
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

                    if member.meta.is_directory {
                        let _ = std::fs::create_dir_all(&target_path);
                    } else if let Some(buf) = payload_opt {
                        if let Some(parent) = target_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if let Err(e) = policy.check_ratio(1, member.meta.unpacked_size) {
                            skipped_hazards.push(format!("{}: {}", rel_path, e));
                            continue;
                        }

                        if policy.quarantine_cloaked_files {
                            let id_res = uru_pronom::PronomMatcher::identify_buffers(
                                &buf,
                                None,
                                buf.len() as u64,
                                Some(&rel_path),
                            );
                            if id_res.is_cloaked {
                                warn!("Blocked cloaked executable hazard in RAR '{}'", rel_path);
                                skipped_hazards.push(format!(
                                    "{}: Blocked cloaked executable masquerading as document",
                                    rel_path
                                ));
                                continue;
                            }
                        }

                        if policy.sanitize_documents {
                            let file_name = target_path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy();
                            let (clean_bytes, report) =
                                uru_policy::CdrSanitizer::sanitize_document(&file_name, &buf)
                                    .unwrap_or_else(|_| {
                                        (
                                            buf.clone(),
                                            uru_policy::CdrReport {
                                                file_name: file_name.to_string(),
                                                original_size: 0,
                                                sanitized_size: 0,
                                                disarmed: false,
                                                threats: Vec::new(),
                                            },
                                        )
                                    });
                            if report.disarmed {
                                info!(
                                    "CDR Sanitizer disarmed {} threat(s) in '{}'",
                                    report.threats.len(),
                                    target_path.display()
                                );
                            }
                            if let Some(ref writer) = batch_writer {
                                let _ = writer.write_file(&target_path, &clean_bytes);
                            } else {
                                let _ = std::fs::write(&target_path, &clean_bytes);
                            }
                            bytes_extracted += clean_bytes.len() as u64;
                            files_extracted += 1;
                        } else if let Some(ref writer) = batch_writer {
                            let _ = writer.write_file(&target_path, &buf);
                            bytes_extracted += buf.len() as u64;
                            files_extracted += 1;
                        } else {
                            let _ = std::fs::write(&target_path, &buf);
                            bytes_extracted += buf.len() as u64;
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
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(
                            &[],
                            None,
                            entry.size(),
                            Some(&name),
                        );
                        (
                            Some(id_res.puid),
                            Some(id_res.format_name),
                            Some(format!("{:?}", id_res.risk_level)),
                            id_res.is_cloaked,
                        )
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
                    ArchiveFormat::TarZst => {
                        Box::new(zstd::stream::Decoder::new(BufReader::new(file))?)
                    }
                    _ => unreachable!(),
                };

                let mut tar = tar::Archive::new(decompressed);
                for entry in tar.entries()? {
                    let e = entry?;
                    let name = e.path()?.to_string_lossy().to_string();
                    let is_dir = e.header().entry_type().is_dir();
                    let (puid, format_name, risk_level, is_cloaked) = if !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(
                            &[],
                            None,
                            e.size(),
                            Some(&name),
                        );
                        (
                            Some(id_res.puid),
                            Some(id_res.format_name),
                            Some(format!("{:?}", id_res.risk_level)),
                            id_res.is_cloaked,
                        )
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
                let reader = zur_core::ZurReader::open(file).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open .zur archive: {}", e))
                })?;

                for entry in reader.entries() {
                    let rel_path = reader
                        .get_path(entry.entry_id)
                        .unwrap_or(&entry.name)
                        .to_string();
                    let is_dir = entry.entry_type == 1;
                    let mut puid = None;
                    let mut format_name = None;
                    let mut risk_level = None;
                    let mut is_cloaked = false;
                    let mut compliance_notice = None;

                    let attrs: Vec<(String, String)> = entry
                        .attributes
                        .iter()
                        .map(|(k, v)| {
                            let val_str = String::from_utf8(v.clone())
                                .unwrap_or_else(|_| format!("<{} bytes>", v.len()));
                            if k == "pronom.puid" {
                                puid = Some(val_str.clone());
                            } else if k == "pronom.name" {
                                format_name = Some(val_str.clone());
                            } else if k == "pronom.risk" {
                                risk_level = Some(val_str.clone());
                            } else if k == "security.cloaked" {
                                is_cloaked = val_str == "true";
                            } else if k == "compliance.tags" {
                                compliance_notice = Some(val_str.clone());
                            }
                            (k.clone(), val_str)
                        })
                        .collect();

                    if puid.is_none() && !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(
                            &[],
                            None,
                            entry.file_size,
                            Some(&rel_path),
                        );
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
            ArchiveFormat::SevenZip => {
                let (paged_reader, len) = PagedFileReader::open(archive_path)?;
                let reader = sevenz_rust::SevenZReader::new(
                    paged_reader,
                    len,
                    sevenz_rust::Password::empty(),
                )
                .map_err(|e| {
                    CoreError::Corruption(format!("Failed to open .7z archive: {}", e))
                })?;
                for entry in &reader.archive().files {
                    let name = entry.name.clone();
                    let is_dir = entry.is_directory;
                    let (puid, format_name, risk_level, is_cloaked) = if !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(
                            &[],
                            None,
                            entry.size,
                            Some(&name),
                        );
                        (
                            Some(id_res.puid),
                            Some(id_res.format_name),
                            Some(format!("{:?}", id_res.risk_level)),
                            id_res.is_cloaked,
                        )
                    } else {
                        (None, None, None, false)
                    };
                    list.push(ArchiveEntryInfo {
                        name,
                        uncompressed_size: entry.size,
                        compressed_size: Some(entry.compressed_size),
                        is_dir,
                        mode: if entry.has_windows_attributes {
                            Some(entry.windows_attributes)
                        } else {
                            None
                        },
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
            ArchiveFormat::Rar => {
                let archive = rars::ArchiveReader::read_path(archive_path).map_err(|e| {
                    CoreError::Corruption(format!("Failed to parse RAR archive: {}", e))
                })?;
                for member in archive.members() {
                    let name = member.meta.name_lossy().replace('\\', "/");
                    let is_dir = member.meta.is_directory;
                    let (puid, format_name, risk_level, is_cloaked) = if !is_dir {
                        let id_res = uru_pronom::PronomMatcher::identify_buffers(
                            &[],
                            None,
                            member.meta.unpacked_size,
                            Some(&name),
                        );
                        (
                            Some(id_res.puid),
                            Some(id_res.format_name),
                            Some(format!("{:?}", id_res.risk_level)),
                            id_res.is_cloaked,
                        )
                    } else {
                        (None, None, None, false)
                    };
                    list.push(ArchiveEntryInfo {
                        name,
                        uncompressed_size: member.meta.unpacked_size,
                        compressed_size: Some(member.meta.packed_size),
                        is_dir,
                        mode: None,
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
        }

        Ok(list)
    }

    /// Read container brand identity if the archive is a ZUR container
    pub fn read_app_identity(
        archive_path: &Path,
    ) -> Result<Option<zur_core::AppIdentityRecord>, CoreError> {
        let fmt = Self::detect_format(archive_path)?;
        if fmt == ArchiveFormat::Zur {
            let file = File::open(archive_path)?;
            let reader = zur_core::ZurReader::open(file).map_err(|e| {
                CoreError::Corruption(format!("Failed to open .zur archive: {}", e))
            })?;
            Ok(reader.app_identity().cloned())
        } else {
            Ok(None)
        }
    }

    /// Check if a ZUR container is protected with NIST FIPS 203 ML-KEM-768 Post-Quantum security
    pub fn is_archive_post_quantum(archive_path: &Path) -> Result<bool, CoreError> {
        let fmt = Self::detect_format(archive_path)?;
        if fmt == ArchiveFormat::Zur {
            let file = File::open(archive_path)?;
            let reader = zur_core::ZurReader::open(file).map_err(|e| {
                CoreError::Corruption(format!("Failed to open .zur archive: {}", e))
            })?;
            Ok(reader.is_post_quantum())
        } else {
            Ok(false)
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
        Self::create_with_parity_and_password(
            archive_path,
            sources,
            format,
            level,
            parity_percent,
            None,
        )
    }

    pub fn create_with_parity_and_password(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
        password: Option<&str>,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_options(
            archive_path,
            sources,
            format,
            level,
            parity_percent,
            password,
            None,
            None,
            None,
        )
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
        io_config: Option<&IoEngineConfig>,
        sign_key: Option<&[u8; 32]>,
        app_identity: Option<zur_core::AppIdentityRecord>,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_brand_and_pq(
            archive_path,
            sources,
            format,
            level,
            parity_percent,
            password,
            governor,
            io_config,
            sign_key,
            app_identity,
            false,
        )
    }

    pub fn create_with_brand_and_pq(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
        password: Option<&str>,
        governor: Option<&MemoryGovernor>,
        io_config: Option<&IoEngineConfig>,
        sign_key: Option<&[u8; 32]>,
        app_identity: Option<zur_core::AppIdentityRecord>,
        post_quantum: bool,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_brand_and_pq_and_clean(
            archive_path,
            sources,
            format,
            level,
            parity_percent,
            password,
            governor,
            io_config,
            sign_key,
            app_identity,
            post_quantum,
            None,
        )
    }

    pub fn create_with_brand_and_pq_and_clean(
        archive_path: &Path,
        sources: &[PathBuf],
        format: ArchiveFormat,
        level: u32,
        parity_percent: u8,
        password: Option<&str>,
        governor: Option<&MemoryGovernor>,
        io_config: Option<&IoEngineConfig>,
        sign_key: Option<&[u8; 32]>,
        app_identity: Option<zur_core::AppIdentityRecord>,
        post_quantum: bool,
        pruned_paths: Option<&std::collections::HashSet<PathBuf>>,
    ) -> Result<HashBundle, CoreError> {
        Self::create_with_brand_and_pq_and_clean_and_knobs(
            archive_path,
            sources,
            format,
            level,
            parity_percent,
            password,
            governor,
            io_config,
            sign_key,
            app_identity,
            post_quantum,
            pruned_paths,
            None,
        )
    }

    pub fn create_with_brand_and_pq_and_clean_and_knobs(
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
        post_quantum: bool,
        pruned_paths: Option<&std::collections::HashSet<PathBuf>>,
        knobs: Option<&ArchivalKnobs>,
    ) -> Result<HashBundle, CoreError> {
        if let Some(gov) = governor {
            gov.check_rss_safety().map_err(|e| {
                CoreError::Corruption(format!("Memory governor safety ceiling exceeded: {}", e))
            })?;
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
                        let file_name = src
                            .file_name()
                            .unwrap_or(src.as_os_str())
                            .to_string_lossy();
                        zip.start_file(file_name, options)?;
                        let mut f = File::open(src)?;
                        std::io::copy(&mut f, &mut zip)?;
                    } else if src.is_dir() {
                        let is_dot = src == Path::new(".");
                        let base_prefix = src.file_name().unwrap_or(src.as_os_str());
                        for entry in walk_dir(src)? {
                            let rel = entry.strip_prefix(src).unwrap();
                            let rel_str = if is_dot {
                                rel.to_string_lossy().to_string()
                            } else if rel.as_os_str().is_empty() {
                                base_prefix.to_string_lossy().to_string()
                            } else {
                                format!(
                                    "{}/{}",
                                    base_prefix.to_string_lossy(),
                                    rel.to_string_lossy()
                                )
                            };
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
                let enc = GzEncoder::new(
                    BufWriter::new(file),
                    Compression::new(level.clamp(0, 9)),
                );
                let mut tar = tar::Builder::new(enc);

                for src in sources {
                    if src.is_file() {
                        let name = src.file_name().unwrap_or(src.as_os_str());
                        tar.append_path_with_name(src, name)?;
                    } else if src.is_dir() {
                        if src == Path::new(".") {
                            for entry in walk_dir(src)? {
                                if let Ok(rel) = entry.strip_prefix(src) {
                                    if !rel.as_os_str().is_empty() {
                                        tar.append_path_with_name(&entry, rel)?;
                                    }
                                }
                            }
                        } else {
                            let name = src.file_name().unwrap_or(src.as_os_str());
                            tar.append_dir_all(name, src)?;
                        }
                    }
                }
                tar.finish()?;
            }
            ArchiveFormat::TarZst => {
                let file = File::create(archive_path)?;
                let enc =
                    zstd::stream::Encoder::new(BufWriter::new(file), level.clamp(1, 22) as i32)?
                        .auto_finish();
                let mut tar = tar::Builder::new(enc);

                for src in sources {
                    if src.is_file() {
                        let name = src.file_name().unwrap_or(src.as_os_str());
                        tar.append_path_with_name(src, name)?;
                    } else if src.is_dir() {
                        if src == Path::new(".") {
                            for entry in walk_dir(src)? {
                                if let Ok(rel) = entry.strip_prefix(src) {
                                    if !rel.as_os_str().is_empty() {
                                        tar.append_path_with_name(&entry, rel)?;
                                    }
                                }
                            }
                        } else {
                            let name = src.file_name().unwrap_or(src.as_os_str());
                            tar.append_dir_all(name, src)?;
                        }
                    }
                }
                tar.finish()?;
            }
            ArchiveFormat::Zur => {
                let file = File::create(archive_path)?;
                let mut writer = zur_core::ZurWriter::with_pq_options(
                    file,
                    parity_percent,
                    password,
                    post_quantum,
                    None,
                    app_identity,
                )
                .map_err(|e| {
                    CoreError::Corruption(format!("Failed to initialize ZurWriter: {}", e))
                })?;

                // Thermal & Power Governor dynamic dispatch (Green Computing standard)
                let power_gov = uru_hardware::PowerGovernor::probe(true);
                let effective_level = power_gov.dispatch_compression_level(level);
                if effective_level != level {
                    info!(
                        "Thermal & Power Governor: throttled compression level from {} to {} (power: {:?}, battery: {:?})",
                        level,
                        effective_level,
                        power_gov.power_source,
                        power_gov.battery_percent
                    );
                }

                // Map level to optimal Zstd level and solid block size for superior archival ratio
                let (zstd_level, block_size_mb) = match effective_level {
                    0 => (1, 8),
                    1 => (1, 8),      // Level 1 (Fast Profile): Zstd 1, 8 MB macro-block (high speed, <120MB RSS)
                    2 => (2, 16),     // Level 2: Zstd 2, 16 MB macro-block
                    3 => (3, 16),     // Level 3: Zstd 3, 16 MB macro-block
                    4..=6 => (6, 32), // Level 4..6 (Balanced Default): Zstd 6, 32 MB macro-block
                    7..=12 => (12, 64), // Level 7..12 (High Archival): Zstd 12, 64 MB macro-block
                    13..=19 => (19, 64), // Level 13..19 (Ultra-Dense): Zstd 19, 64 MB macro-block
                    _ => (22, 128), // Level 20..22 (Extreme): Zstd 22, 128 MB macro-block
                };
                writer.set_solid_block_size(block_size_mb * 1024 * 1024);
                writer.set_compression_level(zstd_level);
                if effective_level <= 1 {
                    writer.set_cdc_profile(zur_core::zur_spec::cdc_profiles::VECTORCDC_SIMD);
                }

                if let Some(k) = knobs {
                    if let Some(bs) = k.solid_block_size {
                        writer.set_solid_block_size(bs);
                        // Ensure chunk size does not exceed solid macro-block boundary
                        if let Some(cs) = k.chunk_size {
                            writer.set_chunk_size(cs.min(bs));
                        } else if bs < 1024 * 1024 {
                            writer.set_chunk_size((bs / 4).max(4096));
                        }
                    } else if let Some(cs) = k.chunk_size {
                        writer.set_chunk_size(cs);
                    }
                    if let Some(p) = k.cdc_profile {
                        writer.set_cdc_profile(p);
                    }
                }

                if let Some(key) = sign_key {
                    writer.set_signing_key(ed25519_dalek::SigningKey::from_bytes(key));
                }

                let sort_order = knobs.and_then(|k| k.sort_order).unwrap_or_default();
                Self::archive_zur_global_clustered(&mut writer, sources, pruned_paths, sort_order)?;
                writer.finalize().map_err(|e| {
                    CoreError::Corruption(format!("Failed to finalize Zur archive: {}", e))
                })?;
            }
            ArchiveFormat::Tar => {
                let file = File::create(archive_path)?;
                let mut tar = tar::Builder::new(BufWriter::new(file));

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
            ArchiveFormat::SevenZip => {
                let file = File::create(archive_path)?;
                let mut sz = sevenz_rust::SevenZWriter::new(file).map_err(|e| {
                    CoreError::Corruption(format!("Failed to initialize SevenZWriter: {}", e))
                })?;

                // Hardware-adaptive LZMA2 dictionary sizing:
                let topo = uru_hardware::HardwareTopology::probe();
                let dict_size = match level {
                    0..=1 => 64 * 1024,        // 64 KB (Fastest)
                    2..=3 => 1024 * 1024,      // 1 MB
                    4..=5 => 16 * 1024 * 1024, // 16 MB (Normal default)
                    6..=7 => 32 * 1024 * 1024, // 32 MB (Maximum)
                    _ => {
                        // Level 8-9 (Ultra): 64 MB dict, clamped to 32 MB if available RAM < 4 GB
                        if topo.available_ram_bytes < 4 * 1024 * 1024 * 1024 {
                            32 * 1024 * 1024
                        } else {
                            64 * 1024 * 1024
                        }
                    }
                };

                let mut lzma_opts =
                    sevenz_rust::lzma::LZMA2Options::with_preset(level.clamp(0, 9) as u32);
                lzma_opts.dict_size = dict_size;
                let method_config: sevenz_rust::SevenZMethodConfiguration = lzma_opts.into();

                if let Some(pwd) = password {
                    if !pwd.is_empty() {
                        let aes_config: sevenz_rust::SevenZMethodConfiguration =
                            sevenz_rust::AesEncoderOptions::new(sevenz_rust::Password::from(pwd))
                                .into();
                        sz.set_content_methods(vec![aes_config, method_config]);
                        sz.set_encrypt_header(true);
                    } else {
                        sz.set_content_methods(vec![method_config]);
                    }
                } else {
                    sz.set_content_methods(vec![method_config]);
                }

                let mut entries_to_add: Vec<(PathBuf, String, bool)> = Vec::new();
                for src in sources {
                    if src.is_file() {
                        let name = src.file_name().unwrap().to_string_lossy().to_string();
                        entries_to_add.push((src.to_path_buf(), name, false));
                    } else if src.is_dir() {
                        let base_parent = src.parent().unwrap_or(src);
                        for entry in walk_dir_with_dirs(src)? {
                            let rel = entry.strip_prefix(base_parent).unwrap_or(&entry);
                            let rel_str = rel.to_string_lossy().replace('\\', "/");
                            let is_dir = entry.is_dir();
                            entries_to_add.push((entry, rel_str, is_dir));
                        }
                    }
                }

                // LSH near-duplicate sorting: cluster similar files together for maximum solid compression
                entries_to_add.sort_by_cached_key(|(path, _, is_dir)| {
                    if *is_dir {
                        0
                    } else if let Ok(mut f) = File::open(path) {
                        let mut sample = vec![0u8; 8192];
                        let n = f.read(&mut sample).unwrap_or(0);
                        crate::lsh::LshFingerprint::compute(&sample[..n]).bits[0]
                    } else {
                        0
                    }
                });

                for (path, rel_name, is_dir) in entries_to_add {
                    let mut entry = sevenz_rust::SevenZArchiveEntry::from_path(&path, rel_name);
                    if is_dir {
                        entry.is_directory = true;
                        sz.push_archive_entry(entry, None::<&[u8]>).map_err(|e| {
                            CoreError::Corruption(format!("Failed to add directory to 7z: {}", e))
                        })?;
                    } else {
                        let f = File::open(&path)?;
                        sz.push_archive_entry(entry, Some(f)).map_err(|e| {
                            CoreError::Corruption(format!("Failed to add entry to 7z: {}", e))
                        })?;
                    }
                }

                sz.finish().map_err(|e| {
                    CoreError::Corruption(format!("Failed to finish 7z archive: {}", e))
                })?;
            }
            ArchiveFormat::Rar => {
                return Err(CoreError::UnsupportedFormat(
                    "RAR archive creation is proprietary to WinRAR and prohibited by license. \
                     URU recommends modern .ZUR (higher density, post-quantum encryption) \
                     or standard .7z / .zip."
                        .to_string(),
                ));
            }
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

        let signatures = reader
            .read_signatures()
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

        reader
            .verify_signatures()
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
                "Git command failed: {}",
                err.trim()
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

    /// Intelligent Semantic Cruft Pruning: creates a slimmed copy of an existing .zur archive
    /// with cached, ephemeral, and generated dependency files omitted.
    /// Non-destructive: original archive and local disk files are NEVER modified.
    pub fn slim_zur_archive(
        input_path: &Path,
        output_path: &Path,
        enabled_tiers: Option<&[CruftTier]>,
    ) -> Result<CruftReport, CoreError> {
        let file = File::open(input_path)?;
        let mut reader = zur_core::ZurReader::open(file)
            .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;

        let active_tiers: std::collections::HashSet<CruftTier> = match enabled_tiers {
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

        let entries = reader.entries().to_vec();
        let mut all_archive_paths = std::collections::HashSet::new();
        for entry in &entries {
            if let Some(p) = reader.get_path(entry.entry_id) {
                all_archive_paths.insert(p.to_string());
            }
        }

        let mut report = CruftReport::default();
        let mut keep_entries = Vec::new();
        let mut pruned_dir_prefixes: Vec<String> = Vec::new();

        for entry in &entries {
            let p_str = match reader.get_path(entry.entry_id) {
                Some(p) => p.to_string(),
                None => continue,
            };

            // 1. If inside an already pruned directory prefix, omit immediately
            if pruned_dir_prefixes
                .iter()
                .any(|prefix| p_str.starts_with(prefix))
            {
                report.total_bytes_pruned += entry.file_size;
                if entry.entry_type == 1 {
                    report.total_dirs_pruned += 1;
                } else {
                    report.total_files_pruned += 1;
                }
                continue;
            }

            // 2. Evaluate entry
            let is_cruft = CruftScanner::evaluate_archive_path(
                &p_str,
                entry.entry_type == 1,
                &all_archive_paths,
                &active_tiers,
            );

            if let Some(candidate) = is_cruft {
                report.total_bytes_pruned += entry.file_size;
                if entry.entry_type == 1 {
                    report.total_dirs_pruned += 1;
                    pruned_dir_prefixes.push(format!("{}/", p_str));
                } else {
                    report.total_files_pruned += 1;
                }
                report.candidates.push(candidate);
            } else {
                keep_entries.push(entry.clone());
            }
        }

        // Create slim archive
        if let Some(parent) = output_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let out_file = File::create(output_path)?;
        let mut writer = zur_core::ZurWriter::new(out_file)
            .map_err(|e| CoreError::Corruption(format!("Failed to initialize ZurWriter: {}", e)))?;

        for entry in keep_entries {
            let rel_path = match reader.get_path(entry.entry_id) {
                Some(p) => p.to_string(),
                None => continue,
            };

            if entry.entry_type == 1 {
                writer
                    .add_directory(0, &rel_path, entry.mode, entry.mtime_nanos)
                    .map_err(|e| CoreError::Corruption(e.to_string()))?;
            } else if entry.entry_type == 0 {
                let mut buf = Vec::with_capacity(entry.file_size as usize);
                reader
                    .read_entry(&entry, &mut buf)
                    .map_err(|e| CoreError::Corruption(e.to_string()))?;
                writer
                    .add_file_with_attributes(
                        0,
                        &rel_path,
                        entry.mode,
                        entry.mtime_nanos,
                        &mut &buf[..],
                        entry.attributes.clone(),
                    )
                    .map_err(|e| CoreError::Corruption(e.to_string()))?;
            }
        }

        writer.finalize().map_err(|e| {
            CoreError::Corruption(format!("Failed to finalize slim archive: {}", e))
        })?;

        Ok(report)
    }

    /// Archive all sources with global archive-wide LSH similarity clustering across directory trees.
    /// This co-locates near-duplicate files across different directories and versions into the same
    /// solid macro-block, maximizing Zstandard dictionary hit rates and FastCDC chunk deduplication.
    fn archive_zur_global_clustered<W: Write + std::io::Seek>(
        writer: &mut zur_core::ZurWriter<W>,
        sources: &[PathBuf],
        excluded_paths: Option<&std::collections::HashSet<PathBuf>>,
        sort_order: SortOrder,
    ) -> Result<(), CoreError> {
        let is_pruned = |p: &Path| -> bool {
            if let Some(pruned) = excluded_paths {
                if pruned.contains(p) {
                    return true;
                }
                for ancestor in p.ancestors() {
                    if pruned.contains(ancestor) {
                        return true;
                    }
                }
            }
            false
        };

        struct IngestionFile {
            dir_id: u64,
            file_name: String,
            full_path: PathBuf,
            mode: u32,
            mtime_nanos: i64,
            size: u64,
            extension: String,
            fingerprint: crate::lsh::LshFingerprint,
        }

        let mut dir_map: std::collections::HashMap<PathBuf, u64> = std::collections::HashMap::new();
        let mut all_files: Vec<IngestionFile> = Vec::new();

        for src in sources {
            if is_pruned(src) {
                continue;
            }
            if src.is_file() {
                let name = src
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let meta = src.metadata().ok();
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let mode = {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        meta.as_ref()
                            .map(|m| m.permissions().mode())
                            .unwrap_or(0o644)
                    }
                    #[cfg(not(unix))]
                    {
                        0o644
                    }
                };
                let mtime_nanos = meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos() as i64)
                    .unwrap_or(0);
                let ext = src
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                all_files.push(IngestionFile {
                    dir_id: 0,
                    file_name: name,
                    full_path: src.clone(),
                    mode,
                    mtime_nanos,
                    size,
                    extension: ext,
                    fingerprint: crate::lsh::LshFingerprint {
                        bits: [0; 4],
                        file_size: size,
                    },
                });
            } else if src.is_dir() {
                let mut dir_queue = std::collections::VecDeque::new();
                let root_name = src
                    .file_name()
                    .unwrap_or(src.as_os_str())
                    .to_string_lossy()
                    .to_string();
                let root_meta = src.metadata().ok();
                let root_mtime = root_meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos() as i64)
                    .unwrap_or(0);
                let root_dir_id = writer
                    .add_directory(0, &root_name, 0o755, root_mtime)
                    .map_err(|e| CoreError::Corruption(e.to_string()))?;
                dir_map.insert(src.clone(), root_dir_id);
                dir_queue.push_back((src.clone(), root_dir_id));

                while let Some((cur_dir, cur_dir_id)) = dir_queue.pop_front() {
                    if let Ok(entries) = std::fs::read_dir(&cur_dir) {
                        let mut sorted_entries: Vec<_> = entries.flatten().collect();
                        sorted_entries.sort_by_key(|e| e.file_name());
                        for entry in sorted_entries {
                            let path = entry.path();
                            if is_pruned(&path) {
                                continue;
                            }
                            if path.is_dir() {
                                let sub_name = path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                                let sub_meta = path.metadata().ok();
                                let sub_mode = {
                                    #[cfg(unix)]
                                    {
                                        use std::os::unix::fs::PermissionsExt;
                                        sub_meta
                                            .as_ref()
                                            .map(|m| m.permissions().mode())
                                            .unwrap_or(0o755)
                                    }
                                    #[cfg(not(unix))]
                                    {
                                        0o755
                                    }
                                };
                                let sub_mtime = sub_meta
                                    .as_ref()
                                    .and_then(|m| m.modified().ok())
                                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                                    .map(|d| d.as_nanos() as i64)
                                    .unwrap_or(0);
                                let sub_dir_id = writer
                                    .add_directory(cur_dir_id, &sub_name, sub_mode, sub_mtime)
                                    .map_err(|e| CoreError::Corruption(e.to_string()))?;
                                dir_map.insert(path.clone(), sub_dir_id);
                                dir_queue.push_back((path, sub_dir_id));
                            } else if path.is_file() {
                                let fname = path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                                let fmeta = path.metadata().ok();
                                let fsize = fmeta.as_ref().map(|m| m.len()).unwrap_or(0);
                                let fmode = {
                                    #[cfg(unix)]
                                    {
                                        use std::os::unix::fs::PermissionsExt;
                                        fmeta
                                            .as_ref()
                                            .map(|m| m.permissions().mode())
                                            .unwrap_or(0o644)
                                    }
                                    #[cfg(not(unix))]
                                    {
                                        0o644
                                    }
                                };
                                let fmtime = fmeta
                                    .as_ref()
                                    .and_then(|m| m.modified().ok())
                                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                                    .map(|d| d.as_nanos() as i64)
                                    .unwrap_or(0);
                                let fext = path
                                    .extension()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                                all_files.push(IngestionFile {
                                    dir_id: cur_dir_id,
                                    file_name: fname,
                                    full_path: path,
                                    mode: fmode,
                                    mtime_nanos: fmtime,
                                    size: fsize,
                                    extension: fext,
                                    fingerprint: crate::lsh::LshFingerprint {
                                        bits: [0; 4],
                                        file_size: fsize,
                                    },
                                });
                            }
                        }
                    }
                }
            }
        }

        // Parallel LSH fingerprinting across all CPU cores via Rayon
        use rayon::prelude::*;
        all_files.par_iter_mut().for_each(|item| {
            if let Ok(fp) = crate::lsh::LshFingerprint::compute_from_path(&item.full_path) {
                item.fingerprint = fp;
            }
        });

        // Global cluster ordering across the entire archive
        let cluster_order: Vec<usize> = match sort_order {
            SortOrder::SimHash => {
                let cluster_items: Vec<crate::lsh::FileClusterItem> = all_files
                    .iter()
                    .map(|f| crate::lsh::FileClusterItem {
                        path: f.full_path.clone(),
                        relative_path: f.file_name.clone(),
                        size: f.size,
                        fingerprint: f.fingerprint,
                        extension: f.extension.clone(),
                    })
                    .collect();
                crate::lsh::LshClusterer::cluster_for_solid_compression(&cluster_items)
            }
            SortOrder::Natural => {
                // Natural: preserve sorted directory traversal order
                (0..all_files.len()).collect()
            }
            SortOrder::Extension => {
                let mut indices: Vec<usize> = (0..all_files.len()).collect();
                indices.sort_by(|&a, &b| {
                    all_files[a]
                        .extension
                        .cmp(&all_files[b].extension)
                        .then_with(|| all_files[a].file_name.cmp(&all_files[b].file_name))
                });
                indices
            }
        };

        let is_fast = writer.cdc_profile() == zur_core::zur_spec::cdc_profiles::VECTORCDC_SIMD;

        // Stream files into writer in globally clustered order
        for idx in cluster_order {
            let item = &all_files[idx];
            let mut f = File::open(&item.full_path)?;
            let mut file_bytes = Vec::with_capacity(item.size as usize);
            f.read_to_end(&mut file_bytes)?;

            let mut attrs = Vec::new();
            if is_fast {
                // Fast profile: bypass heavy PRONOM regex suite and instruction prefilters for maximum ingestion throughput
                let ext = std::path::Path::new(&item.file_name)
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                if matches!(ext, "safetensors" | "pt" | "bin" | "gguf") {
                    writer.set_tensor_hint(Some(2));
                }
                attrs.push(("pronom.puid".to_string(), b"generic".to_vec()));
            } else {
                let bof_len = file_bytes.len().min(8192);
                let pronom_info = uru_pronom::PronomMatcher::identify_buffers(
                    &file_bytes[..bof_len],
                    None,
                    item.size,
                    Some(&item.file_name),
                );
                if pronom_info.recommended_codec == uru_pronom::CodecRecommendation::BitshuffleFilter {
                    writer.set_tensor_hint(Some(2));
                }
                attrs.push(("pronom.puid".to_string(), pronom_info.puid.into_bytes()));
                attrs.push((
                    "pronom.name".to_string(),
                    pronom_info.format_name.into_bytes(),
                ));
                attrs.push((
                    "pronom.risk".to_string(),
                    format!("{:?}", pronom_info.risk_level).into_bytes(),
                ));
                attrs.push((
                    "security.cloaked".to_string(),
                    pronom_info.is_cloaked.to_string().into_bytes(),
                ));
                if !pronom_info.compliance_tags.is_empty() {
                    let tags_str = pronom_info
                        .compliance_tags
                        .iter()
                        .map(|t| format!("{:?}", t))
                        .collect::<Vec<_>>()
                        .join(",");
                    attrs.push(("compliance.tags".to_string(), tags_str.into_bytes()));
                }

                // Executable instruction pre-filtering (BCJ / ARM64 / RISC-V) for balanced/archival modes
                if let Some(arch) = uru_codec::detect_executable_arch(&file_bytes) {
                    let arch_str = match arch {
                        uru_codec::PrefilterArch::X86_64 => "x86_64",
                        uru_codec::PrefilterArch::Arm64 => "arm64",
                        uru_codec::PrefilterArch::RiscV => "riscv",
                    };
                    uru_codec::prefilter_encode(arch, &mut file_bytes);
                    attrs.push(("filter.arch".to_string(), arch_str.as_bytes().to_vec()));
                }
            }

            writer
                .add_file_with_attributes(
                    item.dir_id,
                    &item.file_name,
                    item.mode,
                    item.mtime_nanos,
                    &mut std::io::Cursor::new(file_bytes),
                    attrs,
                )
                .map_err(|e| CoreError::Corruption(e.to_string()))?;
        }

        Ok(())
    }

    #[allow(dead_code)]
    fn add_dir_pronom<W: Write + std::io::Seek>(
        writer: &mut zur_core::ZurWriter<W>,
        dir: &Path,
        parent_id: u64,
    ) -> Result<(), CoreError> {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let dir_id = writer
            .add_directory(parent_id, &name, 0o755, 0)
            .map_err(|e| CoreError::Corruption(e.to_string()))?;

        let mut subdirs = Vec::new();
        let mut file_items = Vec::new();

        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                subdirs.push(path);
            } else if path.is_file() {
                let ext = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let fp = crate::lsh::LshFingerprint::compute_from_path(&path).unwrap_or(
                    crate::lsh::LshFingerprint {
                        bits: [0; 4],
                        file_size: path.metadata().map(|m| m.len()).unwrap_or(0),
                    },
                );
                file_items.push(crate::lsh::FileClusterItem {
                    path: path.clone(),
                    relative_path: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    size: fp.file_size,
                    fingerprint: fp,
                    extension: ext,
                });
            }
        }

        // Apply LSH clustering to sort files so near-duplicates are consecutive in the solid block stream
        let cluster_order = crate::lsh::LshClusterer::cluster_for_solid_compression(&file_items);
        for idx in cluster_order {
            let item = &file_items[idx];
            let path = &item.path;
            let file_name = path.file_name().unwrap().to_string_lossy();
            let mut f = File::open(path)?;
            let _meta = path.metadata()?;
            let mode = {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    _meta.permissions().mode()
                }
                #[cfg(not(unix))]
                {
                    0o644
                }
            };
            let pronom_info = uru_pronom::PronomMatcher::identify_file(path).unwrap_or_default();
            if pronom_info.recommended_codec == uru_pronom::CodecRecommendation::BitshuffleFilter {
                writer.set_tensor_hint(Some(2));
            }
            let mut attrs = vec![
                ("pronom.puid".to_string(), pronom_info.puid.into_bytes()),
                (
                    "pronom.name".to_string(),
                    pronom_info.format_name.into_bytes(),
                ),
                (
                    "pronom.risk".to_string(),
                    format!("{:?}", pronom_info.risk_level).into_bytes(),
                ),
                (
                    "security.cloaked".to_string(),
                    pronom_info.is_cloaked.to_string().into_bytes(),
                ),
            ];
            if !pronom_info.compliance_tags.is_empty() {
                let tags_str = pronom_info
                    .compliance_tags
                    .iter()
                    .map(|t| format!("{:?}", t))
                    .collect::<Vec<_>>()
                    .join(",");
                attrs.push(("compliance.tags".to_string(), tags_str.into_bytes()));
            }
            let mut file_bytes = Vec::new();
            f.read_to_end(&mut file_bytes)?;

            // Executable instruction pre-filtering (BCJ / ARM64 / RISC-V)
            if let Some(arch) = uru_codec::detect_executable_arch(&file_bytes) {
                let arch_str = match arch {
                    uru_codec::PrefilterArch::X86_64 => "x86_64",
                    uru_codec::PrefilterArch::Arm64 => "arm64",
                    uru_codec::PrefilterArch::RiscV => "riscv",
                };
                uru_codec::prefilter_encode(arch, &mut file_bytes);
                attrs.push(("filter.arch".to_string(), arch_str.as_bytes().to_vec()));
            }

            writer
                .add_file_with_attributes(
                    dir_id,
                    &file_name,
                    mode,
                    0,
                    &mut std::io::Cursor::new(file_bytes),
                    attrs,
                )
                .map_err(|e| CoreError::Corruption(e.to_string()))?;
        }

        for sub in subdirs {
            Self::add_dir_pronom(writer, &sub, dir_id)?;
        }
        Ok(())
    }

    /// Audit archive using PRONOM technical registry: calculates digital preservation health score
    /// and flags regulatory compliance concerns (HIPAA, PII, Litigation Hold, Cloaked Files).
    pub fn audit_archive(archive_path: &Path) -> Result<ArchiveIntelligenceReport, CoreError> {
        let entries = Self::list(archive_path)?;
        let total_files = entries.iter().filter(|e| !e.is_dir).count();
        let total_uncompressed_bytes: u64 = entries
            .iter()
            .filter(|e| !e.is_dir)
            .map(|e| e.uncompressed_size)
            .sum();

        let mut pronom_items = Vec::new();
        for entry in &entries {
            if entry.is_dir {
                continue;
            }
            let mut id_res = uru_pronom::PronomMatcher::identify_buffers(
                &[],
                None,
                entry.uncompressed_size,
                Some(&entry.name),
            );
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

        let pres_report = uru_pronom::PreservationAuditor::audit(
            pronom_items.iter().map(|(n, r)| (n.as_str(), r)),
        );
        let comp_report =
            uru_pronom::ComplianceAuditor::audit(pronom_items.iter().map(|(n, r)| (n.as_str(), r)));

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
    pub fn salvage_corrupt_archive(
        archive_path: &Path,
        salvage_dest: &Path,
    ) -> Result<Vec<uru_pronom::CarvedFile>, CoreError> {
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
        Self::read_entry_bytes_with_password(archive_path, entry_name, max_bytes, None)
    }

    /// Read raw entry bytes directly into memory with password support and an optional byte cap
    pub fn read_entry_bytes_with_password(
        archive_path: &Path,
        entry_name: &str,
        max_bytes: usize,
        password: Option<&str>,
    ) -> Result<Vec<u8>, CoreError> {
        let format = Self::detect_format(archive_path)?;
        let norm_target = entry_name
            .replace('\\', "/")
            .trim_start_matches('/')
            .to_string();

        let matches_target =
            |n: &str| n == norm_target || n.ends_with(&format!("/{}", norm_target));

        match format {
            ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
                for i in 0..zip.len() {
                    let mut entry = zip.by_index(i)?;
                    let name = entry
                        .name()
                        .replace('\\', "/")
                        .trim_start_matches('/')
                        .to_string();
                    if matches_target(&name) {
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
                Err(CoreError::NotFound(format!(
                    "Entry '{}' not found in ZIP",
                    entry_name
                )))
            }
            ArchiveFormat::Tar | ArchiveFormat::TarGz | ArchiveFormat::TarZst => {
                let file = File::open(archive_path)?;
                let decompressed: Box<dyn Read> = match format {
                    ArchiveFormat::Tar => Box::new(BufReader::new(file)),
                    ArchiveFormat::TarGz => {
                        Box::new(flate2::read::GzDecoder::new(BufReader::new(file)))
                    }
                    ArchiveFormat::TarZst => {
                        Box::new(zstd::stream::Decoder::new(BufReader::new(file))?)
                    }
                    _ => unreachable!(),
                };
                let mut tar = tar::Archive::new(decompressed);
                for entry_res in tar.entries()? {
                    let mut entry = entry_res?;
                    let name = entry
                        .path()?
                        .to_string_lossy()
                        .replace('\\', "/")
                        .trim_start_matches('/')
                        .to_string();
                    if matches_target(&name) {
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
                Err(CoreError::NotFound(format!(
                    "Entry '{}' not found in TAR",
                    entry_name
                )))
            }
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let mut reader = zur_core::ZurReader::open(file).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open .zur archive: {}", e))
                })?;
                let entries = reader.entries().to_vec();
                for entry in &entries {
                    if let Some(path) = reader.get_path(entry.entry_id) {
                        let name = path.replace('\\', "/").trim_start_matches('/').to_string();
                        if matches_target(&name) {
                            if entry.entry_type == 1 {
                                return Err(CoreError::Io(std::io::Error::new(
                                    std::io::ErrorKind::Other,
                                    "Entry is a directory",
                                )));
                            }
                            let mut buf = Vec::new();
                            reader.read_entry(entry, &mut buf).map_err(|e| {
                                CoreError::Corruption(format!("Failed to read entry: {}", e))
                            })?;
                            if buf.len() > max_bytes {
                                buf.truncate(max_bytes);
                            }
                            return Ok(buf);
                        }
                    }
                }
                Err(CoreError::NotFound(format!(
                    "Entry '{}' not found in ZUR",
                    entry_name
                )))
            }
            ArchiveFormat::SevenZip => {
                let pwd = match password {
                    Some(p) => sevenz_rust::Password::from(p),
                    None => sevenz_rust::Password::empty(),
                };
                let (paged_reader, len) = PagedFileReader::open(archive_path)?;
                let mut reader = sevenz_rust::SevenZReader::new(paged_reader, len, pwd).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open .7z archive: {}", e))
                })?;
                let mut found_bytes = None;
                reader
                    .for_each_entries(|entry, entry_reader| {
                        let name = entry
                            .name
                            .replace('\\', "/")
                            .trim_start_matches('/')
                            .to_string();
                        if matches_target(&name) {
                            if entry.is_directory {
                                return Err(sevenz_rust::Error::other("Entry is a directory"));
                            }
                            let mut buf = Vec::new();
                            let mut take = entry_reader.take(max_bytes as u64);
                            take.read_to_end(&mut buf)
                                .map_err(|e| sevenz_rust::Error::other(e.to_string()))?;
                            found_bytes = Some(buf);
                            return Ok(false); // Stop iteration
                        }
                        Ok(true)
                    })
                    .map_err(|e| {
                        CoreError::Corruption(format!("Failed to read .7z entry: {}", e))
                    })?;

                match found_bytes {
                    Some(b) => Ok(b),
                    None => Err(CoreError::NotFound(format!(
                        "Entry '{}' not found in 7z",
                        entry_name
                    ))),
                }
            }
            ArchiveFormat::Rar => {
                let archive = rars::ArchiveReader::read_path(archive_path).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open RAR archive: {}", e))
                })?;
                let raw_pwd = password.map(|s| s.as_bytes());
                for (idx, member) in archive.members().enumerate() {
                    let name = member
                        .meta
                        .name_lossy()
                        .replace('\\', "/")
                        .trim_start_matches('/')
                        .to_string();
                    if matches_target(&name) {
                        if member.meta.is_directory {
                            return Err(CoreError::Io(std::io::Error::new(
                                std::io::ErrorKind::Other,
                                "Entry is a directory",
                            )));
                        }
                        let payloads = archive.read_members_at(&[idx], raw_pwd).map_err(|e| {
                            CoreError::Corruption(format!("Failed to read RAR member: {}", e))
                        })?;
                        if let Some(Some(mut buf)) = payloads.into_iter().next() {
                            if buf.len() > max_bytes {
                                buf.truncate(max_bytes);
                            }
                            return Ok(buf);
                        } else {
                            return Err(CoreError::Corruption(
                                "Failed to decode RAR payload".to_string(),
                            ));
                        }
                    }
                }
                Err(CoreError::NotFound(format!(
                    "Entry '{}' not found in RAR",
                    entry_name
                )))
            }
        }
    }

    /// Extract a single entry directly from an archive to a destination file path.
    /// In .zur archives, this utilizes O(1) index lookup and macro-block addressing
    /// without decompressing or scanning preceding archive blocks.
    pub fn extract_single_entry(
        archive_path: &Path,
        entry_name: &str,
        dest_path: &Path,
        password: Option<&str>,
    ) -> Result<u64, CoreError> {
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let format = Self::detect_format(archive_path)?;
        let norm_target = entry_name
            .replace('\\', "/")
            .trim_start_matches('/')
            .to_string();

        let matches_target =
            |n: &str| n == norm_target || n.ends_with(&format!("/{}", norm_target));

        match format {
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let mut reader = if let Some(pwd) = password {
                    zur_core::ZurReader::open_with_password(file, pwd).map_err(|e| {
                        CoreError::Corruption(format!("Failed to unlock .zur archive: {}", e))
                    })?
                } else {
                    zur_core::ZurReader::open(file).map_err(|e| {
                        CoreError::Corruption(format!("Failed to open .zur archive: {}", e))
                    })?
                };

                let target_basename = norm_target.rsplit('/').next().unwrap_or(&norm_target);
                let entry_opt = reader
                    .entries()
                    .iter()
                    .find(|e| {
                        if e.name != target_basename {
                            return false;
                        }
                        if let Some(path) = reader.get_path(e.entry_id) {
                            let name = path.replace('\\', "/").trim_start_matches('/').to_string();
                            matches_target(&name)
                        } else {
                            false
                        }
                    })
                    .cloned();

                if let Some(entry) = entry_opt {
                    if entry.entry_type == 1 {
                        return Err(CoreError::Io(std::io::Error::new(
                            std::io::ErrorKind::Other,
                            "Entry is a directory",
                        )));
                    }
                    let mut out = BufWriter::new(File::create(dest_path)?);
                    let bytes = reader.read_entry(&entry, &mut out).map_err(|e| {
                        CoreError::Corruption(format!("Failed to read entry: {}", e))
                    })?;
                    out.flush()?;
                    drop(out);

                    // Post-extraction prefilter decoding if applicable
                    if let Some((_, arch_val)) =
                        entry.attributes.iter().find(|(k, _)| k == "filter.arch")
                    {
                        let arch = match arch_val.as_slice() {
                            b"x86_64" => Some(uru_codec::PrefilterArch::X86_64),
                            b"arm64" => Some(uru_codec::PrefilterArch::Arm64),
                            b"riscv" => Some(uru_codec::PrefilterArch::RiscV),
                            _ => None,
                        };
                        if let Some(arch) = arch {
                            if let Ok(mut bytes_read) = std::fs::read(dest_path) {
                                uru_codec::prefilter_decode(arch, &mut bytes_read);
                                let _ = std::fs::write(dest_path, &bytes_read);
                            }
                        }
                    }

                    Ok(bytes)
                } else {
                    Err(CoreError::NotFound(format!(
                        "Entry '{}' not found in ZUR archive",
                        entry_name
                    )))
                }
            }
            ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
                for i in 0..zip.len() {
                    let mut entry = zip.by_index(i)?;
                    let name = entry
                        .name()
                        .replace('\\', "/")
                        .trim_start_matches('/')
                        .to_string();
                    if matches_target(&name) {
                        if entry.is_dir() {
                            return Err(CoreError::Io(std::io::Error::new(
                                std::io::ErrorKind::Other,
                                "Entry is a directory",
                            )));
                        }
                        let mut out = BufWriter::new(File::create(dest_path)?);
                        let bytes = std::io::copy(&mut entry, &mut out)?;
                        out.flush()?;
                        return Ok(bytes);
                    }
                }
                Err(CoreError::NotFound(format!(
                    "Entry '{}' not found in ZIP archive",
                    entry_name
                )))
            }
            ArchiveFormat::Tar | ArchiveFormat::TarGz | ArchiveFormat::TarZst => {
                let file = File::open(archive_path)?;
                let decompressed: Box<dyn Read> = match format {
                    ArchiveFormat::Tar => Box::new(BufReader::new(file)),
                    ArchiveFormat::TarGz => {
                        Box::new(flate2::read::GzDecoder::new(BufReader::new(file)))
                    }
                    ArchiveFormat::TarZst => {
                        Box::new(zstd::stream::Decoder::new(BufReader::new(file))?)
                    }
                    _ => unreachable!(),
                };
                let mut tar = tar::Archive::new(decompressed);
                for entry_res in tar.entries()? {
                    let mut entry = entry_res?;
                    let name = entry
                        .path()?
                        .to_string_lossy()
                        .replace('\\', "/")
                        .trim_start_matches('/')
                        .to_string();
                    if matches_target(&name) {
                        if entry.header().entry_type().is_dir() {
                            return Err(CoreError::Io(std::io::Error::new(
                                std::io::ErrorKind::Other,
                                "Entry is a directory",
                            )));
                        }
                        let mut out = BufWriter::new(File::create(dest_path)?);
                        let bytes = std::io::copy(&mut entry, &mut out)?;
                        out.flush()?;
                        return Ok(bytes);
                    }
                }
                Err(CoreError::NotFound(format!(
                    "Entry '{}' not found in TAR archive",
                    entry_name
                )))
            }
            ArchiveFormat::SevenZip => {
                let pwd = match password {
                    Some(p) => sevenz_rust::Password::from(p),
                    None => sevenz_rust::Password::empty(),
                };
                let (paged_reader, len) = PagedFileReader::open(archive_path)?;
                let mut reader = sevenz_rust::SevenZReader::new(paged_reader, len, pwd).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open .7z archive: {}", e))
                })?;
                let mut found_bytes = None;
                reader
                    .for_each_entries(|entry, entry_reader| {
                        let name = entry
                            .name
                            .replace('\\', "/")
                            .trim_start_matches('/')
                            .to_string();
                        if matches_target(&name) {
                            if entry.is_directory {
                                return Err(sevenz_rust::Error::other("Entry is a directory"));
                            }
                            let mut out = match File::create(dest_path) {
                                Ok(f) => BufWriter::with_capacity(256 * 1024, f),
                                Err(e) => return Err(sevenz_rust::Error::other(e.to_string())),
                            };
                            match std::io::copy(entry_reader, &mut out) {
                                Ok(n) => {
                                    let _ = out.flush();
                                    found_bytes = Some(n);
                                }
                                Err(e) => return Err(sevenz_rust::Error::other(e.to_string())),
                            }
                            return Ok(false); // Stop iteration
                        }
                        Ok(true)
                    })
                    .map_err(|e| {
                        CoreError::Corruption(format!("Failed to read .7z entry: {}", e))
                    })?;

                match found_bytes {
                    Some(b) => Ok(b),
                    None => Err(CoreError::NotFound(format!(
                        "Entry '{}' not found in 7z",
                        entry_name
                    ))),
                }
            }
            ArchiveFormat::Rar => {
                let bytes = Self::read_entry_bytes_with_password(
                    archive_path,
                    entry_name,
                    usize::MAX,
                    password,
                )?;
                std::fs::write(dest_path, &bytes)?;
                Ok(bytes.len() as u64)
            }
        }
    }

    /// Perform a high-speed, in-memory archive integrity test verifying all payload blocks without writing to disk
    pub fn test_archive(
        archive_path: &Path,
        password: Option<&str>,
    ) -> Result<ArchiveTestReport, CoreError> {
        let format = Self::detect_format(archive_path)?;
        let mut files_tested = 0usize;
        let mut bytes_tested = 0u64;
        let mut errors = Vec::new();

        match format {
            ArchiveFormat::Zur => {
                let file = File::open(archive_path)?;
                let mut reader = zur_core::ZurReader::open(file).map_err(|e| {
                    CoreError::Corruption(format!("Failed to parse .zur archive: {}", e))
                })?;
                let entries = reader.entries().to_vec();
                for entry in &entries {
                    if entry.entry_type == 0 {
                        let mut buf = Vec::new();
                        match reader.read_entry(entry, &mut buf) {
                            Ok(_) => {
                                bytes_tested += buf.len() as u64;
                                files_tested += 1;
                            }
                            Err(e) => {
                                errors.push(format!("Entry ID {}: {}", entry.entry_id, e));
                            }
                        }
                    } else {
                        files_tested += 1;
                    }
                }
            }
            ArchiveFormat::SevenZip => {
                let pwd = match password {
                    Some(p) => sevenz_rust::Password::from(p),
                    None => sevenz_rust::Password::empty(),
                };
                let (paged_reader, len) = PagedFileReader::open(archive_path)?;
                let mut reader = sevenz_rust::SevenZReader::new(paged_reader, len, pwd).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open .7z archive: {}", e))
                })?;

                let res = reader.for_each_entries(|entry, entry_reader| {
                    if !entry.is_directory {
                        let mut sink = std::io::sink();
                        match std::io::copy(entry_reader, &mut sink) {
                            Ok(n) => {
                                bytes_tested += n;
                                files_tested += 1;
                            }
                            Err(e) => {
                                errors.push(format!("{}: {}", entry.name, e));
                            }
                        }
                    } else {
                        files_tested += 1;
                    }
                    Ok(true)
                });
                if let Err(e) = res {
                    errors.push(format!("7z stream error: {}", e));
                }
            }
            ArchiveFormat::Rar => {
                let archive = rars::ArchiveReader::read_path(archive_path).map_err(|e| {
                    CoreError::Corruption(format!("Failed to open RAR archive: {}", e))
                })?;
                let raw_pwd = password.map(|s| s.as_bytes());
                let total_members = archive.members().count();
                let indices: Vec<usize> = (0..total_members).collect();

                match archive.read_members_at(&indices, raw_pwd) {
                    Ok(payloads) => {
                        for (member, payload_opt) in archive.members().zip(payloads.into_iter()) {
                            if !member.meta.is_directory {
                                if let Some(buf) = payload_opt {
                                    bytes_tested += buf.len() as u64;
                                    files_tested += 1;
                                } else {
                                    errors.push(format!(
                                        "{}: failed to decode payload",
                                        member.meta.name_lossy()
                                    ));
                                }
                            } else {
                                files_tested += 1;
                            }
                        }
                    }
                    Err(e) => {
                        errors.push(format!("RAR decode error: {}", e));
                    }
                }
            }
            ArchiveFormat::Zip => {
                let file = File::open(archive_path)?;
                let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
                for i in 0..zip.len() {
                    let mut entry = zip.by_index(i)?;
                    if !entry.is_dir() {
                        let mut sink = std::io::sink();
                        match std::io::copy(&mut entry, &mut sink) {
                            Ok(n) => {
                                bytes_tested += n;
                                files_tested += 1;
                            }
                            Err(e) => {
                                errors.push(format!("{}: {}", entry.name(), e));
                            }
                        }
                    } else {
                        files_tested += 1;
                    }
                }
            }
            ArchiveFormat::Tar | ArchiveFormat::TarGz | ArchiveFormat::TarZst => {
                let file = File::open(archive_path)?;
                let decompressed: Box<dyn Read> = match format {
                    ArchiveFormat::Tar => Box::new(BufReader::new(file)),
                    ArchiveFormat::TarGz => {
                        Box::new(flate2::read::GzDecoder::new(BufReader::new(file)))
                    }
                    ArchiveFormat::TarZst => {
                        Box::new(zstd::stream::Decoder::new(BufReader::new(file))?)
                    }
                    _ => unreachable!(),
                };
                let mut tar = tar::Archive::new(decompressed);
                for entry_res in tar.entries()? {
                    match entry_res {
                        Ok(mut entry) => {
                            if !entry.header().entry_type().is_dir() {
                                let mut sink = std::io::sink();
                                match std::io::copy(&mut entry, &mut sink) {
                                    Ok(n) => {
                                        bytes_tested += n;
                                        files_tested += 1;
                                    }
                                    Err(e) => {
                                        let name = entry
                                            .path()
                                            .map(|p| p.to_string_lossy().to_string())
                                            .unwrap_or_else(|_| "unknown".to_string());
                                        errors.push(format!("{}: {}", name, e));
                                    }
                                }
                            } else {
                                files_tested += 1;
                            }
                        }
                        Err(e) => {
                            errors.push(format!("tar stream error: {}", e));
                        }
                    }
                }
            }
        }

        let is_valid = errors.is_empty();
        Ok(ArchiveTestReport {
            files_tested,
            bytes_tested,
            errors,
            is_valid,
        })
    }

    /// Performs a non-destructive or self-healing integrity scrub across all macro-blocks
    /// in a ZUR archive using its Reed-Solomon parity matrix.
    pub fn scrub(
        archive_path: &Path,
        repair: bool,
        password: Option<&str>,
    ) -> Result<zur_core::ScrubReport, CoreError> {
        let format = Self::detect_format(archive_path)?;
        if format != ArchiveFormat::Zur {
            return Err(CoreError::UnsupportedFormat(
                "Proactive Reed-Solomon scrub is only supported on native .zur archives containing parity frames.".to_string(),
            ));
        }

        let file = File::open(archive_path)?;
        let mut reader = match password {
            Some(pwd) => zur_core::ZurReader::open_with_password(file, pwd),
            None => zur_core::ZurReader::open(file),
        }
        .map_err(|e| CoreError::Corruption(format!("Failed to open .zur archive: {}", e)))?;

        let mut report = reader
            .scrub()
            .map_err(|e| CoreError::Corruption(format!("Scrub failure: {}", e)))?;

        if repair && report.repaired_blocks > 0 {
            use std::io::Seek;
            use zur_core::zur_spec::FrameOuterHeader;

            let mut rw_file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(archive_path)?;

            for &corrupted_offset in &report.corrupted_offsets {
                if let Ok((target_seq, recovered_body)) =
                    reader.recover_raw_block_frame_with_parity(corrupted_offset)
                {
                    // Rewrite healed outer frame header and reconstructed body in-place
                    rw_file.seek(std::io::SeekFrom::Start(corrupted_offset))?;
                    let outer = FrameOuterHeader::new(recovered_body.len() as u32, target_seq);
                    outer.write_to(&mut rw_file).map_err(|e| {
                        CoreError::Io(std::io::Error::new(
                            std::io::ErrorKind::Other,
                            format!("Failed to write outer header during repair: {}", e),
                        ))
                    })?;
                    rw_file.write_all(&recovered_body)?;
                    report.repaired_offsets.push(corrupted_offset);
                }
            }
            rw_file.flush()?;
        }

        Ok(report)
    }

    /// Generate rich in-archive preview metadata, thumbnail base64 data, and decoded text
    pub fn get_entry_preview(
        archive_path: &Path,
        entry_name: &str,
        max_bytes: usize,
    ) -> Result<ArchiveEntryPreview, CoreError> {
        let bytes = Self::read_entry_bytes(archive_path, entry_name, max_bytes)?;
        let is_truncated = bytes.len() >= max_bytes;

        let bof = if bytes.len() > 8192 {
            &bytes[..8192]
        } else {
            &bytes[..]
        };
        let eof = if bytes.len() > 8192 {
            &bytes[bytes.len() - 8192..]
        } else {
            &bytes[..]
        };
        let id_res = uru_pronom::PronomMatcher::identify_buffers(
            bof,
            Some(eof),
            bytes.len() as u64,
            Some(entry_name),
        );

        let ext = Path::new(entry_name)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let is_image = id_res.mime_type.starts_with("image/")
            || matches!(
                ext.as_str(),
                "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "svg"
            );

        let text_extensions = [
            "txt", "md", "markdown", "json", "xml", "html", "htm", "css", "js", "jsx", "ts", "tsx",
            "rs", "cs", "c", "cpp", "h", "hpp", "py", "sh", "bat", "cmd", "ps1", "toml", "yaml",
            "yml", "ini", "cfg", "conf", "log", "csv", "tsv", "sql",
        ];

        let mut is_text =
            id_res.mime_type.starts_with("text/") || text_extensions.contains(&ext.as_str());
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
    pub fn diff_archives(
        archive_a: &Path,
        archive_b: &Path,
    ) -> Result<ArchiveDiffReport, CoreError> {
        let entries_a = Self::list(archive_a)?;
        let entries_b = Self::list(archive_b)?;

        let mut map_a = std::collections::BTreeMap::new();
        for e in &entries_a {
            if !e.is_dir {
                let norm = e
                    .name
                    .replace('\\', "/")
                    .trim_start_matches('/')
                    .to_string();
                map_a.insert(norm, e.clone());
            }
        }

        let mut map_b = std::collections::BTreeMap::new();
        for e in &entries_b {
            if !e.is_dir {
                let norm = e
                    .name
                    .replace('\\', "/")
                    .trim_start_matches('/')
                    .to_string();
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
                        size_delta: entry_b.uncompressed_size as i64
                            - entry_a.uncompressed_size as i64,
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

fn walk_dir_with_dirs(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut entries = Vec::new();
    if dir.is_dir() {
        entries.push(dir.to_path_buf());
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                entries.extend(walk_dir_with_dirs(&path)?);
            } else {
                entries.push(path);
            }
        }
    }
    entries.sort();
    Ok(entries)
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
        let hash =
            UruEngine::create(&archive_path, &[src_file.clone()], ArchiveFormat::Zip, 6).unwrap();
        assert_eq!(hash.blake3.len(), 64);

        // List
        let list = UruEngine::list(&archive_path).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "sample.txt");

        // Extract
        let extract_dir = temp_dir.join("extracted");
        let report =
            UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();
        assert_eq!(report.files_extracted, 1);
        assert_eq!(
            std::fs::read(extract_dir.join("sample.txt")).unwrap(),
            b"Hello URU systems archiver!"
        );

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
        UruEngine::create(&archive_path, &[src_file.clone()], ArchiveFormat::Zip, 6).unwrap();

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
        UruEngine::create(&zur_archive_path, &[src_file], ArchiveFormat::Zur, 3).unwrap();

        let zur_sfx_path = temp_dir.join("installer_zur.exe");
        let zur_total_size = UruEngine::convert_to_sfx(&zur_archive_path, &zur_sfx_path).unwrap();
        assert!(zur_total_size > 0);
        assert!(zur_sfx_path.exists());

        let detected_zur = UruEngine::detect_format(&zur_sfx_path).unwrap();
        assert_eq!(detected_zur, ArchiveFormat::Zur);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_ai_tensor_safetensors_archive_roundtrip() {
        let temp_dir = std::env::temp_dir().join("uru_test_tensor_roundtrip");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let tensor_file = temp_dir.join("model.safetensors");
        // SafeTensors 8-byte header length + JSON header + tensor float weights
        let json_hdr = br#"{"weight":{"dtype":"BF16","shape":[16384],"data_offsets":[0,32768]}}"#;
        let mut raw_data = Vec::new();
        raw_data.extend_from_slice(&(json_hdr.len() as u64).to_le_bytes());
        raw_data.extend_from_slice(json_hdr);

        // Add 16,384 BF16 weights clustered around 0
        let mut seed: u64 = 0xABCD12347890;
        for _ in 0..16384 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let norm = ((seed as i32) as f32) / (i32::MAX as f32);
            let w = norm * 0.05;
            let u = w.to_bits();
            let bf16 = (u >> 16) as u16;
            raw_data.extend_from_slice(&bf16.to_le_bytes());
        }

        std::fs::write(&tensor_file, &raw_data).unwrap();

        let archive_path = temp_dir.join("model.zur");
        UruEngine::create(&archive_path, &[tensor_file.clone()], ArchiveFormat::Zur, 3).unwrap();

        assert!(archive_path.exists());
        let meta = archive_path.metadata().unwrap();
        assert!(meta.len() < raw_data.len() as u64);

        let extract_dir = temp_dir.join("extracted");
        let report =
            UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();
        assert_eq!(report.files_extracted, 1);

        let extracted_file = extract_dir.join("model.safetensors");
        assert!(extracted_file.exists());
        let restored_bytes = std::fs::read(&extracted_file).unwrap();
        assert_eq!(restored_bytes, raw_data);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_cdr_document_sanitization_on_extraction() {
        let temp_dir = std::env::temp_dir().join(format!("uru_test_cdr_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let malicious_pdf = temp_dir.join("invoice.pdf");
        let raw_pdf = b"%PDF-1.4\n1 0 obj << /Type /Action /S /JavaScript /JS (app.alert('PWN')) >> endobj\n%%EOF";
        std::fs::write(&malicious_pdf, raw_pdf).unwrap();

        let archive_path = temp_dir.join("documents.zur");
        UruEngine::create(
            &archive_path,
            &[malicious_pdf.clone()],
            ArchiveFormat::Zur,
            3,
        )
        .unwrap();

        let extract_dir = temp_dir.join("clean_out");
        let mut policy = ExtractionPolicy::default();
        policy.sanitize_documents = true;

        let report = UruEngine::extract(&archive_path, &extract_dir, &policy).unwrap();
        assert_eq!(report.files_extracted, 1);

        let sanitized_pdf = extract_dir.join("invoice.pdf");
        assert!(sanitized_pdf.exists());
        let content = std::fs::read_to_string(&sanitized_pdf).unwrap();
        assert!(!content.contains("/JavaScript"));
        assert!(content.contains("/Neutralizd"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_7z_create_list_and_extract_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!("uru_test_7z_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let src_file1 = temp_dir.join("payload.txt");
        std::fs::write(
            &src_file1,
            b"LZMA2 compressed high-efficiency test payload.",
        )
        .unwrap();

        let src_file2 = temp_dir.join("data.bin");
        std::fs::write(&src_file2, vec![0x42u8; 4096]).unwrap();

        let archive_path = temp_dir.join("test.7z");
        let hash = UruEngine::create(
            &archive_path,
            &[src_file1.clone(), src_file2.clone()],
            ArchiveFormat::SevenZip,
            5,
        )
        .unwrap();
        assert_eq!(hash.blake3.len(), 64);
        assert!(archive_path.exists());

        // Test listing
        let list = UruEngine::list(&archive_path).unwrap();
        assert_eq!(list.len(), 2);

        // Test in-memory archive integrity
        let test_rep = UruEngine::test_archive(&archive_path, None).unwrap();
        assert!(test_rep.is_valid);
        assert_eq!(test_rep.files_tested, 2);
        assert!(test_rep.errors.is_empty());

        // Test in-memory QuickLook entry read
        let preview_bytes =
            UruEngine::read_entry_bytes(&archive_path, "payload.txt", 1024).unwrap();
        assert_eq!(
            preview_bytes,
            b"LZMA2 compressed high-efficiency test payload."
        );

        // Extract
        let extract_dir = temp_dir.join("extracted_7z");
        let report =
            UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();
        assert_eq!(report.files_extracted, 2);
        assert_eq!(
            std::fs::read(extract_dir.join("payload.txt")).unwrap(),
            b"LZMA2 compressed high-efficiency test payload."
        );
        assert_eq!(
            std::fs::read(extract_dir.join("data.bin")).unwrap().len(),
            4096
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_7z_create_with_password_and_extract() {
        let temp_dir = std::env::temp_dir().join(format!("uru_test_7z_pwd_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let src_file = temp_dir.join("secret.txt");
        std::fs::write(&src_file, b"Highly confidential LZMA2+AES256 content!").unwrap();

        let archive_path = temp_dir.join("secure.7z");
        UruEngine::create_with_options(
            &archive_path,
            &[src_file.clone()],
            ArchiveFormat::SevenZip,
            5,
            0,
            Some("SecretMasterKey99!"),
            None,
            None,
            None,
        )
        .unwrap();
        assert!(archive_path.exists());

        // In-memory test with correct password
        let test_rep = UruEngine::test_archive(&archive_path, Some("SecretMasterKey99!")).unwrap();
        assert!(test_rep.is_valid);
        assert_eq!(test_rep.files_tested, 1);

        // In-memory entry read with password
        let preview_bytes = UruEngine::read_entry_bytes_with_password(
            &archive_path,
            "secret.txt",
            1024,
            Some("SecretMasterKey99!"),
        )
        .unwrap();
        assert_eq!(preview_bytes, b"Highly confidential LZMA2+AES256 content!");

        // Extract with password
        let extract_dir = temp_dir.join("extracted_secure");
        let report = UruEngine::extract_with_options(
            &archive_path,
            &extract_dir,
            &ExtractionPolicy::default(),
            Some("SecretMasterKey99!"),
            None,
            None,
        )
        .unwrap();
        assert_eq!(report.files_extracted, 1);
        assert_eq!(
            std::fs::read(extract_dir.join("secret.txt")).unwrap(),
            b"Highly confidential LZMA2+AES256 content!"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_rar_creation_prohibited_by_license() {
        let temp_dir =
            std::env::temp_dir().join(format!("uru_test_rar_prohibit_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        let src_file = temp_dir.join("test.txt");
        std::fs::write(&src_file, b"test").unwrap();

        let archive_path = temp_dir.join("prohibited.rar");
        let result = UruEngine::create(&archive_path, &[src_file], ArchiveFormat::Rar, 3);
        assert!(result.is_err());
        let err_msg = result.err().unwrap().to_string();
        assert!(err_msg.contains("RAR archive creation is proprietary to WinRAR"));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_executable_prefilter_arch_detection_and_bit_exact_extraction() {
        let temp_dir =
            std::env::temp_dir().join(format!("uru_test_prefilter_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();

        // 1. Synthesize a valid Linux ELF x86_64 binary header + code payload
        let mut binary_data = vec![0u8; 4096];
        // ELF Magic: \x7f E L F
        binary_data[0..4].copy_from_slice(b"\x7fELF");
        binary_data[4] = 2; // 64-bit ELF
        binary_data[5] = 1; // Little-endian
        binary_data[6] = 1; // Version
                            // e_machine: x86_64 = 62 (0x003E) at offset 18
        binary_data[18] = 62;
        binary_data[19] = 0;

        // Populate realistic relative call instructions (0xE8) targeting a fixed virtual routine
        // When normalized to absolute addresses, repetitive call sites yield identical bytes.
        let target_func = 0x10000u32;
        for i in (128..2048).step_by(16) {
            binary_data[i] = 0xE8; // CALL opcode
            let rel = target_func.wrapping_sub((i as u32).wrapping_add(5));
            binary_data[i + 1..i + 5].copy_from_slice(&rel.to_le_bytes());
        }

        let original_data = binary_data.clone();
        let src_binary_path = temp_dir.join("application.elf");
        std::fs::write(&src_binary_path, &binary_data).unwrap();

        // 2. Archive using UruEngine with ZUR format
        let archive_path = temp_dir.join("app.zur");
        let hash = UruEngine::create(
            &archive_path,
            &[src_binary_path.clone()],
            ArchiveFormat::Zur,
            3,
        )
        .unwrap();
        assert!(!hash.blake3.is_empty());

        // 3. Inspect archive entries to verify "filter.arch" attribute was attached
        let zur_file = File::open(&archive_path).unwrap();
        let reader = zur_core::ZurReader::open(zur_file).unwrap();
        let entry = reader
            .find_by_path("application.elf")
            .expect("Entry must exist");
        let filter_arch_attr = entry.attributes.iter().find(|(k, _)| k == "filter.arch");
        assert!(
            filter_arch_attr.is_some(),
            "filter.arch attribute must be present"
        );
        assert_eq!(filter_arch_attr.unwrap().1, b"x86_64".to_vec());

        // 4. Extract archive and verify 100% bit-exact restoration
        let extract_dir = temp_dir.join("extracted_app");
        let report =
            UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();
        assert_eq!(report.files_extracted, 1);

        let extracted_data = std::fs::read(extract_dir.join("application.elf")).unwrap();
        assert_eq!(
            extracted_data, original_data,
            "Prefilter forward/reverse transformation must be 100% bit-exact"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_power_governor_dynamic_throttling_integration() {
        let ac_gov = PowerGovernor {
            power_source: PowerSource::AcPower,
            battery_percent: None,
            thermal_status: ThermalStatus::Nominal,
            dynamic_throttling_enabled: true,
        };
        assert_eq!(ac_gov.dispatch_compression_level(19), 19);

        let battery_gov = PowerGovernor {
            power_source: PowerSource::Battery,
            battery_percent: Some(50),
            thermal_status: ThermalStatus::Nominal,
            dynamic_throttling_enabled: true,
        };
        assert_eq!(battery_gov.dispatch_compression_level(19), 3);
        assert_eq!(battery_gov.dispatch_compression_level(1), 1);

        let throttled_gov = PowerGovernor {
            power_source: PowerSource::AcPower,
            battery_percent: None,
            thermal_status: ThermalStatus::Throttled,
            dynamic_throttling_enabled: true,
        };
        assert_eq!(throttled_gov.dispatch_compression_level(19), 3);
    }

    #[test]
    fn test_cruft_pruning_and_slim_archive() {
        let temp_dir = tempfile::tempdir().unwrap();
        let project_dir = temp_dir.path().join("demo_project");
        std::fs::create_dir_all(project_dir.join("src")).unwrap();
        std::fs::create_dir_all(project_dir.join("target/debug")).unwrap();
        std::fs::create_dir_all(project_dir.join("node_modules/lodash")).unwrap();

        // 1. Create real project files
        std::fs::write(
            project_dir.join("src/main.rs"),
            b"fn main() { println!(\"Hello World\"); }",
        )
        .unwrap();
        std::fs::write(
            project_dir.join("Cargo.toml"),
            b"[package]\nname = \"demo\"\nversion = \"0.1.0\"",
        )
        .unwrap();
        std::fs::write(project_dir.join("package.json"), b"{\"name\": \"demo\"}").unwrap();

        // 2. Create cruft files
        std::fs::write(project_dir.join("target/debug/build.bin"), vec![0xAA; 1024]).unwrap();
        std::fs::write(
            project_dir.join("node_modules/lodash/index.js"),
            b"module.exports = {};",
        )
        .unwrap();
        std::fs::write(project_dir.join(".DS_Store"), b"\x00\x00\x00\x01Bud1").unwrap();
        std::fs::write(project_dir.join("src/main.rs.swp"), b"VIM SWAP").unwrap();

        // 3. Scan with CruftScanner
        let report = CruftScanner::scan_sources(&[project_dir.clone()], None);
        assert!(!report.is_empty(), "Cruft scanner must detect cruft files");
        assert!(report.total_bytes_pruned > 1024);

        // 4. Archive with clean / pruned paths
        let pruned_set: std::collections::HashSet<PathBuf> =
            report.candidates.iter().map(|c| c.path.clone()).collect();
        let archive_clean = temp_dir.path().join("clean.zur");
        UruEngine::create_with_brand_and_pq_and_clean(
            &archive_clean,
            &[project_dir.clone()],
            ArchiveFormat::Zur,
            6,
            0,
            None,
            None,
            None,
            None,
            None,
            false,
            Some(&pruned_set),
        )
        .unwrap();

        // 5. Verify local files on disk were NEVER deleted or modified (non-destructive guarantee)
        assert!(
            project_dir.join("target/debug/build.bin").exists(),
            "Local target must remain untouched"
        );
        assert!(
            project_dir.join("node_modules/lodash/index.js").exists(),
            "Local node_modules must remain untouched"
        );
        assert!(
            project_dir.join(".DS_Store").exists(),
            "Local .DS_Store must remain untouched"
        );

        // 6. Extract clean archive and verify cruft is absent
        let extract_dest = temp_dir.path().join("extracted_clean");
        UruEngine::extract(&archive_clean, &extract_dest, &ExtractionPolicy::default()).unwrap();
        assert!(extract_dest.join("demo_project/src/main.rs").exists());
        assert!(extract_dest.join("demo_project/Cargo.toml").exists());
        assert!(
            !extract_dest.join("demo_project/target").exists(),
            "target/ must be omitted"
        );
        assert!(
            !extract_dest.join("demo_project/node_modules").exists(),
            "node_modules/ must be omitted"
        );
        assert!(
            !extract_dest.join("demo_project/.DS_Store").exists(),
            ".DS_Store must be omitted"
        );

        // 7. Test uru slim on an existing unpruned archive
        let archive_dirty = temp_dir.path().join("dirty.zur");
        UruEngine::create(
            &archive_dirty,
            &[project_dir.clone()],
            ArchiveFormat::Zur,
            6,
        )
        .unwrap();

        let archive_slim = temp_dir.path().join("slim.zur");
        let slim_report = UruEngine::slim_zur_archive(&archive_dirty, &archive_slim, None).unwrap();
        assert!(
            !slim_report.is_empty(),
            "Slimming must identify and omit cruft entries"
        );

        let extract_slim = temp_dir.path().join("extracted_slim");
        UruEngine::extract(&archive_slim, &extract_slim, &ExtractionPolicy::default()).unwrap();
        assert!(extract_slim.join("demo_project/src/main.rs").exists());
        assert!(!extract_slim.join("demo_project/target").exists());
    }

    #[test]
    fn test_paged_file_reader_random_seeks() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("paged.bin");
        let total_len = PagedFileReader::PAGE_SIZE * 3 + 1234;
        let payload: Vec<u8> = (0..total_len).map(|i| (i.wrapping_mul(31) & 0xFF) as u8).collect();
        std::fs::write(&file_path, &payload).unwrap();

        let (mut reader, len) = PagedFileReader::open(&file_path).unwrap();
        assert_eq!(len as usize, total_len);

        // Interleaved seeks across 4 distant offsets (simulating BCJ2 multi-stream reads)
        let offsets = [
            0usize,
            PagedFileReader::PAGE_SIZE + 17,
            PagedFileReader::PAGE_SIZE * 2 + 500,
            PagedFileReader::PAGE_SIZE * 3 + 100,
            PagedFileReader::PAGE_SIZE - 5,
        ];
        for &off in &offsets {
            reader.seek(SeekFrom::Start(off as u64)).unwrap();
            let mut buf = [0u8; 64];
            reader.read_exact(&mut buf).unwrap();
            assert_eq!(&buf[..], &payload[off..off + 64]);
        }
    }
}
