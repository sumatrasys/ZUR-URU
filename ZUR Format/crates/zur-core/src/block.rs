// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::error::ZurError;
use std::io::{Read, Seek, SeekFrom, Write};
use zur_spec::{codecs, frame_types, FrameInnerHeader, FrameOuterHeader};

pub const DEFAULT_MAX_BLOCK_RAW: usize = 32 * 1024 * 1024; // 32 MiB solid macro-block
pub const DEFAULT_COMPRESSION_LEVEL: i32 = 6; // Balanced archival compression

/// Macro-block accumulator that packs FastCDC chunks and emits compressed BLOCK frames
pub struct BlockAccumulator {
    raw_buffer: Vec<u8>,
    max_raw_size: usize,
    compression_level: i32,
    tensor_hint: Option<usize>,
}

impl Default for BlockAccumulator {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_BLOCK_RAW)
    }
}

impl BlockAccumulator {
    pub fn new(max_raw_size: usize) -> Self {
        Self::with_level(max_raw_size, DEFAULT_COMPRESSION_LEVEL)
    }

    pub fn with_level(max_raw_size: usize, compression_level: i32) -> Self {
        Self {
            raw_buffer: Vec::with_capacity(std::cmp::min(max_raw_size, 4 * 1024 * 1024)),
            max_raw_size,
            compression_level,
            tensor_hint: None,
        }
    }

    pub fn set_compression_level(&mut self, level: i32) {
        self.compression_level = level;
    }

    pub fn set_max_raw_size(&mut self, size: usize) {
        self.max_raw_size = size;
    }

    pub fn set_tensor_hint(&mut self, elem_size: Option<usize>) {
        self.tensor_hint = elem_size;
    }

    /// Fast upfront entropy and magic signature check to detect incompressible data
    /// (JPEGs, PNGs, ZIPs, GZIPs, high-entropy token shards) without burning CPU cycles.
    pub fn is_incompressible_candidate(data: &[u8]) -> bool {
        if data.len() < 512 {
            return false;
        }

        // 1. Check known incompressible binary container magic bytes
        if data.len() >= 4 {
            // JPEG (\xFF\xD8\xFF)
            if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
                return true;
            }
            // PNG (\x89PNG)
            if data.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
                return true;
            }
            // ZIP / JAR / DOCX (PK\x03\x04)
            if data.starts_with(&[0x50, 0x4B, 0x03, 0x04]) {
                return true;
            }
            // GZIP (\x1F\x8B)
            if data.starts_with(&[0x1F, 0x8B]) {
                return true;
            }
            // Zstandard frame (\x28\xB5\x2F\xFD)
            if data.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
                return true;
            }
            // XZ (\xFD7zXZ)
            if data.len() >= 6 && data.starts_with(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]) {
                return true;
            }
            // 7-Zip (7z\xBC\xAF\x27\x1C)
            if data.len() >= 6 && data.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
                return true;
            }
            // MP4 / MOV video (ftyp)
            if data.len() >= 12 && &data[4..8] == b"ftyp" {
                return true;
            }
        }

        // 2. Shannon byte entropy check on 4 KiB sample
        let sample_len = data.len().min(4096);
        let sample = &data[..sample_len];
        let mut counts = [0u32; 256];
        for &b in sample {
            counts[b as usize] += 1;
        }
        let total = sample_len as f64;
        let mut entropy = 0.0f64;
        for &c in &counts {
            if c > 0 {
                let p = (c as f64) / total;
                entropy -= p * p.log2();
            }
        }

        // Maximum theoretical byte entropy is 8.0 bits/byte.
        // Data with entropy > 7.96 is virtually uncompressible pseudo-random noise or ciphertext.
        if entropy > 7.96 {
            return true;
        }

        false
    }

    pub fn is_empty(&self) -> bool {
        self.raw_buffer.is_empty()
    }

    pub fn current_size(&self) -> usize {
        self.raw_buffer.len()
    }

    /// Appends a raw chunk. Returns (offset_in_raw_block, is_full).
    pub fn append_chunk(&mut self, chunk: &[u8]) -> (u32, bool) {
        let offset = self.raw_buffer.len() as u32;
        self.raw_buffer.extend_from_slice(chunk);
        let is_full = self.raw_buffer.len() >= self.max_raw_size;
        (offset, is_full)
    }

    /// Flushes the accumulated block to the writer as a BLOCK frame.
    /// Returns (frame_offset, raw_len, codec, body).
    pub fn flush<W: Write + Seek>(
        &mut self,
        writer: &mut W,
        seq: &mut u64,
    ) -> Result<Option<(u64, u32, u16, Vec<u8>)>, ZurError> {
        self.flush_with_key(writer, seq, None)
    }

    pub fn flush_with_key<W: Write + Seek>(
        &mut self,
        writer: &mut W,
        seq: &mut u64,
        master_key: Option<&[u8; 32]>,
    ) -> Result<Option<(u64, u32, u16, Vec<u8>)>, ZurError> {
        if self.raw_buffer.is_empty() {
            return Ok(None);
        }

        let frame_offset = writer.stream_position()?;
        let raw_len = self.raw_buffer.len() as u32;

        // Fast upfront check: if small block consists of incompressible pre-compressed media
        // (JPEG, PNG, ZIP, high-entropy tokens), bypass expensive Zstd compression entirely.
        let is_incompressible = self.raw_buffer.len() <= 512 * 1024
            && Self::is_incompressible_candidate(&self.raw_buffer);
        let (mut best_compressed, mut best_codec) = if is_incompressible {
            (Vec::new(), codecs::STORE)
        } else {
            let zstd_data = Self::compress_zstd_mt(&self.raw_buffer[..], self.compression_level)?;
            (zstd_data, codecs::ZSTD)
        };

        if best_codec != codecs::STORE {
            // Heuristic Probe: Test 64 KiB sample to determine if specialized codecs yield >5% gain
            let probe_len = self.raw_buffer.len().min(64 * 1024);
            let probe = &self.raw_buffer[..probe_len];

            // 1. AI Tensor probe: compare SIMD Bitshuffle vs ZipNN-style Byte-Grouping vs vanilla Zstd
            if let Some(elem_size) = self.tensor_hint {
                let probe_zstd = zstd::encode_all(probe, 3);
                let probe_split = crate::tensor::compress_floats_split_zstd(probe, elem_size as u8, 3);
                let probe_bitshuffle = crate::tensor::compress_bitshuffle_zstd(probe, elem_size, 3);

                if let Ok(zstd_p) = probe_zstd {
                    let mut candidate_codec = None;
                    let mut best_probe_len = zstd_p.len();

                    if let Ok(split_p) = probe_split {
                        if (split_p.len() as f64) < (zstd_p.len() as f64) * 0.95 {
                            best_probe_len = split_p.len();
                            candidate_codec = Some(codecs::FLOAT_SPLIT);
                        }
                    }

                    if let Ok(shuffled_p) = probe_bitshuffle {
                        if shuffled_p.len() < best_probe_len && (shuffled_p.len() as f64) < (zstd_p.len() as f64) * 0.95 {
                            candidate_codec = Some(codecs::BITSHUFFLE_ZSTD);
                        }
                    }

                    if let Some(chosen_codec) = candidate_codec {
                        let full_compressed = if chosen_codec == codecs::FLOAT_SPLIT {
                            crate::tensor::compress_floats_split_zstd(
                                &self.raw_buffer,
                                elem_size as u8,
                                self.compression_level,
                            )
                        } else {
                            crate::tensor::compress_bitshuffle_zstd(
                                &self.raw_buffer,
                                elem_size,
                                self.compression_level,
                            )
                        };

                        if let Ok(compressed) = full_compressed {
                            if compressed.len() < best_compressed.len() {
                                best_compressed = compressed;
                                best_codec = chosen_codec;
                            }
                        }
                    }
                }
            }

            // 2. Vortex Columnar probe for structured tabular/JSON/CSV data
            if crate::vortex::VortexCodec::is_tabular_candidate(probe) {
                let probe_vortex = crate::vortex::VortexCodec::compress_tabular(probe);
                if let Ok(transformed_probe) = probe_vortex {
                    let vortex_probe_zstd = zstd::encode_all(&transformed_probe[..], 3);
                    let raw_probe_zstd = zstd::encode_all(probe, 3);
                    if let (Ok(vpz), Ok(rpz)) = (vortex_probe_zstd, raw_probe_zstd) {
                        if (vpz.len() as f64) < (rpz.len() as f64) * 0.95 {
                            if let Ok(transformed) =
                                crate::vortex::VortexCodec::compress_tabular(&self.raw_buffer)
                            {
                                if let Ok(vortex_zstd) =
                                    Self::compress_zstd_mt(&transformed[..], self.compression_level)
                                {
                                    if vortex_zstd.len() < best_compressed.len() {
                                        best_compressed = vortex_zstd;
                                        best_codec = codecs::VORTEX_COLUMNAR;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let (codec, mut payload) = if best_codec == codecs::STORE || best_compressed.len() >= self.raw_buffer.len() {
            (codecs::STORE, std::mem::take(&mut self.raw_buffer))
        } else {
            (best_codec, best_compressed)
        };

        let mut flags = 0u8;
        if let Some(key) = master_key {
            let nonce = crate::crypto::derive_frame_nonce(key, *seq);
            payload = crate::crypto::encrypt_frame_payload(key, &nonce, &payload)?;
            flags |= 0x01; // FRAME_FLAG_ENCRYPTED
        }

        // Prepare Inner Header (16 bytes)
        let inner = FrameInnerHeader {
            frame_type: frame_types::BLOCK,
            flags,
            codec,
            raw_len,
            aux: 0,
            reserved: 0,
        };
        let mut inner_bytes = Vec::with_capacity(16);
        inner.write_to(&mut inner_bytes)?;

        // Compute BLAKE3 over (Inner Header || Payload)
        let mut hasher = blake3::Hasher::new();
        hasher.update(&inner_bytes);
        hasher.update(&payload);
        let blake3_hash = *hasher.finalize().as_bytes();

        let mut body = Vec::with_capacity(inner_bytes.len() + payload.len() + blake3_hash.len());
        body.extend_from_slice(&inner_bytes);
        body.extend_from_slice(&payload);
        body.extend_from_slice(&blake3_hash);

        // Outer Header (24 bytes)
        let stored_len = body.len() as u32;
        let outer = FrameOuterHeader::new(stored_len, *seq);
        *seq += 1;

        // Write outer header and body
        outer.write_to(writer)?;
        writer.write_all(&body)?;

        self.raw_buffer.clear();
        Ok(Some((frame_offset, raw_len, codec, body)))
    }

    /// Parallel multi-threaded Zstandard compression harnessing available CPU cores
    pub(crate) fn compress_zstd_mt(data: &[u8], level: i32) -> Result<Vec<u8>, ZurError> {
        let is_deterministic = std::env::var("SOURCE_DATE_EPOCH").is_ok();
        let threads = if is_deterministic {
            1
        } else {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
                .min(16) as u32
        };

        if threads > 1 && data.len() >= 256 * 1024 {
            let mut out = Vec::with_capacity(data.len() / 2);
            let mut encoder = zstd::stream::Encoder::new(&mut out, level)
                .map_err(|e| ZurError::Codec(format!("Zstd encoder init failed: {}", e)))?;
            let _ = encoder.multithread(threads);
            use std::io::Write;
            encoder
                .write_all(data)
                .map_err(|e| ZurError::Codec(format!("Zstd write failed: {}", e)))?;
            encoder
                .finish()
                .map_err(|e| ZurError::Codec(format!("Zstd finish failed: {}", e)))?;
            Ok(out)
        } else {
            zstd::encode_all(data, level)
                .map_err(|e| ZurError::Codec(format!("Zstd compression failed: {}", e)))
        }
    }
}

/// Decompresses and authenticates a BLOCK frame body
pub fn decompress_block_body(body: &[u8]) -> Result<Vec<u8>, ZurError> {
    decompress_block_body_with_key(body, None, 0)
}

/// Decompresses and authenticates a BLOCK frame body with optional master key decryption
pub fn decompress_block_body_with_key(
    body: &[u8],
    master_key: Option<&[u8; 32]>,
    seq: u64,
) -> Result<Vec<u8>, ZurError> {
    if body.len() < 16 + 32 {
        return Err(ZurError::CorruptFrame(format!(
            "Block body length {} is too small for inner header and hash",
            body.len()
        )));
    }

    let inner_and_payload_len = body.len() - 32;
    let declared_hash = &body[inner_and_payload_len..];

    // Verify BLAKE3 authentication
    let calc_hash = blake3::hash(&body[..inner_and_payload_len]);
    if calc_hash.as_bytes() != declared_hash {
        return Err(ZurError::HashMismatch {
            expected: hex::encode(declared_hash),
            calculated: hex::encode(calc_hash.as_bytes()),
        });
    }

    // Read inner header
    let mut inner_cursor = &body[0..16];
    let inner = FrameInnerHeader::read_from(&mut inner_cursor)?;

    if inner.frame_type != frame_types::BLOCK {
        return Err(ZurError::CorruptFrame(format!(
            "Expected BLOCK frame (0x01), found frame type 0x{:02x}",
            inner.frame_type
        )));
    }

    let raw_payload = &body[16..inner_and_payload_len];

    // If frame is encrypted, decrypt with master key and frame nonce
    let decrypted_buf;
    let payload = if (inner.flags & 0x01) != 0 {
        let key = master_key.ok_or_else(|| {
            ZurError::CorruptFrame(
                "Block frame is encrypted. Please provide the archive password or identity key."
                    .to_string(),
            )
        })?;
        let nonce = crate::crypto::derive_frame_nonce(key, seq);
        decrypted_buf = crate::crypto::decrypt_frame_payload(key, &nonce, raw_payload)?;
        &decrypted_buf[..]
    } else {
        raw_payload
    };

    // Decompress based on codec
    let raw = match inner.codec {
        codecs::STORE => payload.to_vec(),
        codecs::ZSTD => {
            let mut decompressor = zstd::bulk::Decompressor::new()
                .map_err(|e| ZurError::Codec(format!("Zstd bulk decompressor init failed: {}", e)))?;
            decompressor.decompress(payload, inner.raw_len as usize)
                .map_err(|e| ZurError::Codec(format!("Zstd decompression failed: {}", e)))?
        }
        codecs::FLOAT_SPLIT => {
            crate::tensor::decompress_floats_split_zstd(payload, inner.raw_len as usize)?
        }
        codecs::BITSHUFFLE_ZSTD => {
            crate::tensor::decompress_bitshuffle_zstd(payload, inner.raw_len as usize)?
        }
        codecs::VORTEX_COLUMNAR => {
            let zstd_decoded = zstd::decode_all(payload)
                .map_err(|e| ZurError::Codec(format!("Vortex Zstd decompress failed: {}", e)))?;
            crate::vortex::VortexCodec::decompress_tabular(&zstd_decoded)
                .map_err(|e| ZurError::Codec(format!("Vortex columnar decompress failed: {}", e)))?
        }
        other => {
            return Err(ZurError::Codec(format!("Unsupported codec ID: {}", other)));
        }
    };

    if raw.len() != inner.raw_len as usize {
        return Err(ZurError::CorruptFrame(format!(
            "Decompressed length mismatch: expected {}, got {}",
            inner.raw_len,
            raw.len()
        )));
    }

    Ok(raw)
}

/// Reads and decompresses a BLOCK frame from an arbitrary offset in a .zur file
pub fn read_block_at<R: Read + Seek>(reader: &mut R, offset: u64) -> Result<Vec<u8>, ZurError> {
    read_block_at_with_key(reader, offset, None)
}

/// Reads and decompresses a BLOCK frame with optional decryption
pub fn read_block_at_with_key<R: Read + Seek>(
    reader: &mut R,
    offset: u64,
    master_key: Option<&[u8; 32]>,
) -> Result<Vec<u8>, ZurError> {
    reader.seek(SeekFrom::Start(offset))?;

    // Read outer header
    let outer = FrameOuterHeader::read_from(reader)?;

    if (outer.stored_len as usize) < 16 + 32 {
        return Err(ZurError::CorruptFrame(format!(
            "Stored frame length {} is too small for inner header and hash",
            outer.stored_len
        )));
    }

    let mut body = vec![0u8; outer.stored_len as usize];
    reader.read_exact(&mut body)?;

    decompress_block_body_with_key(&body, master_key, outer.seq)
}

mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_block_accumulator_and_reader() {
        let mut buffer = Cursor::new(Vec::new());
        let mut seq = 1;
        let mut acc = BlockAccumulator::new(64 * 1024);

        let chunk1 = b"Hello FastCDC Chunk 1 with some data to compress repeated repeated repeated";
        let chunk2 = b"Chunk 2 with more repeated content repeated repeated repeated";

        let (off1, _) = acc.append_chunk(chunk1);
        let (off2, _) = acc.append_chunk(chunk2);

        let (frame_offset, _raw_len, _codec, _) =
            acc.flush(&mut buffer, &mut seq).unwrap().unwrap();
        assert_eq!(frame_offset, 0);
        assert_eq!(seq, 2);

        // Read block back
        let raw = read_block_at(&mut buffer, frame_offset).unwrap();
        assert_eq!(&raw[off1 as usize..off1 as usize + chunk1.len()], chunk1);
        assert_eq!(&raw[off2 as usize..off2 as usize + chunk2.len()], chunk2);
    }
}
