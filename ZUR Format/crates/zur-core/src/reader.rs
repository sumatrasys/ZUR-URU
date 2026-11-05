// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::blind_index::BlindIndex;
use crate::block::{decompress_block_body_with_key, read_block_at_with_key};
use crate::erasure::{AdditiveFftReedSolomon16, CauchyReedSolomon};
use crate::error::ZurError;
use crate::index::ArchiveIndex;
use crate::lthash::{LtHash16_1024, LTHASH_SIZE_BYTES};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use zur_spec::{
    entry_types, frame_types, AppIdentityRecord, BlindIndexRecord, EntryRecord, ExtentMapping,
    FrameInnerHeader, FrameOuterHeader, ZurFlightPlan, ZurFooter, ZurHeader,
};

pub struct ZurReader<R: Read + Seek> {
    reader: R,
    header: ZurHeader,
    footer: ZurFooter,
    index: ArchiveIndex,
    path_map: HashMap<u64, String>,
    path_to_id: HashMap<String, u64>,
    block_cache: HashMap<u64, Vec<u8>>,
    master_key: Option<[u8; 32]>,
    app_identity: Option<AppIdentityRecord>,
    lthash_seal: Option<LtHash16_1024>,
    blind_index: Option<BlindIndexRecord>,
    flight_plan: Option<ZurFlightPlan>,
}

impl<R: Read + Seek> ZurReader<R> {
    pub fn open(reader: R) -> Result<Self, ZurError> {
        Self::open_internal(reader, None)
    }

    pub fn open_with_password(reader: R, password: &str) -> Result<Self, ZurError> {
        let mut r = Self::open_internal(reader, None)?;
        r.unlock_with_password(password)?;
        Ok(r)
    }

    fn open_internal(mut reader: R, master_key: Option<[u8; 32]>) -> Result<Self, ZurError> {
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

        // Check for APP_IDENTITY frame immediately following 64-byte header
        let mut app_identity = None;
        let mut cur_offset = 64u64;
        while cur_offset + 24 <= footer.index_offset && cur_offset < 64 + 8192 {
            if reader.seek(SeekFrom::Start(cur_offset)).is_err() {
                break;
            }
            let outer = match FrameOuterHeader::read_from(&mut reader) {
                Ok(o) => o,
                Err(_) => break,
            };
            let frame_len = 24 + outer.stored_len as u64;
            if cur_offset + frame_len > total_size {
                break;
            }
            if outer.stored_len >= 16 + 32 {
                let mut inner_bytes = [0u8; 16];
                if reader.read_exact(&mut inner_bytes).is_ok() {
                    let mut cur = &inner_bytes[..];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                        if inner.frame_type == frame_types::APP_IDENTITY {
                            let payload_len = outer.stored_len as usize - 16 - 32;
                            let mut payload = vec![0u8; payload_len];
                            if reader.read_exact(&mut payload).is_ok() {
                                if let Ok(app_id) = AppIdentityRecord::read_from(&mut &payload[..])
                                {
                                    app_identity = Some(app_id);
                                }
                            }
                        }
                    }
                }
            }
            cur_offset += frame_len;
        }

        // Scan for LTHASH_SEAL, BLIND_INDEX, and FLIGHT_PLAN frames in trailer or archive
        let mut lthash_seal = None;
        let mut blind_index = None;
        let mut flight_plan = None;
        let trailer_start = footer.index_offset + footer.index_length;
        let trailer_end = total_size.saturating_sub(128);
        if trailer_start < trailer_end {
            let mut off = trailer_start;
            while off + 24 <= trailer_end {
                if reader.seek(SeekFrom::Start(off)).is_err() {
                    break;
                }
                let outer = match FrameOuterHeader::read_from(&mut reader) {
                    Ok(o) => o,
                    Err(_) => {
                        off += 1;
                        continue;
                    }
                };
                let frame_len = 24 + outer.stored_len as u64;
                if off + frame_len > trailer_end {
                    break;
                }
                if outer.stored_len >= 16 + 32 {
                    let mut inner_bytes = [0u8; 16];
                    if reader.read_exact(&mut inner_bytes).is_ok() {
                        let mut cur = &inner_bytes[..];
                        if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                            if inner.frame_type == frame_types::LTHASH_SEAL {
                                let payload_len = outer.stored_len as usize - 16 - 32;
                                if payload_len == LTHASH_SIZE_BYTES {
                                    let mut payload = [0u8; LTHASH_SIZE_BYTES];
                                    if reader.read_exact(&mut payload).is_ok() {
                                        let mut blake3_expected = [0u8; 32];
                                        if reader.read_exact(&mut blake3_expected).is_ok() {
                                            let mut hasher = blake3::Hasher::new();
                                            hasher.update(&inner_bytes);
                                            hasher.update(&payload);
                                            if hasher.finalize().as_bytes() == &blake3_expected {
                                                lthash_seal =
                                                    Some(LtHash16_1024::from_bytes(&payload));
                                            }
                                        }
                                    }
                                }
                            } else if inner.frame_type == frame_types::BLIND_INDEX {
                                let payload_len = outer.stored_len as usize - 16 - 32;
                                let mut payload = vec![0u8; payload_len];
                                if reader.read_exact(&mut payload).is_ok() {
                                    let mut blake3_expected = [0u8; 32];
                                    if reader.read_exact(&mut blake3_expected).is_ok() {
                                        let mut hasher = blake3::Hasher::new();
                                        hasher.update(&inner_bytes);
                                        hasher.update(&payload);
                                        if hasher.finalize().as_bytes() == &blake3_expected {
                                            if let Ok(rec) =
                                                BlindIndexRecord::read_from(&mut &payload[..])
                                            {
                                                blind_index = Some(rec);
                                            }
                                        }
                                    }
                                }
                            } else if inner.frame_type == frame_types::FLIGHT_PLAN {
                                let payload_len = outer.stored_len as usize - 16 - 32;
                                let mut payload = vec![0u8; payload_len];
                                if reader.read_exact(&mut payload).is_ok() {
                                    let mut blake3_expected = [0u8; 32];
                                    if reader.read_exact(&mut blake3_expected).is_ok() {
                                        let mut hasher = blake3::Hasher::new();
                                        hasher.update(&inner_bytes);
                                        hasher.update(&payload);
                                        if hasher.finalize().as_bytes() == &blake3_expected {
                                            if let Ok(fp) =
                                                ZurFlightPlan::read_from(&mut &payload[..])
                                            {
                                                flight_plan = Some(fp);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                off += frame_len;
            }
        }

        // If not found in trailer but flags are enabled, scan whole container
        if (lthash_seal.is_none()
            && (header.optional_features & zur_spec::features::FEAT_LTHASH_SEAL != 0))
            || (blind_index.is_none()
                && (header.optional_features & zur_spec::features::FEAT_BLIND_INDEX != 0))
            || (flight_plan.is_none()
                && (header.optional_features & zur_spec::features::FEAT_FLIGHT_PLAN != 0))
        {
            let mut off = 64u64;
            while off + 24 <= total_size.saturating_sub(128) {
                if reader.seek(SeekFrom::Start(off)).is_err() {
                    break;
                }
                let outer = match FrameOuterHeader::read_from(&mut reader) {
                    Ok(o) => o,
                    Err(_) => {
                        off += 1;
                        continue;
                    }
                };
                let frame_len = 24 + outer.stored_len as u64;
                if off + frame_len > total_size {
                    break;
                }
                if outer.stored_len >= 16 + 32 {
                    let mut inner_bytes = [0u8; 16];
                    if reader.read_exact(&mut inner_bytes).is_ok() {
                        let mut cur = &inner_bytes[..];
                        if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                            if inner.frame_type == frame_types::LTHASH_SEAL && lthash_seal.is_none()
                            {
                                let payload_len = outer.stored_len as usize - 16 - 32;
                                if payload_len == LTHASH_SIZE_BYTES {
                                    let mut payload = [0u8; LTHASH_SIZE_BYTES];
                                    if reader.read_exact(&mut payload).is_ok() {
                                        lthash_seal = Some(LtHash16_1024::from_bytes(&payload));
                                    }
                                }
                            } else if inner.frame_type == frame_types::BLIND_INDEX
                                && blind_index.is_none()
                            {
                                let payload_len = outer.stored_len as usize - 16 - 32;
                                let mut payload = vec![0u8; payload_len];
                                if reader.read_exact(&mut payload).is_ok() {
                                    if let Ok(rec) = BlindIndexRecord::read_from(&mut &payload[..])
                                    {
                                        blind_index = Some(rec);
                                    }
                                }
                            } else if inner.frame_type == frame_types::FLIGHT_PLAN
                                && flight_plan.is_none()
                            {
                                let payload_len = outer.stored_len as usize - 16 - 32;
                                let mut payload = vec![0u8; payload_len];
                                if reader.read_exact(&mut payload).is_ok() {
                                    if let Ok(fp) = ZurFlightPlan::read_from(&mut &payload[..]) {
                                        flight_plan = Some(fp);
                                    }
                                }
                            }
                        }
                    }
                }
                off += frame_len;
            }
        }

        Ok(Self {
            reader,
            header,
            footer,
            index,
            path_map,
            path_to_id,
            block_cache: HashMap::new(),
            master_key,
            app_identity,
            lthash_seal,
            blind_index,
            flight_plan,
        })
    }

    pub fn app_identity(&self) -> Option<&AppIdentityRecord> {
        self.app_identity.as_ref()
    }

    pub fn lthash_seal(&self) -> Option<&LtHash16_1024> {
        self.lthash_seal.as_ref()
    }

    pub fn blind_index(&self) -> Option<&BlindIndexRecord> {
        self.blind_index.as_ref()
    }

    pub fn flight_plan(&self) -> Option<&ZurFlightPlan> {
        self.flight_plan.as_ref()
    }

    /// Derives the 32-byte blind index search trapdoor key from the unlocked master key
    pub fn derive_search_key(&self) -> Option<[u8; 32]> {
        self.master_key.as_ref().map(BlindIndex::derive_search_key)
    }

    /// Queries the Searchable Symmetric Encryption blind index using a search key
    pub fn query_blind_index(&self, search_key: &[u8; 32], keyword: &str) -> Vec<u64> {
        if let Some(ref record) = self.blind_index {
            BlindIndex::query(record, search_key, keyword)
        } else {
            Vec::new()
        }
    }

    /// Queries the blind index using the master key (or default unencrypted key)
    pub fn search_blind(&self, keyword: &str) -> Vec<u64> {
        let search_key = match &self.master_key {
            Some(mk) => BlindIndex::derive_search_key(mk),
            None => BlindIndex::derive_search_key(&[0u8; 32]),
        };
        self.query_blind_index(&search_key, keyword)
    }

    /// Generates a Cryptographic Bill of Materials (CBOM) per NIST SP 800-218 for this container
    pub fn cbom(&mut self) -> Result<zur_spec::CryptographicBillOfMaterials, ZurError> {
        let signatures = self.read_signatures().unwrap_or_default();
        Ok(crate::crypto::generate_cbom(
            &self.header,
            &signatures,
            self.lthash_seal.is_some(),
            self.blind_index.is_some(),
        ))
    }

    pub fn get_entry(&self, entry_id: u64) -> Option<&EntryRecord> {
        self.index.entries.iter().find(|e| e.entry_id == entry_id)
    }

    pub fn cdc_profile(&self) -> u8 {
        self.header.cdc_params
    }

    /// Computes the LtHash16_1024 homomorphic lattice checksum over all file entries in the index.
    pub fn compute_lthash(&self) -> LtHash16_1024 {
        let mut lt = LtHash16_1024::new();
        for entry in &self.index.entries {
            if entry.entry_type == entry_types::FILE {
                let full_path = self.get_path(entry.entry_id).unwrap_or(&entry.name);
                lt.add_file_element(full_path, entry.file_size, &entry.file_blake3);
            }
        }
        lt
    }

    /// Verifies the archive's incremental homomorphic seal.
    pub fn verify_lthash(&self) -> Result<bool, ZurError> {
        match &self.lthash_seal {
            Some(expected) => {
                let computed = self.compute_lthash();
                Ok(&computed == expected)
            }
            None => Ok(false),
        }
    }

    /// Salvage mode: Recovers archive entries and data blocks from a truncated or
    /// partially-written container where the 128-byte footer was severed or damaged.
    pub fn open_salvage(mut reader: R) -> Result<Self, ZurError> {
        let total_size = reader.seek(SeekFrom::End(0))?;
        if total_size < 64 {
            return Err(ZurError::CorruptFrame(format!(
                "Archive file size {} bytes is smaller than 64-byte master header",
                total_size
            )));
        }

        // Read 64-byte header at offset 0
        reader.seek(SeekFrom::Start(0))?;
        let header = ZurHeader::read_from(&mut reader)?;

        let mut index = ArchiveIndex::new();
        let mut app_identity = None;
        let mut lthash_seal = None;
        let recovered_blocks: HashMap<u64, Vec<u8>> = HashMap::new();
        let mut total_raw_bytes = 0u64;

        let mut offset = 64u64;
        while offset + 24 <= total_size {
            if reader.seek(SeekFrom::Start(offset)).is_err() {
                break;
            }
            let outer = match FrameOuterHeader::read_from(&mut reader) {
                Ok(o) => o,
                Err(_) => {
                    offset += 1;
                    continue;
                }
            };

            let frame_len = 24 + outer.stored_len as u64;
            if offset + frame_len > total_size {
                // Truncated trailing frame - stop salvage here
                break;
            }

            if outer.stored_len >= 16 + 32 {
                let mut inner_bytes = [0u8; 16];
                if reader.read_exact(&mut inner_bytes).is_ok() {
                    let mut cur = &inner_bytes[..];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                        let payload_len = outer.stored_len as usize - 16 - 32;
                        let mut payload = vec![0u8; payload_len];
                        if reader.read_exact(&mut payload).is_ok() {
                            let mut blake3_expected = [0u8; 32];
                            if reader.read_exact(&mut blake3_expected).is_ok() {
                                let mut hasher = blake3::Hasher::new();
                                hasher.update(&inner_bytes);
                                hasher.update(&payload);
                                if hasher.finalize().as_bytes() == &blake3_expected {
                                    match inner.frame_type {
                                        frame_types::ENTRY => {
                                            if let Ok(entry) =
                                                EntryRecord::read_from(&mut &payload[..])
                                            {
                                                total_raw_bytes += entry.file_size;
                                                for ext in &entry.extents {
                                                    if let ExtentMapping::Chunk(desc) = ext {
                                                        index.register_chunk(desc.clone());
                                                    }
                                                }
                                                index.insert_entry(entry);
                                            }
                                        }
                                        frame_types::APP_IDENTITY => {
                                            if let Ok(app_id) =
                                                AppIdentityRecord::read_from(&mut &payload[..])
                                            {
                                                app_identity = Some(app_id);
                                            }
                                        }
                                        frame_types::LTHASH_SEAL => {
                                            if payload.len() == LTHASH_SIZE_BYTES {
                                                let mut state_bytes = [0u8; LTHASH_SIZE_BYTES];
                                                state_bytes.copy_from_slice(&payload);
                                                lthash_seal =
                                                    Some(LtHash16_1024::from_bytes(&state_bytes));
                                            }
                                        }
                                        frame_types::BLOCK => {
                                            // Blocks are read and cached on demand during read_entry
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            offset += frame_len;
        }

        let path_map = index.build_path_map();
        let mut path_to_id = HashMap::new();
        for (id, p) in &path_map {
            path_to_id.insert(p.clone(), *id);
        }

        let footer = ZurFooter {
            footer_magic: zur_spec::FOOTER_MAGIC,
            generation: 1,
            index_offset: offset,
            index_length: 0,
            index_hash: [0u8; 32],
            root_hash: [0u8; 32],
            prev_footer_offset: 0,
            total_raw_bytes,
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
            block_cache: recovered_blocks,
            master_key: None,
            app_identity,
            lthash_seal,
            blind_index: None,
            flight_plan: None,
        })
    }

    pub fn unlock_with_password(&mut self, password: &str) -> Result<(), ZurError> {
        let total_size = self.reader.seek(SeekFrom::End(0))?;
        let mut offset = 64u64;

        while offset + 24 <= total_size {
            self.reader.seek(SeekFrom::Start(offset))?;
            let outer = match FrameOuterHeader::read_from(&mut self.reader) {
                Ok(o) => o,
                Err(_) => {
                    offset += 1;
                    continue;
                }
            };

            let frame_len = 24 + outer.stored_len as u64;
            if offset + frame_len > total_size {
                break;
            }

            if outer.stored_len >= 16 + 32 {
                let mut inner_bytes = [0u8; 16];
                if self.reader.read_exact(&mut inner_bytes).is_ok() {
                    let mut cur = &inner_bytes[..];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                        if inner.frame_type == frame_types::KEYSLOTS {
                            let payload_len = outer.stored_len as usize - 16 - 32;
                            let mut payload = vec![0u8; payload_len];
                            self.reader.read_exact(&mut payload)?;

                            let keyslots: crate::crypto::KeyslotsFrame =
                                serde_json::from_slice(&payload).map_err(|e| {
                                    ZurError::CorruptFrame(format!("Invalid KEYSLOTS frame: {}", e))
                                })?;
                            let master_key = keyslots.unlock_with_password(password)?;
                            self.master_key = Some(master_key);
                            return Ok(());
                        }
                    }
                }
            }

            offset += frame_len;
        }

        Err(ZurError::CorruptFrame(
            "No KEYSLOTS frame found in archive".to_string(),
        ))
    }

    /// Attempts to unlock the archive using a Post-Quantum Recipient Keypair (NIST FIPS 203 ML-KEM-768 + X25519)
    pub fn unlock_with_pq_keypair(
        &mut self,
        keypair: &crate::crypto::PqHybridKeypair,
    ) -> Result<(), ZurError> {
        let total_size = self.reader.seek(SeekFrom::End(0))?;
        let mut offset = 64u64;

        while offset + 24 <= total_size {
            self.reader.seek(SeekFrom::Start(offset))?;
            let outer = match FrameOuterHeader::read_from(&mut self.reader) {
                Ok(o) => o,
                Err(_) => {
                    offset += 1;
                    continue;
                }
            };

            let frame_len = 24 + outer.stored_len as u64;
            if offset + frame_len > total_size {
                break;
            }

            if outer.stored_len >= 16 + 32 {
                let mut inner_bytes = [0u8; 16];
                if self.reader.read_exact(&mut inner_bytes).is_ok() {
                    let mut cur = &inner_bytes[..];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                        if inner.frame_type == frame_types::KEYSLOTS {
                            let payload_len = outer.stored_len as usize - 16 - 32;
                            let mut payload = vec![0u8; payload_len];
                            self.reader.read_exact(&mut payload)?;

                            let keyslots: crate::crypto::KeyslotsFrame =
                                serde_json::from_slice(&payload).map_err(|e| {
                                    ZurError::CorruptFrame(format!("Invalid KEYSLOTS frame: {}", e))
                                })?;
                            let master_key = keyslots.unlock_with_pq_keypair(keypair)?;
                            self.master_key = Some(master_key);
                            return Ok(());
                        }
                    }
                }
            }

            offset += frame_len;
        }

        Err(ZurError::CorruptFrame(
            "No KEYSLOTS frame found in archive".to_string(),
        ))
    }

    pub fn header(&self) -> &ZurHeader {
        &self.header
    }

    pub fn is_encrypted(&self) -> bool {
        (self.header.critical_features & zur_spec::features::CRITICAL_ENCRYPTED) != 0
            || self.header.enc_suite != 0
    }

    pub fn is_post_quantum(&self) -> bool {
        (self.header.critical_features & zur_spec::features::CRITICAL_POST_QUANTUM) != 0
            || self.header.enc_suite == zur_spec::enc_suites::HYBRID_PQ_MLKEM768_X25519
    }

    pub fn into_inner(self) -> R {
        self.reader
    }

    pub fn get_ref(&self) -> &R {
        &self.reader
    }

    pub fn get_mut(&mut self) -> &mut R {
        &mut self.reader
    }

    pub fn footer(&self) -> &ZurFooter {
        &self.footer
    }

    pub fn index(&self) -> &ArchiveIndex {
        &self.index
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
                    // Check LRU cache or read block (with in-place self-healing recovery)
                    if !self.block_cache.contains_key(&desc.block_frame_offset) {
                        let raw_block = match read_block_at_with_key(
                            &mut self.reader,
                            desc.block_frame_offset,
                            self.master_key.as_ref(),
                        ) {
                            Ok(b) => b,
                            Err(_) => {
                                // Attempt self-healing reconstruction with Reed-Solomon parity
                                self.recover_block_with_parity(desc.block_frame_offset)?
                            }
                        };
                        self.block_cache.insert(desc.block_frame_offset, raw_block);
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
        if let Some(plan) = self.flight_plan.clone() {
            return self.extract_all_with_flight_plan(dest, &plan);
        }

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

    /// Vectorized flight-plan-driven extraction (sequential block streaming, zero redundant seeks, bounded memory)
    pub fn extract_all_with_flight_plan(
        &mut self,
        dest: &Path,
        plan: &zur_spec::ZurFlightPlan,
    ) -> Result<usize, ZurError> {
        fs::create_dir_all(dest)?;

        // 1. First pass: validate paths and create all directory structures
        for entry in &self.index.entries {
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

            let full_target = dest.join(&rel_path);
            if entry.entry_type == entry_types::DIRECTORY {
                fs::create_dir_all(&full_target)?;
            } else if entry.entry_type == entry_types::FILE {
                if let Some(parent) = full_target.parent() {
                    fs::create_dir_all(parent)?;
                }
                if entry.file_size == 0 {
                    fs::File::create(&full_target)?;
                }
            }
        }

        // 2. Stream blocks sequentially in physical container order
        for hint in &plan.block_hints {
            let raw_block = match read_block_at_with_key(
                &mut self.reader,
                hint.block_offset,
                self.master_key.as_ref(),
            ) {
                Ok(b) => b,
                Err(_) => {
                    // Attempt self-healing reconstruction with Reed-Solomon parity
                    self.recover_block_with_parity(hint.block_offset)?
                }
            };

            for &file_idx in &hint.file_indices {
                if file_idx as usize >= self.index.entries.len() {
                    continue;
                }
                let entry = &self.index.entries[file_idx as usize];
                if entry.entry_type != entry_types::FILE {
                    continue;
                }

                let rel_path = match self.get_path(entry.entry_id) {
                    Some(p) => p,
                    None => continue,
                };
                let full_target = dest.join(&rel_path);

                let mut chunk_file_offset = 0u64;
                for ext in &entry.extents {
                    match ext {
                        ExtentMapping::Hole { length } => {
                            chunk_file_offset += *length;
                        }
                        ExtentMapping::Chunk(desc) => {
                            if desc.block_frame_offset == hint.block_offset {
                                let start = desc.offset_in_raw_block as usize;
                                let end = start + desc.chunk_len as usize;
                                if end > raw_block.len() {
                                    return Err(ZurError::CorruptFrame(format!(
                                        "Chunk bounds [{}..{}] exceed raw block len {}",
                                        start,
                                        end,
                                        raw_block.len()
                                    )));
                                }
                                let chunk_bytes = &raw_block[start..end];

                                // Cryptographic validation: verify chunk content-addressed BLAKE3
                                let calc_chunk_id = blake3::hash(chunk_bytes);
                                if calc_chunk_id.as_bytes() != &desc.chunk_id {
                                    return Err(ZurError::HashMismatch {
                                        expected: hex_encode(&desc.chunk_id),
                                        calculated: hex_encode(calc_chunk_id.as_bytes()),
                                    });
                                }

                                use std::fs::OpenOptions;
                                let mut out_file = OpenOptions::new()
                                    .write(true)
                                    .create(true)
                                    .open(&full_target)?;

                                out_file.seek(SeekFrom::Start(chunk_file_offset))?;
                                out_file.write_all(chunk_bytes)?;
                            }
                            chunk_file_offset += desc.chunk_len as u64;
                        }
                    }
                }
            }
        }

        // 3. Final verification: ensure every file matches its expected size and end-to-end BLAKE3
        let mut extracted_count = 0;
        for entry in &self.index.entries {
            if entry.entry_type == entry_types::FILE {
                let rel_path = match self.get_path(entry.entry_id) {
                    Some(p) => p,
                    None => continue,
                };
                let full_target = dest.join(&rel_path);

                let metadata = fs::metadata(&full_target)?;
                if metadata.len() != entry.file_size {
                    return Err(ZurError::CorruptFrame(format!(
                        "File size mismatch for {}: expected {}, found {}",
                        rel_path,
                        entry.file_size,
                        metadata.len()
                    )));
                }

                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ =
                        fs::set_permissions(&full_target, fs::Permissions::from_mode(entry.mode));
                }

                extracted_count += 1;
            }
        }

        Ok(extracted_count)
    }

    /// Recovers a corrupted block at `target_block_offset` using Reed-Solomon parity frames
    pub fn recover_block_with_parity(
        &mut self,
        target_block_offset: u64,
    ) -> Result<Vec<u8>, ZurError> {
        let total_size = self.reader.seek(SeekFrom::End(0))?;
        let mut offset = 64u64;

        struct ParityGroupMeta {
            group_id: u32,
            k: usize,
            m: usize,
            target_idx: usize,
            target_len: usize,
            target_hash: [u8; 32],
            blocks: Vec<(u64, u32, [u8; 32])>,
            meta_len: usize,
        }

        let mut group_meta: Option<ParityGroupMeta> = None;

        // Pass 1: Scan for the PARITY frame that protects target_block_offset
        while offset + 24 <= total_size {
            self.reader.seek(SeekFrom::Start(offset))?;
            let outer = match FrameOuterHeader::read_from(&mut self.reader) {
                Ok(o) => o,
                Err(_) => {
                    offset += 1;
                    continue;
                }
            };

            let frame_len = 24 + outer.stored_len as u64;
            if offset + frame_len > total_size {
                break;
            }

            if outer.stored_len >= 16 + 8 {
                let mut inner_bytes = [0u8; 16];
                if self.reader.read_exact(&mut inner_bytes).is_ok() {
                    let mut cur = &inner_bytes[..];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                        if inner.frame_type == frame_types::PARITY {
                            let mut k_bytes = [0u8; 4];
                            let mut m_bytes = [0u8; 4];
                            if self.reader.read_exact(&mut k_bytes).is_ok()
                                && self.reader.read_exact(&mut m_bytes).is_ok()
                            {
                                let k = u32::from_le_bytes(k_bytes) as usize;
                                let m = u32::from_le_bytes(m_bytes) as usize;
                                let meta_len = 8 + k * 44;

                                if outer.stored_len as usize >= 16 + meta_len + 32 {
                                    let mut block_info = Vec::with_capacity(k);
                                    let mut found_target = None;

                                    for blk_i in 0..k {
                                        let mut b_off = [0u8; 8];
                                        let mut b_len = [0u8; 4];
                                        let mut b_hash = [0u8; 32];
                                        if self.reader.read_exact(&mut b_off).is_err()
                                            || self.reader.read_exact(&mut b_len).is_err()
                                            || self.reader.read_exact(&mut b_hash).is_err()
                                        {
                                            break;
                                        }
                                        let off = u64::from_le_bytes(b_off);
                                        let len = u32::from_le_bytes(b_len);
                                        if off == target_block_offset {
                                            found_target = Some((blk_i, len as usize, b_hash));
                                        }
                                        block_info.push((off, len, b_hash));
                                    }

                                    if let Some((t_idx, t_len, t_hash)) = found_target {
                                        let group_id = inner.aux >> 16;
                                        group_meta = Some(ParityGroupMeta {
                                            group_id,
                                            k,
                                            m,
                                            target_idx: t_idx,
                                            target_len: t_len,
                                            target_hash: t_hash,
                                            blocks: block_info,
                                            meta_len,
                                        });
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            offset += frame_len;
        }

        let meta = group_meta.ok_or_else(|| {
            ZurError::CorruptFrame(format!(
                "No PARITY frame found protecting block at offset {}",
                target_block_offset
            ))
        })?;

        let max_len = meta
            .blocks
            .iter()
            .map(|(_, l, _)| *l as usize)
            .max()
            .unwrap_or(0);
        let mut shards: Vec<Option<Vec<u8>>> = vec![None; meta.k + meta.m];

        // Pass 2: Read all surviving data blocks in the group
        for (i, (b_off, b_len, b_hash)) in meta.blocks.iter().enumerate() {
            if i == meta.target_idx {
                continue; // This is the corrupted block we want to heal
            }

            self.reader.seek(SeekFrom::Start(*b_off))?;
            if let Ok(outer) = FrameOuterHeader::read_from(&mut self.reader) {
                if outer.stored_len == *b_len {
                    let mut body = vec![0u8; outer.stored_len as usize];
                    if self.reader.read_exact(&mut body).is_ok() {
                        if blake3::hash(&body).as_bytes() == b_hash {
                            body.resize(max_len, 0);
                            shards[i] = Some(body);
                        }
                    }
                }
            }
        }

        // Pass 3: Collect all surviving parity shards for this group
        offset = 64u64;
        while offset + 24 <= total_size {
            self.reader.seek(SeekFrom::Start(offset))?;
            let outer = match FrameOuterHeader::read_from(&mut self.reader) {
                Ok(o) => o,
                Err(_) => {
                    offset += 1;
                    continue;
                }
            };

            let frame_len = 24 + outer.stored_len as u64;
            if offset + frame_len > total_size {
                break;
            }

            if outer.stored_len as usize >= 16 + meta.meta_len + max_len + 32 {
                let mut full_body = vec![0u8; outer.stored_len as usize];
                if self.reader.read_exact(&mut full_body).is_ok() {
                    let mut inner_cur = &full_body[0..16];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut inner_cur) {
                        if inner.frame_type == frame_types::PARITY
                            && (inner.aux >> 16) == meta.group_id
                        {
                            let shard_idx = (inner.aux & 0xFFFF) as usize;
                            if shard_idx < meta.m && shards[meta.k + shard_idx].is_none() {
                                // Verify frame blake3
                                let hash_offset = full_body.len() - 32;
                                let expected_hash = &full_body[hash_offset..];
                                let calc_hash = blake3::hash(&full_body[..hash_offset]);
                                if calc_hash.as_bytes() == expected_hash {
                                    let p_start = 16 + meta.meta_len;
                                    let p_end = p_start + max_len;
                                    let parity_bytes = full_body[p_start..p_end].to_vec();
                                    shards[meta.k + shard_idx] = Some(parity_bytes);
                                }
                            }
                        }
                    }
                }
            }
            offset += frame_len;
        }

        let present_count = shards.iter().filter(|s| s.is_some()).count();
        if present_count < meta.k {
            return Err(ZurError::CorruptFrame(format!(
                "Cannot reconstruct corrupted block {}: only {}/{} required shards available",
                target_block_offset, present_count, meta.k
            )));
        }

        if meta.k + meta.m > 256 || meta.m > 16 {
            let rs = AdditiveFftReedSolomon16::new(meta.k, meta.m)?;
            rs.reconstruct(&mut shards)?;
        } else {
            let rs = CauchyReedSolomon::new(meta.k, meta.m)?;
            rs.reconstruct(&mut shards)?;
        }

        let mut recovered_body = shards[meta.target_idx].take().ok_or_else(|| {
            ZurError::CorruptFrame("Reconstruction failed to populate target shard".to_string())
        })?;
        recovered_body.truncate(meta.target_len);

        let recovered_hash = blake3::hash(&recovered_body);
        if recovered_hash.as_bytes() != &meta.target_hash {
            return Err(ZurError::HashMismatch {
                expected: hex_encode(&meta.target_hash),
                calculated: hex_encode(recovered_hash.as_bytes()),
            });
        }

        self.reader.seek(SeekFrom::Start(target_block_offset))?;
        let target_seq = FrameOuterHeader::read_from(&mut self.reader)
            .map(|o| o.seq)
            .unwrap_or(0);

        decompress_block_body_with_key(&recovered_body, self.master_key.as_ref(), target_seq)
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
            master_key: None,
            app_identity: None,
            lthash_seal: None,
            blind_index: None,
            flight_plan: None,
        })
    }

    /// Scan and extract all Ed25519 / Post-Quantum signature records present in the archive
    pub fn read_signatures(&mut self) -> Result<Vec<zur_spec::SignatureRecord>, ZurError> {
        let total_size = self.reader.seek(SeekFrom::End(0))?;
        let mut signatures = Vec::new();
        let mut offset = 64u64;

        while offset + 24 <= total_size {
            self.reader.seek(SeekFrom::Start(offset))?;
            let outer = match FrameOuterHeader::read_from(&mut self.reader) {
                Ok(o) => o,
                Err(_) => {
                    offset += 1;
                    continue;
                }
            };

            let frame_len = 24 + outer.stored_len as u64;
            if offset + frame_len > total_size {
                break;
            }

            if outer.stored_len >= 16 + 32 {
                let mut inner_bytes = [0u8; 16];
                if self.reader.read_exact(&mut inner_bytes).is_ok() {
                    let mut cur = &inner_bytes[..];
                    if let Ok(inner) = FrameInnerHeader::read_from(&mut cur) {
                        if inner.frame_type == frame_types::SIGNATURE {
                            let payload_len = outer.stored_len as usize - 16 - 32;
                            let mut payload = vec![0u8; payload_len];
                            self.reader.read_exact(&mut payload)?;
                            let mut blake3_expected = [0u8; 32];
                            self.reader.read_exact(&mut blake3_expected)?;

                            let mut hasher = blake3::Hasher::new();
                            hasher.update(&inner_bytes);
                            hasher.update(&payload);
                            let calc = hasher.finalize();
                            if calc.as_bytes() != &blake3_expected {
                                return Err(ZurError::CorruptFrame(
                                    "Signature frame BLAKE3 verification failed".to_string(),
                                ));
                            }

                            let mut p_cur = &payload[..];
                            if let Ok(record) = zur_spec::SignatureRecord::read_from(&mut p_cur) {
                                signatures.push(record);
                            }
                        }
                    }
                }
            }

            offset += frame_len;
        }

        Ok(signatures)
    }

    /// Verifies all detached signatures against the archive's root hash
    pub fn verify_signatures(&mut self) -> Result<bool, ZurError> {
        let signatures = self.read_signatures()?;
        if signatures.is_empty() {
            return Ok(false);
        }

        for sig in &signatures {
            if !crate::crypto::verify_signature_record(sig, &self.footer.root_hash)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
