use crate::error::ZurError;
use std::io::{Read, Seek, SeekFrom, Write};
use zur_spec::{codecs, frame_types, FrameInnerHeader, FrameOuterHeader};

pub const DEFAULT_MAX_BLOCK_RAW: usize = 4 * 1024 * 1024; // 4 MiB

/// Macro-block accumulator that packs FastCDC chunks and emits compressed BLOCK frames
pub struct BlockAccumulator {
    raw_buffer: Vec<u8>,
    max_raw_size: usize,
}

impl Default for BlockAccumulator {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_BLOCK_RAW)
    }
}

impl BlockAccumulator {
    pub fn new(max_raw_size: usize) -> Self {
        Self {
            raw_buffer: Vec::with_capacity(max_raw_size),
            max_raw_size,
        }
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
    /// Returns the absolute file offset where this BLOCK frame starts.
    pub fn flush<W: Write + Seek>(
        &mut self,
        writer: &mut W,
        seq: &mut u64,
    ) -> Result<Option<u64>, ZurError> {
        if self.raw_buffer.is_empty() {
            return Ok(None);
        }

        let frame_offset = writer.stream_position()?;
        let raw_len = self.raw_buffer.len() as u32;

        // Attempt Zstandard compression (level 3 standard)
        let compressed = zstd::encode_all(&self.raw_buffer[..], 3)
            .map_err(|e| ZurError::Codec(format!("Zstd compression failed: {}", e)))?;

        let (codec, payload) = if compressed.len() < self.raw_buffer.len() {
            (codecs::ZSTD, compressed)
        } else {
            (codecs::STORE, std::mem::take(&mut self.raw_buffer))
        };

        // Prepare Inner Header (16 bytes)
        let inner = FrameInnerHeader {
            frame_type: frame_types::BLOCK,
            flags: 0,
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

        // Stored length = inner (16) + payload + blake3 (32)
        let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;

        // Outer Header (24 bytes)
        let outer = FrameOuterHeader::new(stored_len, *seq);
        *seq += 1;

        // Write outer header
        outer.write_to(writer)?;

        // Write body
        writer.write_all(&inner_bytes)?;
        writer.write_all(&payload)?;
        writer.write_all(&blake3_hash)?;

        self.raw_buffer.clear();
        Ok(Some(frame_offset))
    }
}

/// Reads and decompresses a BLOCK frame from an arbitrary offset in a .zur file
pub fn read_block_at<R: Read + Seek>(reader: &mut R, offset: u64) -> Result<Vec<u8>, ZurError> {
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

    let payload = &body[16..inner_and_payload_len];

    // Decompress based on codec
    let raw = match inner.codec {
        codecs::STORE => payload.to_vec(),
        codecs::ZSTD => zstd::decode_all(payload)
            .map_err(|e| ZurError::Codec(format!("Zstd decompression failed: {}", e)))?,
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

        let frame_offset = acc.flush(&mut buffer, &mut seq).unwrap().unwrap();
        assert_eq!(frame_offset, 0);
        assert_eq!(seq, 2);

        // Read block back
        let raw = read_block_at(&mut buffer, frame_offset).unwrap();
        assert_eq!(&raw[off1 as usize..off1 as usize + chunk1.len()], chunk1);
        assert_eq!(&raw[off2 as usize..off2 as usize + chunk2.len()], chunk2);
    }
}
