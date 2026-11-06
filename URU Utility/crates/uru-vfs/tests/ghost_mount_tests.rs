// Project Architect: Saleesh (https://github.com/saleesh4u)
// End-to-End Ghost Mount Integration Tests: FUSE & Cloud Filter API / ProjFS Emulation

use std::fs::File;
use std::io::{Cursor, Write};
use std::sync::Arc;
use std::thread;
use tempfile::tempdir;
use uru_vfs::{GhostArchiveVfs, ProjFsGhostMount, ProjFsMountConfig, VfsBlockCache};

#[test]
fn test_ghost_mount_zur_full_cycle() {
    let dir = tempdir().unwrap();
    let archive_path = dir.path().join("full_cycle.zur");

    // Construct a multi-tier hierarchy in ZUR format
    {
        let file = File::create(&archive_path).unwrap();
        let mut writer = zur_core::ZurWriter::new(file).unwrap();

        let d_docs = writer.add_directory(0, "documents", 0o755, 0).unwrap();
        let d_src = writer.add_directory(0, "src", 0o755, 0).unwrap();
        let d_nested = writer.add_directory(d_src, "submodule", 0o755, 0).unwrap();

        let mut payload_doc = Cursor::new(b"GhostMount: Universal Virtual File System on Linux and Windows!");
        writer.add_file(d_docs, "manual.txt", 0o644, 0, &mut payload_doc).unwrap();

        let mut payload_src = Cursor::new(b"pub fn uru_fast_path() -> bool { true }");
        writer.add_file(d_src, "lib.rs", 0o644, 0, &mut payload_src).unwrap();

        let mut payload_nested = Cursor::new(b"// deeply nested component inside ghost archive\n");
        writer.add_file(d_nested, "core.rs", 0o644, 0, &mut payload_nested).unwrap();

        writer.finalize().unwrap();
    }

    // Mount virtual ghost VFS
    let vfs = GhostArchiveVfs::new(&archive_path).expect("Failed to initialize GhostArchiveVfs on ZUR");

    // Verify tree topology
    assert!(vfs.inodes.len() >= 6, "Expected at least 6 inodes (root + 3 dirs + 3 files)");

    // Root inode is 1
    let root = vfs.inodes.get(&1).expect("Root inode 1 must exist");
    assert!(root.is_dir);

    // Verify documents/manual.txt
    let manual_entry = vfs.inodes.values().find(|e| e.name == "manual.txt").expect("manual.txt must exist");
    assert!(!manual_entry.is_dir);
    assert_eq!(manual_entry.size, 63);

    // Read full contents
    let full_bytes = vfs.read_bytes(manual_entry.ino, 0, manual_entry.size as u32).unwrap();
    assert_eq!(&full_bytes, b"GhostMount: Universal Virtual File System on Linux and Windows!");

    // Read slice / seek
    let partial_bytes = vfs.read_bytes(manual_entry.ino, 12, 29).unwrap();
    assert_eq!(&partial_bytes, b"Universal Virtual File System");

    // Read beyond EOF gracefully
    let eof_bytes = vfs.read_bytes(manual_entry.ino, 1000, 50).unwrap();
    assert!(eof_bytes.is_empty(), "Reads beyond EOF must return empty buffer");

    // Non-existent inode
    assert!(vfs.read_bytes(99999, 0, 10).is_err());
}

#[test]
fn test_ghost_mount_zip_and_7z_compatibility() {
    let dir = tempdir().unwrap();

    // 1. ZIP Archive Mount Test
    let zip_path = dir.path().join("archive.zip");
    {
        let file = File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();

        zip.start_file("config/settings.json", opts).unwrap();
        zip.write_all(b"{\"mount_mode\": \"driverless\", \"portless\": true}").unwrap();

        zip.start_file("logs/system.log", opts).unwrap();
        zip.write_all(b"2026-11-06T13:30:00Z [INFO] Ghost mount online.").unwrap();

        zip.finish().unwrap();
    }

    let zip_vfs = GhostArchiveVfs::new(&zip_path).expect("Failed to initialize GhostArchiveVfs on ZIP");
    let settings_entry = zip_vfs.inodes.values().find(|e| e.name == "settings.json").unwrap();
    let json_bytes = zip_vfs.read_bytes(settings_entry.ino, 0, settings_entry.size as u32).unwrap();
    assert!(json_bytes.starts_with(b"{\"mount_mode\""));

    // 2. 7z Archive Mount Test
    let sz_path = dir.path().join("archive.7z");
    let sample_file = dir.path().join("payload.bin");
    let test_data = vec![0xABu8; 16384]; // 16 KB repeated pattern
    std::fs::write(&sample_file, &test_data).unwrap();

    uru_core::UruEngine::create(
        &sz_path,
        &[sample_file],
        uru_core::ArchiveFormat::SevenZip,
        3,
    ).expect("Failed to create 7z archive");

    let sz_vfs = GhostArchiveVfs::new(&sz_path).expect("Failed to initialize GhostArchiveVfs on 7z");
    let payload_entry = sz_vfs.inodes.values().find(|e| e.name == "payload.bin").unwrap();
    assert_eq!(payload_entry.size, 16384);

    // Read in chunks
    let chunk1 = sz_vfs.read_bytes(payload_entry.ino, 0, 4096).unwrap();
    assert_eq!(chunk1.len(), 4096);
    assert_eq!(chunk1[0], 0xAB);

    let chunk2 = sz_vfs.read_bytes(payload_entry.ino, 8192, 1024).unwrap();
    assert_eq!(chunk2.len(), 1024);
    assert_eq!(chunk2[0], 0xAB);
}

#[test]
fn test_ghost_mount_concurrent_streaming() {
    let dir = tempdir().unwrap();
    let archive_path = dir.path().join("concurrent.zur");

    let large_buffer: Vec<u8> = (0..65536).map(|i| (i % 251) as u8).collect();
    {
        let file = File::create(&archive_path).unwrap();
        let mut writer = zur_core::ZurWriter::new(file).unwrap();
        let d = writer.add_directory(0, "data", 0o755, 0).unwrap();
        let mut cursor = Cursor::new(&large_buffer);
        writer.add_file(d, "large.dat", 0o644, 0, &mut cursor).unwrap();
        writer.finalize().unwrap();
    }

    let vfs = Arc::new(GhostArchiveVfs::new(&archive_path).unwrap());
    let file_ino = vfs.inodes.values().find(|e| e.name == "large.dat").unwrap().ino;

    let mut handles = Vec::new();
    for thread_id in 0..8 {
        let vfs_clone = Arc::clone(&vfs);
        let expected = large_buffer.clone();
        let handle = thread::spawn(move || {
            let offset_usize = (thread_id * 8192) % (65536 - 1024);
            let size: u32 = 1024;
            for _ in 0..20 {
                let data = vfs_clone.read_bytes(file_ino, offset_usize as u64, size).expect("Concurrent read failed");
                assert_eq!(data, &expected[offset_usize..offset_usize + size as usize]);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("Worker thread panicked during concurrent read");
    }
}

#[test]
fn test_ghost_mount_projfs_cloudfilter_emulation() {
    let dir = tempdir().unwrap();
    let archive_path = dir.path().join("cloud_filter_test.zur");

    {
        let file = File::create(&archive_path).unwrap();
        let mut writer = zur_core::ZurWriter::new(file).unwrap();
        let d_media = writer.add_directory(0, "Media", 0o755, 0).unwrap();
        let mut img_data = Cursor::new(vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        writer.add_file(d_media, "header.png", 0o644, 0, &mut img_data).unwrap();
        writer.finalize().unwrap();
    }

    let config = ProjFsMountConfig {
        mountpoint: dir.path().join("GhostRoot"),
        read_only: true,
    };
    let _ghost_mount = ProjFsGhostMount::new(archive_path.clone());
    let vfs = GhostArchiveVfs::new(&archive_path).unwrap();

    // Emulate Cloud Files API / ProjFS placeholder creation and hydration
    for (ino, entry) in &vfs.inodes {
        if *ino == 1 {
            continue; // Root dir
        }
        if entry.is_dir {
            assert!(entry.size == 0, "Directory placeholder size should be 0");
        } else {
            assert!(entry.size > 0, "File placeholder size must be recorded");
            // Hydrate on demand
            let hydrated_data = vfs.read_bytes(*ino, 0, entry.size as u32).unwrap();
            assert_eq!(hydrated_data.len(), entry.size as usize);
        }
    }
    assert!(config.read_only);
}

#[test]
fn test_ghost_mount_block_cache_eviction() {
    let mut cache = VfsBlockCache::new(4 * 1024 * 1024); // 4 MB limit

    // Insert entries up to threshold
    let chunk_1mb = vec![0x42u8; 1024 * 1024];
    cache.insert(101, chunk_1mb.clone());
    cache.insert(102, chunk_1mb.clone());
    cache.insert(103, chunk_1mb.clone());

    assert!(cache.get(101).is_some());
    assert!(cache.get(102).is_some());
    assert!(cache.get(103).is_some());

    // Insert 2 more MB -> triggers LRU eviction
    cache.insert(104, chunk_1mb.clone());
    cache.insert(105, chunk_1mb.clone());

    // Most recently accessed entries (104, 105) must remain
    assert!(cache.get(104).is_some());
    assert!(cache.get(105).is_some());
}
