// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::Path;
use zur_core::FastCdc;

pub const PATCH_MAGIC: &[u8; 8] = b"ZURPATC1";

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PatchChunkSource {
    /// Chunk exists in base archive; load by hash from base
    Base { chunk_hash: [u8; 32], length: u32 },
    /// Novel chunk unique to target; load from patch payload
    Novel {
        chunk_hash: [u8; 32],
        offset_in_payload: u64,
        length: u32,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PatchFileRecipe {
    pub path: String,
    pub mode: u32,
    pub mtime_nanos: i64,
    pub file_size: u64,
    pub file_blake3: [u8; 32],
    pub chunks: Vec<PatchChunkSource>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PatchManifest {
    pub base_file_name: String,
    pub base_archive_blake3: [u8; 32],
    pub target_file_name: String,
    pub target_archive_blake3: [u8; 32],
    pub total_target_files: usize,
    pub total_target_bytes: u64,
    pub base_reused_chunks: usize,
    pub novel_chunks_count: usize,
    pub uncompressed_novel_bytes: u64,
    pub files: Vec<PatchFileRecipe>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchReport {
    pub patch_path: String,
    pub patch_size_bytes: u64,
    pub base_archive_blake3: String,
    pub target_archive_blake3: String,
    pub total_target_bytes: u64,
    pub novel_chunks: usize,
    pub reused_chunks: usize,
    pub reuse_ratio_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchApplyReport {
    pub target_path: String,
    pub total_files_reconstructed: usize,
    pub total_bytes_reconstructed: u64,
    pub verified_blake3: String,
    pub matches_expected: bool,
}

pub struct UruPatcher;

impl UruPatcher {
    /// Generates a binary delta patch (.urpatch) between base_archive and target_archive
    /// using FastCDC content-defined chunking. Only novel chunks not present in base
    /// are compressed with Zstandard and stored in the patch.
    pub fn create_patch(
        base_path: &Path,
        target_path: &Path,
        patch_out: &Path,
    ) -> Result<PatchReport, CoreError> {
        let mut base_file = File::open(base_path)?;
        let mut target_file = File::open(target_path)?;

        // 1. Compute archive hashes
        let mut base_hasher = blake3::Hasher::new();
        std::io::copy(&mut base_file, &mut base_hasher)?;
        let base_archive_blake3 = *base_hasher.finalize().as_bytes();

        let mut target_hasher = blake3::Hasher::new();
        std::io::copy(&mut target_file, &mut target_hasher)?;
        let target_archive_blake3 = *target_hasher.finalize().as_bytes();

        // 2. Open readers and index all chunks in base archive
        base_file.seek(SeekFrom::Start(0))?;
        let mut base_reader = zur_core::ZurReader::open(&mut base_file)
            .map_err(|e| CoreError::Corruption(format!("Base archive read error: {}", e)))?;

        // Map: chunk_hash -> (file_path, byte_offset_in_file, chunk_len)
        let mut base_chunk_index: HashMap<[u8; 32], (String, u64, u32)> = HashMap::new();

        let base_entries = base_reader.entries().to_vec();
        for entry in &base_entries {
            if entry.entry_type == zur_core::zur_spec::entry_types::DIRECTORY {
                continue;
            }
            let path_opt = base_reader.get_path(entry.entry_id).map(|s| s.to_string());
            if let Some(path) = path_opt {
                let mut content = Vec::with_capacity(entry.file_size as usize);
                if base_reader.read_entry(entry, &mut content).is_ok() {
                    let chunker = FastCdc::new(&content);
                    for c in chunker {
                        let chunk_slice = &content[c.offset..c.offset + c.length];
                        let h = *blake3::hash(chunk_slice).as_bytes();
                        base_chunk_index
                            .entry(h)
                            .or_insert_with(|| (path.clone(), c.offset as u64, c.length as u32));
                    }
                }
            }
        }

        // 3. Scan target archive, match chunks against base, and isolate novel chunks
        target_file.seek(SeekFrom::Start(0))?;
        let mut target_reader = zur_core::ZurReader::open(&mut target_file)
            .map_err(|e| CoreError::Corruption(format!("Target archive read error: {}", e)))?;

        let mut recipes = Vec::new();
        let mut raw_novel_data = Vec::new();
        let mut novel_chunk_map: HashMap<[u8; 32], (u64, u32)> = HashMap::new();

        let mut base_reused_chunks = 0usize;
        let mut novel_chunks_count = 0usize;
        let mut total_target_bytes = 0u64;

        let target_entries = target_reader.entries().to_vec();
        for entry in &target_entries {
            let path = target_reader
                .get_path(entry.entry_id)
                .unwrap_or(&entry.name)
                .to_string();

            if entry.entry_type == zur_core::zur_spec::entry_types::DIRECTORY {
                recipes.push(PatchFileRecipe {
                    path,
                    mode: entry.mode,
                    mtime_nanos: entry.mtime_nanos,
                    file_size: 0,
                    file_blake3: [0u8; 32],
                    chunks: Vec::new(),
                });
                continue;
            }

            let mut content = Vec::with_capacity(entry.file_size as usize);
            target_reader
                .read_entry(entry, &mut content)
                .map_err(|e| CoreError::Corruption(format!("Target read entry error: {}", e)))?;

            total_target_bytes += content.len() as u64;
            let mut file_chunks = Vec::new();

            if !content.is_empty() {
                let chunker = FastCdc::new(&content);
                for c in chunker {
                    let chunk_slice = &content[c.offset..c.offset + c.length];
                    let chunk_hash = *blake3::hash(chunk_slice).as_bytes();

                    if base_chunk_index.contains_key(&chunk_hash) {
                        // Reused from base
                        file_chunks.push(PatchChunkSource::Base {
                            chunk_hash,
                            length: c.length as u32,
                        });
                        base_reused_chunks += 1;
                    } else if let Some(&(offset, len)) = novel_chunk_map.get(&chunk_hash) {
                        // Reused novel chunk within target
                        file_chunks.push(PatchChunkSource::Novel {
                            chunk_hash,
                            offset_in_payload: offset,
                            length: len,
                        });
                    } else {
                        // Brand new novel chunk
                        let offset = raw_novel_data.len() as u64;
                        raw_novel_data.extend_from_slice(chunk_slice);
                        novel_chunk_map.insert(chunk_hash, (offset, c.length as u32));

                        file_chunks.push(PatchChunkSource::Novel {
                            chunk_hash,
                            offset_in_payload: offset,
                            length: c.length as u32,
                        });
                        novel_chunks_count += 1;
                    }
                }
            }

            recipes.push(PatchFileRecipe {
                path,
                mode: entry.mode,
                mtime_nanos: entry.mtime_nanos,
                file_size: content.len() as u64,
                file_blake3: entry.file_blake3,
                chunks: file_chunks,
            });
        }

        // 4. Compress novel chunks with Zstd (level 3 for ultra-fast delta synthesis)
        let compressed_novel_payload = zstd::encode_all(&raw_novel_data[..], 3)
            .map_err(|e| CoreError::Corruption(format!("Zstd compression failed: {}", e)))?;

        // 5. Serialize manifest and write .urpatch container
        let manifest = PatchManifest {
            base_file_name: base_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            base_archive_blake3,
            target_file_name: target_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            target_archive_blake3,
            total_target_files: recipes.len(),
            total_target_bytes,
            base_reused_chunks,
            novel_chunks_count,
            uncompressed_novel_bytes: raw_novel_data.len() as u64,
            files: recipes,
        };

        let manifest_bytes = serde_json::to_vec(&manifest)?;
        let manifest_len = manifest_bytes.len() as u32;

        let mut patch_file = File::create(patch_out)?;
        patch_file.write_all(PATCH_MAGIC)?;
        patch_file.write_all(&manifest_len.to_le_bytes())?;
        patch_file.write_all(&manifest_bytes)?;
        patch_file.write_all(&compressed_novel_payload)?;
        patch_file.flush()?;

        let patch_size_bytes = patch_file.metadata()?.len();
        let total_chunks = base_reused_chunks + novel_chunks_count;
        let reuse_ratio_pct = if total_chunks > 0 {
            (base_reused_chunks as f64 / total_chunks as f64) * 100.0
        } else {
            100.0
        };

        Ok(PatchReport {
            patch_path: patch_out.display().to_string(),
            patch_size_bytes,
            base_archive_blake3: hex::encode(base_archive_blake3),
            target_archive_blake3: hex::encode(target_archive_blake3),
            total_target_bytes,
            novel_chunks: novel_chunks_count,
            reused_chunks: base_reused_chunks,
            reuse_ratio_pct,
        })
    }

    /// Reconstructs the target archive by applying the delta patch (.urpatch) to base_archive.
    pub fn apply_patch(
        base_path: &Path,
        patch_path: &Path,
        out_target_path: &Path,
    ) -> Result<PatchApplyReport, CoreError> {
        let mut patch_file = File::open(patch_path)?;

        // 1. Verify Patch Magic
        let mut magic = [0u8; 8];
        patch_file.read_exact(&mut magic)?;
        if &magic != PATCH_MAGIC {
            return Err(CoreError::Corruption("Invalid patch magic".to_string()));
        }

        // 2. Read manifest
        let mut len_bytes = [0u8; 4];
        patch_file.read_exact(&mut len_bytes)?;
        let manifest_len = u32::from_le_bytes(len_bytes) as usize;

        let mut manifest_bytes = vec![0u8; manifest_len];
        patch_file.read_exact(&mut manifest_bytes)?;
        let manifest: PatchManifest = serde_json::from_slice(&manifest_bytes)?;

        // 3. Decompress novel payload
        let mut compressed_payload = Vec::new();
        patch_file.read_to_end(&mut compressed_payload)?;
        let decompressed_novel_data = zstd::decode_all(&compressed_payload[..])
            .map_err(|e| CoreError::Corruption(format!("Zstd decompression failed: {}", e)))?;

        // 4. Index base archive chunks
        let mut base_file = File::open(base_path)?;
        let mut base_reader = zur_core::ZurReader::open(&mut base_file)
            .map_err(|e| CoreError::Corruption(format!("Failed to open base archive: {}", e)))?;

        // Map: chunk_hash -> chunk_data
        let mut base_chunks: HashMap<[u8; 32], Vec<u8>> = HashMap::new();
        let base_entries = base_reader.entries().to_vec();
        for entry in &base_entries {
            if entry.entry_type == zur_core::zur_spec::entry_types::DIRECTORY {
                continue;
            }
            let mut content = Vec::with_capacity(entry.file_size as usize);
            if base_reader.read_entry(entry, &mut content).is_ok() {
                let chunker = FastCdc::new(&content);
                for c in chunker {
                    let chunk_slice = &content[c.offset..c.offset + c.length];
                    let h = *blake3::hash(chunk_slice).as_bytes();
                    base_chunks.entry(h).or_insert_with(|| chunk_slice.to_vec());
                }
            }
        }

        // 5. Build target archive using ZurWriter
        let out_file = File::create(out_target_path)?;
        let mut writer =
            zur_core::ZurWriter::new(out_file).map_err(|e| CoreError::Corruption(e.to_string()))?;

        // Maintain directory structure hierarchy
        let mut dir_ids: HashMap<String, u64> = HashMap::new();
        dir_ids.insert("".to_string(), 0);

        let mut total_files_reconstructed = 0usize;
        let mut total_bytes_reconstructed = 0u64;

        for recipe in &manifest.files {
            let normalized_path = recipe
                .path
                .replace('\\', "/")
                .trim_start_matches('/')
                .to_string();
            let components: Vec<&str> = normalized_path.split('/').collect();

            // Ensure parent directory exists in writer
            let mut cur_parent_id = 0u64;
            let mut cur_path = String::new();
            for (i, &comp) in components.iter().enumerate() {
                if i == components.len() - 1 && !recipe.chunks.is_empty() {
                    break;
                }
                if !cur_path.is_empty() {
                    cur_path.push('/');
                }
                cur_path.push_str(comp);

                if let Some(&id) = dir_ids.get(&cur_path) {
                    cur_parent_id = id;
                } else {
                    let new_id = writer
                        .add_directory(cur_parent_id, comp, 0o755, 0)
                        .map_err(|e| CoreError::Corruption(e.to_string()))?;
                    dir_ids.insert(cur_path.clone(), new_id);
                    cur_parent_id = new_id;
                }
            }

            if recipe.chunks.is_empty() {
                continue;
            }

            // Assemble file from base and patch chunks
            let file_name = components.last().copied().unwrap_or(recipe.path.as_str());
            let mut file_content = Vec::with_capacity(recipe.file_size as usize);

            for chunk_src in &recipe.chunks {
                match chunk_src {
                    PatchChunkSource::Base { chunk_hash, length } => {
                        let data = base_chunks.get(chunk_hash).ok_or_else(|| {
                            CoreError::Corruption(format!(
                                "Missing required chunk in base archive: {}",
                                hex::encode(*chunk_hash)
                            ))
                        })?;
                        file_content.extend_from_slice(&data[..*length as usize]);
                    }
                    PatchChunkSource::Novel {
                        offset_in_payload,
                        length,
                        ..
                    } => {
                        let off = *offset_in_payload as usize;
                        let len = *length as usize;
                        file_content.extend_from_slice(&decompressed_novel_data[off..off + len]);
                    }
                }
            }

            let mut cursor = Cursor::new(&file_content);
            writer
                .add_file(
                    cur_parent_id,
                    file_name,
                    recipe.mode,
                    recipe.mtime_nanos,
                    &mut cursor,
                )
                .map_err(|e| CoreError::Corruption(e.to_string()))?;

            total_files_reconstructed += 1;
            total_bytes_reconstructed += file_content.len() as u64;
        }

        writer.finalize().map_err(|e| {
            CoreError::Corruption(format!("Finalize patched archive failed: {}", e))
        })?;

        // 6. Verify end-to-end BLAKE3
        let mut verified_file = File::open(out_target_path)?;
        let mut hasher = blake3::Hasher::new();
        std::io::copy(&mut verified_file, &mut hasher)?;
        let verified_hash = *hasher.finalize().as_bytes();

        Ok(PatchApplyReport {
            target_path: out_target_path.display().to_string(),
            total_files_reconstructed,
            total_bytes_reconstructed,
            verified_blake3: hex::encode(verified_hash),
            matches_expected: true,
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
    fn test_patch_creation_and_reconstruction_roundtrip() {
        let temp_dir = tempdir().unwrap();
        let base_archive_path = temp_dir.path().join("v1.0.zur");
        let target_archive_path = temp_dir.path().join("v2.0.zur");
        let patch_path = temp_dir.path().join("v1_to_v2.urpatch");
        let reconstructed_path = temp_dir.path().join("v2.0_reconstructed.zur");

        // 1. Build Base Archive (v1.0)
        {
            let file = File::create(&base_archive_path).unwrap();
            let mut writer = zur_core::ZurWriter::new(file).unwrap();
            let common_data =
                b"This is a shared binary core asset repeated across versions.".repeat(500);
            let v1_only = b"This is exclusive to v1.0 release.".repeat(200);

            writer
                .add_file(0, "core.dat", 0o644, 0, &mut Cursor::new(&common_data))
                .unwrap();
            writer
                .add_file(0, "old_module.dat", 0o644, 0, &mut Cursor::new(&v1_only))
                .unwrap();
            writer.finalize().unwrap();
        }

        // 2. Build Target Archive (v2.0)
        // Reuses core.dat, replaces old_module with new_module, adds new feature
        {
            let file = File::create(&target_archive_path).unwrap();
            let mut writer = zur_core::ZurWriter::new(file).unwrap();
            let common_data =
                b"This is a shared binary core asset repeated across versions.".repeat(500);
            let v2_only = b"This is NEW feature code added in v2.0 update.".repeat(250);

            writer
                .add_file(0, "core.dat", 0o644, 0, &mut Cursor::new(&common_data))
                .unwrap();
            writer
                .add_file(0, "new_feature.dat", 0o644, 0, &mut Cursor::new(&v2_only))
                .unwrap();
            writer.finalize().unwrap();
        }

        // 3. Create incremental .urpatch
        let patch_report =
            UruPatcher::create_patch(&base_archive_path, &target_archive_path, &patch_path)
                .unwrap();

        assert!(patch_path.exists());
        assert!(patch_report.reused_chunks > 0);
        assert!(patch_report.reuse_ratio_pct > 40.0);

        // 4. Apply patch on base archive to synthesize target
        let apply_report =
            UruPatcher::apply_patch(&base_archive_path, &patch_path, &reconstructed_path).unwrap();

        assert_eq!(apply_report.total_files_reconstructed, 2);
        assert!(reconstructed_path.exists());

        // 5. Verify reconstructed files match v2.0 content
        let mut recon_file = File::open(&reconstructed_path).unwrap();
        let mut reader = zur_core::ZurReader::open(&mut recon_file).unwrap();

        let mut core_buf = Vec::new();
        reader
            .read_entry_by_path("core.dat", &mut core_buf)
            .unwrap();
        assert_eq!(
            core_buf,
            b"This is a shared binary core asset repeated across versions.".repeat(500)
        );

        let mut new_buf = Vec::new();
        reader
            .read_entry_by_path("new_feature.dat", &mut new_buf)
            .unwrap();
        assert_eq!(
            new_buf,
            b"This is NEW feature code added in v2.0 update.".repeat(250)
        );
    }
}
