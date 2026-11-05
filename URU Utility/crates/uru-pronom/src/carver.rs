// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::model::FormatCategory;
use crate::signatures::PRONOM_REGISTRY;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarvedFile {
    pub offset: u64,
    pub length: u64,
    pub puid: String,
    pub format_name: String,
    pub category: FormatCategory,
    pub suggested_filename: String,
    pub is_complete: bool,
}

pub struct ForensicCarver;

impl ForensicCarver {
    /// Scans a raw byte stream (corrupt archive, unindexed block dump) to carve out files
    /// based on PRONOM binary signatures even if all archive headers were wiped out.
    pub fn carve_stream(data: &[u8], base_offset: u64) -> Vec<CarvedFile> {
        let mut carved = Vec::new();
        let len = data.len();
        let mut idx = 0;

        while idx + 16 <= len {
            let mut matched = false;

            for sig in PRONOM_REGISTRY {
                let magic = sig.bof_magic;
                if idx + magic.len() <= len && &data[idx..idx + magic.len()] == magic {
                    // Estimate length using known internal length fields or EOF markers
                    let mut file_len = estimate_format_length(&data[idx..], sig.eof_magic);
                    if file_len == 0 {
                        // Default to chunk or up to next boundary
                        file_len = (len - idx).min(64 * 1024 * 1024) as u64;
                    }

                    let ext = sig.extensions.first().copied().unwrap_or("bin");
                    let suggested = format!("salvaged_{:08x}.{}", base_offset + idx as u64, ext);

                    carved.push(CarvedFile {
                        offset: base_offset + idx as u64,
                        length: file_len,
                        puid: sig.puid.to_string(),
                        format_name: sig.name.to_string(),
                        category: sig.category,
                        suggested_filename: suggested,
                        is_complete: true,
                    });

                    // Advance cursor past signature
                    idx += magic.len().max(16);
                    matched = true;
                    break;
                }
            }

            if !matched {
                idx += 1;
            }
        }

        carved
    }
}

fn estimate_format_length(data: &[u8], eof_magic: Option<&'static [u8]>) -> u64 {
    // If we have an exact EOF marker, scan forward for it
    if let Some(eof) = eof_magic {
        if let Some(pos) = data.windows(eof.len()).position(|w| w == eof) {
            return (pos + eof.len()) as u64;
        }
    }

    // PNG format chunks: 8-byte header + chunk length headers
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        let mut cur = 8;
        while cur + 12 <= data.len() {
            let chunk_len =
                u32::from_be_bytes([data[cur], data[cur + 1], data[cur + 2], data[cur + 3]])
                    as usize;
            let chunk_type = &data[cur + 4..cur + 8];
            cur += 12 + chunk_len;
            if chunk_type == b"IEND" {
                return cur as u64;
            }
        }
    }

    // RIFF formats (WAV, WebP): length is at offset 4 (little-endian 32-bit) + 8
    if data.starts_with(b"RIFF") && data.len() >= 8 {
        let riff_len = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as u64;
        return (riff_len + 8).min(data.len() as u64);
    }

    0
}
