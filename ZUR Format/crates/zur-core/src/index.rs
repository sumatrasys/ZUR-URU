// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::error::ZurError;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use zur_spec::{
    codecs, frame_types, ChunkDescriptor, EntryRecord, FrameInnerHeader, FrameOuterHeader,
    PageDirectoryEntry, PageTable,
};

pub const ENTRIES_PER_INDEX_PAGE: usize = 1000;

/// In-memory index holding all entry records and deduplication caches
#[derive(Default, Debug, Clone)]
pub struct ArchiveIndex {
    pub entries: Vec<EntryRecord>,
    pub chunk_cache: HashMap<[u8; 32], ChunkDescriptor>,
    pub next_entry_id: u64,
}

impl ArchiveIndex {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            chunk_cache: HashMap::new(),
            next_entry_id: 1, // 0 is reserved for root parent
        }
    }

    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_entry_id;
        self.next_entry_id += 1;
        id
    }

    pub fn insert_entry(&mut self, entry: EntryRecord) {
        if entry.entry_id >= self.next_entry_id {
            self.next_entry_id = entry.entry_id + 1;
        }
        self.entries.push(entry);
    }

    pub fn register_chunk(&mut self, descriptor: ChunkDescriptor) {
        self.chunk_cache.insert(descriptor.chunk_id, descriptor);
    }

    pub fn get_chunk(&self, chunk_id: &[u8; 32]) -> Option<&ChunkDescriptor> {
        self.chunk_cache.get(chunk_id)
    }

    /// Reconstructs full paths for all entries: entry_id -> "dir/subdir/file"
    pub fn build_path_map(&self) -> HashMap<u64, String> {
        let mut entry_by_id: HashMap<u64, &EntryRecord> = HashMap::new();
        for e in &self.entries {
            entry_by_id.insert(e.entry_id, e);
        }

        let mut path_map = HashMap::new();
        for e in &self.entries {
            let mut parts = vec![e.name.clone()];
            let mut cur_parent = e.parent_id;
            while cur_parent != 0 {
                if let Some(parent_entry) = entry_by_id.get(&cur_parent) {
                    parts.push(parent_entry.name.clone());
                    cur_parent = parent_entry.parent_id;
                } else {
                    break;
                }
            }
            parts.reverse();
            let full_path = parts.join("/");
            path_map.insert(e.entry_id, full_path);
        }
        path_map
    }

    /// Writes all INDEX_PAGE frames and the final PAGE_TABLE frame.
    /// Returns (page_table_offset, total_index_region_len, index_blake3_hash).
    pub fn write_index_region<W: Write + Seek>(
        &self,
        writer: &mut W,
        seq: &mut u64,
        generation: u64,
    ) -> Result<(u64, u64, [u8; 32]), ZurError> {
        let index_start_offset = writer.stream_position()?;
        let mut region_hasher = blake3::Hasher::new();

        // 1. Prepare all index pages in memory
        struct PreparedPage {
            page_id: u32,
            inner_bytes: Vec<u8>,
            payload: Vec<u8>,
            page_hash: [u8; 32],
            frame_len: u32,
            first_entry_name: String,
            last_entry_name: String,
        }

        let mut prepared_pages = Vec::new();
        let chunks = self.entries.chunks(ENTRIES_PER_INDEX_PAGE);

        for (page_id, entry_group) in chunks.enumerate() {
            let mut raw_bytes = Vec::new();
            for entry in entry_group {
                entry.write_to(&mut raw_bytes)?;
            }

            let first_entry_name = entry_group
                .first()
                .map(|e| e.name.clone())
                .unwrap_or_default();
            let last_entry_name = entry_group
                .last()
                .map(|e| e.name.clone())
                .unwrap_or_default();

            // Compress page data with Zstd
            let compressed = zstd::encode_all(&raw_bytes[..], 3)
                .map_err(|e| ZurError::Codec(format!("Index page compression error: {}", e)))?;

            let (codec, payload) = if compressed.len() < raw_bytes.len() {
                (codecs::ZSTD, compressed)
            } else {
                (codecs::STORE, raw_bytes)
            };

            let inner = FrameInnerHeader {
                frame_type: frame_types::INDEX_PAGE,
                flags: 0,
                codec,
                raw_len: payload.len() as u32,
                aux: page_id as u32,
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&payload);
            let page_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + payload.len() + page_hash.len()) as u32;
            let frame_len = 24 + stored_len;

            prepared_pages.push(PreparedPage {
                page_id: page_id as u32,
                inner_bytes,
                payload,
                page_hash,
                frame_len,
                first_entry_name,
                last_entry_name,
            });
        }

        // 2. Compute exact byte size of PageTable frame
        let mut pt_raw_size: usize = 8 + 4; // generation (8) + pages_len (4)
        for p in &prepared_pages {
            pt_raw_size += 4 + 8 + 4 + 32; // page_id + frame_offset + frame_len + page_hash
            pt_raw_size += 2 + p.first_entry_name.as_bytes().len();
            pt_raw_size += 2 + p.last_entry_name.as_bytes().len();
        }
        let pt_stored_len = (16 + pt_raw_size + 32) as u32;
        let pt_frame_len = (24 + pt_stored_len) as u64;

        // 3. Compute absolute frame offsets for all pages
        let mut current_page_offset = index_start_offset + pt_frame_len;
        let mut page_directory_entries = Vec::with_capacity(prepared_pages.len());

        for p in &prepared_pages {
            page_directory_entries.push(PageDirectoryEntry {
                page_id: p.page_id,
                frame_offset: current_page_offset,
                frame_len: p.frame_len,
                page_hash: p.page_hash,
                first_entry_name: p.first_entry_name.clone(),
                last_entry_name: p.last_entry_name.clone(),
            });
            current_page_offset += p.frame_len as u64;
        }

        // 4. Write PAGE_TABLE frame at index_start_offset
        let page_table = PageTable {
            generation,
            pages: page_directory_entries,
        };
        let mut pt_raw = Vec::with_capacity(pt_raw_size);
        page_table.write_to(&mut pt_raw)?;

        let pt_inner = FrameInnerHeader {
            frame_type: frame_types::PAGE_TABLE,
            flags: 0,
            codec: codecs::STORE,
            raw_len: pt_raw.len() as u32,
            aux: 0,
            reserved: 0,
        };
        let mut pt_inner_bytes = Vec::with_capacity(16);
        pt_inner.write_to(&mut pt_inner_bytes)?;

        let mut pt_hasher = blake3::Hasher::new();
        pt_hasher.update(&pt_inner_bytes);
        pt_hasher.update(&pt_raw);
        let pt_hash = *pt_hasher.finalize().as_bytes();

        let pt_outer = FrameOuterHeader::new(pt_stored_len, *seq);
        *seq += 1;

        let mut pt_outer_bytes = Vec::with_capacity(24);
        pt_outer.write_to(&mut pt_outer_bytes)?;

        writer.write_all(&pt_outer_bytes)?;
        writer.write_all(&pt_inner_bytes)?;
        writer.write_all(&pt_raw)?;
        writer.write_all(&pt_hash)?;

        region_hasher.update(&pt_outer_bytes);
        region_hasher.update(&pt_inner_bytes);
        region_hasher.update(&pt_raw);
        region_hasher.update(&pt_hash);

        // 5. Write each INDEX_PAGE frame
        for p in prepared_pages {
            let stored_len = (p.inner_bytes.len() + p.payload.len() + p.page_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, *seq);
            *seq += 1;

            let mut outer_bytes = Vec::with_capacity(24);
            outer.write_to(&mut outer_bytes)?;

            writer.write_all(&outer_bytes)?;
            writer.write_all(&p.inner_bytes)?;
            writer.write_all(&p.payload)?;
            writer.write_all(&p.page_hash)?;

            region_hasher.update(&outer_bytes);
            region_hasher.update(&p.inner_bytes);
            region_hasher.update(&p.payload);
            region_hasher.update(&p.page_hash);
        }

        let index_end_offset = writer.stream_position()?;
        let total_index_len = index_end_offset - index_start_offset;
        let index_region_hash = *region_hasher.finalize().as_bytes();

        Ok((index_start_offset, total_index_len, index_region_hash))
    }

    /// Reads all entries from a PAGE_TABLE frame at index_offset
    pub fn read_index_region<R: Read + Seek>(
        reader: &mut R,
        page_table_offset: u64,
    ) -> Result<Self, ZurError> {
        reader.seek(SeekFrom::Start(page_table_offset))?;

        // Read Page Table frame
        let pt_outer = FrameOuterHeader::read_from(reader)?;
        let mut pt_body = vec![0u8; pt_outer.stored_len as usize];
        reader.read_exact(&mut pt_body)?;

        let pt_inner_and_payload_len = pt_body.len() - 32;
        let pt_declared_hash = &pt_body[pt_inner_and_payload_len..];
        let calc_hash = blake3::hash(&pt_body[..pt_inner_and_payload_len]);
        if calc_hash.as_bytes() != pt_declared_hash {
            return Err(ZurError::HashMismatch {
                expected: hex_encode(pt_declared_hash),
                calculated: hex_encode(calc_hash.as_bytes()),
            });
        }

        let mut pt_inner_cur = &pt_body[0..16];
        let pt_inner = FrameInnerHeader::read_from(&mut pt_inner_cur)?;
        if pt_inner.frame_type != frame_types::PAGE_TABLE {
            return Err(ZurError::CorruptFrame(format!(
                "Expected PAGE_TABLE frame (0x06), found 0x{:02x}",
                pt_inner.frame_type
            )));
        }

        let pt_payload = &pt_body[16..pt_inner_and_payload_len];
        let page_table = PageTable::read_from(&mut &pt_payload[..])?;

        let mut index = ArchiveIndex::new();

        // For each page in directory, read INDEX_PAGE frame and deserialize entries
        for p in &page_table.pages {
            reader.seek(SeekFrom::Start(p.frame_offset))?;
            let page_outer = FrameOuterHeader::read_from(reader)?;
            let mut page_body = vec![0u8; page_outer.stored_len as usize];
            reader.read_exact(&mut page_body)?;

            let page_inner_payload_len = page_body.len() - 32;
            let page_hash = blake3::hash(&page_body[..page_inner_payload_len]);
            if page_hash.as_bytes() != &page_body[page_inner_payload_len..] {
                return Err(ZurError::HashMismatch {
                    expected: hex_encode(&page_body[page_inner_payload_len..]),
                    calculated: hex_encode(page_hash.as_bytes()),
                });
            }

            let mut page_inner_cur = &page_body[0..16];
            let page_inner = FrameInnerHeader::read_from(&mut page_inner_cur)?;
            let page_payload = &page_body[16..page_inner_payload_len];

            let raw_page_bytes = match page_inner.codec {
                codecs::STORE => page_payload.to_vec(),
                codecs::ZSTD => zstd::decode_all(page_payload)
                    .map_err(|e| ZurError::Codec(format!("Decompressing page failed: {}", e)))?,
                other => {
                    return Err(ZurError::Codec(format!(
                        "Unsupported index page codec: {}",
                        other
                    )));
                }
            };

            let mut cur = &raw_page_bytes[..];
            while !cur.is_empty() {
                let entry = EntryRecord::read_from(&mut cur)?;
                // Populate chunk cache from entry extents
                for ext in &entry.extents {
                    if let zur_spec::ExtentMapping::Chunk(desc) = ext {
                        index.register_chunk(desc.clone());
                    }
                }
                index.insert_entry(entry);
            }
        }

        Ok(index)
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
