// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use serde::{Deserialize, Serialize};

/// High-level format categories according to PRONOM digital taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FormatCategory {
    Document,
    Image,
    Audio,
    Video,
    Archive,
    Executable,
    Database,
    SourceCode,
    Font,
    System,
    Unknown,
}

/// Digital preservation risk classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RiskLevel {
    /// Standard, well-documented, open formats (e.g. PDF/A, PNG, CSV, Plain Text, FLAC).
    Low,
    /// Common proprietary formats with active software support but minor vendor lock-in.
    Medium,
    /// Deprecated, obsolete, or abandoned formats (e.g. Flash SWF, WordPerfect, Lotus 1-2-3).
    High,
    /// Critical security or execution hazard (e.g. cloaked executable masquerading as document).
    Critical,
}

/// Regulatory compliance tags identifying legally-governed content inside archives.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ComplianceTag {
    /// Medical diagnostic images (DICOM) regulated under HIPAA / HITECH.
    HipaaDicom,
    /// Relational or structured database files holding potential PII (GDPR / CCPA).
    PiiDatabase,
    /// Email archives subject to legal discovery, litigation hold, or FOIA requests.
    EmailDiscovery,
    /// Cryptographic key material, certificates, or secrets (PEM, PFX, PKCS#12).
    CryptoKeyOrCertificate,
    /// Native binary executable or dynamic library.
    ExecutableBinary,
    /// High-risk legacy format with active known security vulnerabilities (e.g. Adobe Flash).
    LegacyVulnerability,
}

/// Confidence rating of the format identification match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdentificationConfidence {
    /// Exact match on both BOF (beginning-of-file) and EOF (end-of-file) binary signatures.
    ExactByteMatch,
    /// Strong match on unique prefix magic bytes with valid internal structural constraints.
    HeaderByteMatch,
    /// Heuristic match on internal patterns or text structure.
    HeuristicMatch,
    /// File extension match only (no distinguishing magic bytes or signature available).
    ExtensionOnly,
    /// Unrecognized file structure.
    Unknown,
}

/// Optimal codec recommendation derived from true format traits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CodecRecommendation {
    /// File is already compressed (JPEG, MP4, 7Z, PNG); recompression wastes CPU. Store directly.
    Store,
    /// Balanced general-purpose compression (Fast Zstandard level 3).
    FastZstd,
    /// High compressibility text/code (Zstandard level 19+ with dictionary).
    DenseZstd,
    /// Executable binary; applies BCJ2 / x86 call-relative pre-filter before compression.
    BcjExecutableFilter,
    /// AI / Deep learning tensor weights (.safetensors, .pt, .onnx, .npy, .arrow); applies SIMD Bitshuffle filter before compression.
    BitshuffleFilter,
}

/// Comprehensive PRONOM format definition record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PronomFormat {
    pub puid: String,
    pub name: String,
    pub mime: String,
    pub extensions: Vec<String>,
    pub category: FormatCategory,
    pub risk_level: RiskLevel,
    pub is_precompressed: bool,
    pub successor_puid: Option<String>,
    pub successor_name: Option<String>,
    pub compliance_tags: Vec<ComplianceTag>,
}

/// Result of format identification against a byte stream or file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentificationResult {
    pub puid: String,
    pub format_name: String,
    pub mime_type: String,
    pub category: FormatCategory,
    pub risk_level: RiskLevel,
    pub confidence: IdentificationConfidence,
    pub extension_mismatch: bool,
    pub is_cloaked: bool,
    pub is_polyglot: bool,
    pub conflicting_puids: Vec<String>,
    pub is_precompressed: bool,
    pub compliance_tags: Vec<ComplianceTag>,
    pub recommended_codec: CodecRecommendation,
    pub successor_puid: Option<String>,
    pub successor_name: Option<String>,
    pub slack_space_detected: bool,
    pub slack_bytes_count: u64,
}

impl Default for IdentificationResult {
    fn default() -> Self {
        Self {
            puid: "x-fmt/unknown".to_string(),
            format_name: "Generic Binary Stream".to_string(),
            mime_type: "application/octet-stream".to_string(),
            category: FormatCategory::Unknown,
            risk_level: RiskLevel::Low,
            confidence: IdentificationConfidence::Unknown,
            extension_mismatch: false,
            is_cloaked: false,
            is_polyglot: false,
            conflicting_puids: Vec::new(),
            is_precompressed: false,
            compliance_tags: Vec::new(),
            recommended_codec: CodecRecommendation::FastZstd,
            successor_puid: None,
            successor_name: None,
            slack_space_detected: false,
            slack_bytes_count: 0,
        }
    }
}
