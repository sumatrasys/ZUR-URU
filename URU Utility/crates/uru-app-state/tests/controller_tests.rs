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
    fs::write(img_dir.join("icon.png"), vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]).unwrap();

    let archive_path = PathBuf::from("/tmp/gui_controller_test.zur");
    let _ = fs::remove_file(&archive_path);

    let controller = AppController::new();

    // 2. Test Hardware Telemetry Engine
    let hw = controller.get_hardware_status();
    println!("[✓] Hardware Telemetry: SIMD={}, RAM_Gov={}, Cores={}, Total_RAM={:.1}GB",
             hw.simd_badge, hw.ram_governor_badge, hw.cpu_cores, hw.total_ram_gb);
    assert!(!hw.simd_badge.is_empty());
    assert_eq!(hw.ram_governor_badge, "RAM GOVERNOR: ACTIVE");
    assert!(hw.cpu_cores >= 1);

    // 3. Test Archive Creation
    println!("[*] Testing Archive Creation via Controller...");
    controller.create_archive(
        &archive_path,
        &[test_dir.clone()],
        "zur",
        6,
        None,
        5,
    ).expect("Creation failed");
    assert!(archive_path.exists());

    // 4. Test Archive Opening & Metadata
    println!("[*] Testing Archive Open...");
    controller.open_archive(&archive_path).expect("Open failed");
    assert_eq!(controller.get_current_archive_path().unwrap(), archive_path.to_string_lossy());

    let (count, uncomp, comp, ratio) = controller.get_status_summary();
    println!("[✓] Archive Summary: {} items, Uncomp={}, Comp={}, Ratio={}", count, uncomp, comp, ratio);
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
        println!("    Tree node: depth={} name='{}' path='{}'", node.depth, node.name, node.path);
    }
    assert!(tree.len() >= 3);
    assert_eq!(tree[0].name, "Archive Root");
    assert_eq!(tree[0].depth, 0);

    // 7. Test Search / Filter Query
    println!("[*] Testing Live Filter Search...");
    controller.set_search_query("report");
    let filtered = controller.get_entries_in_current_dir();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].name, "uru_controller_test_data/documents/report.csv");
    controller.set_search_query(""); // Clear search

    // 8. Test Archive Integrity Verification
    println!("[*] Testing Archive Integrity Check...");
    let test_report = controller.test_archive(None).expect("Integrity test failed");
    println!("[✓] Test report: {}", test_report);
    assert!(test_report.contains("OK (100% Verified)"));

    // 9. Test Hardware Benchmark Engine
    println!("[*] Testing Benchmark Engine...");
    let bench = controller.run_benchmark();
    println!("[✓] Benchmark: {:.1} MB/s in {} ms, Score = {} pts", bench.throughput_mb_s, bench.duration_ms, bench.score);
    assert!(bench.throughput_mb_s > 0.0);
    assert!(bench.score > 0);

    // 10. Test Safe Extraction
    println!("[*] Testing Archive Extraction...");
    let extract_dest = PathBuf::from("/tmp/gui_extract_dest");
    let _ = fs::remove_dir_all(&extract_dest);
    fs::create_dir_all(&extract_dest).unwrap();

    controller.extract_all(&extract_dest, None).expect("Extraction failed");
    let extracted_readme = extract_dest.join("uru_controller_test_data/documents/readme.txt");
    assert!(extracted_readme.exists());
    assert_eq!(fs::read_to_string(extracted_readme).unwrap(), "Universal Archiver Test");
    println!("[✓] Extraction verified byte-for-byte.");

    // Cleanup
    let _ = fs::remove_dir_all(&test_dir);
    let _ = fs::remove_file(&archive_path);
    let _ = fs::remove_dir_all(&extract_dest);

    println!("\n⭐ [SUCCESS] ALL 10 GUI COMPONENTS & CONTROLLER SUBSYSTEMS PASSED 100%!");
}

