// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::block::BlockAccumulator;
use crate::error::ZurError;
use crate::fastcdc::{FastCdc, KeyedGearTable};
use crate::index::ArchiveIndex;
use crate::vectorcdc::VectorCdc;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;
use zur_spec::{
    entry_types, frame_types, AppIdentityRecord, BlockExtractionHint, CheckpointRecord,
    ChunkDescriptor, EntryRecord, ExtentMapping, FileStateFingerprint, FrameInnerHeader,
    FrameOuterHeader, ZurFlightPlan, ZurFooter, ZurHeader, FOOTER_MAGIC,
};

use crate::blind_index::BlindIndex;
use crate::erasure::{AdditiveFftReedSolomon16, CauchyReedSolomon};
use crate::lthash::LtHash16_1024;

pub fn compute_head_tail_hash(content: &[u8]) -> [u8; 16] {
    if content.len() <= 16 {
        let mut out = [0u8; 16];
        out[..content.len()].copy_from_slice(content);
        out
    } else {
        let mut h = blake3::Hasher::new();
        h.update(&content[..8]);
        h.update(&content[content.len() - 8..]);
        let mut out = [0u8; 16];
        out.copy_from_slice(&h.finalize().as_bytes()[..16]);
        out
    }
}

enum PendingExtent {
    Resolved(ChunkDescriptor),
    PendingChunk([u8; 32]),
}

struct PendingEntry {
    entry_id: u64,
    parent_id: u64,
    entry_type: u8,
    name: String,
    mode: u32,
    mtime_nanos: i64,
    file_size: u64,
    file_blake3: [u8; 32],
    extents: Vec<PendingExtent>,
    attributes: Vec<(String, Vec<u8>)>,
    fast_head_tail_hash: [u8; 16],
}

pub struct ZurWriter<W: Write + Seek> {
    writer: W,
    seq: u64,
    index: ArchiveIndex,
    accumulator: BlockAccumulator,
    pending_chunks: HashMap<[u8; 32], (u32, u32)>, // chunk_id -> (offset_in_raw, len)
    pending_entries: Vec<PendingEntry>,
    flushed_blocks: Vec<(u64, u32, u16)>, // (block_offset, raw_len, codec)
    state_fingerprints: Vec<FileStateFingerprint>,
    total_raw_bytes: u64,
    generation: u64,
    parity_percent: u8,
    parity_group_blocks: Vec<(u64, Vec<u8>)>,
    current_group_id: u32,
    master_key: Option<[u8; 32]>,
    gear_table: Option<KeyedGearTable>,
    signing_key: Option<ed25519_dalek::SigningKey>,
    header: ZurHeader,
    lthash: Option<LtHash16_1024>,
    dir_paths: HashMap<u64, String>,
    entry_paths: Vec<(u64, String)>,
    blind_index: bool,
    dual_anchor: bool,
    chunk_size: Option<usize>,
    last_block_offset: u64,
    checkpoint_seq: u64,
}

impl<W: Write + Seek> ZurWriter<W> {
    pub fn new(writer: W) -> Result<Self, ZurError> {
        Self::with_full_options(writer, 0, None, None)
    }

    pub fn with_parity(writer: W, parity_percent: u8) -> Result<Self, ZurError> {
        Self::with_full_options(writer, parity_percent, None, None)
    }

    pub fn with_password(writer: W, password: &str) -> Result<Self, ZurError> {
        Self::with_full_options(writer, 0, Some(password), None)
    }

    pub fn with_app_identity(writer: W, app_identity: AppIdentityRecord) -> Result<Self, ZurError> {
        Self::with_full_options(writer, 0, None, Some(app_identity))
    }

    pub fn with_options(
        writer: W,
        parity_percent: u8,
        password: Option<&str>,
    ) -> Result<Self, ZurError> {
        Self::with_full_options(writer, parity_percent, password, None)
    }

    pub fn with_full_options(
        writer: W,
        parity_percent: u8,
        password: Option<&str>,
        app_identity: Option<AppIdentityRecord>,
    ) -> Result<Self, ZurError> {
        Self::with_pq_options(writer, parity_percent, password, false, None, app_identity)
    }

    pub fn with_pq_options(
        mut writer: W,
        parity_percent: u8,
        password: Option<&str>,
        post_quantum: bool,
        pq_recipient: Option<crate::crypto::PqHybridPublicKey>,
        app_identity: Option<AppIdentityRecord>,
    ) -> Result<Self, ZurError> {
        let mut header = ZurHeader::default();
        if parity_percent > 0 {
            header.critical_features |= 0x02; // PARITY_PRESENT
        }

        let is_encrypted = password.is_some() || pq_recipient.is_some();
        let master_key = if is_encrypted {
            header.critical_features |= zur_spec::features::CRITICAL_ENCRYPTED;
            if post_quantum || pq_recipient.is_some() {
                header.critical_features |= zur_spec::features::CRITICAL_POST_QUANTUM;
                header.enc_suite = zur_spec::enc_suites::HYBRID_PQ_MLKEM768_X25519;
            } else {
                header.enc_suite = zur_spec::enc_suites::XCHACHA20_POLY1305_ARGON2ID;
            }

            let mut key_hasher = blake3::Hasher::new();
            key_hasher.update(b"ZUR-ARCHIVE-MASTER-KEY");
            if let Some(pwd) = password {
                key_hasher.update(pwd.as_bytes());
            } else {
                let random_bytes: [u8; 32] = rand::random();
                key_hasher.update(&random_bytes);
            }
            let m_key = *key_hasher.finalize().as_bytes();
            Some(m_key)
        } else {
            None
        };

        // Enable LtHash incremental homomorphic seal, Blind Index, and Flight Plan by default in v0.4.0+
        header.optional_features |= zur_spec::features::FEAT_LTHASH_SEAL
            | zur_spec::features::FEAT_BLIND_INDEX
            | zur_spec::features::FEAT_FLIGHT_PLAN;

        header.write_to(&mut writer)?;
        let mut seq = 1u64;

        if let Some(m_key) = &master_key {
            let mut keyslots = crate::crypto::KeyslotsFrame::new();
            let salt = [0x5Au8; 16];
            let nonce = [0xA5u8; 24];

            if let Some(recipient) = &pq_recipient {
                keyslots.add_pq_hybrid_slot(recipient, m_key, salt, nonce)?;
            }
            if let Some(pwd) = password {
                if post_quantum {
                    keyslots.add_pq_password_slot(pwd, m_key, salt, nonce)?;
                } else {
                    keyslots.add_password_slot(pwd, m_key, salt, nonce)?;
                }
            }
            let payload = serde_json::to_vec(&keyslots)?;

            let inner = FrameInnerHeader {
                frame_type: frame_types::KEYSLOTS,
                flags: 0,
                codec: zur_spec::codecs::STORE,
                raw_len: payload.len() as u32,
                aux: 0,
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&payload);
            let blake3_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, seq);
            seq += 1;

            outer.write_to(&mut writer)?;
            writer.write_all(&inner_bytes)?;
            writer.write_all(&payload)?;
            writer.write_all(&blake3_hash)?;
        }

        if let Some(app_id) = &app_identity {
            let mut payload = Vec::new();
            app_id.write_to(&mut payload)?;

            let inner = FrameInnerHeader {
                frame_type: frame_types::APP_IDENTITY,
                flags: 0,
                codec: zur_spec::codecs::STORE,
                raw_len: payload.len() as u32,
                aux: 0,
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&payload);
            let blake3_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, seq);
            seq += 1;

            outer.write_to(&mut writer)?;
            writer.write_all(&inner_bytes)?;
            writer.write_all(&payload)?;
            writer.write_all(&blake3_hash)?;
        }

        let mut dir_paths = HashMap::new();
        dir_paths.insert(0u64, String::new());

        Ok(Self {
            writer,
            seq,
            index: ArchiveIndex::new(),
            accumulator: BlockAccumulator::default(),
            pending_chunks: HashMap::new(),
            pending_entries: Vec::new(),
            flushed_blocks: Vec::new(),
            state_fingerprints: Vec::new(),
            total_raw_bytes: 0,
            generation: 1,
            parity_percent,
            parity_group_blocks: Vec::new(),
            current_group_id: 1,
            gear_table: master_key.as_ref().map(KeyedGearTable::from_key),
            master_key,
            signing_key: None,
            header,
            lthash: Some(LtHash16_1024::new()),
            dir_paths,
            entry_paths: Vec::new(),
            blind_index: true,
            dual_anchor: false,
            chunk_size: None,
            last_block_offset: 0,
            checkpoint_seq: 0,
        })
    }

    pub fn set_compression_level(&mut self, level: i32) {
        self.accumulator.set_compression_level(level);
    }

    pub fn set_solid_block_size(&mut self, size: usize) {
        self.accumulator.set_max_raw_size(size);
    }

    pub fn set_chunk_size(&mut self, size: usize) {
        self.chunk_size = Some(size);
    }

    pub fn with_chunk_size(mut self, size: usize) -> Self {
        self.set_chunk_size(size);
        self
    }

    pub fn chunk_size(&self) -> Option<usize> {
        self.chunk_size
    }

    pub fn set_tensor_hint(&mut self, elem_size: Option<usize>) {
        self.accumulator.set_tensor_hint(elem_size);
    }

    pub fn with_lthash_seal(mut self, enabled: bool) -> Self {
        self.set_lthash_seal(enabled);
        self
    }

    pub fn set_lthash_seal(&mut self, enabled: bool) {
        if enabled {
            self.header.optional_features |= zur_spec::features::FEAT_LTHASH_SEAL;
            if self.lthash.is_none() {
                self.lthash = Some(LtHash16_1024::new());
            }
        } else {
            self.header.optional_features &= !zur_spec::features::FEAT_LTHASH_SEAL;
            self.lthash = None;
        }
        let _ = self.rewrite_header();
    }

    pub fn with_blind_index(mut self, enabled: bool) -> Self {
        self.set_blind_index(enabled);
        self
    }

    pub fn set_blind_index(&mut self, enabled: bool) {
        self.blind_index = enabled;
        if enabled {
            self.header.optional_features |= zur_spec::features::FEAT_BLIND_INDEX;
        } else {
            self.header.optional_features &= !zur_spec::features::FEAT_BLIND_INDEX;
        }
        let _ = self.rewrite_header();
    }

    pub fn with_cdc_profile(mut self, profile: u8) -> Self {
        self.set_cdc_profile(profile);
        self
    }

    pub fn set_cdc_profile(&mut self, profile: u8) {
        self.header.cdc_params = profile;
        let _ = self.rewrite_header();
    }

    pub fn cdc_profile(&self) -> u8 {
        self.header.cdc_params
    }

    pub fn with_dual_anchor(mut self, enabled: bool) -> Self {
        self.set_dual_anchor(enabled);
        self
    }

    pub fn set_dual_anchor(&mut self, enabled: bool) {
        self.dual_anchor = enabled;
        if enabled {
            self.header.optional_features |= zur_spec::features::FEAT_DUAL_ANCHOR;
        } else {
            self.header.optional_features &= !zur_spec::features::FEAT_DUAL_ANCHOR;
        }
        let _ = self.rewrite_header();
    }

    pub fn with_vortex_columnar(mut self, enabled: bool) -> Self {
        self.set_vortex_columnar(enabled);
        self
    }

    pub fn set_vortex_columnar(&mut self, enabled: bool) {
        if enabled {
            self.header.optional_features |= zur_spec::features::FEAT_VORTEX_COLUMNAR;
        } else {
            self.header.optional_features &= !zur_spec::features::FEAT_VORTEX_COLUMNAR;
        }
        let _ = self.rewrite_header();
    }

    fn rewrite_header(&mut self) -> Result<(), ZurError> {
        let cur_pos = self.writer.stream_position()?;
        self.writer.seek(std::io::SeekFrom::Start(0))?;
        self.header.write_to(&mut self.writer)?;
        self.writer.seek(std::io::SeekFrom::Start(cur_pos))?;
        Ok(())
    }

    /// Emits a self-synchronizing CHECKPOINT_SYNC frame (0x0A) for dual-anchor stream recovery
    pub fn emit_checkpoint(&mut self) -> Result<(), ZurError> {
        let lthash_digest = if let Some(ref lt) = self.lthash {
            *blake3::hash(&lt.to_bytes()).as_bytes()
        } else {
            [0u8; 32]
        };

        let cp = CheckpointRecord {
            checkpoint_seq: self.checkpoint_seq,
            entry_count: self.index.entries.len() as u64 + self.pending_entries.len() as u64,
            total_raw_bytes: self.total_raw_bytes,
            last_block_offset: self.last_block_offset,
            lthash_digest,
            timestamp_sec: std::env::var("SOURCE_DATE_EPOCH")
                .ok()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or_else(|| {
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0)
                }),
        };
        self.checkpoint_seq += 1;

        let mut payload = Vec::with_capacity(72);
        cp.write_to(&mut payload)?;

        let inner = FrameInnerHeader {
            frame_type: frame_types::CHECKPOINT_SYNC,
            flags: 0,
            codec: zur_spec::codecs::STORE,
            raw_len: payload.len() as u32,
            aux: self.checkpoint_seq as u32,
            reserved: 0,
        };
        let mut inner_bytes = Vec::with_capacity(16);
        inner.write_to(&mut inner_bytes)?;

        let mut hasher = blake3::Hasher::new();
        hasher.update(&inner_bytes);
        hasher.update(&payload);
        let blake3_hash = *hasher.finalize().as_bytes();

        let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;
        let outer = FrameOuterHeader::new(stored_len, self.seq);
        self.seq += 1;

        outer.write_to(&mut self.writer)?;
        self.writer.write_all(&inner_bytes)?;
        self.writer.write_all(&payload)?;
        self.writer.write_all(&blake3_hash)?;

        Ok(())
    }

    pub fn with_signing_key(mut self, key: ed25519_dalek::SigningKey) -> Self {
        self.signing_key = Some(key);
        self
    }

    pub fn set_signing_key(&mut self, key: ed25519_dalek::SigningKey) {
        self.signing_key = Some(key);
    }

    /// Adds a directory entry to the archive
    pub fn add_directory(
        &mut self,
        parent_id: u64,
        name: &str,
        mode: u32,
        mtime_nanos: i64,
    ) -> Result<u64, ZurError> {
        let entry_id = self.index.allocate_id();
        let full_path = match self.dir_paths.get(&parent_id) {
            Some(p) if !p.is_empty() => format!("{}/{}", p, name),
            _ => name.to_string(),
        };
        self.dir_paths.insert(entry_id, full_path.clone());
        self.entry_paths.push((entry_id, full_path));

        let entry = EntryRecord {
            entry_id,
            parent_id,
            entry_type: entry_types::DIRECTORY,
            name: name.to_string(),
            mode,
            mtime_nanos,
            file_size: 0,
            file_blake3: [0u8; 32],
            extents: Vec::new(),
            attributes: Vec::new(),
        };

        // Write ENTRY journal frame
        self.write_entry_frame(&entry)?;
        self.index.insert_entry(entry);
        Ok(entry_id)
    }

    /// Adds a file entry to the archive by reading all bytes from `reader`
    pub fn add_file<R: Read>(
        &mut self,
        parent_id: u64,
        name: &str,
        mode: u32,
        mtime_nanos: i64,
        reader: &mut R,
    ) -> Result<u64, ZurError> {
        self.add_file_with_attributes(parent_id, name, mode, mtime_nanos, reader, Vec::new())
    }

    /// Adds a file entry with custom namespaced attributes
    pub fn add_file_with_attributes<R: Read>(
        &mut self,
        parent_id: u64,
        name: &str,
        mode: u32,
        mtime_nanos: i64,
        reader: &mut R,
        attributes: Vec<(String, Vec<u8>)>,
    ) -> Result<u64, ZurError> {
        let mut content = Vec::new();
        reader.read_to_end(&mut content)?;

        let file_size = content.len() as u64;
        let file_blake3 = *blake3::hash(&content).as_bytes();

        let full_path = match self.dir_paths.get(&parent_id) {
            Some(p) if !p.is_empty() => format!("{}/{}", p, name),
            _ => name.to_string(),
        };
        if let Some(ref mut lt) = self.lthash {
            lt.add_file_element(&full_path, file_size, &file_blake3);
        }

        let mut extents = Vec::new();

        if !content.is_empty() {
            let chunks: Vec<_> = if let Some(avg_size) = self.chunk_size {
                let min_size = (avg_size / 4).max(1024);
                let max_size = (avg_size * 4).max(min_size * 2);
                if content.len() <= min_size {
                    vec![crate::fastcdc::ChunkInfo {
                        offset: 0,
                        length: content.len(),
                    }]
                } else {
                    match &self.gear_table {
                        Some(gt) => FastCdc::with_all(&content, min_size, avg_size, max_size, gt.as_ref()).collect(),
                        None => FastCdc::with_sizes(&content, min_size, avg_size, max_size).collect(),
                    }
                }
            } else if content.len() <= crate::fastcdc::MIN_CHUNK_SIZE {
                vec![crate::fastcdc::ChunkInfo {
                    offset: 0,
                    length: content.len(),
                }]
            } else if self.header.cdc_params == zur_spec::cdc_profiles::VECTORCDC_SIMD {
                match &self.gear_table {
                    Some(gt) => VectorCdc::chunk_all_keyed(&content, gt),
                    None => VectorCdc::chunk_all(&content),
                }
            } else {
                match &self.gear_table {
                    Some(gt) => FastCdc::with_gear_table(&content, gt.as_ref()).collect(),
                    None => FastCdc::new(&content).collect(),
                }
            };
            for c in chunks {
                let chunk_data = &content[c.offset..c.offset + c.length];
                let chunk_id = *blake3::hash(chunk_data).as_bytes();

                // 1. Check global dedup cache
                if let Some(desc) = self.index.get_chunk(&chunk_id) {
                    extents.push(PendingExtent::Resolved(desc.clone()));
                    continue;
                }

                // 2. Check pending chunks in active block
                if self.pending_chunks.contains_key(&chunk_id) {
                    extents.push(PendingExtent::PendingChunk(chunk_id));
                    continue;
                }

                // 3. Append to block accumulator
                let (raw_offset, is_full) = self.accumulator.append_chunk(chunk_data);
                self.pending_chunks
                    .insert(chunk_id, (raw_offset, c.length as u32));
                extents.push(PendingExtent::PendingChunk(chunk_id));

                if is_full {
                    self.flush_current_block()?;
                }
            }
        }

        let entry_id = self.index.allocate_id();
        let fast_head_tail_hash = compute_head_tail_hash(&content);
        self.entry_paths.push((entry_id, full_path));
        self.pending_entries.push(PendingEntry {
            entry_id,
            parent_id,
            entry_type: entry_types::FILE,
            name: name.to_string(),
            mode,
            mtime_nanos,
            file_size,
            file_blake3,
            extents,
            attributes,
            fast_head_tail_hash,
        });
        self.total_raw_bytes += file_size;

        Ok(entry_id)
    }

    /// Recursively indexes and archives a directory tree on disk
    pub fn add_tree(&mut self, root_path: &Path) -> Result<(), ZurError> {
        self.add_tree_recursive(root_path, 0)?;
        Ok(())
    }

    fn add_tree_recursive(&mut self, current_path: &Path, parent_id: u64) -> Result<(), ZurError> {
        let entries = std::fs::read_dir(current_path)?;
        let mut sorted_entries = Vec::new();
        for entry in entries {
            sorted_entries.push(entry?);
        }
        sorted_entries.sort_by_key(|e| e.file_name());

        for entry in sorted_entries {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();
            let metadata = entry.metadata()?;

            let mode = {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    metadata.permissions().mode()
                }
                #[cfg(not(unix))]
                {
                    0o755
                }
            };

            let mtime_nanos = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as i64)
                .unwrap_or(0);

            if metadata.is_dir() {
                let dir_id = self.add_directory(parent_id, &file_name, mode, mtime_nanos)?;
                self.add_tree_recursive(&path, dir_id)?;
            } else if metadata.is_file() {
                let mut f = File::open(&path)?;
                self.add_file(parent_id, &file_name, mode, mtime_nanos, &mut f)?;
            }
        }
        Ok(())
    }

    fn flush_current_block(&mut self) -> Result<(), ZurError> {
        if let Some((frame_offset, raw_len, codec, body)) = self.accumulator.flush_with_key(
            &mut self.writer,
            &mut self.seq,
            self.master_key.as_ref(),
        )? {
            self.flushed_blocks.push((frame_offset, raw_len, codec));
            // Register all pending chunks with their new block_frame_offset
            for (chunk_id, (raw_offset, chunk_len)) in self.pending_chunks.drain() {
                let desc = ChunkDescriptor {
                    chunk_id,
                    block_frame_offset: frame_offset,
                    offset_in_raw_block: raw_offset,
                    chunk_len,
                };
                self.index.register_chunk(desc);
            }

            if self.parity_percent > 0 {
                self.parity_group_blocks.push((frame_offset, body));
                if self.parity_group_blocks.len() >= 8 {
                    self.emit_parity_shards()?;
                }
            }

            self.last_block_offset = frame_offset;
            if self.dual_anchor {
                self.emit_checkpoint()?;
            }
        }

        // Now resolve and commit all pending entries whose chunks are now in the chunk cache
        let pending = std::mem::take(&mut self.pending_entries);
        for pe in pending {
            let mut resolved_extents = Vec::with_capacity(pe.extents.len());
            for ext in pe.extents {
                match ext {
                    PendingExtent::Resolved(d) => resolved_extents.push(ExtentMapping::Chunk(d)),
                    PendingExtent::PendingChunk(cid) => {
                        let desc = self
                            .index
                            .get_chunk(&cid)
                            .expect("Flushed chunk descriptor must exist in cache")
                            .clone();
                        resolved_extents.push(ExtentMapping::Chunk(desc));
                    }
                }
            }

            let entry = EntryRecord {
                entry_id: pe.entry_id,
                parent_id: pe.parent_id,
                entry_type: pe.entry_type,
                name: pe.name,
                mode: pe.mode,
                mtime_nanos: pe.mtime_nanos,
                file_size: pe.file_size,
                file_blake3: pe.file_blake3,
                extents: resolved_extents,
                attributes: pe.attributes,
            };

            self.write_entry_frame(&entry)?;
            self.index.insert_entry(entry);
            let entry_index = (self.index.entries.len() - 1) as u32;
            if pe.entry_type == entry_types::FILE {
                self.state_fingerprints.push(FileStateFingerprint {
                    entry_index,
                    file_size: pe.file_size,
                    mtime_nanos: pe.mtime_nanos,
                    inode_or_id: pe.entry_id,
                    fast_head_tail_hash: pe.fast_head_tail_hash,
                });
            }
        }

        Ok(())
    }

    fn emit_parity_shards(&mut self) -> Result<(), ZurError> {
        if self.parity_group_blocks.is_empty() {
            return Ok(());
        }

        let k = self.parity_group_blocks.len();
        let m = std::cmp::max(1, (k * self.parity_percent as usize + 99) / 100);

        let max_body_len = self
            .parity_group_blocks
            .iter()
            .map(|(_, b)| b.len())
            .max()
            .unwrap_or(0);

        let mut padded_shards: Vec<Vec<u8>> = Vec::with_capacity(k);
        for (_, b) in &self.parity_group_blocks {
            let mut padded = b.clone();
            padded.resize(max_body_len, 0);
            padded_shards.push(padded);
        }

        let shard_refs: Vec<&[u8]> = padded_shards.iter().map(|s| s.as_slice()).collect();
        let parity_shards = if k + m > 256 || m > 16 {
            let rs = AdditiveFftReedSolomon16::new(k, m)?;
            rs.encode(&shard_refs)?
        } else {
            let rs = CauchyReedSolomon::new(k, m)?;
            rs.encode(&shard_refs)?
        };

        use byteorder::{LittleEndian, WriteBytesExt};
        let mut meta = Vec::with_capacity(8 + k * (8 + 4 + 32));
        meta.write_u32::<LittleEndian>(k as u32)?;
        meta.write_u32::<LittleEndian>(m as u32)?;

        for (offset, body) in &self.parity_group_blocks {
            meta.write_u64::<LittleEndian>(*offset)?;
            meta.write_u32::<LittleEndian>(body.len() as u32)?;
            let hash = *blake3::hash(body).as_bytes();
            meta.write_all(&hash)?;
        }

        for (shard_idx, p_data) in parity_shards.into_iter().enumerate() {
            let mut payload = Vec::with_capacity(meta.len() + p_data.len());
            payload.extend_from_slice(&meta);
            payload.extend_from_slice(&p_data);

            let inner = FrameInnerHeader {
                frame_type: frame_types::PARITY,
                flags: 0,
                codec: zur_spec::codecs::STORE,
                raw_len: payload.len() as u32,
                aux: (self.current_group_id << 16) | (shard_idx as u32),
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&payload);
            let blake3_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, self.seq);
            self.seq += 1;

            outer.write_to(&mut self.writer)?;
            self.writer.write_all(&inner_bytes)?;
            self.writer.write_all(&payload)?;
            self.writer.write_all(&blake3_hash)?;
        }

        self.current_group_id += 1;
        self.parity_group_blocks.clear();
        Ok(())
    }

    fn write_entry_frame(&mut self, entry: &EntryRecord) -> Result<(), ZurError> {
        let mut raw_bytes = Vec::new();
        entry.write_to(&mut raw_bytes)?;

        let inner = FrameInnerHeader {
            frame_type: frame_types::ENTRY,
            flags: 0,
            codec: zur_spec::codecs::STORE,
            raw_len: raw_bytes.len() as u32,
            aux: entry.entry_id as u32,
            reserved: 0,
        };
        let mut inner_bytes = Vec::with_capacity(16);
        inner.write_to(&mut inner_bytes)?;

        let mut hasher = blake3::Hasher::new();
        hasher.update(&inner_bytes);
        hasher.update(&raw_bytes);
        let blake3_hash = *hasher.finalize().as_bytes();

        let stored_len = (inner_bytes.len() + raw_bytes.len() + blake3_hash.len()) as u32;
        let outer = FrameOuterHeader::new(stored_len, self.seq);
        self.seq += 1;

        outer.write_to(&mut self.writer)?;
        self.writer.write_all(&inner_bytes)?;
        self.writer.write_all(&raw_bytes)?;
        self.writer.write_all(&blake3_hash)?;

        Ok(())
    }

    /// Commits the index region and pins the 128-byte ZurFooter at EOF
    pub fn finalize(mut self) -> Result<ZurFooter, ZurError> {
        self.flush_current_block()?;

        if self.parity_percent > 0 {
            self.emit_parity_shards()?;
        }

        // Write INDEX_PAGE and PAGE_TABLE frames
        let (index_offset, index_length, index_hash) =
            self.index
                .write_index_region(&mut self.writer, &mut self.seq, self.generation)?;

        // Compute container root hash (Merkle root combining index hash and entry count)
        let mut root_hasher = blake3::Hasher::new();
        root_hasher.update(&index_hash);
        root_hasher.update(&self.total_raw_bytes.to_le_bytes());
        root_hasher.update(&(self.index.entries.len() as u64).to_le_bytes());
        let root_hash = *root_hasher.finalize().as_bytes();

        if self.dual_anchor {
            self.emit_checkpoint()?;
        }

        if let Some(ref lt) = self.lthash {
            let payload = lt.to_bytes();
            let inner = FrameInnerHeader {
                frame_type: frame_types::LTHASH_SEAL,
                flags: 0,
                codec: zur_spec::codecs::STORE,
                raw_len: payload.len() as u32,
                aux: 0,
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&payload);
            let blake3_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, self.seq);
            self.seq += 1;

            outer.write_to(&mut self.writer)?;
            self.writer.write_all(&inner_bytes)?;
            self.writer.write_all(&payload)?;
            self.writer.write_all(&blake3_hash)?;
        }

        if self.blind_index && !self.entry_paths.is_empty() {
            let search_key = match &self.master_key {
                Some(mk) => BlindIndex::derive_search_key(mk),
                None => BlindIndex::derive_search_key(&[0u8; 32]),
            };
            let salt: [u8; 16] = if std::env::var("SOURCE_DATE_EPOCH").is_ok() {
                let mut s = [0u8; 16];
                let h = blake3::hash(&search_key);
                s.copy_from_slice(&h.as_bytes()[0..16]);
                s
            } else {
                rand::random()
            };
            let entry_refs: Vec<(u64, &str)> = self
                .entry_paths
                .iter()
                .map(|(id, p)| (*id, p.as_str()))
                .collect();
            let blind_record = BlindIndex::build_record(&entry_refs, &search_key, salt);
            let mut payload = Vec::new();
            blind_record.write_to(&mut payload)?;

            let inner = FrameInnerHeader {
                frame_type: frame_types::BLIND_INDEX,
                flags: 0,
                codec: zur_spec::codecs::STORE,
                raw_len: payload.len() as u32,
                aux: 0,
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&payload);
            let blake3_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + payload.len() + blake3_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, self.seq);
            self.seq += 1;

            outer.write_to(&mut self.writer)?;
            self.writer.write_all(&inner_bytes)?;
            self.writer.write_all(&payload)?;
            self.writer.write_all(&blake3_hash)?;
        }

        // Construct and write ZurFlightPlan frame (0x0F)
        let mut block_hints = Vec::with_capacity(self.flushed_blocks.len());
        for (block_offset, raw_bytes, codec) in &self.flushed_blocks {
            let mut file_indices = Vec::new();
            for (idx, entry) in self.index.entries.iter().enumerate() {
                for ext in &entry.extents {
                    if let ExtentMapping::Chunk(desc) = ext {
                        if desc.block_frame_offset == *block_offset {
                            if !file_indices.contains(&(idx as u32)) {
                                file_indices.push(idx as u32);
                            }
                            break;
                        }
                    }
                }
            }
            block_hints.push(BlockExtractionHint {
                block_offset: *block_offset,
                raw_bytes: *raw_bytes,
                codec: *codec,
                file_indices,
            });
        }

        let rec_threads = std::thread::available_parallelism()
            .map(|n| n.get() as u16)
            .unwrap_or(4);
        let max_raw = self
            .flushed_blocks
            .iter()
            .map(|(_, r, _)| *r as u64)
            .max()
            .unwrap_or(0);
        let peak_arena_bytes =
            max_raw * (rec_threads as u64).min(self.flushed_blocks.len().max(1) as u64);

        let flight_plan = ZurFlightPlan {
            version: 1,
            flags: 0,
            recommended_threads: rec_threads,
            peak_arena_bytes,
            block_hints,
            state_fingerprints: std::mem::take(&mut self.state_fingerprints),
        };

        let mut plan_bytes = Vec::new();
        flight_plan.write_to(&mut plan_bytes)?;

        let inner = FrameInnerHeader {
            frame_type: frame_types::FLIGHT_PLAN,
            flags: 0,
            codec: zur_spec::codecs::STORE,
            raw_len: plan_bytes.len() as u32,
            aux: 0,
            reserved: 0,
        };
        let mut inner_bytes = Vec::with_capacity(16);
        inner.write_to(&mut inner_bytes)?;

        let mut hasher = blake3::Hasher::new();
        hasher.update(&inner_bytes);
        hasher.update(&plan_bytes);
        let blake3_hash = *hasher.finalize().as_bytes();

        let stored_len = (inner_bytes.len() + plan_bytes.len() + blake3_hash.len()) as u32;
        let outer = FrameOuterHeader::new(stored_len, self.seq);
        self.seq += 1;

        outer.write_to(&mut self.writer)?;
        self.writer.write_all(&inner_bytes)?;
        self.writer.write_all(&plan_bytes)?;
        self.writer.write_all(&blake3_hash)?;

        if let Some(ref sk) = self.signing_key {
            let keypair = crate::crypto::Ed25519Keypair {
                signing_key: sk.clone(),
                verifying_key: sk.verifying_key(),
            };
            let sig_record = keypair.sign_root_hash(&root_hash);
            let mut sig_payload = Vec::new();
            sig_record.write_to(&mut sig_payload)?;

            let inner = FrameInnerHeader {
                frame_type: frame_types::SIGNATURE,
                flags: 0,
                codec: zur_spec::codecs::STORE,
                raw_len: sig_payload.len() as u32,
                aux: 0,
                reserved: 0,
            };
            let mut inner_bytes = Vec::with_capacity(16);
            inner.write_to(&mut inner_bytes)?;

            let mut hasher = blake3::Hasher::new();
            hasher.update(&inner_bytes);
            hasher.update(&sig_payload);
            let blake3_hash = *hasher.finalize().as_bytes();

            let stored_len = (inner_bytes.len() + sig_payload.len() + blake3_hash.len()) as u32;
            let outer = FrameOuterHeader::new(stored_len, self.seq);
            self.seq += 1;

            outer.write_to(&mut self.writer)?;
            self.writer.write_all(&inner_bytes)?;
            self.writer.write_all(&sig_payload)?;
            self.writer.write_all(&blake3_hash)?;
        }

        let footer = ZurFooter {
            footer_magic: FOOTER_MAGIC,
            generation: self.generation,
            index_offset,
            index_length,
            index_hash,
            root_hash,
            prev_footer_offset: 0,
            total_raw_bytes: self.total_raw_bytes,
            entry_count: self.index.entries.len() as u64,
            reserved: 0,
            footer_crc32: 0,
        };

        // Write dual redundant footers for high-resilience fault tolerance:
        // 1. Secondary backup footer at EOF - 256
        footer.write_to(&mut self.writer)?;
        // 2. Primary footer pinned at EOF - 128
        footer.write_to(&mut self.writer)?;
        self.writer.flush()?;

        Ok(footer)
    }
}
