// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

pub mod block;
pub mod crypto;
pub mod error;
pub mod erasure;
pub mod fastcdc;
pub mod index;
pub mod reader;
pub mod tensor;
pub mod writer;

pub use block::{BlockAccumulator, DEFAULT_MAX_BLOCK_RAW};
pub use crypto::{derive_frame_nonce, derive_kek_argon2id, Ed25519Keypair, KeyslotsFrame, verify_signature_record};
pub use error::ZurError;
pub use erasure::{AdditiveFftReedSolomon16, CauchyReedSolomon, CauchyReedSolomon16, GaloisField, GaloisField16};
pub use fastcdc::{FastCdc, UltraCdc};
pub use index::ArchiveIndex;
pub use reader::ZurReader;
pub use writer::ZurWriter;
pub use zur_spec::AppIdentityRecord;
pub use zur_spec;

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

        let file_content = b"The quick brown fox jumps over the lazy dog. ZUR Format Standard v0.1!";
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

        let entry = reader.find_by_path("docs/readme.txt").expect("Must find docs/readme.txt");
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
        writer.add_file(0, "payload1.bin", 0o644, 0, &mut f1).unwrap();

        // Add file 2 with identical content (should be 100% deduplicated!)
        let mut f2 = Cursor::new(&payload);
        writer.add_file(0, "payload2.bin", 0o644, 0, &mut f2).unwrap();

        let footer = writer.finalize().unwrap();
        assert_eq!(footer.entry_count, 2);
        assert_eq!(footer.total_raw_bytes, 200 * 1024);

        // Verify deduplication: total archive size should be much smaller than 200 KiB
        let total_archive_size = buffer.get_ref().len();
        println!("Archive size with 2x 100 KiB identical files: {} bytes", total_archive_size);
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
        std::fs::write(src_dir.join("sub1/sub2/nested.txt"), b"Deeply nested file content").unwrap();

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
        let mut reader = ZurReader::open(Cursor::new(archive_bytes)).unwrap();
        let entry = reader.find_by_path("protected.txt").expect("Must find protected.txt");

        // 4. Read entry: normal read_block_at fails due to corrupted byte,
        // which triggers recover_block_with_parity, healing the block transparently!
        let mut read_back = Vec::new();
        let bytes_read = reader.read_entry(&entry, &mut read_back).unwrap();

        assert_eq!(bytes_read, file_content.len() as u64);
        assert_eq!(&read_back[..], file_content);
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
                .add_file(0, "classified.txt", 0o600, 0, &mut Cursor::new(secret_content))
                .unwrap();
            writer.finalize().unwrap();
        }

        let archive_bytes = buffer.into_inner();

        // 2. Verify confidentiality: secret_content substring MUST NOT appear in raw bytes
        let secret_needle = b"TOP SECRET: Post-quantum security envelope";
        let found = archive_bytes
            .windows(secret_needle.len())
            .any(|w| w == secret_needle);
        assert!(!found, "Ciphertext leak: plaintext found inside raw archive buffer!");

        // 3. Opening with wrong password must fail
        assert!(ZurReader::open_with_password(Cursor::new(&archive_bytes), "WrongPassword!").is_err());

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
        let secret_payload = b"NIST FIPS 203 ML-KEM-768 + X25519 Post-Quantum Top Secret Document 2026!";
        let password = "PostQuantumPassphrase!2026";
        let mut buffer = Cursor::new(Vec::new());

        // Part 1: Post-Quantum Password Vault Archive
        {
            let mut writer = ZurWriter::with_pq_options(&mut buffer, 0, Some(password), true, None, None).unwrap();
            writer
                .add_file(0, "quantum_doc.txt", 0o600, 0, &mut Cursor::new(secret_payload))
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw_bytes = buffer.into_inner();

        // Ensure header declares Post-Quantum protection
        let reader = ZurReader::open(Cursor::new(&raw_bytes)).unwrap();
        assert!(reader.is_post_quantum());
        assert!(reader.is_encrypted());

        // Opening with correct password succeeds and decapsulates ML-KEM secret
        let mut pq_reader = ZurReader::open_with_password(Cursor::new(&raw_bytes), password).unwrap();
        let entry = pq_reader.find_by_path("quantum_doc.txt").expect("entry exists");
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
            ).unwrap();
            writer
                .add_file(0, "recipient_doc.txt", 0o600, 0, &mut Cursor::new(secret_payload))
                .unwrap();
            writer.finalize().unwrap();
        }

        let raw_recipient_bytes = recipient_buffer.into_inner();
        let mut rec_reader = ZurReader::open(Cursor::new(&raw_recipient_bytes)).unwrap();
        assert!(rec_reader.is_post_quantum());

        // Unauthorized key fails
        let unauthorized_keypair = crypto::PqHybridKeypair::generate();
        assert!(rec_reader.unlock_with_pq_keypair(&unauthorized_keypair).is_err());

        // Authorized key succeeds
        rec_reader.unlock_with_pq_keypair(&recipient_keypair).unwrap();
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
        // The signature frame is positioned right before the 128-byte footer;
        // tamper with the Ed25519 signature payload
        let sig_payload_offset = raw.len() - 128 - 20;
        tampered[sig_payload_offset] ^= 0xFF;
        let mut tampered_reader = ZurReader::open(Cursor::new(&tampered)).unwrap();
        assert!(!tampered_reader.verify_signatures().unwrap_or(false));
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
        assert_eq!(detected_brand.mime_type, "application/vnd.studio.gamepack+zur");
        assert_eq!(detected_brand.schema_hash, [0x42; 32]);
        assert_eq!(detected_brand.metadata.len(), 2);

        // Verify entry attributes
        let entry = reader.find_by_path("character.mesh").expect("Entry must exist");
        assert_eq!(entry.attributes.len(), 2);
        assert_eq!(entry.attributes[0].0, "mesh.lod");
        assert_eq!(entry.attributes[0].1, vec![0]);
        assert_eq!(entry.attributes[1].0, "mesh.vertex_format");
        assert_eq!(entry.attributes[1].1, b"pos3_norm3_uv2".to_vec());
    }
}

