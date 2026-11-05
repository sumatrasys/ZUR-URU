// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::model::{
    CodecRecommendation, FormatCategory, IdentificationConfidence, IdentificationResult, RiskLevel,
};
use crate::signatures::{CompiledSignature, PRONOM_REGISTRY};

pub const BOF_SAMPLE_LEN: usize = 8192;
pub const EOF_SAMPLE_LEN: usize = 8192;

pub struct PronomMatcher;

impl PronomMatcher {
    /// Identifies format using byte buffers: a BOF sample (up to 8KB) and an optional EOF sample.
    pub fn identify_buffers(
        bof: &[u8],
        eof: Option<&[u8]>,
        total_file_size: u64,
        filename: Option<&str>,
    ) -> IdentificationResult {
        let mut best_sig: Option<&'static CompiledSignature> = None;
        let mut matched_puids = Vec::new();

        // 1. Scan compiled signatures against BOF
        for sig in PRONOM_REGISTRY {
            if bof.len() >= sig.bof_offset + sig.bof_magic.len() {
                let slice = &bof[sig.bof_offset..sig.bof_offset + sig.bof_magic.len()];
                if slice == sig.bof_magic {
                    // Check secondary BOF magic if required
                    if let Some(sec_magic) = sig.secondary_bof_magic {
                        if bof.len() >= sig.secondary_bof_offset + sec_magic.len() {
                            let sec_slice = &bof[sig.secondary_bof_offset
                                ..sig.secondary_bof_offset + sec_magic.len()];
                            if sec_slice != sec_magic {
                                continue;
                            }
                        } else {
                            continue;
                        }
                    }

                    matched_puids.push(sig.puid.to_string());
                    if let Some(current) = best_sig {
                        if sig.bof_magic.len() > current.bof_magic.len() {
                            best_sig = Some(sig);
                        }
                    } else {
                        best_sig = Some(sig);
                    }
                }
            }
        }

        // 2. Resolve extension
        let ext = filename
            .and_then(|f| Path::new(f).extension())
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        let mut res = IdentificationResult::default();

        if let Some(sig) = best_sig {
            res.puid = sig.puid.to_string();
            res.format_name = sig.name.to_string();
            res.mime_type = sig.mime.to_string();
            res.category = sig.category;
            res.risk_level = sig.risk_level;
            res.confidence = IdentificationConfidence::HeaderByteMatch;
            res.is_precompressed = sig.is_precompressed;
            res.compliance_tags = sig.compliance_tags.to_vec();
            res.successor_puid = sig.successor_puid.map(|s| s.to_string());
            res.successor_name = sig.successor_name.map(|s| s.to_string());

            // Check if EOF marker also matches
            if let (Some(eof_slice), Some(eof_magic)) = (eof, sig.eof_magic) {
                if let Some(found_pos) = find_subsequence(eof_slice, eof_magic) {
                    res.confidence = IdentificationConfidence::ExactByteMatch;
                    let remaining_after = eof_slice.len() - (found_pos + eof_magic.len());
                    if remaining_after > 64 {
                        res.slack_space_detected = true;
                        res.slack_bytes_count = remaining_after as u64;
                    }
                }
            }

            // Extension validation
            if !ext.is_empty() {
                let matches_ext = sig.extensions.iter().any(|&e| e.eq_ignore_ascii_case(&ext));
                if !matches_ext {
                    res.extension_mismatch = true;
                    // Check for cloaking: dangerous executable disguised as document/media
                    if sig.category == FormatCategory::Executable {
                        let benign_doc_or_media = [
                            "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "jpg", "jpeg",
                            "png", "gif", "mp3", "mp4", "txt", "rtf", "zip",
                        ];
                        if benign_doc_or_media.contains(&ext.as_str()) {
                            res.is_cloaked = true;
                            res.risk_level = RiskLevel::Critical;
                        }
                    }
                }
            }

            // Polyglot detection: multiple distinct format families
            if matched_puids.len() > 1 {
                res.is_polyglot = true;
                res.conflicting_puids = matched_puids;
            }

            // Codec recommendation
            res.recommended_codec = if sig.is_precompressed {
                CodecRecommendation::Store
            } else if sig.puid == "fmt/safetensors"
                || sig.puid == "fmt/npy"
                || sig.puid == "fmt/arrow"
                || sig.puid == "fmt/gguf"
                || sig.puid == "fmt/onnx"
                || sig.puid == "fmt/pytorch"
            {
                CodecRecommendation::BitshuffleFilter
            } else if sig.category == FormatCategory::Executable {
                CodecRecommendation::BcjExecutableFilter
            } else if sig.category == FormatCategory::Document
                || sig.category == FormatCategory::Database
            {
                CodecRecommendation::DenseZstd
            } else {
                CodecRecommendation::FastZstd
            };

            return res;
        }

        // 3. Fallback: Extension heuristics for plain text, source code, and AI model weights
        if !ext.is_empty() {
            match ext.as_str() {
                "safetensors" => {
                    res.puid = "fmt/safetensors".to_string();
                    res.format_name = "SafeTensors Deep Learning Weights".to_string();
                    res.mime_type = "application/x-safetensors".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::BitshuffleFilter;
                }
                "pt" | "pth" | "bin" | "ckpt" => {
                    res.puid = "fmt/pytorch".to_string();
                    res.format_name = "PyTorch / ML Tensor Checkpoint".to_string();
                    res.mime_type = "application/x-pytorch".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::BitshuffleFilter;
                }
                "onnx" => {
                    res.puid = "fmt/onnx".to_string();
                    res.format_name = "Open Neural Network Exchange (ONNX) Model".to_string();
                    res.mime_type = "application/x-onnx".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::BitshuffleFilter;
                }
                "npy" => {
                    res.puid = "fmt/npy".to_string();
                    res.format_name = "NumPy Numerical Array".to_string();
                    res.mime_type = "application/x-numpy".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::BitshuffleFilter;
                }
                "arrow" | "feather" => {
                    res.puid = "fmt/arrow".to_string();
                    res.format_name = "Apache Arrow Columnar IPC Format".to_string();
                    res.mime_type = "application/vnd.apache.arrow.file".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::BitshuffleFilter;
                }
                "gguf" => {
                    res.puid = "fmt/gguf".to_string();
                    res.format_name = "GGUF Quantized Neural Network Model".to_string();
                    res.mime_type = "application/x-gguf".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::BitshuffleFilter;
                }
                "txt" | "md" | "markdown" => {
                    res.puid = "x-fmt/111-text".to_string();
                    res.format_name = "Plain Text Document".to_string();
                    res.mime_type = "text/plain".to_string();
                    res.category = FormatCategory::Document;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::DenseZstd;
                }
                "rs" | "c" | "cpp" | "h" | "hpp" | "py" | "js" | "ts" | "java" | "go" | "cs"
                | "html" | "css" => {
                    res.puid = "x-fmt/source-code".to_string();
                    res.format_name = "Program Source Code".to_string();
                    res.mime_type = "text/plain".to_string();
                    res.category = FormatCategory::SourceCode;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::DenseZstd;
                }
                "json" => {
                    res.puid = "fmt/817".to_string();
                    res.format_name = "JSON Data Interchange Format".to_string();
                    res.mime_type = "application/json".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::DenseZstd;
                }
                "xml" => {
                    res.puid = "fmt/101".to_string();
                    res.format_name = "Extensible Markup Language (XML)".to_string();
                    res.mime_type = "application/xml".to_string();
                    res.category = FormatCategory::Document;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::DenseZstd;
                }
                "csv" => {
                    res.puid = "x-fmt/283".to_string();
                    res.format_name = "Comma Separated Values (CSV)".to_string();
                    res.mime_type = "text/csv".to_string();
                    res.category = FormatCategory::Database;
                    res.confidence = IdentificationConfidence::ExtensionOnly;
                    res.recommended_codec = CodecRecommendation::DenseZstd;
                }
                _ => {}
            }
        }

        let _ = total_file_size;
        res
    }

    /// High-performance windowed file identification.
    /// Reads at most 8KB from head and 8KB from tail, strictly bounded memory usage.
    pub fn identify_file(path: &Path) -> std::io::Result<IdentificationResult> {
        let mut file = File::open(path)?;
        let metadata = file.metadata()?;
        let total_size = metadata.len();

        let mut bof = vec![0u8; BOF_SAMPLE_LEN.min(total_size as usize)];
        file.read_exact(&mut bof)?;

        let eof = if total_size > (BOF_SAMPLE_LEN as u64) {
            let eof_len = EOF_SAMPLE_LEN.min(total_size as usize);
            file.seek(SeekFrom::End(-(eof_len as i64)))?;
            let mut eof_buf = vec![0u8; eof_len];
            file.read_exact(&mut eof_buf)?;
            Some(eof_buf)
        } else {
            None
        };

        let file_name = path.file_name().and_then(|n| n.to_str());
        Ok(Self::identify_buffers(
            &bof,
            eof.as_deref(),
            total_size,
            file_name,
        ))
    }
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .rposition(|window| window == needle)
}
