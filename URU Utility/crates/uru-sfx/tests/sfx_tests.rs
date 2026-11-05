// URU Self-Extracting Archive (SFX) Comprehensive Unit & Integration Tests
// Project Architect: Saleesh (https://github.com/saleesh4u)

use std::fs;
use std::io::{Cursor, Write};
use tempfile::tempdir;
use uru_sfx::{
    extract_zip, extract_zur, find_subsequence, get_pe_overlay_offset, locate_sfx_payload,
    SfxPayloadType, ZIP_MAGIC, ZUR_MAGIC,
};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;
use zur_core::writer::ZurWriter;

#[test]
fn test_find_subsequence() {
    assert_eq!(find_subsequence(b"", b""), None);
    assert_eq!(find_subsequence(b"hello", b""), None);
    assert_eq!(find_subsequence(b"", b"hello"), None);
    assert_eq!(find_subsequence(b"abc", b"abcd"), None);

    assert_eq!(find_subsequence(b"abcdef", b"abc"), Some(0));
    assert_eq!(find_subsequence(b"abcdef", b"cde"), Some(2));
    assert_eq!(find_subsequence(b"abcdef", b"def"), Some(3));
    assert_eq!(find_subsequence(b"abcdef", b"xyz"), None);
}

#[test]
fn test_get_pe_overlay_offset_invalid_inputs() {
    assert_eq!(get_pe_overlay_offset(b""), None);
    assert_eq!(get_pe_overlay_offset(b"MZ1234"), None);

    // MZ header but invalid e_lfanew
    let mut header = vec![0u8; 128];
    header[0..2].copy_from_slice(b"MZ");
    assert_eq!(get_pe_overlay_offset(&header), None);

    // MZ header pointing to non-PE signature
    header[0x3c..0x40].copy_from_slice(&(64u32).to_le_bytes());
    header[64..68].copy_from_slice(b"NE\0\0");
    assert_eq!(get_pe_overlay_offset(&header), None);
}

#[test]
fn test_get_pe_overlay_offset_synthetic_pe() {
    // Construct a minimal valid synthetic PE layout
    let mut pe = vec![0u8; 512];
    pe[0..2].copy_from_slice(b"MZ");
    let e_lfanew = 128u32;
    pe[0x3c..0x40].copy_from_slice(&e_lfanew.to_le_bytes());

    // PE signature
    let pe_idx = e_lfanew as usize;
    pe[pe_idx..pe_idx + 4].copy_from_slice(b"PE\0\0");

    // COFF header: 2 sections, opt header size = 96
    let num_sections = 2u16;
    let opt_size = 96u16;
    pe[pe_idx + 6..pe_idx + 8].copy_from_slice(&num_sections.to_le_bytes());
    pe[pe_idx + 20..pe_idx + 22].copy_from_slice(&opt_size.to_le_bytes());

    let sec_offset = pe_idx + 24 + opt_size as usize;

    // Section 1: Raw Size = 100, Raw Pointer = 200 -> End = 300
    pe[sec_offset + 16..sec_offset + 20].copy_from_slice(&(100u32).to_le_bytes());
    pe[sec_offset + 20..sec_offset + 24].copy_from_slice(&(200u32).to_le_bytes());

    // Section 2: Raw Size = 80, Raw Pointer = 300 -> End = 380
    let sec2_offset = sec_offset + 40;
    pe[sec2_offset + 16..sec2_offset + 20].copy_from_slice(&(80u32).to_le_bytes());
    pe[sec2_offset + 20..sec2_offset + 24].copy_from_slice(&(300u32).to_le_bytes());

    // The overlay should start at 380
    assert_eq!(get_pe_overlay_offset(&pe), Some(380));
}

#[test]
fn test_locate_sfx_payload() {
    // Case 1: Raw ZUR stream at offset 0
    let mut zur_payload = Vec::new();
    zur_payload.extend_from_slice(ZUR_MAGIC);
    zur_payload.extend_from_slice(b"container_data");
    assert_eq!(
        locate_sfx_payload(&zur_payload),
        Some((0, SfxPayloadType::Zur))
    );

    // Case 2: Raw ZIP stream at offset 0
    let mut zip_payload = Vec::new();
    zip_payload.extend_from_slice(ZIP_MAGIC);
    zip_payload.extend_from_slice(b"archive_data");
    assert_eq!(
        locate_sfx_payload(&zip_payload),
        Some((0, SfxPayloadType::Zip))
    );

    // Case 3: Executable stub preceding payload
    let mut sfx_data = vec![0x90u8; 1000]; // simulated code
    let offset = sfx_data.len();
    sfx_data.extend_from_slice(ZUR_MAGIC);
    sfx_data.extend_from_slice(b"payload_bytes");
    assert_eq!(
        locate_sfx_payload(&sfx_data),
        Some((offset, SfxPayloadType::Zur))
    );

    // Case 4: No payload marker
    let random_noise = vec![0x42u8; 256];
    assert_eq!(locate_sfx_payload(&random_noise), None);
}

#[test]
fn test_extract_zip_roundtrip() {
    let dir = tempdir().unwrap();
    let dest_dir = dir.path().join("extracted_zip");

    // Build ZIP in memory
    let mut zip_buf = Cursor::new(Vec::new());
    {
        let mut zip_writer = ZipWriter::new(&mut zip_buf);
        let options = SimpleFileOptions::default();

        zip_writer.start_file("hello.txt", options).unwrap();
        zip_writer.write_all(b"Hello from URU SFX Zip!").unwrap();

        zip_writer.start_file("nested/sub.txt", options).unwrap();
        zip_writer.write_all(b"Subfolder test content").unwrap();

        zip_writer.finish().unwrap();
    }

    let payload = zip_buf.into_inner();
    let count = extract_zip(&payload, &dest_dir).unwrap();
    assert_eq!(count, 2);

    assert_eq!(
        fs::read_to_string(dest_dir.join("hello.txt")).unwrap(),
        "Hello from URU SFX Zip!"
    );
    assert_eq!(
        fs::read_to_string(dest_dir.join("nested/sub.txt")).unwrap(),
        "Subfolder test content"
    );
}

#[test]
fn test_extract_zur_roundtrip() {
    let dir = tempdir().unwrap();
    let dest_dir = dir.path().join("extracted_zur");

    // Build ZUR in memory
    let mut zur_buf = Cursor::new(Vec::new());
    {
        let mut zur_writer = ZurWriter::new(&mut zur_buf).unwrap();
        let folder_id = zur_writer.add_directory(0, "assets", 0o755, 0).unwrap();

        let doc1 = b"Alpha document inside native ZUR self-extractor";
        let mut cur1 = Cursor::new(doc1);
        zur_writer
            .add_file(folder_id, "alpha.txt", 0o644, 0, &mut cur1)
            .unwrap();

        let doc2 = b"Beta binary or text resource in root";
        let mut cur2 = Cursor::new(doc2);
        zur_writer
            .add_file(0, "beta.dat", 0o644, 0, &mut cur2)
            .unwrap();

        zur_writer.finalize().unwrap();
    }

    let payload = zur_buf.into_inner();
    let count = extract_zur(&payload, &dest_dir).unwrap();
    assert_eq!(count, 2); // 2 files extracted (directory creation does not increment file counter)

    assert_eq!(
        fs::read_to_string(dest_dir.join("assets/alpha.txt")).unwrap(),
        "Alpha document inside native ZUR self-extractor"
    );
    assert_eq!(
        fs::read_to_string(dest_dir.join("beta.dat")).unwrap(),
        "Beta binary or text resource in root"
    );
}
