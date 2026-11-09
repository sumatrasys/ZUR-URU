// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

pub mod blind_index;
pub mod block;
pub mod crypto;
pub mod erasure;
pub mod error;
pub mod fastcdc;
pub mod index;
pub mod lthash;
pub mod reader;
pub mod splat;
pub mod tensor;
pub mod vectorcdc;
pub mod vortex;
pub mod writer;

pub use blind_index::BlindIndex;
pub use block::{BlockAccumulator, DEFAULT_MAX_BLOCK_RAW};
pub use crypto::{
    derive_frame_nonce, derive_kek_argon2id, generate_cbom, verify_signature_record,
    Ed25519Keypair, HybridKeypair, KeyslotsFrame,
};
pub use erasure::{
    AdditiveFftReedSolomon16, CauchyReedSolomon, CauchyReedSolomon16, GaloisField, GaloisField16,
};
pub use error::ZurError;
pub use fastcdc::{FastCdc, KeyedGearTable, UltraCdc, GEAR_TABLE};
pub use index::ArchiveIndex;
pub use lthash::LtHash16_1024;
pub use reader::{ScrubReport, ZurReader};
pub use splat::{GaussianSplat, MortonOrder, SmallestThreeQuat, SpatialSplatCodec};
pub use vectorcdc::{VectorCdc, VectorCdcArch};
pub use vortex::{AlpFloatColumn, FsstTable, VortexCodec, VortexError};
pub use writer::ZurWriter;
pub use zur_spec;
pub use zur_spec::AppIdentityRecord;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use tempfile::tempdir;

    #[test]
    fn test_zur_roundtrip_basic() {
        let mut buffer = Cursor::new(Vec::new());

        // 1. Create archive
        let mut writer = ZurWriter::new(&mut buffer).unwrap();
        let dir_id = writer.add_directory(0, "docs", 0o755, 0).unwrap();

        let file_content =
            b"The quick brown fox jumps over the lazy dog. ZUR Format Standard v0.1!";
        let mut f_cursor = Cursor::new(file_content);
        writer
            .add_file(dir_id, "readme.txt", 0o644, 0, &mut f_cursor)
            .unwrap();

        let footer = writer.finalize().unwrap();
        assert_eq!(footer.entry_count, 2);
        assert_eq!(footer.total_raw_bytes, file_content.len() as u64);

        // 2. Read archive
        buffer.set_position(0);
        let mut reader = ZurReader::open(&mut buffer).unwrap();
        assert_eq!(reader.entries().len(), 2);

        let entry = reader
            .find_by_path("docs/readme.txt")
            .expect("Must find docs/readme.txt");
        assert_eq!(entry.file_size, file_content.len() as u64);

        let mut read_back = Vec::new();
        let bytes_read = reader.read_entry(&entry, &mut read_back).unwrap();
        assert_eq!(bytes_read, file_content.len() as u64);
        assert_eq!(&read_back[..], file_content);
    }

    #[test]
    fn test_zur_deduplication() {
        let mut buffer = Cursor::new(Vec::new());

        let mut writer = ZurWriter::new(&mut buffer).unwrap();

        // 100 KiB repeating payload
        let payload = vec![0x77u8; 100 * 1024];

        // Add file 1
        let mut f1 = Cursor::new(&payload);
        writer
            .add_file(0, "payload1.bin", 0o644, 0, &mut f1)
            .unwrap();

        // Add file 2 with identical content (should be 100% deduplicated!)
        let mut f2 = Cursor::new(&payload);
        writer
            .add_file(0, "payload2.bin", 0o644, 0, &mut f2)
            .unwrap();

        let footer = writer.finalize().unwrap();
        assert_eq!(footer.entry_count, 2);
        assert_eq!(footer.total_raw_bytes, 200 * 1024);

        // Verify deduplication: total archive size should be much smaller than 200 KiB
        let total_archive_size = buffer.get_ref().len();
        println!(
            "Archive size with 2x 100 KiB identical files: {} bytes",
            total_archive_size
        );
        // Zstandard compressed 100 KiB repeated byte is ~500 bytes. Plus headers/index: < 3 KiB.
        assert!(total_archive_size < 10 * 1024);

        // Read both files back
        buffer.set_position(0);
        let mut reader = ZurReader::open(&mut buffer).unwrap();

        let mut out1 = Vec::new();
        let mut out2 = Vec::new();
        let e1 = reader.find_by_path("payload1.bin").unwrap();
        let e2 = reader.find_by_path("payload2.bin").unwrap();

        reader.read_entry(&e1, &mut out1).unwrap();
        reader.read_entry(&e2, &mut out2).unwrap();

        assert_eq!(out1, payload);
        assert_eq!(out2, payload);
    }

    #[test]
    fn test_zur_directory_tree_extraction() {
        let temp_dir = tempdir().unwrap();
        let src_dir = temp_dir.path().join("source");
        let dest_dir = temp_dir.path().join("extracted");

        std::fs::create_dir_all(src_dir.join("sub1/sub2")).unwrap();
        std::fs::write(src_dir.join("root.txt"), b"Root file content").unwrap();
        std::fs::write(
            src_dir.join("sub1/sub2/nested.txt"),
            b"Deeply nested file content",
        )
        .unwrap();

        let mut archive_buf = Cursor::new(Vec::new());

        // Create archive from directory tree
        {
            let mut writer = ZurWriter::new(&mut archive_buf).unwrap();
            writer.add_tree(&src_dir).unwrap();
            writer.finalize().unwrap();
        }

        // Extract to dest_dir
        archive_buf.set_position(0);
        let mut reader = ZurReader::open(&mut archive_buf).unwrap();
        let extracted_files = reader.extract_all(&dest_dir).unwrap();
        assert_eq!(extracted_files, 2);

        // Verify files on disk
        let root_read = std::fs::read(dest_dir.join("root.txt")).unwrap();
        assert_eq!(root_read, b"Root file content");

        let nested_read = std::fs::read(dest_dir.join("sub1/sub2/nested.txt")).unwrap();
        assert_eq!(nested_read, b"Deeply nested file content");
    }

    #[test]
    fn test_zur_linear_journal_recovery() {
        let mut buffer = Cursor::new(Vec::new());

        // 1. Create archive
        let mut writer = ZurWriter::new(&mut buffer).unwrap();
        let d = writer.add_directory(0, "recovered_dir", 0o755, 0).unwrap();
        let file_data = b"Critical data to recover even if footer is destroyed!";
        writer
            .add_file(d, "file.txt", 0o644, 0, &mut Cursor::new(file_data))
            .unwrap();
        writer.finalize().unwrap();

        // 2. Corrupt/truncate the footer and index (destroy last 500 bytes)
        let mut corrupted_bytes = buffer.into_inner();
        let orig_len = corrupted_bytes.len();
        corrupted_bytes.truncate(orig_len - 200);

        // 3. Attempt normal open -> should fail because footer is missing
        let mut corrupt_cursor = Cursor::new(&corrupted_bytes[..]);
        assert!(ZurReader::open(&mut corrupt_cursor).is_err());

        // 4. Run linear journal recovery scanner
        corrupt_cursor.set_position(0);
        let recovered = ZurReader::reconstruct_from_journal(&mut corrupt_cursor).unwrap();
        assert_eq!(recovered.entries().len(), 2);
        assert!(recovered.find_by_path("recovered_dir/file.txt").is_some());
    }

    #[test]
    fn test_zur_parity_corruption_and_self_healing() {
        let mut buffer = Cursor::new(Vec::new());

        // 1. Create archive with 25% parity
        let file_content = b"Reed-Solomon Self-Healing Test: The ZUR format guarantees that even if blocks on disk suffer bit flips or bad sectors, Cauchy Reed-Solomon parity will seamlessly reconstruct the original data transparently!";
        {
            let mut writer = ZurWriter::with_parity(&mut buffer, 25).unwrap();
            writer
                .add_file(0, "protected.txt", 0o644, 0, &mut Cursor::new(file_content))
                .unwrap();
            writer.finalize().unwrap();
        }

        let mut archive_bytes = buffer.into_inner();

        // 2. Locate the BLOCK frame and corrupt its body
        let mut block_found = false;
        let mut scan_offset = 64usize;
        while scan_offset + 24 <= archive_bytes.len() {
            let magic = &archive_bytes[scan_offset..scan_offset + 4];
            if magic == b"ZRF1" {
                let stored_len = u32::from_le_bytes(
                    archive_bytes[scan_offset + 4..scan_offset + 8]
                        .try_into()
                        .unwrap(),
                ) as usize;
                let frame_type = archive_bytes[scan_offset + 24]; // inner header frame_type
                if frame_type == zur_spec::frame_types::BLOCK {
                    // Corrupt a byte in the payload
                    archive_bytes[scan_offset + 24 + 10] ^= 0xFF;
                    block_found = true;
                    break;
                }
                scan_offset += 24 + stored_len;
            } else {
                scan_offset += 1;
            }
        }
        assert!(block_found, "Must find a BLOCK frame to corrupt");

        // 3. Open archive with ZurReader
        let mut reader = ZurReader::open(Cursor::new(archive_bytes.clone())).unwrap();
        let entry = reader
            .find_by_path("protected.txt")
            .expect("Must find protected.txt");

        // 4. Read entry: normal read_block_at fails due to corrupted byte,
        // which triggers recover_block_with_parity, healing the block transparently!
        let mut read_back = Vec::new();
        let bytes_read = reader.read_entry(&entry, &mut read_back).unwrap();

        assert_eq!(bytes_read, file_content.len() as u64);
        assert_eq!(&read_back[..], file_content);

        // 5. Test scrub detection on the corrupted block
        let mut scrub_reader = ZurReader::open(Cursor::new(archive_bytes)).unwrap();
        let scrub_report = scrub_reader.scrub().unwrap();
        assert_eq!(scrub_report.corrupted_blocks, 1);
        assert_eq!(scrub_report.repaired_blocks, 1);
        assert_eq!(scrub_report.unrecoverable_blocks, 0);
    }

    #[test]
    fn test_zur_encryption_and_decryption_roundtrip() {
        let mut buffer = Cursor::new(Vec::new());
        let password = "UltraSecureZeroTrustPassphrase#2026";
        let secret_content = b"TOP SECRET: Post-quantum security envelope ensures confidentiality against future quantum cryptanalysis!";

        // 1. Create encrypted archive
        {
            let mut writer = ZurWriter::with_password(&mut buffer, password).unwrap();
            writer
                .add_file(
                    0,
                    "classified.txt",
                    0o600,
                    0,
                    &mut Cursor::new(secret_content),
                )
                .unwrap();
            writer.finalize().unwrap();
        }

        let archive_bytes = buffer.into_inner();

        // 2. Verify confidentiality: secret_content substring MUST NOT appear in raw bytes
        let secret_needle = b"TOP SECRET: Post-quantum security envelope";
        let found = archive_bytes
            .windows(secret_needle.len())
            .any(|w| w == secret_needle);
        assert!(
            !found,
            "Ciphertext leak: plaintext found inside raw archive buffer!"
        );

        // 3. Opening with wrong password must fail
        assert!(
            ZurReader::open_with_password(Cursor::new(&archive_bytes), "WrongPassword!").is_err()
        );

        // 4. Opening with correct password succeeds and decrypts perfectly
        let mut reader =
            ZurReader::open_with_password(Cursor::new(&archive_bytes), password).unwrap();
        let entry = reader
            .find_by_path("classified.txt")
            .expect("Must find classified.txt");

        let mut decrypted_data = Vec::new();
        let read_bytes = reader.read_entry(&entry, &mut decrypted_data).unwrap();
        assert_eq!(read_bytes, secret_content.len() as u64);
        assert_eq!(&decrypted_data[..], secret_content);
    }

    #[test]
    fn test_zur_post_quantum_archive_creation_and_extraction() {
        let secret_payload =
            b"NIST FIPS 203 ML-KEM-768 + X25519 Post-Quantum Top Secret Document 2026!";
        let password = "PostQuantumPassphrase!2026";
        let mut buffer = Cursor::new(Vec::new());

        // Part 1: Post-Quantum Password Vault Archive
        {
            let mut writer =
                ZurWriter::with_pq_options(&mut buffer, 0, Some(password), true, None, None)
                    .unwrap();
            writer
                .add_file(
                    0,
                    "quantum_doc.txt",
                    0o600,
                    0,
                    &mut Cursor::new(secret_payload),
                )
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw_bytes = buffer.into_inner();

        // Ensure header declares Post-Quantum protection
        let reader = ZurReader::open(Cursor::new(&raw_bytes)).unwrap();
        assert!(reader.is_post_quantum());
        assert!(reader.is_encrypted());

        // Opening with correct password succeeds and decapsulates ML-KEM secret
        let mut pq_reader =
            ZurReader::open_with_password(Cursor::new(&raw_bytes), password).unwrap();
        let entry = pq_reader
            .find_by_path("quantum_doc.txt")
            .expect("entry exists");
        let mut decrypted = Vec::new();
        pq_reader.read_entry(&entry, &mut decrypted).unwrap();
        assert_eq!(&decrypted[..], secret_payload);

        // Part 2: Post-Quantum Recipient Key Encapsulation Archive
        let recipient_keypair = crypto::PqHybridKeypair::generate();
        let recipient_pub = recipient_keypair.public_key();
        let mut recipient_buffer = Cursor::new(Vec::new());

        {
            let mut writer = ZurWriter::with_pq_options(
                &mut recipient_buffer,
                0,
                None,
                true,
                Some(recipient_pub),
                None,
            )
            .unwrap();
            writer
                .add_file(
                    0,
                    "recipient_doc.txt",
                    0o600,
                    0,
                    &mut Cursor::new(secret_payload),
                )
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw_recipient_bytes = recipient_buffer.into_inner();
        let mut rec_reader = ZurReader::open(Cursor::new(&raw_recipient_bytes)).unwrap();
        assert!(rec_reader.is_post_quantum());

        // Unauthorized key fails
        let unauthorized_keypair = crypto::PqHybridKeypair::generate();
        assert!(rec_reader
            .unlock_with_pq_keypair(&unauthorized_keypair)
            .is_err());

        // Authorized key succeeds
        rec_reader
            .unlock_with_pq_keypair(&recipient_keypair)
            .unwrap();
        let entry = rec_reader.find_by_path("recipient_doc.txt").unwrap();
        let mut decrypted_rec = Vec::new();
        rec_reader.read_entry(&entry, &mut decrypted_rec).unwrap();
        assert_eq!(&decrypted_rec[..], secret_payload);
    }

    #[test]
    fn test_zur_signed_archive_creation_and_verification() {
        let mut buffer = Cursor::new(Vec::new());
        let keypair = Ed25519Keypair::generate();
        let file_content = b"Cryptographically signed release artifact: v1.0.0";

        // 1. Create signed archive
        {
            let mut writer = ZurWriter::new(&mut buffer)
                .unwrap()
                .with_signing_key(keypair.signing_key.clone());
            writer
                .add_file(0, "release.bin", 0o755, 0, &mut Cursor::new(file_content))
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw = buffer.into_inner();

        // 2. Read signed archive and verify signatures
        let mut reader = ZurReader::open(Cursor::new(&raw)).unwrap();
        let signatures = reader.read_signatures().unwrap();
        assert_eq!(signatures.len(), 1);
        assert_eq!(signatures[0].sig_alg, zur_spec::sig_algs::ED25519);
        assert_eq!(signatures[0].key_id, keypair.public_key_bytes());

        // 3. Signature verification succeeds
        assert!(reader.verify_signatures().unwrap());

        // 4. Verification against tampered signature frame fails
        let mut tampered = raw.clone();
        // The signature frame is positioned right before the dual 128-byte footers (256 bytes);
        // tamper with the Ed25519 signature payload
        let sig_payload_offset = raw.len() - 256 - 20;
        tampered[sig_payload_offset] ^= 0xFF;
        let mut tampered_reader = ZurReader::open(Cursor::new(&tampered)).unwrap();
        assert!(!tampered_reader.verify_signatures().unwrap_or(false));
    }

    #[test]
    fn test_dual_redundant_footer_recovery() {
        let mut buffer = Cursor::new(Vec::new());
        let mut writer = ZurWriter::new(&mut buffer).unwrap();
        let payload = b"Critical enterprise data protected by redundant footers.";
        writer
            .add_file(
                0,
                "critical_doc.txt",
                0o644,
                1_700_000_000,
                &mut Cursor::new(payload),
            )
            .unwrap();
        writer.finalize().unwrap();

        let raw = buffer.into_inner();
        assert!(raw.len() >= 256);

        // Corrupt the primary footer at EOF - 128
        let mut corrupted = raw.clone();
        let primary_footer_offset = corrupted.len() - 128;
        for i in 0..128 {
            corrupted[primary_footer_offset + i] = 0x00; // Zero out primary footer completely
        }

        // Open with ZurReader: should automatically recover using secondary redundant footer at EOF - 256
        let mut reader = ZurReader::open(Cursor::new(&corrupted)).expect("Should recover from secondary footer");
        let entry = reader.find_by_path("critical_doc.txt").expect("Entry should be found");
        let mut extracted = Vec::new();
        reader.read_entry(&entry, &mut extracted).expect("Extraction should succeed");
        assert_eq!(&extracted[..], payload);
    }

    #[test]
    fn test_zur_app_identity_and_entry_attributes_roundtrip() {
        let mut buffer = Cursor::new(Vec::new());

        let app_id = AppIdentityRecord {
            brand: "studio.gamepack".to_string(),
            version: [3, 0, 0],
            preferred_extension: "gpk".to_string(),
            mime_type: "application/vnd.studio.gamepack+zur".to_string(),
            schema_hash: [0x42; 32],
            metadata: vec![
                ("target_platform".to_string(), "vulkan_linux".to_string()),
                ("load_priority".to_string(), "high".to_string()),
            ],
        };

        // Create archive with custom brand application identity
        let mut writer = ZurWriter::with_app_identity(&mut buffer, app_id.clone()).unwrap();

        let asset_content = b"Binary 3D Mesh Vertex Buffer Data with Custom Attributes";
        let custom_attrs = vec![
            ("mesh.lod".to_string(), vec![0]),
            ("mesh.vertex_format".to_string(), b"pos3_norm3_uv2".to_vec()),
        ];

        writer
            .add_file_with_attributes(
                0,
                "character.mesh",
                0o644,
                0,
                &mut Cursor::new(asset_content),
                custom_attrs.clone(),
            )
            .unwrap();

        writer.finalize().unwrap();

        // Read archive and verify container brand identity + attributes
        let raw = buffer.into_inner();
        let reader = ZurReader::open(Cursor::new(&raw)).unwrap();

        let detected_brand = reader.app_identity().expect("AppIdentity must be present");
        assert_eq!(detected_brand.brand, "studio.gamepack");
        assert_eq!(detected_brand.version, [3, 0, 0]);
        assert_eq!(detected_brand.preferred_extension, "gpk");
        assert_eq!(
            detected_brand.mime_type,
            "application/vnd.studio.gamepack+zur"
        );
        assert_eq!(detected_brand.schema_hash, [0x42; 32]);
        assert_eq!(detected_brand.metadata.len(), 2);

        // Verify entry attributes
        let entry = reader
            .find_by_path("character.mesh")
            .expect("Entry must exist");
        assert_eq!(entry.attributes.len(), 2);
        assert_eq!(entry.attributes[0].0, "mesh.lod");
        assert_eq!(entry.attributes[0].1, vec![0]);
        assert_eq!(entry.attributes[1].0, "mesh.vertex_format");
        assert_eq!(entry.attributes[1].1, b"pos3_norm3_uv2".to_vec());
    }

    #[test]
    fn test_zur_keyed_fastcdc_encrypted_archives_boundary_variation() {
        // Generate a 512 KiB buffer using a full-period 64-bit LCG
        let mut test_payload = Vec::with_capacity(512 * 1024);
        let mut state = 0x123456789abcdef0u64;
        for _ in 0..(512 * 1024) {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            test_payload.push((state >> 33) as u8);
        }

        // Archive A encrypted with key A
        let mut buf_a = Cursor::new(Vec::new());
        {
            let mut writer =
                ZurWriter::with_password(&mut buf_a, "VaultPassphrase-A-2026").unwrap();
            writer
                .add_file(0, "blob.bin", 0o644, 0, &mut Cursor::new(&test_payload))
                .unwrap();
            writer.finalize().unwrap();
        }

        // Archive B encrypted with key B
        let mut buf_b = Cursor::new(Vec::new());
        {
            let mut writer =
                ZurWriter::with_password(&mut buf_b, "VaultPassphrase-B-9999").unwrap();
            writer
                .add_file(0, "blob.bin", 0o644, 0, &mut Cursor::new(&test_payload))
                .unwrap();
            writer.finalize().unwrap();
        }

        // Read and verify bit-exact decryption for both archives
        let raw_a = buf_a.into_inner();
        let mut reader_a = ZurReader::open(Cursor::new(&raw_a)).unwrap();
        reader_a
            .unlock_with_password("VaultPassphrase-A-2026")
            .unwrap();
        let entry_a = reader_a.find_by_path("blob.bin").unwrap();
        let mut restored_a = Vec::new();
        reader_a.read_entry(&entry_a, &mut restored_a).unwrap();
        assert_eq!(restored_a, test_payload);

        let raw_b = buf_b.into_inner();
        let mut reader_b = ZurReader::open(Cursor::new(&raw_b)).unwrap();
        reader_b
            .unlock_with_password("VaultPassphrase-B-9999")
            .unwrap();
        let entry_b = reader_b.find_by_path("blob.bin").unwrap();
        let mut restored_b = Vec::new();
        reader_b.read_entry(&entry_b, &mut restored_b).unwrap();
        assert_eq!(restored_b, test_payload);

        // Verify that chunk lengths or partition extents differ between Archive A and Archive B
        // due to distinct KeyedGearTables derived from their respective master keys
        let chunk_lens_a: Vec<u32> = entry_a
            .extents
            .iter()
            .map(|ext| match ext {
                zur_spec::ExtentMapping::Chunk(desc) => desc.chunk_len,
                _ => 0,
            })
            .collect();
        let chunk_lens_b: Vec<u32> = entry_b
            .extents
            .iter()
            .map(|ext| match ext {
                zur_spec::ExtentMapping::Chunk(desc) => desc.chunk_len,
                _ => 0,
            })
            .collect();

        assert_ne!(
            chunk_lens_a, chunk_lens_b,
            "Encrypted archives under distinct keys must produce randomized chunk boundaries"
        );
    }

    #[test]
    fn test_zur_lthash_seal_verification_and_o1_mutation() {
        let mut buffer = Cursor::new(Vec::new());

        let doc1 = b"Scientific report draft #1 on homomorphic integrity seals.";
        let doc2 = b"Hardware telemetry logs: thermal nominal, battery 98%.";
        let doc3 = b"Post-quantum hybrid signature public key bundle.";

        // 1. Create archive with LtHash homomorphic seal
        {
            let mut writer = ZurWriter::new(&mut buffer).unwrap();
            let docs_id = writer.add_directory(0, "research", 0o755, 0).unwrap();
            writer
                .add_file(docs_id, "paper.txt", 0o644, 0, &mut Cursor::new(doc1))
                .unwrap();
            writer
                .add_file(docs_id, "telemetry.log", 0o644, 0, &mut Cursor::new(doc2))
                .unwrap();
            writer
                .add_file(0, "root_key.bin", 0o644, 0, &mut Cursor::new(doc3))
                .unwrap();
            writer.finalize().unwrap();
        }

        // 2. Open and verify LtHash seal
        let raw = buffer.into_inner();
        let reader = ZurReader::open(Cursor::new(&raw)).unwrap();
        assert!(
            reader.lthash_seal().is_some(),
            "LtHash seal must be present in archive"
        );
        assert!(
            reader.verify_lthash().unwrap(),
            "LtHash seal must verify against indexed entries"
        );

        // 3. Demonstrate O(1) Homomorphic Mutation:
        // Removing doc2 ("research/telemetry.log") and adding updated_doc2 ("research/telemetry.log")
        // updates the seal without rehashing paper.txt or root_key.bin!
        let updated_doc2 =
            b"Hardware telemetry logs: thermal THROTTLED, battery 45% (switched to AC).";
        let doc2_hash = *blake3::hash(doc2).as_bytes();
        let updated_doc2_hash = *blake3::hash(updated_doc2).as_bytes();

        let mut mutated_seal = *reader.lthash_seal().unwrap();
        // Remove old file element in O(1)
        mutated_seal.remove_file_element("research/telemetry.log", doc2.len() as u64, &doc2_hash);
        // Add updated file element in O(1)
        mutated_seal.add_file_element(
            "research/telemetry.log",
            updated_doc2.len() as u64,
            &updated_doc2_hash,
        );

        // Compute ground truth by computing independent LtHash over the new file set
        let mut ground_truth = LtHash16_1024::new();
        ground_truth.add_file_element(
            "research/paper.txt",
            doc1.len() as u64,
            blake3::hash(doc1).as_bytes(),
        );
        ground_truth.add_file_element(
            "research/telemetry.log",
            updated_doc2.len() as u64,
            &updated_doc2_hash,
        );
        ground_truth.add_file_element(
            "root_key.bin",
            doc3.len() as u64,
            blake3::hash(doc3).as_bytes(),
        );

        assert_eq!(
            mutated_seal, ground_truth,
            "O(1) homomorphic subtraction and addition must match ground-truth full hash"
        );
        assert_eq!(mutated_seal.to_hex(), ground_truth.to_hex());
    }

    #[test]
    fn test_zur_dual_anchor_salvage_recovery() {
        let mut buffer = Cursor::new(Vec::new());

        let file1_data = b"Ultra-reliable stream block 1: payload mission telemetry.";
        let file2_data = b"Ultra-reliable stream block 2: geospatial coordinates.";

        // 1. Create archive with dual anchor enabled
        {
            let mut writer = ZurWriter::new(&mut buffer).unwrap().with_dual_anchor(true);

            writer
                .add_file(0, "mission.dat", 0o644, 0, &mut Cursor::new(file1_data))
                .unwrap();
            writer
                .add_file(0, "coords.dat", 0o644, 0, &mut Cursor::new(file2_data))
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw = buffer.into_inner();
        let total_size = raw.len();

        // 2. Simulate catastrophic truncation: chop off the trailing 512 bytes
        // (which destroys the 128-byte ZurFooter, index page table, and index pages)
        let truncated_len = total_size.saturating_sub(512);
        let truncated = &raw[..truncated_len];

        // 3. Standard ZurReader::open must fail because the 128-byte footer is missing
        let standard_open_res = ZurReader::open(Cursor::new(truncated));
        assert!(
            standard_open_res.is_err(),
            "Standard open must fail on truncated footer"
        );

        // 4. ZurReader::open_salvage must successfully recover entries from journal stream
        let mut salvage_reader = ZurReader::open_salvage(Cursor::new(truncated)).unwrap();
        assert!(salvage_reader.find_by_path("mission.dat").is_some());
        assert!(salvage_reader.find_by_path("coords.dat").is_some());

        // 5. Extract and verify data integrity of recovered entries
        let mission_entry = salvage_reader.find_by_path("mission.dat").unwrap();
        let mut recovered_mission = Vec::new();
        salvage_reader
            .read_entry(&mission_entry, &mut recovered_mission)
            .unwrap();
        assert_eq!(recovered_mission, file1_data);

        let coords_entry = salvage_reader.find_by_path("coords.dat").unwrap();
        let mut recovered_coords = Vec::new();
        salvage_reader
            .read_entry(&coords_entry, &mut recovered_coords)
            .unwrap();
        assert_eq!(recovered_coords, file2_data);
    }

    #[test]
    fn test_zur_blind_index_encrypted_search_and_cbom() {
        let mut buffer = Cursor::new(Vec::new());
        let password = "UltraSecureVaultPassword!2026";

        let doc1 = b"Q3 corporate financial balance sheet and forecast model.";
        let doc2 = b"Confidential employment agreement and non-disclosure terms.";
        let doc3 = b"NIST FIPS 203 Post-Quantum ML-KEM cryptographic key engine.";

        // 1. Create encrypted container with Blind Index enabled
        {
            let mut writer = ZurWriter::with_password(&mut buffer, password).unwrap();
            let docs_id = writer.add_directory(0, "docs", 0o755, 0).unwrap();
            let fin_id = writer
                .add_directory(docs_id, "financial", 0o755, 0)
                .unwrap();
            let legal_id = writer.add_directory(docs_id, "legal", 0o755, 0).unwrap();
            let src_id = writer.add_directory(0, "src", 0o755, 0).unwrap();

            writer
                .add_file(fin_id, "q3_forecast.xlsx", 0o644, 0, &mut Cursor::new(doc1))
                .unwrap();
            writer
                .add_file(
                    legal_id,
                    "employment_agreement.pdf",
                    0o644,
                    0,
                    &mut Cursor::new(doc2),
                )
                .unwrap();
            writer
                .add_file(src_id, "mlkem_engine.rs", 0o644, 0, &mut Cursor::new(doc3))
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw = buffer.into_inner();

        // 2. Client unlocks archive and performs search
        let mut reader = ZurReader::open_with_password(Cursor::new(&raw), password).unwrap();
        assert!(
            reader.blind_index().is_some(),
            "Blind index record must be present"
        );

        // Query token "forecast" matches specific file
        let res_forecast = reader.search_blind("forecast");
        assert_eq!(res_forecast.len(), 1);
        let fin_entry = reader.get_entry(res_forecast[0]).unwrap();
        assert_eq!(fin_entry.name, "q3_forecast.xlsx");

        // Query token "financial" matches both directory and child file
        let res_fin = reader.search_blind("financial");
        assert_eq!(res_fin.len(), 2);
        assert!(res_fin.contains(&fin_entry.entry_id));

        let res_legal = reader.search_blind("agreement");
        assert_eq!(res_legal.len(), 1);
        let legal_entry = reader.get_entry(res_legal[0]).unwrap();
        assert_eq!(legal_entry.name, "employment_agreement.pdf");

        let res_mlkem = reader.search_blind("mlkem");
        assert_eq!(res_mlkem.len(), 1);
        let mlkem_entry = reader.get_entry(res_mlkem[0]).unwrap();
        assert_eq!(mlkem_entry.name, "mlkem_engine.rs");

        // 3. Untrusted Delegated Search without Password:
        // A cloud worker given ONLY the 32-byte search trapdoor key can query matching entries
        // without obtaining master password or payload decryption capability.
        let search_key = reader.derive_search_key().unwrap();
        let unauthenticated_reader = ZurReader::open(Cursor::new(&raw)).unwrap();
        let delegated_matches = unauthenticated_reader.query_blind_index(&search_key, "agreement");
        assert_eq!(delegated_matches.len(), 1);
        assert_eq!(delegated_matches[0], legal_entry.entry_id);

        // 4. Verify Cryptographic Bill of Materials (CBOM)
        let cbom = reader.cbom().unwrap();
        assert_eq!(cbom.spec_version, "ZUR-0.4.2");
        assert!(cbom.blind_index_enabled);
        assert!(cbom.homomorphic_seal.is_some());
        assert!(cbom.symmetric_cipher.contains("XChaCha20-Poly1305"));
    }

    #[test]
    fn test_zur_vectorcdc_simd_archive_roundtrip() {
        let mut buffer = Cursor::new(Vec::new());

        // Create archive with VectorCDC profile
        let mut writer = ZurWriter::new(&mut buffer)
            .unwrap()
            .with_cdc_profile(zur_spec::cdc_profiles::VECTORCDC_SIMD);

        assert_eq!(writer.cdc_profile(), zur_spec::cdc_profiles::VECTORCDC_SIMD);

        let data1 = b"VectorCDC Stream SIMD Chunking: High-performance 25-40 GB/s NVMe ingestion!"
            .repeat(100);
        let data2 = b"VectorCDC Stream SIMD Chunking: High-performance 25-40 GB/s NVMe ingestion!"
            .repeat(100);

        writer
            .add_file(0, "vec1.bin", 0o644, 0, &mut Cursor::new(&data1))
            .unwrap();
        writer
            .add_file(0, "vec2.bin", 0o644, 0, &mut Cursor::new(&data2))
            .unwrap();
        writer.finalize().unwrap();

        let raw = buffer.into_inner();
        let mut reader = ZurReader::open(Cursor::new(&raw)).unwrap();
        assert_eq!(reader.cdc_profile(), zur_spec::cdc_profiles::VECTORCDC_SIMD);

        // Verify deduplication occurred
        assert_eq!(reader.index().chunk_cache.len(), 1);

        let mut out1 = Vec::new();
        let entry1 = reader.find_by_path("vec1.bin").unwrap();
        reader.read_entry(&entry1, &mut out1).unwrap();
        assert_eq!(out1, data1);
    }

    #[test]
    fn test_zur_vortex_columnar_tabular_roundtrip() {
        let mut buffer = Cursor::new(Vec::new());

        let mut writer = ZurWriter::new(&mut buffer)
            .unwrap()
            .with_vortex_columnar(true);

        let csv_data = b"id,dept,salary,bonus,hire_date\n101,Engineering,150000.50,15000.25,2021-01-15\n102,Engineering,165000.00,16500.00,2021-03-20\n103,Marketing,110000.75,11000.50,2022-05-10\n104,Engineering,180000.00,18000.00,2020-11-01\n".repeat(50);

        writer
            .add_file(0, "payroll.csv", 0o644, 0, &mut Cursor::new(&csv_data))
            .unwrap();
        writer.finalize().unwrap();

        let raw = buffer.into_inner();
        let mut reader = ZurReader::open(Cursor::new(&raw)).unwrap();

        let entry = reader.find_by_path("payroll.csv").unwrap();
        let mut extracted = Vec::new();
        let bytes_read = reader.read_entry(&entry, &mut extracted).unwrap();

        assert_eq!(bytes_read, csv_data.len() as u64);
        assert_eq!(extracted, csv_data);
    }

    #[test]
    fn test_zur_flight_plan_creation_and_vectorized_extraction() {
        let temp_dir = tempfile::tempdir().unwrap();
        let archive_path = temp_dir.path().join("flight_plan_test.zur");
        let dest_dir = temp_dir.path().join("extracted");

        // 1. Create archive with multiple files
        {
            let file = std::fs::File::create(&archive_path).unwrap();
            let mut writer = ZurWriter::new(file).unwrap();

            let file1_data = b"Flight Plan Payload Alpha: High-velocity parallel streaming file 1";
            let file2_data = b"Flight Plan Payload Beta: High-velocity parallel streaming file 2 with more repeated content";
            let file3_data =
                b"Flight Plan Payload Gamma: Third file verifying multi-file block schedule hints";

            writer
                .add_file(0, "alpha.txt", 0o644, 1000, &mut &file1_data[..])
                .unwrap();
            writer
                .add_file(0, "beta.txt", 0o644, 2000, &mut &file2_data[..])
                .unwrap();
            writer
                .add_file(0, "gamma.txt", 0o644, 3000, &mut &file3_data[..])
                .unwrap();

            writer.finalize().unwrap();
        }

        // 2. Open archive and verify flight plan presence
        let file = std::fs::File::open(&archive_path).unwrap();
        let mut reader = ZurReader::open(file).unwrap();

        let plan = reader
            .flight_plan()
            .expect("Flight plan frame must be present in trailer");
        assert_eq!(plan.version, 1);
        assert!(
            !plan.block_hints.is_empty(),
            "Block hints must be populated"
        );
        assert_eq!(
            plan.state_fingerprints.len(),
            3,
            "State fingerprints must track all 3 files"
        );

        // 3. Extract all via vectorized flight plan
        let extracted_count = reader.extract_all(&dest_dir).unwrap();
        assert_eq!(extracted_count, 3);

        assert_eq!(
            std::fs::read(dest_dir.join("alpha.txt")).unwrap(),
            b"Flight Plan Payload Alpha: High-velocity parallel streaming file 1"
        );
        assert_eq!(
            std::fs::read(dest_dir.join("beta.txt")).unwrap(),
            b"Flight Plan Payload Beta: High-velocity parallel streaming file 2 with more repeated content"
        );
        assert_eq!(
            std::fs::read(dest_dir.join("gamma.txt")).unwrap(),
            b"Flight Plan Payload Gamma: Third file verifying multi-file block schedule hints"
        );
    }
}
