// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use crc32fast::Hasher as Crc32;
use std::io::{Read, Write};
use thiserror::Error;

pub const ZUR_MAGIC: [u8; 8] = [0x89, 0x5A, 0x55, 0x52, 0x0D, 0x0A, 0x1A, 0x0A]; // \x89ZUR\r\n\x1a\n
pub const FRAME_MAGIC: [u8; 4] = [0x5A, 0x52, 0x46, 0x31]; // 'ZRF1'
pub const FOOTER_MAGIC: [u8; 8] = [0x5A, 0x55, 0x52, 0x46, 0x4F, 0x4F, 0x54, 0x31]; // 'ZURFOOT1'

/// Critical Feature Bit 63: Marks archive as pre-1.0 evaluation draft container.
pub const FEATURE_DRAFT_CONTAINER: u64 = 1 << 63;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum SpecError {
    #[error("Invalid magic identifier: expected {expected:?}, found {found:?}")]
    InvalidMagic { expected: Vec<u8>, found: Vec<u8> },

    #[error("CRC32 checksum mismatch: expected {expected:#010x}, calculated {calculated:#010x}")]
    ChecksumMismatch { expected: u32, calculated: u32 },

    #[error("Unsupported specification version: {major}.{minor}")]
    UnsupportedVersion { major: u16, minor: u16 },

    #[error("I/O error: {0}")]
    Io(String),
}

impl From<std::io::Error> for SpecError {
    fn from(err: std::io::Error) -> Self {
        SpecError::Io(err.to_string())
    }
}

/// 64-byte aligned Master File Header at Offset 0x00
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZurHeader {
    pub magic: [u8; 8],
    pub version_major: u16,
    pub version_minor: u16,
    pub header_len: u32,
    pub critical_features: u64,
    pub optional_features: u64,
    pub container_uuid: [u8; 16],
    pub profile: u8,
    pub hash_alg: u8,
    pub cdc_params: u8,
    pub enc_suite: u8,
    pub max_block_raw: u32,
    pub reserved: u32,
    pub header_crc32: u32,
}

impl Default for ZurHeader {
    fn default() -> Self {
        Self {
            magic: ZUR_MAGIC,
            version_major: 0,
            version_minor: 3,
            header_len: 64,
            critical_features: FEATURE_DRAFT_CONTAINER,
            optional_features: 0,
            container_uuid: [0u8; 16],
            profile: 1,                     // std
            hash_alg: 1,                    // BLAKE3
            cdc_params: 1,                  // FastCDC standard
            enc_suite: 0,                   // None (unencrypted default)
            max_block_raw: 4 * 1024 * 1024, // 4 MiB
            reserved: 0,
            header_crc32: 0,
        }
    }
}

impl ZurHeader {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        let mut buf = Vec::with_capacity(64);
        buf.extend_from_slice(&self.magic);
        buf.write_u16::<LittleEndian>(self.version_major)?;
        buf.write_u16::<LittleEndian>(self.version_minor)?;
        buf.write_u32::<LittleEndian>(self.header_len)?;
        buf.write_u64::<LittleEndian>(self.critical_features)?;
        buf.write_u64::<LittleEndian>(self.optional_features)?;
        buf.extend_from_slice(&self.container_uuid);
        buf.write_u8(self.profile)?;
        buf.write_u8(self.hash_alg)?;
        buf.write_u8(self.cdc_params)?;
        buf.write_u8(self.enc_suite)?;
        buf.write_u32::<LittleEndian>(self.max_block_raw)?;
        buf.write_u32::<LittleEndian>(self.reserved)?;

        // Calculate CRC32 over the first 60 bytes
        let mut crc = Crc32::new();
        crc.update(&buf);
        let checksum = crc.finalize();
        buf.write_u32::<LittleEndian>(checksum)?;

        w.write_all(&buf)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let mut raw = [0u8; 64];
        r.read_exact(&mut raw)?;

        let mut magic = [0u8; 8];
        magic.copy_from_slice(&raw[0..8]);
        if magic != ZUR_MAGIC {
            return Err(SpecError::InvalidMagic {
                expected: ZUR_MAGIC.to_vec(),
                found: magic.to_vec(),
            });
        }

        let mut cur = &raw[8..];
        let version_major = cur.read_u16::<LittleEndian>()?;
        let version_minor = cur.read_u16::<LittleEndian>()?;
        let header_len = cur.read_u32::<LittleEndian>()?;
        let critical_features = cur.read_u64::<LittleEndian>()?;
        let optional_features = cur.read_u64::<LittleEndian>()?;

        let mut container_uuid = [0u8; 16];
        cur.read_exact(&mut container_uuid)?;

        let profile = cur.read_u8()?;
        let hash_alg = cur.read_u8()?;
        let cdc_params = cur.read_u8()?;
        let enc_suite = cur.read_u8()?;
        let max_block_raw = cur.read_u32::<LittleEndian>()?;
        let reserved = cur.read_u32::<LittleEndian>()?;
        let header_crc32 = cur.read_u32::<LittleEndian>()?;

        // Verify CRC32
        let mut crc = Crc32::new();
        crc.update(&raw[0..60]);
        let calc_crc = crc.finalize();
        if calc_crc != header_crc32 {
            return Err(SpecError::ChecksumMismatch {
                expected: header_crc32,
                calculated: calc_crc,
            });
        }

        Ok(Self {
            magic,
            version_major,
            version_minor,
            header_len,
            critical_features,
            optional_features,
            container_uuid,
            profile,
            hash_alg,
            cdc_params,
            enc_suite,
            max_block_raw,
            reserved,
            header_crc32,
        })
    }
}

/// 24-byte Outer Frame Header (Always in Plaintext)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameOuterHeader {
    pub frame_magic: [u8; 4],
    pub stored_len: u32,
    pub seq: u64,
    pub reserved: u32,
    pub crc32: u32,
}

impl FrameOuterHeader {
    pub fn new(stored_len: u32, seq: u64) -> Self {
        let mut f = Self {
            frame_magic: FRAME_MAGIC,
            stored_len,
            seq,
            reserved: 0,
            crc32: 0,
        };
        f.crc32 = f.compute_crc();
        f
    }

    fn compute_crc(&self) -> u32 {
        let mut buf = Vec::with_capacity(20);
        buf.extend_from_slice(&self.frame_magic);
        let _ = buf.write_u32::<LittleEndian>(self.stored_len);
        let _ = buf.write_u64::<LittleEndian>(self.seq);
        let _ = buf.write_u32::<LittleEndian>(self.reserved);
        let mut crc = Crc32::new();
        crc.update(&buf);
        crc.finalize()
    }

    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        let mut buf = Vec::with_capacity(24);
        buf.extend_from_slice(&self.frame_magic);
        buf.write_u32::<LittleEndian>(self.stored_len)?;
        buf.write_u64::<LittleEndian>(self.seq)?;
        buf.write_u32::<LittleEndian>(self.reserved)?;
        buf.write_u32::<LittleEndian>(self.crc32)?;
        w.write_all(&buf)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let mut raw = [0u8; 24];
        r.read_exact(&mut raw)?;

        let mut frame_magic = [0u8; 4];
        frame_magic.copy_from_slice(&raw[0..4]);
        if frame_magic != FRAME_MAGIC {
            return Err(SpecError::InvalidMagic {
                expected: FRAME_MAGIC.to_vec(),
                found: frame_magic.to_vec(),
            });
        }

        let mut cur = &raw[4..];
        let stored_len = cur.read_u32::<LittleEndian>()?;
        let seq = cur.read_u64::<LittleEndian>()?;
        let reserved = cur.read_u32::<LittleEndian>()?;
        let crc32 = cur.read_u32::<LittleEndian>()?;

        let mut crc = Crc32::new();
        crc.update(&raw[0..20]);
        let calc_crc = crc.finalize();
        if calc_crc != crc32 {
            return Err(SpecError::ChecksumMismatch {
                expected: crc32,
                calculated: calc_crc,
            });
        }

        Ok(Self {
            frame_magic,
            stored_len,
            seq,
            reserved,
            crc32,
        })
    }
}

/// 16-byte Inner Frame Header
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameInnerHeader {
    pub frame_type: u8,
    pub flags: u8,
    pub codec: u16,
    pub raw_len: u32,
    pub aux: u32,
    pub reserved: u32,
}

impl FrameInnerHeader {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u8(self.frame_type)?;
        w.write_u8(self.flags)?;
        w.write_u16::<LittleEndian>(self.codec)?;
        w.write_u32::<LittleEndian>(self.raw_len)?;
        w.write_u32::<LittleEndian>(self.aux)?;
        w.write_u32::<LittleEndian>(self.reserved)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let frame_type = r.read_u8()?;
        let flags = r.read_u8()?;
        let codec = r.read_u16::<LittleEndian>()?;
        let raw_len = r.read_u32::<LittleEndian>()?;
        let aux = r.read_u32::<LittleEndian>()?;
        let reserved = r.read_u32::<LittleEndian>()?;

        Ok(Self {
            frame_type,
            flags,
            codec,
            raw_len,
            aux,
            reserved,
        })
    }
}

/// 128-byte Tail Footer pinned to EOF
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZurFooter {
    pub footer_magic: [u8; 8],
    pub generation: u64,
    pub index_offset: u64,
    pub index_length: u64,
    pub index_hash: [u8; 32],
    pub root_hash: [u8; 32],
    pub prev_footer_offset: u64,
    pub total_raw_bytes: u64,
    pub entry_count: u64,
    pub reserved: u32,
    pub footer_crc32: u32,
}

impl ZurFooter {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        let mut buf = Vec::with_capacity(128);
        buf.extend_from_slice(&self.footer_magic);
        buf.write_u64::<LittleEndian>(self.generation)?;
        buf.write_u64::<LittleEndian>(self.index_offset)?;
        buf.write_u64::<LittleEndian>(self.index_length)?;
        buf.extend_from_slice(&self.index_hash);
        buf.extend_from_slice(&self.root_hash);
        buf.write_u64::<LittleEndian>(self.prev_footer_offset)?;
        buf.write_u64::<LittleEndian>(self.total_raw_bytes)?;
        buf.write_u64::<LittleEndian>(self.entry_count)?;
        buf.write_u32::<LittleEndian>(self.reserved)?;

        let mut crc = Crc32::new();
        crc.update(&buf);
        let checksum = crc.finalize();
        buf.write_u32::<LittleEndian>(checksum)?;

        w.write_all(&buf)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let mut raw = [0u8; 128];
        r.read_exact(&mut raw)?;

        let mut footer_magic = [0u8; 8];
        footer_magic.copy_from_slice(&raw[0..8]);
        if footer_magic != FOOTER_MAGIC {
            return Err(SpecError::InvalidMagic {
                expected: FOOTER_MAGIC.to_vec(),
                found: footer_magic.to_vec(),
            });
        }

        let mut cur = &raw[8..];
        let generation = cur.read_u64::<LittleEndian>()?;
        let index_offset = cur.read_u64::<LittleEndian>()?;
        let index_length = cur.read_u64::<LittleEndian>()?;

        let mut index_hash = [0u8; 32];
        cur.read_exact(&mut index_hash)?;

        let mut root_hash = [0u8; 32];
        cur.read_exact(&mut root_hash)?;

        let prev_footer_offset = cur.read_u64::<LittleEndian>()?;
        let total_raw_bytes = cur.read_u64::<LittleEndian>()?;
        let entry_count = cur.read_u64::<LittleEndian>()?;
        let reserved = cur.read_u32::<LittleEndian>()?;
        let footer_crc32 = cur.read_u32::<LittleEndian>()?;

        let mut crc = Crc32::new();
        crc.update(&raw[0..124]);
        let calc_crc = crc.finalize();
        if calc_crc != footer_crc32 {
            return Err(SpecError::ChecksumMismatch {
                expected: footer_crc32,
                calculated: calc_crc,
            });
        }

        Ok(Self {
            footer_magic,
            generation,
            index_offset,
            index_length,
            index_hash,
            root_hash,
            prev_footer_offset,
            total_raw_bytes,
            entry_count,
            reserved,
            footer_crc32,
        })
    }
}

pub mod frame_types {
    pub const BLOCK: u8 = 0x01;
    pub const ZERO: u8 = 0x02;
    pub const ENTRY: u8 = 0x03;
    pub const PARITY: u8 = 0x04;
    pub const INDEX_PAGE: u8 = 0x05;
    pub const PAGE_TABLE: u8 = 0x06;
    pub const SIGNATURE: u8 = 0x07;
    pub const KEYSLOTS: u8 = 0x08;
    /// Application / Brand identity frame (declares brand ID, custom extension, MIME, metadata)
    pub const APP_IDENTITY: u8 = 0x09;
    /// Dual-Anchor Head Mirror / Checkpoint Synchronization Frame (USENIX FAST / Ultrafuturistic spec)
    pub const CHECKPOINT_SYNC: u8 = 0x0A;
    /// Incremental Homomorphic Seal Frame (LtHash16_1024)
    pub const LTHASH_SEAL: u8 = 0x0B;
    /// Searchable Symmetric Encryption (Blind Index) Frame
    pub const BLIND_INDEX: u8 = 0x0C;
    /// Vortex Columnar Tabular Stream Frame (FSST / ALP)
    pub const VORTEX_COLUMNAR: u8 = 0x0D;
    /// 3D Gaussian Splatting & Spatial Computing Frame (SPZ / SOG)
    pub const SPATIAL_SPLAT: u8 = 0x0E;
    /// ZurFlightPlan Execution Recipe Frame (Hardware-Saturating Decompression & Delta Fast-Path)
    pub const FLIGHT_PLAN: u8 = 0x0F;
    pub const PAD: u8 = 0x7F;
}

pub mod cdc_profiles {
    pub const FASTCDC_STANDARD: u8 = 0x01;
    pub const VECTORCDC_SIMD: u8 = 0x02; // USENIX FAST 2025 VectorCDC SIMD engine (25-40 GB/s)
    pub const ULTRACDC_JUMPING: u8 = 0x03; // UltraCDC zero-run jumping
}

/// Dynamic Brand / Application Identity Record
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppIdentityRecord {
    /// Brand/application identifier (e.g. "zur.generic", "studio.gamepack", "cad.project")
    pub brand: String,
    /// Semantic version of the application/format profile (e.g. [1, 0, 0])
    pub version: [u16; 3],
    /// Preferred file extension without leading dot (e.g. "zur", "gpk", "3zp")
    pub preferred_extension: String,
    /// MIME type (e.g. "application/x-zur", "application/vnd.studio.gamepack+zur")
    pub mime_type: String,
    /// 32-byte BLAKE3 hash of external schema, configuration, or profile descriptor
    pub schema_hash: [u8; 32],
    /// Custom application metadata key-value pairs
    pub metadata: Vec<(String, String)>,
}

impl Default for AppIdentityRecord {
    fn default() -> Self {
        Self {
            brand: "zur.generic".to_string(),
            version: [0, 1, 0],
            preferred_extension: "zur".to_string(),
            mime_type: "application/x-zur".to_string(),
            schema_hash: [0u8; 32],
            metadata: Vec::new(),
        }
    }
}

impl AppIdentityRecord {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        let brand_bytes = self.brand.as_bytes();
        w.write_u16::<LittleEndian>(brand_bytes.len() as u16)?;
        w.write_all(brand_bytes)?;

        w.write_u16::<LittleEndian>(self.version[0])?;
        w.write_u16::<LittleEndian>(self.version[1])?;
        w.write_u16::<LittleEndian>(self.version[2])?;

        let ext_bytes = self.preferred_extension.as_bytes();
        w.write_u16::<LittleEndian>(ext_bytes.len() as u16)?;
        w.write_all(ext_bytes)?;

        let mime_bytes = self.mime_type.as_bytes();
        w.write_u16::<LittleEndian>(mime_bytes.len() as u16)?;
        w.write_all(mime_bytes)?;

        w.write_all(&self.schema_hash)?;

        w.write_u16::<LittleEndian>(self.metadata.len() as u16)?;
        for (k, v) in &self.metadata {
            let k_bytes = k.as_bytes();
            w.write_u16::<LittleEndian>(k_bytes.len() as u16)?;
            w.write_all(k_bytes)?;

            let v_bytes = v.as_bytes();
            w.write_u32::<LittleEndian>(v_bytes.len() as u32)?;
            w.write_all(v_bytes)?;
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let brand_len = r.read_u16::<LittleEndian>()? as usize;
        let mut brand_buf = vec![0u8; brand_len];
        r.read_exact(&mut brand_buf)?;
        let brand = String::from_utf8(brand_buf)
            .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in brand: {}", e)))?;

        let v0 = r.read_u16::<LittleEndian>()?;
        let v1 = r.read_u16::<LittleEndian>()?;
        let v2 = r.read_u16::<LittleEndian>()?;

        let ext_len = r.read_u16::<LittleEndian>()? as usize;
        let mut ext_buf = vec![0u8; ext_len];
        r.read_exact(&mut ext_buf)?;
        let preferred_extension = String::from_utf8(ext_buf)
            .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in preferred_extension: {}", e)))?;

        let mime_len = r.read_u16::<LittleEndian>()? as usize;
        let mut mime_buf = vec![0u8; mime_len];
        r.read_exact(&mut mime_buf)?;
        let mime_type = String::from_utf8(mime_buf)
            .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in mime_type: {}", e)))?;

        let mut schema_hash = [0u8; 32];
        r.read_exact(&mut schema_hash)?;

        let meta_len = r.read_u16::<LittleEndian>()? as usize;
        let mut metadata = Vec::with_capacity(meta_len);
        for _ in 0..meta_len {
            let k_len = r.read_u16::<LittleEndian>()? as usize;
            let mut k_buf = vec![0u8; k_len];
            r.read_exact(&mut k_buf)?;
            let k = String::from_utf8(k_buf)
                .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in metadata key: {}", e)))?;

            let v_len = r.read_u32::<LittleEndian>()? as usize;
            let mut v_buf = vec![0u8; v_len];
            r.read_exact(&mut v_buf)?;
            let v = String::from_utf8(v_buf)
                .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in metadata val: {}", e)))?;
            metadata.push((k, v));
        }

        Ok(Self {
            brand,
            version: [v0, v1, v2],
            preferred_extension,
            mime_type,
            schema_hash,
            metadata,
        })
    }
}

pub mod features {
    pub const CRITICAL_ENCRYPTED: u64 = 1 << 0;
    pub const CRITICAL_POST_QUANTUM: u64 = 1 << 1; // NIST FIPS 203 ML-KEM-768
    pub const CRITICAL_COMPRESSION: u64 = 1 << 2;
    pub const CRITICAL_PARITY_SEALED: u64 = 1 << 3;

    // Ultrafuturistic Extensions (Sprint 1 to 4)
    pub const FEAT_DUAL_ANCHOR: u64 = 1 << 4; // Head mirror DAG + trailer index
    pub const FEAT_LTHASH_SEAL: u64 = 1 << 5; // LtHash16_1024 incremental homomorphic seal
    pub const FEAT_CHECKPOINTS: u64 = 1 << 6; // Periodic self-synchronizing checkpoint frames
    pub const FEAT_VORTEX_COLUMNAR: u64 = 1 << 7; // Vortex (FSST / ALP) columnar tabular streams
    pub const FEAT_INSTRUCTION_PREFILTER: u64 = 1 << 8; // Executable instruction normalization pre-filter
    pub const FEAT_BLIND_INDEX: u64 = 1 << 9; // Searchable Symmetric Encryption (Blind Index)
    pub const FEAT_SPATIAL_SPLAT: u64 = 1 << 10; // 3D Gaussian Splatting & Spatial Computing filters (SPZ/SOG)
    pub const FEAT_FLIGHT_PLAN: u64 = 1 << 11; // Zero-Trust Hardware-Saturating Flight Plan
}

pub mod enc_suites {
    pub const NONE: u8 = 0x00;
    pub const XCHACHA20_POLY1305_ARGON2ID: u8 = 0x01;
    pub const HYBRID_PQ_MLKEM768_X25519: u8 = 0x02; // ML-KEM-768 + X25519 + XChaCha20Poly1305
}

pub mod sig_algs {
    pub const ED25519: u8 = 0x01;
    pub const ML_DSA: u8 = 0x02; // Post-Quantum Dilithium (FIPS 204)
    pub const SLH_DSA: u8 = 0x03; // Post-Quantum SPHINCS+ (FIPS 205) Stateless Hash
    pub const HYBRID_ED25519_ML_DSA: u8 = 0x04; // Dual hybrid signature
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SignatureRecord {
    pub sig_alg: u8,
    pub key_id: [u8; 32],
    pub timestamp_sec: u64,
    pub signature_bytes: Vec<u8>,
}

impl SignatureRecord {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u8(self.sig_alg)?;
        w.write_all(&self.key_id)?;
        w.write_u64::<LittleEndian>(self.timestamp_sec)?;
        w.write_u32::<LittleEndian>(self.signature_bytes.len() as u32)?;
        w.write_all(&self.signature_bytes)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let sig_alg = r.read_u8()?;
        let mut key_id = [0u8; 32];
        r.read_exact(&mut key_id)?;
        let timestamp_sec = r.read_u64::<LittleEndian>()?;
        let sig_len = r.read_u32::<LittleEndian>()? as usize;
        let mut signature_bytes = vec![0u8; sig_len];
        r.read_exact(&mut signature_bytes)?;
        Ok(Self {
            sig_alg,
            key_id,
            timestamp_sec,
            signature_bytes,
        })
    }
}

/// Checkpoint synchronization record for dual-anchor stream recovery (USENIX FAST spec)
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CheckpointRecord {
    pub checkpoint_seq: u64,
    pub entry_count: u64,
    pub total_raw_bytes: u64,
    pub last_block_offset: u64,
    pub lthash_digest: [u8; 32],
    pub timestamp_sec: u64,
}

impl CheckpointRecord {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u64::<LittleEndian>(self.checkpoint_seq)?;
        w.write_u64::<LittleEndian>(self.entry_count)?;
        w.write_u64::<LittleEndian>(self.total_raw_bytes)?;
        w.write_u64::<LittleEndian>(self.last_block_offset)?;
        w.write_all(&self.lthash_digest)?;
        w.write_u64::<LittleEndian>(self.timestamp_sec)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let checkpoint_seq = r.read_u64::<LittleEndian>()?;
        let entry_count = r.read_u64::<LittleEndian>()?;
        let total_raw_bytes = r.read_u64::<LittleEndian>()?;
        let last_block_offset = r.read_u64::<LittleEndian>()?;
        let mut lthash_digest = [0u8; 32];
        r.read_exact(&mut lthash_digest)?;
        let timestamp_sec = r.read_u64::<LittleEndian>()?;
        Ok(Self {
            checkpoint_seq,
            entry_count,
            total_raw_bytes,
            last_block_offset,
            lthash_digest,
            timestamp_sec,
        })
    }
}

/// Individual Bloom filter entry in the Searchable Symmetric Encryption (Blind Index) frame
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlindIndexEntry {
    pub entry_id: u64,
    /// 256-bit Bloom filter representing tokenized path and metadata keywords
    pub bloom_filter: [u64; 4],
}

/// Searchable Symmetric Encryption (Blind Index) Record
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlindIndexRecord {
    pub salt: [u8; 16],
    pub entries: Vec<BlindIndexEntry>,
}

impl BlindIndexRecord {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_all(&self.salt)?;
        w.write_u32::<LittleEndian>(self.entries.len() as u32)?;
        for e in &self.entries {
            w.write_u64::<LittleEndian>(e.entry_id)?;
            w.write_u64::<LittleEndian>(e.bloom_filter[0])?;
            w.write_u64::<LittleEndian>(e.bloom_filter[1])?;
            w.write_u64::<LittleEndian>(e.bloom_filter[2])?;
            w.write_u64::<LittleEndian>(e.bloom_filter[3])?;
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let mut salt = [0u8; 16];
        r.read_exact(&mut salt)?;
        let count = r.read_u32::<LittleEndian>()? as usize;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            let entry_id = r.read_u64::<LittleEndian>()?;
            let b0 = r.read_u64::<LittleEndian>()?;
            let b1 = r.read_u64::<LittleEndian>()?;
            let b2 = r.read_u64::<LittleEndian>()?;
            let b3 = r.read_u64::<LittleEndian>()?;
            entries.push(BlindIndexEntry {
                entry_id,
                bloom_filter: [b0, b1, b2, b3],
            });
        }
        Ok(Self { salt, entries })
    }
}

/// Cryptographic Bill of Materials (CBOM) record (NIST SP 800-218 / CycloneDX compliant)
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CryptographicBillOfMaterials {
    pub spec_version: String,
    pub container_uuid: String,
    pub symmetric_cipher: String,
    pub key_encapsulation: String,
    pub signature_algorithms: Vec<String>,
    pub hashing_algorithms: Vec<String>,
    pub homomorphic_seal: Option<String>,
    pub post_quantum_ready: bool,
    pub quantum_security_bits: u16,
    pub blind_index_enabled: bool,
}

pub mod codecs {
    pub const STORE: u16 = 0x00;
    pub const ZSTD: u16 = 0x01;
    pub const ZSTD_DICT: u16 = 0x02;
    pub const FILTER_ZSTD: u16 = 0x03;
    pub const LZMA2: u16 = 0x04;
    pub const FLOAT_SPLIT: u16 = 0x05;
    pub const BITSHUFFLE_ZSTD: u16 = 0x06;
    pub const VORTEX_COLUMNAR: u16 = 0x07; // FSST / ALP columnar tabular codec
    pub const SPATIAL_SPLAT: u16 = 0x08; // 3D Gaussian Splatting & Spatial Computing codec
}

pub mod entry_types {
    pub const FILE: u8 = 0;
    pub const DIRECTORY: u8 = 1;
    pub const SYMLINK: u8 = 2;
    pub const HARDLINK: u8 = 3;
}

/// Content-addressed chunk descriptor inside a macro-block
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChunkDescriptor {
    pub chunk_id: [u8; 32],
    pub block_frame_offset: u64,
    pub offset_in_raw_block: u32,
    pub chunk_len: u32,
}

impl ChunkDescriptor {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_all(&self.chunk_id)?;
        w.write_u64::<LittleEndian>(self.block_frame_offset)?;
        w.write_u32::<LittleEndian>(self.offset_in_raw_block)?;
        w.write_u32::<LittleEndian>(self.chunk_len)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let mut chunk_id = [0u8; 32];
        r.read_exact(&mut chunk_id)?;
        let block_frame_offset = r.read_u64::<LittleEndian>()?;
        let offset_in_raw_block = r.read_u32::<LittleEndian>()?;
        let chunk_len = r.read_u32::<LittleEndian>()?;
        Ok(Self {
            chunk_id,
            block_frame_offset,
            offset_in_raw_block,
            chunk_len,
        })
    }
}

/// Extent mapping for a file: either a chunk reference or a sparse hole
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ExtentMapping {
    Chunk(ChunkDescriptor),
    Hole { length: u64 },
}

impl ExtentMapping {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        match self {
            ExtentMapping::Chunk(c) => {
                w.write_u8(0)?; // tag 0 = Chunk
                c.write_to(w)?;
            }
            ExtentMapping::Hole { length } => {
                w.write_u8(1)?; // tag 1 = Hole
                let dummy_id = [0u8; 32];
                w.write_all(&dummy_id)?;
                w.write_u64::<LittleEndian>(*length)?;
                w.write_u32::<LittleEndian>(0)?;
                w.write_u32::<LittleEndian>(0)?;
            }
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let tag = r.read_u8()?;
        let desc = ChunkDescriptor::read_from(r)?;
        match tag {
            0 => Ok(ExtentMapping::Chunk(desc)),
            1 => Ok(ExtentMapping::Hole {
                length: desc.block_frame_offset,
            }),
            _ => Err(SpecError::Io(format!("Unknown extent tag: {}", tag))),
        }
    }
}

/// Journal entry record representing a file, directory, or symlink
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EntryRecord {
    pub entry_id: u64,
    pub parent_id: u64,
    pub entry_type: u8,
    pub name: String,
    pub mode: u32,
    pub mtime_nanos: i64,
    pub file_size: u64,
    pub file_blake3: [u8; 32],
    pub extents: Vec<ExtentMapping>,
    /// Extensible namespaced key-value attributes (e.g. "com.app.layer", "org.sbom.spdx")
    pub attributes: Vec<(String, Vec<u8>)>,
}

impl EntryRecord {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u64::<LittleEndian>(self.entry_id)?;
        w.write_u64::<LittleEndian>(self.parent_id)?;
        w.write_u8(self.entry_type)?;
        w.write_u32::<LittleEndian>(self.mode)?;
        w.write_i64::<LittleEndian>(self.mtime_nanos)?;
        w.write_u64::<LittleEndian>(self.file_size)?;
        w.write_all(&self.file_blake3)?;

        let name_bytes = self.name.as_bytes();
        w.write_u16::<LittleEndian>(name_bytes.len() as u16)?;
        w.write_all(name_bytes)?;

        w.write_u32::<LittleEndian>(self.extents.len() as u32)?;
        for ext in &self.extents {
            ext.write_to(w)?;
        }

        w.write_u16::<LittleEndian>(self.attributes.len() as u16)?;
        for (k, v) in &self.attributes {
            let k_bytes = k.as_bytes();
            w.write_u16::<LittleEndian>(k_bytes.len() as u16)?;
            w.write_all(k_bytes)?;
            w.write_u32::<LittleEndian>(v.len() as u32)?;
            w.write_all(v)?;
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let entry_id = r.read_u64::<LittleEndian>()?;
        let parent_id = r.read_u64::<LittleEndian>()?;
        let entry_type = r.read_u8()?;
        let mode = r.read_u32::<LittleEndian>()?;
        let mtime_nanos = r.read_i64::<LittleEndian>()?;
        let file_size = r.read_u64::<LittleEndian>()?;
        let mut file_blake3 = [0u8; 32];
        r.read_exact(&mut file_blake3)?;

        let name_len = r.read_u16::<LittleEndian>()? as usize;
        let mut name_buf = vec![0u8; name_len];
        r.read_exact(&mut name_buf)?;
        let name = String::from_utf8(name_buf)
            .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in entry name: {}", e)))?;

        let extents_len = r.read_u32::<LittleEndian>()? as usize;
        let mut extents = Vec::with_capacity(extents_len);
        for _ in 0..extents_len {
            extents.push(ExtentMapping::read_from(r)?);
        }

        let attributes = if let Ok(attr_len) = r.read_u16::<LittleEndian>() {
            let mut attrs = Vec::with_capacity(attr_len as usize);
            for _ in 0..attr_len {
                let k_len = r.read_u16::<LittleEndian>()? as usize;
                let mut k_buf = vec![0u8; k_len];
                r.read_exact(&mut k_buf)?;
                let k = String::from_utf8(k_buf)
                    .map_err(|e| SpecError::Io(format!("Invalid UTF-8 in attribute key: {}", e)))?;

                let v_len = r.read_u32::<LittleEndian>()? as usize;
                let mut v_buf = vec![0u8; v_len];
                r.read_exact(&mut v_buf)?;
                attrs.push((k, v_buf));
            }
            attrs
        } else {
            Vec::new()
        };

        Ok(Self {
            entry_id,
            parent_id,
            entry_type,
            name,
            mode,
            mtime_nanos,
            file_size,
            file_blake3,
            extents,
            attributes,
        })
    }
}

/// Directory entry pointer inside the Page Directory / Page Table
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PageDirectoryEntry {
    pub page_id: u32,
    pub frame_offset: u64,
    pub frame_len: u32,
    pub page_hash: [u8; 32],
    pub first_entry_name: String,
    pub last_entry_name: String,
}

impl PageDirectoryEntry {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u32::<LittleEndian>(self.page_id)?;
        w.write_u64::<LittleEndian>(self.frame_offset)?;
        w.write_u32::<LittleEndian>(self.frame_len)?;
        w.write_all(&self.page_hash)?;

        let f_bytes = self.first_entry_name.as_bytes();
        w.write_u16::<LittleEndian>(f_bytes.len() as u16)?;
        w.write_all(f_bytes)?;

        let l_bytes = self.last_entry_name.as_bytes();
        w.write_u16::<LittleEndian>(l_bytes.len() as u16)?;
        w.write_all(l_bytes)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let page_id = r.read_u32::<LittleEndian>()?;
        let frame_offset = r.read_u64::<LittleEndian>()?;
        let frame_len = r.read_u32::<LittleEndian>()?;
        let mut page_hash = [0u8; 32];
        r.read_exact(&mut page_hash)?;

        let f_len = r.read_u16::<LittleEndian>()? as usize;
        let mut f_buf = vec![0u8; f_len];
        r.read_exact(&mut f_buf)?;
        let first_entry_name =
            String::from_utf8(f_buf).map_err(|e| SpecError::Io(format!("Invalid UTF-8: {}", e)))?;

        let l_len = r.read_u16::<LittleEndian>()? as usize;
        let mut l_buf = vec![0u8; l_len];
        r.read_exact(&mut l_buf)?;
        let last_entry_name =
            String::from_utf8(l_buf).map_err(|e| SpecError::Io(format!("Invalid UTF-8: {}", e)))?;

        Ok(Self {
            page_id,
            frame_offset,
            frame_len,
            page_hash,
            first_entry_name,
            last_entry_name,
        })
    }
}

/// Master Page Table pointing to all Index Pages
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PageTable {
    pub generation: u64,
    pub pages: Vec<PageDirectoryEntry>,
}

impl PageTable {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u64::<LittleEndian>(self.generation)?;
        w.write_u32::<LittleEndian>(self.pages.len() as u32)?;
        for p in &self.pages {
            p.write_to(w)?;
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let generation = r.read_u64::<LittleEndian>()?;
        let pages_len = r.read_u32::<LittleEndian>()? as usize;
        let mut pages = Vec::with_capacity(pages_len);
        for _ in 0..pages_len {
            pages.push(PageDirectoryEntry::read_from(r)?);
        }
        Ok(Self { generation, pages })
    }
}

/// Advisory hint for sequential, vectorized block decompression
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlockExtractionHint {
    pub block_offset: u64,
    pub raw_bytes: u32,
    pub codec: u16,
    pub file_indices: Vec<u32>, // indices of entries residing fully/partially in this block
}

impl BlockExtractionHint {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u64::<LittleEndian>(self.block_offset)?;
        w.write_u32::<LittleEndian>(self.raw_bytes)?;
        w.write_u16::<LittleEndian>(self.codec)?;
        w.write_u32::<LittleEndian>(self.file_indices.len() as u32)?;
        for idx in &self.file_indices {
            w.write_u32::<LittleEndian>(*idx)?;
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let block_offset = r.read_u64::<LittleEndian>()?;
        let raw_bytes = r.read_u32::<LittleEndian>()?;
        let codec = r.read_u16::<LittleEndian>()?;
        let count = r.read_u32::<LittleEndian>()? as usize;
        let mut file_indices = Vec::with_capacity(count);
        for _ in 0..count {
            file_indices.push(r.read_u32::<LittleEndian>()?);
        }
        Ok(Self {
            block_offset,
            raw_bytes,
            codec,
            file_indices,
        })
    }
}

/// 4-point lightweight file fingerprint for sub-second re-archiving / delta bypass
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FileStateFingerprint {
    pub entry_index: u32,
    pub file_size: u64,
    pub mtime_nanos: i64,
    pub inode_or_id: u64,
    pub fast_head_tail_hash: [u8; 16], // 8B head + 8B tail BLAKE3 prefix
}

impl FileStateFingerprint {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u32::<LittleEndian>(self.entry_index)?;
        w.write_u64::<LittleEndian>(self.file_size)?;
        w.write_i64::<LittleEndian>(self.mtime_nanos)?;
        w.write_u64::<LittleEndian>(self.inode_or_id)?;
        w.write_all(&self.fast_head_tail_hash)?;
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let entry_index = r.read_u32::<LittleEndian>()?;
        let file_size = r.read_u64::<LittleEndian>()?;
        let mtime_nanos = r.read_i64::<LittleEndian>()?;
        let inode_or_id = r.read_u64::<LittleEndian>()?;
        let mut fast_head_tail_hash = [0u8; 16];
        r.read_exact(&mut fast_head_tail_hash)?;
        Ok(Self {
            entry_index,
            file_size,
            mtime_nanos,
            inode_or_id,
            fast_head_tail_hash,
        })
    }
}

/// Complete Zero-Trust Flight Plan (Frame 0x0F)
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ZurFlightPlan {
    pub version: u16,
    pub flags: u16,
    pub recommended_threads: u16,
    pub peak_arena_bytes: u64,
    pub block_hints: Vec<BlockExtractionHint>,
    pub state_fingerprints: Vec<FileStateFingerprint>,
}

impl Default for ZurFlightPlan {
    fn default() -> Self {
        Self {
            version: 1,
            flags: 0,
            recommended_threads: 0,
            peak_arena_bytes: 0,
            block_hints: Vec::new(),
            state_fingerprints: Vec::new(),
        }
    }
}

impl ZurFlightPlan {
    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), SpecError> {
        w.write_u16::<LittleEndian>(self.version)?;
        w.write_u16::<LittleEndian>(self.flags)?;
        w.write_u16::<LittleEndian>(self.recommended_threads)?;
        w.write_u64::<LittleEndian>(self.peak_arena_bytes)?;

        w.write_u32::<LittleEndian>(self.block_hints.len() as u32)?;
        for bh in &self.block_hints {
            bh.write_to(w)?;
        }

        w.write_u32::<LittleEndian>(self.state_fingerprints.len() as u32)?;
        for fp in &self.state_fingerprints {
            fp.write_to(w)?;
        }
        Ok(())
    }

    pub fn read_from<R: Read>(r: &mut R) -> Result<Self, SpecError> {
        let version = r.read_u16::<LittleEndian>()?;
        let flags = r.read_u16::<LittleEndian>()?;
        let recommended_threads = r.read_u16::<LittleEndian>()?;
        let peak_arena_bytes = r.read_u64::<LittleEndian>()?;

        let block_count = r.read_u32::<LittleEndian>()? as usize;
        let mut block_hints = Vec::with_capacity(block_count);
        for _ in 0..block_count {
            block_hints.push(BlockExtractionHint::read_from(r)?);
        }

        let fp_count = r.read_u32::<LittleEndian>()? as usize;
        let mut state_fingerprints = Vec::with_capacity(fp_count);
        for _ in 0..fp_count {
            state_fingerprints.push(FileStateFingerprint::read_from(r)?);
        }

        Ok(Self {
            version,
            flags,
            recommended_threads,
            peak_arena_bytes,
            block_hints,
            state_fingerprints,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_serialization() {
        let mut header = ZurHeader::default();
        header.critical_features = 0x01;
        let mut bytes = Vec::new();
        header.write_to(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 64);

        let parsed = ZurHeader::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(header.magic, parsed.magic);
        assert_eq!(header.critical_features, parsed.critical_features);
    }

    #[test]
    fn test_frame_header_serialization() {
        let frame = FrameOuterHeader::new(1024, 42);
        let mut bytes = Vec::new();
        frame.write_to(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 24);

        let parsed = FrameOuterHeader::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(frame.stored_len, parsed.stored_len);
        assert_eq!(frame.seq, parsed.seq);
        assert_eq!(frame.crc32, parsed.crc32);
    }

    #[test]
    fn test_footer_serialization() {
        let footer = ZurFooter {
            footer_magic: FOOTER_MAGIC,
            generation: 1,
            index_offset: 4096,
            index_length: 512,
            index_hash: [0xAA; 32],
            root_hash: [0xBB; 32],
            prev_footer_offset: 0,
            total_raw_bytes: 1_000_000,
            entry_count: 50,
            reserved: 0,
            footer_crc32: 0,
        };

        let mut bytes = Vec::new();
        footer.write_to(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 128);

        let parsed = ZurFooter::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(footer.generation, parsed.generation);
        assert_eq!(footer.total_raw_bytes, parsed.total_raw_bytes);
        assert_eq!(footer.index_hash, parsed.index_hash);
    }

    #[test]
    fn test_entry_record_serialization() {
        let entry = EntryRecord {
            entry_id: 10,
            parent_id: 0,
            entry_type: entry_types::FILE,
            name: "test_binary.bin".to_string(),
            mode: 0o755,
            mtime_nanos: 1700000000_000000000,
            file_size: 10240,
            file_blake3: [0x55; 32],
            extents: vec![
                ExtentMapping::Chunk(ChunkDescriptor {
                    chunk_id: [0x11; 32],
                    block_frame_offset: 64,
                    offset_in_raw_block: 0,
                    chunk_len: 4096,
                }),
                ExtentMapping::Hole { length: 2048 },
                ExtentMapping::Chunk(ChunkDescriptor {
                    chunk_id: [0x22; 32],
                    block_frame_offset: 64,
                    offset_in_raw_block: 4096,
                    chunk_len: 4096,
                }),
            ],
            attributes: vec![
                ("com.app.layer".to_string(), vec![1, 2, 3]),
                ("org.format.brand".to_string(), b"custom_game".to_vec()),
            ],
        };

        let mut bytes = Vec::new();
        entry.write_to(&mut bytes).unwrap();

        let parsed = EntryRecord::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(entry, parsed);
    }

    #[test]
    fn test_app_identity_record_serialization() {
        let app_id = AppIdentityRecord {
            brand: "studio.gamepack".to_string(),
            version: [2, 1, 0],
            preferred_extension: "gpk".to_string(),
            mime_type: "application/vnd.studio.gamepack+zur".to_string(),
            schema_hash: [0xAA; 32],
            metadata: vec![
                ("engine.target".to_string(), "vulkan".to_string()),
                ("engine.version".to_string(), "5.4.1".to_string()),
            ],
        };

        let mut bytes = Vec::new();
        app_id.write_to(&mut bytes).unwrap();

        let parsed = AppIdentityRecord::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(app_id, parsed);
    }

    #[test]
    fn test_page_table_serialization() {
        let table = PageTable {
            generation: 1,
            pages: vec![
                PageDirectoryEntry {
                    page_id: 0,
                    frame_offset: 10000,
                    frame_len: 256,
                    page_hash: [0x99; 32],
                    first_entry_name: "a.txt".to_string(),
                    last_entry_name: "m.txt".to_string(),
                },
                PageDirectoryEntry {
                    page_id: 1,
                    frame_offset: 10256,
                    frame_len: 256,
                    page_hash: [0x88; 32],
                    first_entry_name: "n.txt".to_string(),
                    last_entry_name: "z.txt".to_string(),
                },
            ],
        };

        let mut bytes = Vec::new();
        table.write_to(&mut bytes).unwrap();

        let parsed = PageTable::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(table, parsed);
    }

    #[test]
    fn test_flight_plan_serialization() {
        let plan = ZurFlightPlan {
            version: 1,
            flags: 0,
            recommended_threads: 8,
            peak_arena_bytes: 64 * 1024 * 1024,
            block_hints: vec![
                BlockExtractionHint {
                    block_offset: 1024,
                    raw_bytes: 4 * 1024 * 1024,
                    codec: 1,
                    file_indices: vec![0, 1, 2],
                },
                BlockExtractionHint {
                    block_offset: 2048,
                    raw_bytes: 2 * 1024 * 1024,
                    codec: 1,
                    file_indices: vec![2, 3],
                },
            ],
            state_fingerprints: vec![
                FileStateFingerprint {
                    entry_index: 0,
                    file_size: 1024,
                    mtime_nanos: 1700000000_000000000,
                    inode_or_id: 12345,
                    fast_head_tail_hash: [0x7A; 16],
                },
                FileStateFingerprint {
                    entry_index: 1,
                    file_size: 2048,
                    mtime_nanos: 1700000001_000000000,
                    inode_or_id: 12346,
                    fast_head_tail_hash: [0x8B; 16],
                },
            ],
        };

        let mut bytes = Vec::new();
        plan.write_to(&mut bytes).unwrap();

        let parsed = ZurFlightPlan::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(plan, parsed);
    }
}
