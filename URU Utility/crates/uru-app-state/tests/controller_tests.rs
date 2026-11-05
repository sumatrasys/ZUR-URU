// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::fs;
use std::path::PathBuf;
use uru_app_state::AppController;

#[test]
fn test_all_gui_components_and_controller() {
    // 1. Prepare sample archive
    let test_dir = PathBuf::from("/tmp/uru_controller_test_data");
    let docs_dir = test_dir.join("documents");
    let img_dir = test_dir.join("images");
    fs::create_dir_all(&docs_dir).unwrap();
    fs::create_dir_all(&img_dir).unwrap();

    fs::write(docs_dir.join("readme.txt"), b"Universal Archiver Test").unwrap();
    fs::write(docs_dir.join("report.csv"), b"id,val\n1,100\n2,200\n").unwrap();
    fs::write(
        img_dir.join("icon.png"),
        vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
    )
    .unwrap();

    let archive_path = PathBuf::from("/tmp/gui_controller_test.zur");
    let _ = fs::remove_file(&archive_path);

    let controller = AppController::new();

    // 2. Test Hardware Telemetry Engine
    let hw = controller.get_hardware_status();
    println!(
        "[✓] Hardware Telemetry: SIMD={}, RAM_Gov={}, Power_Gov={}, Cores={}, Total_RAM={:.1}GB",
        hw.simd_badge,
        hw.ram_governor_badge,
        hw.power_governor_badge,
        hw.cpu_cores,
        hw.total_ram_gb
    );
    assert!(!hw.simd_badge.is_empty());
    assert_eq!(hw.ram_governor_badge, "RAM GOVERNOR: ACTIVE");
    assert!(!hw.power_governor_badge.is_empty());
    assert!(hw.cpu_cores >= 1);

    // 3. Test Archive Creation
    println!("[*] Testing Archive Creation via Controller...");
    controller
        .create_archive(&archive_path, &[test_dir.clone()], "zur", 6, None, 5)
        .expect("Creation failed");
    assert!(archive_path.exists());

    // 4. Test Archive Opening & Metadata
    println!("[*] Testing Archive Open...");
    controller.open_archive(&archive_path).expect("Open failed");
    assert_eq!(
        controller.get_current_archive_path().unwrap(),
        archive_path.to_string_lossy()
    );

    let (count, uncomp, comp, ratio) = controller.get_status_summary();
    println!(
        "[✓] Archive Summary: {} items, Uncomp={}, Comp={}, Ratio={}",
        count, uncomp, comp, ratio
    );
    assert!(count >= 3);

    // 5. Test Hierarchical Navigation
    println!("[*] Testing Root Navigation...");
    let root_entries = controller.get_entries_in_current_dir();
    assert_eq!(root_entries.len(), 1);
    assert_eq!(root_entries[0].name, "uru_controller_test_data");
    assert!(root_entries[0].is_dir);

    println!("[*] Testing Subdirectory Navigation...");
    controller.navigate_to("uru_controller_test_data");
    let sub_entries = controller.get_entries_in_current_dir();
    assert_eq!(sub_entries.len(), 2);
    let names: Vec<_> = sub_entries.iter().map(|e| e.name.as_str()).collect();
    assert!(names.contains(&"documents"));
    assert!(names.contains(&"images"));

    controller.navigate_to("uru_controller_test_data/documents");
    let doc_entries = controller.get_entries_in_current_dir();
    assert_eq!(doc_entries.len(), 2);
    let doc_names: Vec<_> = doc_entries.iter().map(|e| e.name.as_str()).collect();
    assert!(doc_names.contains(&"readme.txt"));
    assert!(doc_names.contains(&"report.csv"));

    // Test Navigate Up
    controller.navigate_up();
    assert_eq!(controller.get_current_dir(), "uru_controller_test_data");
    controller.navigate_up();
    assert_eq!(controller.get_current_dir(), "");

    // 6. Test Folder Tree Generation
    println!("[*] Testing Folder Tree...");
    let tree = controller.get_folder_tree();
    for node in &tree {
        println!(
            "    Tree node: depth={} name='{}' path='{}'",
            node.depth, node.name, node.path
        );
    }
    assert!(tree.len() >= 3);
    assert_eq!(tree[0].name, "Archive Root");
    assert_eq!(tree[0].depth, 0);

    // 7. Test Search / Filter Query
    println!("[*] Testing Live Filter Search...");
    controller.set_search_query("report");
    let filtered = controller.get_entries_in_current_dir();
    assert_eq!(filtered.len(), 1);
    assert_eq!(
        filtered[0].name,
        "uru_controller_test_data/documents/report.csv"
    );
    controller.set_search_query(""); // Clear search

    // 8. Test Archive Integrity Verification
    println!("[*] Testing Archive Integrity Check...");
    let test_report = controller
        .test_archive(None)
        .expect("Integrity test failed");
    println!("[✓] Test report: {}", test_report);
    assert!(test_report.contains("OK (100% Verified)"));

    // 9. Test Hardware Benchmark Engine
    println!("[*] Testing Benchmark Engine...");
    let bench = controller.run_benchmark();
    println!(
        "[✓] Benchmark: {:.1} MB/s in {} ms, Score = {} pts",
        bench.throughput_mb_s, bench.duration_ms, bench.score
    );
    assert!(bench.throughput_mb_s > 0.0);
    assert!(bench.score > 0);

    // 10. Test Safe Extraction
    println!("[*] Testing Archive Extraction...");
    let extract_dest = PathBuf::from("/tmp/gui_extract_dest");
    let _ = fs::remove_dir_all(&extract_dest);
    fs::create_dir_all(&extract_dest).unwrap();

    controller
        .extract_all(&extract_dest, None)
        .expect("Extraction failed");
    let extracted_readme = extract_dest.join("uru_controller_test_data/documents/readme.txt");
    assert!(extracted_readme.exists());
    assert_eq!(
        fs::read_to_string(extracted_readme).unwrap(),
        "Universal Archiver Test"
    );
    println!("[✓] Extraction verified byte-for-byte.");

    // Cleanup
    let _ = fs::remove_dir_all(&test_dir);
    let _ = fs::remove_file(&archive_path);
    let _ = fs::remove_dir_all(&extract_dest);

    println!("\n⭐ [SUCCESS] ALL 10 GUI COMPONENTS & CONTROLLER SUBSYSTEMS PASSED 100%!");
}

#[test]
fn test_trial_compression_entropy_router_edge_cases() {
    let controller = AppController::new();
    let temp_dir = std::env::temp_dir().join(format!("uru_entropy_test_{}", std::process::id()));
    let _ = fs::create_dir_all(&temp_dir);

    // Case 1: Incompressible cryptographic random noise
    let random_path = temp_dir.join("crypto_noise.bin");
    let mut rand_bytes = vec![0u8; 64 * 1024];
    let mut state = 0x9e3779b97f4a7c15u64;
    for b in rand_bytes.iter_mut() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        *b = (state >> 33) as u8;
    }
    fs::write(&random_path, &rand_bytes).unwrap();
    let rep_random = controller.compute_entropy(&random_path).unwrap();
    println!(
        "[Entropy Test] Crypto noise: {:.2} bits/byte, verdict: {}",
        rep_random.overall_entropy, rep_random.verdict
    );
    assert!(rep_random.overall_entropy > 7.80);
    assert!(rep_random.verdict.contains("High Entropy"));

    // Case 2: Order-0 Shannon entropy trap: 1 KiB random block repeated 64 times
    // Shannon entropy is high (~8.0 bits/byte), but trial compression reveals ~60x compressibility
    let trap_path = temp_dir.join("order0_trap.bin");
    let pattern_block = &rand_bytes[..1024];
    let mut trap_data = Vec::with_capacity(64 * 1024);
    for _ in 0..64 {
        trap_data.extend_from_slice(pattern_block);
    }
    fs::write(&trap_path, &trap_data).unwrap();
    let rep_trap = controller.compute_entropy(&trap_path).unwrap();
    println!(
        "[Entropy Test] Order-0 Trap: {:.2} bits/byte, verdict: {}",
        rep_trap.overall_entropy, rep_trap.verdict
    );
    assert!(rep_trap.overall_entropy > 7.0);
    assert!(rep_trap.verdict.contains("Compressible with Dict"));

    // Case 3: Sparse repeated data
    let sparse_path = temp_dir.join("sparse.bin");
    fs::write(&sparse_path, vec![0u8; 64 * 1024]).unwrap();
    let rep_sparse = controller.compute_entropy(&sparse_path).unwrap();
    println!(
        "[Entropy Test] Sparse zeros: {:.2} bits/byte, verdict: {}",
        rep_sparse.overall_entropy, rep_sparse.verdict
    );
    assert!(rep_sparse.overall_entropy < 1.0);
    assert!(rep_sparse.verdict.contains("Sparse"));

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_stream_salvage_blind_search_and_cbom_controller() {
    let controller = AppController::new();
    let temp_dir = std::env::temp_dir().join(format!("uru_sprint2_test_{}", std::process::id()));
    let _ = fs::create_dir_all(&temp_dir);

    let doc_a = temp_dir.join("financial_report.xlsx");
    let doc_b = temp_dir.join("security_spec.pdf");
    fs::write(&doc_a, b"Confidential company quarterly forecast data").unwrap();
    fs::write(&doc_b, b"Post-Quantum Zero-Trust Archive Security Model").unwrap();

    let archive_path = temp_dir.join("vault.zur");

    // 1. Create encrypted container with password
    controller
        .create_archive(
            &archive_path,
            &[doc_a.clone(), doc_b.clone()],
            "zur",
            6,
            Some("VaultPassphrase2026!"),
            0,
        )
        .expect("Creation failed");

    // 2. Test Blind Index Search via controller
    let results = controller
        .search_blind_index(
            &archive_path,
            "financial",
            Some("VaultPassphrase2026!"),
            None,
        )
        .expect("Blind search failed");
    assert_eq!(results.len(), 1);
    assert!(results[0].1.contains("financial_report.xlsx"));

    // 3. Test CBOM Export via controller
    let cbom_json = controller
        .export_cbom(&archive_path)
        .expect("CBOM export failed");
    assert!(cbom_json.contains("ZUR-0.4.2"));
    assert!(cbom_json.contains("XChaCha20-Poly1305"));

    // 4. Test Stream Salvage via controller on truncated archive
    let raw = fs::read(&archive_path).unwrap();
    let truncated_path = temp_dir.join("severed.zur");
    fs::write(&truncated_path, &raw[..raw.len().saturating_sub(256)]).unwrap();

    let salvage_dest = temp_dir.join("salvaged_out");
    let rescued = controller
        .salvage_stream_archive(
            &truncated_path,
            Some(&salvage_dest),
            Some("VaultPassphrase2026!"),
        )
        .expect("Salvage failed");
    assert!(
        rescued >= 1,
        "Must rescue at least 1 file from severed stream"
    );

    // 5. Test Mock Cloud Direct Range Streaming & Selective Extraction
    let mut mock_reader = uru_vfs::HttpRangeReader::new_mock(
        "s3://corporate-vault/backups/vault.zur".to_string(),
        raw,
    );
    let summary = mock_reader
        .inspect_archive()
        .expect("Mock cloud inspect failed");
    assert_eq!(summary.entries.len(), 2);
    assert!(summary.encrypted);

    let fetched = mock_reader
        .fetch_file("financial_report.xlsx", Some("VaultPassphrase2026!"))
        .expect("Fetch failed");
    assert_eq!(fetched, b"Confidential company quarterly forecast data");

    let _ = fs::remove_dir_all(&temp_dir);
}
