// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use zur_core::erasure::{AdditiveFftReedSolomon16, CauchyReedSolomon};
use zur_core::FastCdc;

pub const SEAL_MAGIC: &[u8; 8] = b"ZURSEAL1";

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SealedChunkMeta {
    pub offset: u64,
    pub length: u32,
    pub hash: [u8; 32],
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SealedGroupMeta {
    pub chunk_indices: Vec<usize>,
    pub max_shard_len: usize,
    pub k: usize,
    pub m: usize,
    pub parity_data_offset: u64,
    pub parity_data_length: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SealManifest {
    pub target_file_name: String,
    pub target_file_size: u64,
    pub target_blake3: [u8; 32],
    pub parity_percent: u8,
    pub chunks: Vec<SealedChunkMeta>,
    pub groups: Vec<SealedGroupMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SealReport {
    pub target_file: PathBuf,
    pub sidecar_path: PathBuf,
    pub total_bytes: u64,
    pub chunk_count: usize,
    pub group_count: usize,
    pub parity_percent: u8,
    pub target_blake3: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairReport {
    pub target_file: PathBuf,
    pub total_chunks: usize,
    pub corrupt_chunks: usize,
    pub repaired_chunks: usize,
    pub target_blake3: String,
    pub fully_restored: bool,
}

pub struct UruSealer;

impl UruSealer {
    /// Generates a detached .zur-seal sidecar for any target file with Reed-Solomon redundancy
    pub fn seal(
        target_path: &Path,
        sidecar_out: Option<&Path>,
        parity_percent: u8,
    ) -> Result<SealReport, CoreError> {
        Self::seal_with_group_size(target_path, sidecar_out, parity_percent, None)
    }

    /// Generates a detached .zur-seal sidecar with optional custom parity group size
    pub fn seal_with_group_size(
        target_path: &Path,
        sidecar_out: Option<&Path>,
        parity_percent: u8,
        group_size: Option<usize>,
    ) -> Result<SealReport, CoreError> {
        let mut target_file = File::open(target_path)?;
        let total_bytes = target_file.metadata()?.len();

        let sidecar_path = match sidecar_out {
            Some(p) => p.to_path_buf(),
            None => {
                let mut p = target_path.to_path_buf();
                let orig_name = p.file_name().unwrap().to_string_lossy().to_string();
                p.set_file_name(format!("{}.zur-seal", orig_name));
                p
            }
        };

        let mut sidecar_file = File::create(&sidecar_path)?;

        // 1. Chunk target file using FastCDC and compute hashes
        let mut target_data = Vec::with_capacity(total_bytes as usize);
        target_file.read_to_end(&mut target_data)?;

        let target_blake3 = *blake3::hash(&target_data).as_bytes();

        let chunker = FastCdc::with_sizes(&target_data, 16 * 1024, 64 * 1024, 128 * 1024);
        let mut chunks = Vec::new();
        for chunk in chunker {
            let chunk_slice = &target_data[chunk.offset..chunk.offset + chunk.length];
            let hash = *blake3::hash(chunk_slice).as_bytes();
            chunks.push(SealedChunkMeta {
                offset: chunk.offset as u64,
                length: chunk.length as u32,
                hash,
            });
        }

        // If target file was empty (0 bytes)
        if chunks.is_empty() {
            chunks.push(SealedChunkMeta {
                offset: 0,
                length: 0,
                hash: target_blake3,
            });
        }

        // 2. Group chunks into parity groups (default K=8)
        let k_size = group_size.unwrap_or(8usize);
        let mut groups = Vec::new();
        let mut raw_parity_bytes = Vec::new();

        let eff_parity = if parity_percent == 0 {
            10
        } else {
            parity_percent
        };

        for chunk_indices in chunks
            .iter()
            .enumerate()
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
            .chunks(k_size)
        {
            let k = chunk_indices.len();
            let m = std::cmp::max(1, (k * eff_parity as usize + 99) / 100);

            let max_shard_len = chunk_indices
                .iter()
                .map(|&i| chunks[i].length as usize)
                .max()
                .unwrap_or(0);

            // Even if max_shard_len is 0, ensure at least 1 byte for RS
            let shard_len = std::cmp::max(1, max_shard_len);

            let mut padded_shards = Vec::with_capacity(k);
            for &idx in chunk_indices {
                let off = chunks[idx].offset as usize;
                let len = chunks[idx].length as usize;
                let mut shard = if len > 0 {
                    target_data[off..off + len].to_vec()
                } else {
                    Vec::new()
                };
                shard.resize(shard_len, 0);
                padded_shards.push(shard);
            }

            let shard_refs: Vec<&[u8]> = padded_shards.iter().map(|s| s.as_slice()).collect();
            let parities = if k + m > 256 || m > 16 {
                let rs = AdditiveFftReedSolomon16::new(k, m).map_err(|e| {
                    CoreError::Corruption(format!("Reed-Solomon init failed: {}", e))
                })?;
                rs.encode(&shard_refs).map_err(|e| {
                    CoreError::Corruption(format!("Reed-Solomon encode failed: {}", e))
                })?
            } else {
                let rs = CauchyReedSolomon::new(k, m).map_err(|e| {
                    CoreError::Corruption(format!("Reed-Solomon init failed: {}", e))
                })?;
                rs.encode(&shard_refs).map_err(|e| {
                    CoreError::Corruption(format!("Reed-Solomon encode failed: {}", e))
                })?
            };

            let parity_data_offset = raw_parity_bytes.len() as u64;
            let mut group_parity_len = 0u64;
            for p in parities {
                group_parity_len += p.len() as u64;
                raw_parity_bytes.extend_from_slice(&p);
            }

            groups.push(SealedGroupMeta {
                chunk_indices: chunk_indices.to_vec(),
                max_shard_len: shard_len,
                k,
                m,
                parity_data_offset,
                parity_data_length: group_parity_len,
            });
        }

        // 3. Assemble and serialize manifest
        let manifest = SealManifest {
            target_file_name: target_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string(),
            target_file_size: total_bytes,
            target_blake3,
            parity_percent: eff_parity,
            chunks: chunks.clone(),
            groups,
        };

        let manifest_json = serde_json::to_vec(&manifest)?;
        let manifest_len = manifest_json.len() as u32;

        // 4. Write sidecar container:
        // [SEAL_MAGIC (8)] [manifest_len (4)] [manifest_json] [raw_parity_bytes]
        sidecar_file.write_all(SEAL_MAGIC)?;
        sidecar_file.write_all(&manifest_len.to_le_bytes())?;
        sidecar_file.write_all(&manifest_json)?;
        sidecar_file.write_all(&raw_parity_bytes)?;
        sidecar_file.flush()?;

        Ok(SealReport {
            target_file: target_path.to_path_buf(),
            sidecar_path,
            total_bytes,
            chunk_count: chunks.len(),
            group_count: manifest.groups.len(),
            parity_percent: eff_parity,
            target_blake3: hex::encode(target_blake3),
        })
    }

    /// Verifies and repairs any damaged sectors in target file using the sidecar container
    pub fn repair(
        target_path: &Path,
        sidecar_in: Option<&Path>,
    ) -> Result<RepairReport, CoreError> {
        let sidecar_path = match sidecar_in {
            Some(p) => p.to_path_buf(),
            None => {
                let p = target_path.to_path_buf();
                let orig_name = p.file_name().unwrap().to_string_lossy().to_string();
                let default_seal = p.with_file_name(format!("{}.zur-seal", orig_name));
                if default_seal.exists() {
                    default_seal
                } else {
                    p.with_file_name(format!("{}.zur", orig_name))
                }
            }
        };

        if !sidecar_path.exists() {
            return Err(CoreError::NotFound(format!(
                "Sidecar container not found at '{}'",
                sidecar_path.display()
            )));
        }

        // 1. Read sidecar manifest
        let mut sidecar_file = File::open(&sidecar_path)?;
        let mut magic = [0u8; 8];
        sidecar_file.read_exact(&mut magic)?;
        if &magic != SEAL_MAGIC {
            return Err(CoreError::Corruption(format!(
                "Invalid sidecar magic: expected {:?}, got {:?}",
                SEAL_MAGIC, magic
            )));
        }

        let mut len_bytes = [0u8; 4];
        sidecar_file.read_exact(&mut len_bytes)?;
        let manifest_len = u32::from_le_bytes(len_bytes) as usize;

        let mut manifest_bytes = vec![0u8; manifest_len];
        sidecar_file.read_exact(&mut manifest_bytes)?;
        let manifest: SealManifest = serde_json::from_slice(&manifest_bytes)?;

        let parity_data_base_offset = 8 + 4 + manifest_len as u64;

        // 2. Open target file in read-write mode
        let mut target_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(target_path)?;

        let cur_target_size = target_file.metadata()?.len();
        if cur_target_size < manifest.target_file_size {
            target_file.set_len(manifest.target_file_size)?;
        }

        // 3. Scan each chunk in target file and check hash
        let mut corrupt_indices = Vec::new();
        for (idx, chunk) in manifest.chunks.iter().enumerate() {
            target_file.seek(SeekFrom::Start(chunk.offset))?;
            let mut buf = vec![0u8; chunk.length as usize];
            let read_res = target_file.read_exact(&mut buf);
            if read_res.is_err() || blake3::hash(&buf).as_bytes() != &chunk.hash {
                corrupt_indices.push(idx);
            }
        }

        let total_corrupt = corrupt_indices.len();
        let mut repaired_count = 0usize;

        // 4. Reconstruct corrupt chunks group by group
        if !corrupt_indices.is_empty() {
            for group in &manifest.groups {
                let group_corrupt: Vec<usize> = group
                    .chunk_indices
                    .iter()
                    .filter(|i| corrupt_indices.contains(i))
                    .cloned()
                    .collect();

                if group_corrupt.is_empty() {
                    continue;
                }

                if group_corrupt.len() > group.m {
                    return Err(CoreError::Corruption(format!(
                        "Unrecoverable corruption: group has {} corrupt chunks, but parity allows max {}",
                        group_corrupt.len(),
                        group.m
                    )));
                }

                let mut shards: Vec<Option<Vec<u8>>> = vec![None; group.k + group.m];

                // Load healthy data shards from target file
                for (local_idx, &global_chunk_idx) in group.chunk_indices.iter().enumerate() {
                    if !group_corrupt.contains(&global_chunk_idx) {
                        let c = &manifest.chunks[global_chunk_idx];
                        target_file.seek(SeekFrom::Start(c.offset))?;
                        let mut buf = vec![0u8; c.length as usize];
                        target_file.read_exact(&mut buf)?;
                        buf.resize(group.max_shard_len, 0);
                        shards[local_idx] = Some(buf);
                    }
                }

                // Load parity shards from sidecar file
                let p_offset = parity_data_base_offset + group.parity_data_offset;
                sidecar_file.seek(SeekFrom::Start(p_offset))?;
                for p_idx in 0..group.m {
                    let mut p_buf = vec![0u8; group.max_shard_len];
                    sidecar_file.read_exact(&mut p_buf)?;
                    shards[group.k + p_idx] = Some(p_buf);
                }

                // Reconstruct with Additive FFT RS or Cauchy Reed-Solomon
                if group.k + group.m > 256 || group.m > 16 {
                    let rs = AdditiveFftReedSolomon16::new(group.k, group.m).map_err(|e| {
                        CoreError::Corruption(format!("Reed-Solomon init failed: {}", e))
                    })?;
                    rs.reconstruct(&mut shards).map_err(|e| {
                        CoreError::Corruption(format!("Reed-Solomon reconstruct failed: {}", e))
                    })?;
                } else {
                    let rs = CauchyReedSolomon::new(group.k, group.m).map_err(|e| {
                        CoreError::Corruption(format!("Reed-Solomon init failed: {}", e))
                    })?;
                    rs.reconstruct(&mut shards).map_err(|e| {
                        CoreError::Corruption(format!("Reed-Solomon reconstruct failed: {}", e))
                    })?;
                }

                // Write reconstructed chunks directly into target file in-place!
                for &global_chunk_idx in &group_corrupt {
                    let local_idx = group
                        .chunk_indices
                        .iter()
                        .position(|&x| x == global_chunk_idx)
                        .unwrap();
                    let mut healed = shards[local_idx].take().unwrap();
                    let expected_len = manifest.chunks[global_chunk_idx].length as usize;
                    healed.truncate(expected_len);

                    let healed_hash = blake3::hash(&healed);
                    if healed_hash.as_bytes() != &manifest.chunks[global_chunk_idx].hash {
                        return Err(CoreError::Corruption(format!(
                            "Reconstructed chunk {} hash mismatch",
                            global_chunk_idx
                        )));
                    }

                    target_file.seek(SeekFrom::Start(manifest.chunks[global_chunk_idx].offset))?;
                    target_file.write_all(&healed)?;
                    repaired_count += 1;
                }
            }
            target_file.flush()?;
        }

        // 5. Final end-to-end verification
        target_file.seek(SeekFrom::Start(0))?;
        let mut final_data = Vec::with_capacity(manifest.target_file_size as usize);
        target_file.read_to_end(&mut final_data)?;
        let final_hash = *blake3::hash(&final_data).as_bytes();

        let fully_restored = final_hash == manifest.target_blake3;
        if !fully_restored {
            return Err(CoreError::Corruption(format!(
                "Target file final hash {} does not match expected seal hash {}",
                hex::encode(final_hash),
                hex::encode(manifest.target_blake3)
            )));
        }

        Ok(RepairReport {
            target_file: target_path.to_path_buf(),
            total_chunks: manifest.chunks.len(),
            corrupt_chunks: total_corrupt,
            repaired_chunks: repaired_count,
            target_blake3: hex::encode(final_hash),
            fully_restored: true,
        })
    }
}

mod hex {
    pub fn encode(bytes: [u8; 32]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_seal_and_repair_in_place_corruption() {
        let temp_dir = tempdir().unwrap();
        let target_path = temp_dir.path().join("disk_image.raw");

        // 1. Create a 1 MB binary target file with deterministic data
        let original_data: Vec<u8> = (0..1024 * 1024).map(|i| (i % 251) as u8).collect();
        std::fs::write(&target_path, &original_data).unwrap();

        // 2. Seal the file with 20% parity redundancy
        let seal_rep = UruSealer::seal(&target_path, None, 20).unwrap();
        assert!(seal_rep.sidecar_path.exists());
        assert_eq!(seal_rep.total_bytes, 1024 * 1024);

        // 3. Corrupt several sectors in the target file (bit flips and bad blocks)
        {
            let mut file = OpenOptions::new().write(true).open(&target_path).unwrap();
            // Corrupt at offset 50,000 (first chunk)
            file.seek(SeekFrom::Start(50_000)).unwrap();
            file.write_all(&[0xDE, 0xAD, 0xBE, 0xEF]).unwrap();

            // Corrupt at offset 300,000 (another chunk)
            file.seek(SeekFrom::Start(300_000)).unwrap();
            file.write_all(&[0xCA, 0xFE, 0xBA, 0xBE]).unwrap();
            file.flush().unwrap();
        }

        // Verify that target file is indeed corrupted right now
        let corrupted_read = std::fs::read(&target_path).unwrap();
        assert_ne!(corrupted_read, original_data);

        // 4. Run repair using the sidecar!
        let rep = UruSealer::repair(&target_path, None).unwrap();
        assert_eq!(rep.corrupt_chunks, 2);
        assert_eq!(rep.repaired_chunks, 2);
        assert!(rep.fully_restored);

        // 5. Verify bit-for-bit identity after repair
        let restored_data = std::fs::read(&target_path).unwrap();
        assert_eq!(restored_data, original_data);
    }

    #[test]
    fn test_seal_and_repair_high_parity_fft_rs16() {
        let temp_dir = tempdir().unwrap();
        let target_path = temp_dir.path().join("ml_model_weights.bin");

        // Create 2 MB binary file (generates ~32 FastCDC chunks)
        let original_data: Vec<u8> = (0..2 * 1024 * 1024).map(|i| (i * 37 % 251) as u8).collect();
        std::fs::write(&target_path, &original_data).unwrap();

        // Seal with group_size=32 and 60% parity -> M=20 (>16), triggering AdditiveFftReedSolomon16
        let seal_rep = UruSealer::seal_with_group_size(&target_path, None, 60, Some(32)).unwrap();
        assert!(seal_rep.sidecar_path.exists());
        assert_eq!(seal_rep.total_bytes, 2 * 1024 * 1024);

        // Corrupt 5 distinct chunks
        {
            let mut file = OpenOptions::new().write(true).open(&target_path).unwrap();
            for &offset in &[40_000, 200_000, 500_000, 1_100_000, 1_700_000] {
                file.seek(SeekFrom::Start(offset)).unwrap();
                file.write_all(&[0xBA, 0xAD, 0xF0, 0x0D, 0xCA, 0xFE, 0x00, 0x01])
                    .unwrap();
            }
            file.flush().unwrap();
        }

        // Verify corruption
        assert_ne!(std::fs::read(&target_path).unwrap(), original_data);

        // Run repair using the Additive FFT RS16 sidecar
        let rep = UruSealer::repair(&target_path, None).unwrap();
        assert_eq!(rep.corrupt_chunks, 5);
        assert_eq!(rep.repaired_chunks, 5);
        assert!(rep.fully_restored);

        // Verify restored data is 100% bit-exact
        let restored_data = std::fs::read(&target_path).unwrap();
        assert_eq!(restored_data, original_data);
    }
}
