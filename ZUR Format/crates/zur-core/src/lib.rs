pub mod block;
pub mod error;
pub mod fastcdc;
pub mod index;
pub mod reader;
pub mod writer;

pub use block::{BlockAccumulator, DEFAULT_MAX_BLOCK_RAW};
pub use error::ZurError;
pub use fastcdc::FastCdc;
pub use index::ArchiveIndex;
pub use reader::ZurReader;
pub use writer::ZurWriter;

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
}
