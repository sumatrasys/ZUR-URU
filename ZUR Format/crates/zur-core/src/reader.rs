use crate::block::read_block_at;
use crate::error::ZurError;
use crate::index::ArchiveIndex;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use zur_spec::{
    entry_types, frame_types, EntryRecord, ExtentMapping, FrameInnerHeader, FrameOuterHeader,
    ZurFooter, ZurHeader,
};

pub struct ZurReader<R: Read + Seek> {
    reader: R,
    header: ZurHeader,
    footer: ZurFooter,
    index: ArchiveIndex,
    path_map: HashMap<u64, String>,
    path_to_id: HashMap<String, u64>,
    block_cache: HashMap<u64, Vec<u8>>,
}

impl<R: Read + Seek> ZurReader<R> {
    pub fn open(mut reader: R) -> Result<Self, ZurError> {
        let total_size = reader.seek(SeekFrom::End(0))?;
        if total_size < 64 + 128 {
            return Err(ZurError::CorruptFrame(format!(
                "Archive file size {} bytes is smaller than minimum header + footer (192 bytes)",
                total_size
            )));
        }

        // Read and validate 128-byte footer pinned at EOF
        reader.seek(SeekFrom::End(-128))?;
        let footer = ZurFooter::read_from(&mut reader)?;

        // Read and validate 64-byte header at offset 0
        reader.seek(SeekFrom::Start(0))?;
        let header = ZurHeader::read_from(&mut reader)?;

        // Verify index region hash
        reader.seek(SeekFrom::Start(footer.index_offset))?;
        let mut index_buf = vec![0u8; footer.index_length as usize];
        reader.read_exact(&mut index_buf)?;
        let calc_index_hash = blake3::hash(&index_buf);
        if calc_index_hash.as_bytes() != &footer.index_hash {
            return Err(ZurError::HashMismatch {
                expected: hex_encode(&footer.index_hash),
                calculated: hex_encode(calc_index_hash.as_bytes()),
            });
        }

        // Read index region
        let index = ArchiveIndex::read_index_region(&mut reader, footer.index_offset)?;
        let path_map = index.build_path_map();
        let mut path_to_id = HashMap::new();
        for (id, p) in &path_map {
            path_to_id.insert(p.clone(), *id);
        }

        Ok(Self {
            reader,
            header,
            footer,
            index,
            path_map,
            path_to_id,
            block_cache: HashMap::new(),
        })
    }

    pub fn header(&self) -> &ZurHeader {
        &self.header
    }

    pub fn footer(&self) -> &ZurFooter {
        &self.footer
    }

    pub fn entries(&self) -> &[EntryRecord] {
        &self.index.entries
    }

    pub fn get_path(&self, entry_id: u64) -> Option<&str> {
        self.path_map.get(&entry_id).map(|s| s.as_str())
    }

    pub fn find_by_path(&self, path: &str) -> Option<EntryRecord> {
        let clean = path.trim_matches('/');
        self.path_to_id
            .get(clean)
            .and_then(|id| self.index.entries.iter().find(|e| e.entry_id == *id))
            .cloned()
    }

    pub fn read_entry_by_path<W: Write>(
        &mut self,
        path: &str,
        out: &mut W,
    ) -> Result<u64, ZurError> {
        let entry = self
            .find_by_path(path)
            .ok_or_else(|| ZurError::NotFound(path.to_string()))?;
        self.read_entry(&entry, out)
    }

    /// Reads the complete content of an entry to the provided writer, validating end-to-end BLAKE3
    pub fn read_entry<W: Write>(
        &mut self,
        entry: &EntryRecord,
        out: &mut W,
    ) -> Result<u64, ZurError> {
        if entry.entry_type == entry_types::DIRECTORY {
            return Ok(0);
        }

        let mut hasher = blake3::Hasher::new();
        let mut bytes_written: u64 = 0;

        for ext in &entry.extents {
            match ext {
                ExtentMapping::Hole { length } => {
                    let zero_buf = [0u8; 8192];
                    let mut rem = *length;
                    while rem > 0 {
                        let chunk = (rem as usize).min(zero_buf.len());
                        out.write_all(&zero_buf[..chunk])?;
                        hasher.update(&zero_buf[..chunk]);
                        bytes_written += chunk as u64;
                        rem -= chunk as u64;
                    }
                }
                ExtentMapping::Chunk(desc) => {
                    // Check LRU cache or read block
                    if !self.block_cache.contains_key(&desc.block_frame_offset) {
                        let raw_block =
                            read_block_at(&mut self.reader, desc.block_frame_offset)?;
                        self.block_cache
                            .insert(desc.block_frame_offset, raw_block);
                    }

                    let raw_block = self
                        .block_cache
                        .get(&desc.block_frame_offset)
                        .expect("Block was just inserted into cache");

                    let start = desc.offset_in_raw_block as usize;
                    let end = start + desc.chunk_len as usize;

                    if end > raw_block.len() {
                        return Err(ZurError::CorruptFrame(format!(
                            "Chunk bounds [{}..{}] exceed block size {}",
                            start,
                            end,
                            raw_block.len()
                        )));
                    }

                    let chunk_bytes = &raw_block[start..end];

                    // Verify chunk content-addressed BLAKE3 hash
                    let calc_chunk_id = blake3::hash(chunk_bytes);
                    if calc_chunk_id.as_bytes() != &desc.chunk_id {
                        return Err(ZurError::HashMismatch {
                            expected: hex_encode(&desc.chunk_id),
                            calculated: hex_encode(calc_chunk_id.as_bytes()),
                        });
                    }

                    out.write_all(chunk_bytes)?;
                    hasher.update(chunk_bytes);
                    bytes_written += chunk_bytes.len() as u64;
                }
            }
        }

        // Verify file level BLAKE3 hash
        let final_hash = *hasher.finalize().as_bytes();
        if final_hash != entry.file_blake3 {
            return Err(ZurError::HashMismatch {
                expected: hex_encode(&entry.file_blake3),
                calculated: hex_encode(&final_hash),
            });
        }

        Ok(bytes_written)
    }

    /// Extracts all files and directories into the target destination directory
    pub fn extract_all(&mut self, dest: &Path) -> Result<usize, ZurError> {
        fs::create_dir_all(dest)?;

        // Sort entries: directories first
        let mut entries = self.index.entries.clone();
        entries.sort_by_key(|e| {
            if e.entry_type == entry_types::DIRECTORY {
                0
            } else {
                1
            }
        });

        let mut extracted_count = 0;

        for entry in &entries {
            let rel_path = self
                .get_path(entry.entry_id)
                .ok_or_else(|| ZurError::NotFound(format!("Entry ID {}", entry.entry_id)))?;

            // Neutralize traversal attacks: reject absolute or '..'
            if rel_path.starts_with('/')
                || rel_path.contains("..")
                || rel_path.contains('\\')
                || rel_path.contains(':')
            {
                return Err(ZurError::SecurityViolation(format!(
                    "Unsafe path component detected: {}",
                    rel_path
                )));
            }

            let full_target = dest.join(rel_path);

            if entry.entry_type == entry_types::DIRECTORY {
                fs::create_dir_all(&full_target)?;
            } else if entry.entry_type == entry_types::FILE {
                if let Some(parent) = full_target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out_file = File::create(&full_target)?;
                self.read_entry(entry, &mut out_file)?;
                extracted_count += 1;
            }
        }

        Ok(extracted_count)
    }

    /// Linear Crash Recovery Scanner (Section 5.2 of Specification)
    /// Scans sequentially from offset 0x40 forward, finds all ENTRY frames, and recovers file tree
    pub fn reconstruct_from_journal(mut reader: R) -> Result<Self, ZurError> {
        let total_size = reader.seek(SeekFrom::End(0))?;
        reader.seek(SeekFrom::Start(0))?;
        let header = ZurHeader::read_from(&mut reader)?;

        let mut offset = 64u64;
        let mut index = ArchiveIndex::new();

        while offset + 24 <= total_size {
            reader.seek(SeekFrom::Start(offset))?;
            match FrameOuterHeader::read_from(&mut reader) {
                Ok(outer) => {
                    let frame_len = 24 + outer.stored_len as u64;
                    if offset + frame_len > total_size {
                        break;
                    }

                    let mut body = vec![0u8; outer.stored_len as usize];
                    if reader.read_exact(&mut body).is_ok() {
                        let inner_and_payload_len = body.len().saturating_sub(32);
                        if inner_and_payload_len >= 16 {
                            let mut inner_cur = &body[0..16];
                            if let Ok(inner) = FrameInnerHeader::read_from(&mut inner_cur) {
                                if inner.frame_type == frame_types::ENTRY {
                                    let mut entry_cur = &body[16..inner_and_payload_len];
                                    if let Ok(entry) = EntryRecord::read_from(&mut entry_cur) {
                                        index.insert_entry(entry);
                                    }
                                }
                            }
                        }
                    }
                    offset += frame_len;
                }
                Err(_) => {
                    // Advance 1 byte and hunt for next ZRF1 frame magic
                    offset += 1;
                }
            }
        }

        let path_map = index.build_path_map();
        let mut path_to_id = HashMap::new();
        for (id, p) in &path_map {
            path_to_id.insert(p.clone(), *id);
        }

        let footer = ZurFooter {
            footer_magic: zur_spec::FOOTER_MAGIC,
            generation: 1,
            index_offset: 0,
            index_length: 0,
            index_hash: [0u8; 32],
            root_hash: [0u8; 32],
            prev_footer_offset: 0,
            total_raw_bytes: 0,
            entry_count: index.entries.len() as u64,
            reserved: 0,
            footer_crc32: 0,
        };

        Ok(Self {
            reader,
            header,
            footer,
            index,
            path_map,
            path_to_id,
            block_cache: HashMap::new(),
        })
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
