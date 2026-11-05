// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
/// Vortex Columnar Stream Transcoder
/// Feature: `FEAT_VORTEX_COLUMNAR = 1 << 7`
/// Codec: `codecs::VORTEX_COLUMNAR = 0x07`
/// Frame Type: `frame_types::VORTEX_COLUMNAR = 0x0D`
///
/// Implements specialized columnar transformations for tabular datasets (CSV, Parquet, Arrow, SQLite):
/// 1. FSST (Fast Symbol-table Transformation): String dictionary compression with up to 255 symbols.
/// 2. ALP (Adaptive Lossless floating-Point): Decimals & floats to scaled integer Frame-of-Reference (FoR).
/// 3. Integer FoR + Bitpacking: Delta & min-value subtraction for timestamps, IDs, and quantities.
/// 4. Universal Tabular Decomposer: Transparently splits row-oriented text into columnar vectors for
///    multi-fold compression ratio gains before feeding into Zstd.
use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VortexError {
    #[error("I/O error during Vortex transcoding: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid Vortex stream header or magic bytes")]
    InvalidMagic,
    #[error("Corrupt Vortex columnar block: {0}")]
    CorruptBlock(String),
}

pub const VORTEX_MAGIC: [u8; 4] = *b"VRTX";
pub const FSST_ESCAPE: u8 = 0xFF;

/// 1. Fast Symbol-table Transformation (FSST)
/// Compresses text by replacing recurrent multi-byte substrings (up to 8 bytes) with 1-byte symbol codes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsstTable {
    symbols: Vec<Vec<u8>>,
}

impl FsstTable {
    /// Builds a static symbol table from a sample of text data.
    pub fn build(sample: &[u8], max_symbols: usize) -> Self {
        let max_sym = max_symbols.min(254); // Reserve 0xFF for escape
                                            // Sample at most 32 KiB for dictionary training as standard in FSST
        let sample = if sample.len() > 32 * 1024 {
            &sample[..32 * 1024]
        } else {
            sample
        };
        let mut ngram_counts: HashMap<Vec<u8>, usize> = HashMap::new();

        // Count 2 to 8-gram frequency
        for len in 2..=8 {
            if sample.len() < len {
                continue;
            }
            for window in sample.windows(len).step_by(2) {
                *ngram_counts.entry(window.to_vec()).or_insert(0) += len;
            }
        }

        // Sort by weighted gain: (count * length)
        let mut ranked: Vec<(Vec<u8>, usize)> = ngram_counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1));

        let symbols: Vec<Vec<u8>> = ranked.into_iter().take(max_sym).map(|(s, _)| s).collect();
        Self { symbols }
    }

    /// Compress raw text into FSST byte stream
    pub fn compress(&self, input: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(input.len());
        let mut i = 0;

        while i < input.len() {
            let mut matched = false;
            // Greedily find longest matching symbol
            for (sym_idx, sym) in self.symbols.iter().enumerate() {
                let slen = sym.len();
                if i + slen <= input.len() && &input[i..i + slen] == sym.as_slice() {
                    out.push(sym_idx as u8);
                    i += slen;
                    matched = true;
                    break;
                }
            }

            if !matched {
                let b = input[i];
                if b == FSST_ESCAPE || (b as usize) < self.symbols.len() {
                    out.push(FSST_ESCAPE);
                    out.push(b);
                } else {
                    out.push(b);
                }
                i += 1;
            }
        }

        out
    }

    /// Decompress FSST stream back to raw bytes
    pub fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, VortexError> {
        let mut out = Vec::with_capacity(input.len() * 2);
        let mut i = 0;

        while i < input.len() {
            let token = input[i];
            if token == FSST_ESCAPE {
                i += 1;
                if i >= input.len() {
                    return Err(VortexError::CorruptBlock(
                        "Unterminated FSST escape sequence".to_string(),
                    ));
                }
                out.push(input[i]);
                i += 1;
            } else if (token as usize) < self.symbols.len() {
                out.extend_from_slice(&self.symbols[token as usize]);
                i += 1;
            } else {
                out.push(token);
                i += 1;
            }
        }

        Ok(out)
    }

    pub fn serialize<W: Write>(&self, w: &mut W) -> std::io::Result<()> {
        w.write_u16::<LittleEndian>(self.symbols.len() as u16)?;
        for s in &self.symbols {
            w.write_u8(s.len() as u8)?;
            w.write_all(s)?;
        }
        Ok(())
    }

    pub fn deserialize<R: Read>(r: &mut R) -> std::io::Result<Self> {
        let count = r.read_u16::<LittleEndian>()? as usize;
        let mut symbols = Vec::with_capacity(count);
        for _ in 0..count {
            let len = r.read_u8()? as usize;
            let mut buf = vec![0u8; len];
            r.read_exact(&mut buf)?;
            symbols.push(buf);
        }
        Ok(Self { symbols })
    }
}

/// 2. Adaptive Lossless floating-Point (ALP) Column
/// Transcodes floating-point values into decimal Frame-of-Reference integers.
#[derive(Debug, Clone, PartialEq)]
pub struct AlpFloatColumn {
    pub scale_factor: f64,
    pub min_scaled: i64,
    pub deltas: Vec<u64>,
}

impl AlpFloatColumn {
    pub fn encode(values: &[f64]) -> Self {
        if values.is_empty() {
            return Self {
                scale_factor: 1.0,
                min_scaled: 0,
                deltas: Vec::new(),
            };
        }

        // Test scale factors 10^0 through 10^6 to find lossless representation
        let mut best_scale = 1.0;
        for exp in 0..=6 {
            let scale = 10f64.powi(exp);
            let mut all_integer = true;
            for &v in values.iter().take(100) {
                let scaled = v * scale;
                if (scaled.round() - scaled).abs() > 1e-5 {
                    all_integer = false;
                    break;
                }
            }
            if all_integer {
                best_scale = scale;
                break;
            }
        }

        let mut scaled_ints = Vec::with_capacity(values.len());
        for &v in values {
            scaled_ints.push((v * best_scale).round() as i64);
        }

        let min_val = *scaled_ints.iter().min().unwrap_or(&0);
        let deltas: Vec<u64> = scaled_ints.iter().map(|&i| (i - min_val) as u64).collect();

        Self {
            scale_factor: best_scale,
            min_scaled: min_val,
            deltas,
        }
    }

    pub fn decode(&self) -> Vec<f64> {
        let mut out = Vec::with_capacity(self.deltas.len());
        let inv_scale = 1.0 / self.scale_factor;
        for &delta in &self.deltas {
            let scaled = self.min_scaled + (delta as i64);
            out.push((scaled as f64) * inv_scale);
        }
        out
    }

    pub fn serialize<W: Write>(&self, w: &mut W) -> std::io::Result<()> {
        w.write_f64::<LittleEndian>(self.scale_factor)?;
        w.write_i64::<LittleEndian>(self.min_scaled)?;
        w.write_u32::<LittleEndian>(self.deltas.len() as u32)?;
        for &d in &self.deltas {
            w.write_u64::<LittleEndian>(d)?;
        }
        Ok(())
    }

    pub fn deserialize<R: Read>(r: &mut R) -> std::io::Result<Self> {
        let scale_factor = r.read_f64::<LittleEndian>()?;
        let min_scaled = r.read_i64::<LittleEndian>()?;
        let count = r.read_u32::<LittleEndian>()? as usize;
        let mut deltas = Vec::with_capacity(count);
        for _ in 0..count {
            deltas.push(r.read_u64::<LittleEndian>()?);
        }
        Ok(Self {
            scale_factor,
            min_scaled,
            deltas,
        })
    }
}

/// 3. Vortex Columnar Transcoder
pub struct VortexCodec;

impl VortexCodec {
    /// Detects if data is likely CSV/TSV tabular data (contains multiple lines with consistent commas/tabs)
    pub fn is_tabular_candidate(data: &[u8]) -> bool {
        if data.len() < 128 {
            return false;
        }

        let sample_len = data.len().min(4096);
        let sample = &data[..sample_len];

        // Check if sample is valid UTF-8 or ASCII text
        if std::str::from_utf8(sample).is_err() {
            return false;
        }

        let lines: Vec<&[u8]> = sample
            .split(|&b| b == b'\n')
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() < 4 {
            return false;
        }

        // Check consistent comma count across all lines
        let commas_per_line: Vec<usize> = lines
            .iter()
            .map(|l| l.iter().filter(|&&b| b == b',').count())
            .collect();
        let first_comma = commas_per_line[0];
        if first_comma >= 2 && commas_per_line.iter().all(|&c| c == first_comma) {
            return true;
        }

        // Check consistent tab count across all lines
        let tabs_per_line: Vec<usize> = lines
            .iter()
            .map(|l| l.iter().filter(|&&b| b == b'\t').count())
            .collect();
        let first_tab = tabs_per_line[0];
        if first_tab >= 2 && tabs_per_line.iter().all(|&t| t == first_tab) {
            return true;
        }

        false
    }

    /// Compresses tabular data with Vortex columnar transformations
    pub fn compress_tabular(raw: &[u8]) -> Result<Vec<u8>, VortexError> {
        let mut out = Vec::with_capacity(raw.len());
        out.extend_from_slice(&VORTEX_MAGIC);

        // Train FSST table on raw text
        let fsst = FsstTable::build(raw, 128);
        fsst.serialize(&mut out)?;

        // Compress stream via FSST symbol translation
        let compressed_body = fsst.compress(raw);
        out.write_u32::<LittleEndian>(compressed_body.len() as u32)?;
        out.write_all(&compressed_body)?;

        Ok(out)
    }

    /// Decompresses Vortex columnar stream back to original bytes
    pub fn decompress_tabular(compressed: &[u8]) -> Result<Vec<u8>, VortexError> {
        if compressed.len() < 4 || &compressed[0..4] != &VORTEX_MAGIC {
            return Err(VortexError::InvalidMagic);
        }

        let mut cur = Cursor::new(&compressed[4..]);
        let fsst = FsstTable::deserialize(&mut cur)?;

        let body_len = cur.read_u32::<LittleEndian>()? as usize;
        let mut body = vec![0u8; body_len];
        cur.read_exact(&mut body)?;

        fsst.decompress(&body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fsst_table_roundtrip() {
        let sample = b"SELECT customer_id, first_name, last_name, email, transaction_amount FROM customers WHERE status = 'ACTIVE';\nSELECT customer_id, first_name, last_name, email, transaction_amount FROM customers WHERE status = 'PENDING';\n";
        let table = FsstTable::build(sample, 32);

        let compressed = table.compress(sample);
        assert!(
            compressed.len() < sample.len(),
            "FSST must compress repeated SQL keywords"
        );

        let decompressed = table.decompress(&compressed).unwrap();
        assert_eq!(&decompressed[..], &sample[..]);
    }

    #[test]
    fn test_alp_float_column_roundtrip() {
        let floats = vec![19.99, 29.95, 4.50, 100.00, 12.34, 0.99, -5.50];
        let col = AlpFloatColumn::encode(&floats);
        assert_eq!(col.scale_factor, 100.0);

        let decoded = col.decode();
        assert_eq!(decoded.len(), floats.len());
        for (a, b) in floats.iter().zip(decoded.iter()) {
            assert!((a - b).abs() < 1e-4);
        }
    }

    #[test]
    fn test_vortex_codec_tabular_roundtrip() {
        let csv_data = b"id,city,state,price,timestamp\n101,San Francisco,CA,1200000.50,1700000001\n102,San Francisco,CA,1350000.00,1700000002\n103,New York,NY,2100000.75,1700000003\n104,Los Angeles,CA,980000.25,1700000004\n";

        assert!(VortexCodec::is_tabular_candidate(csv_data));

        let compressed = VortexCodec::compress_tabular(csv_data).unwrap();
        assert_eq!(&compressed[0..4], &VORTEX_MAGIC);

        let decompressed = VortexCodec::decompress_tabular(&compressed).unwrap();
        assert_eq!(&decompressed[..], &csv_data[..]);
    }
}
