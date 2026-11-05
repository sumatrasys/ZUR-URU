// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use uru_core::{ArchiveFormat, ExtractionPolicy, UruEngine};

fn create_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("uru_test_{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn test_zip_slip_rejection() {
    let test_dir = create_temp_dir("zip_slip");
    let archive_path = test_dir.join("slip.zip");

    // Construct ZIP with path traversal
    {
        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();

        zip.start_file("../../escaped_secret.txt", opts).unwrap();
        zip.write_all(b"EVIL_PAYLOAD").unwrap();

        zip.start_file("valid_folder/valid_file.txt", opts).unwrap();
        zip.write_all(b"SAFE_DATA").unwrap();

        zip.finish().unwrap();
    }

    let extract_dir = test_dir.join("dest");
    let report =
        UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();

    // Verification: malicious entry was skipped
    assert_eq!(report.files_extracted, 1);
    assert_eq!(report.skipped_hazards.len(), 1);
    assert!(report.skipped_hazards[0].contains("Path traversal"));

    // Verify no file was written outside extract_dir
    assert!(!test_dir.join("escaped_secret.txt").exists());
    assert!(extract_dir.join("valid_folder/valid_file.txt").exists());

    let _ = std::fs::remove_dir_all(&test_dir);
}

#[test]
fn test_absolute_path_rejection() {
    let test_dir = create_temp_dir("absolute_path");
    let archive_path = test_dir.join("abs.zip");

    {
        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();

        zip.start_file("/etc/shadow", opts).unwrap();
        zip.write_all(b"ILLEGAL").unwrap();

        zip.start_file("C:/Windows/calc.exe", opts).unwrap();
        zip.write_all(b"ILLEGAL").unwrap();

        zip.finish().unwrap();
    }

    let extract_dir = test_dir.join("dest");
    let report =
        UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();

    assert_eq!(report.files_extracted, 0);
    assert_eq!(report.skipped_hazards.len(), 2);

    let _ = std::fs::remove_dir_all(&test_dir);
}

#[test]
fn test_alternate_data_stream_rejection() {
    let test_dir = create_temp_dir("ads");
    let archive_path = test_dir.join("ads.zip");

    {
        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();

        zip.start_file("safe.txt:hidden.exe", opts).unwrap();
        zip.write_all(b"MALWARE").unwrap();

        zip.finish().unwrap();
    }

    let extract_dir = test_dir.join("dest");
    let report =
        UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();

    assert_eq!(report.files_extracted, 0);
    assert_eq!(report.skipped_hazards.len(), 1);
    assert!(report.skipped_hazards[0].contains("Alternate data stream"));

    let _ = std::fs::remove_dir_all(&test_dir);
}

#[test]
fn test_windows_reserved_names_rejection() {
    let test_dir = create_temp_dir("windows_reserved");
    let archive_path = test_dir.join("reserved.zip");

    {
        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();

        zip.start_file("CON.txt", opts).unwrap();
        zip.write_all(b"DEVICE").unwrap();

        zip.start_file("aux/payload.dat", opts).unwrap();
        zip.write_all(b"DEVICE").unwrap();

        zip.finish().unwrap();
    }

    let extract_dir = test_dir.join("dest");
    let report =
        UruEngine::extract(&archive_path, &extract_dir, &ExtractionPolicy::default()).unwrap();

    assert_eq!(report.files_extracted, 0);
    assert_eq!(report.skipped_hazards.len(), 2);
    assert!(report.skipped_hazards[0].contains("reserved name"));

    let _ = std::fs::remove_dir_all(&test_dir);
}

#[test]
fn test_zip_bomb_ratio_limit_protection() {
    let test_dir = create_temp_dir("zip_bomb");
    let archive_path = test_dir.join("bomb.zip");

    // Create a file with high compression ratio (e.g. 1 MB of repeated zeros)
    {
        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        zip.start_file("huge_zeros.bin", opts).unwrap();
        let zeros = [0u8; 1024 * 1024]; // 1 MiB zeros compresses to ~1 KiB
        zip.write_all(&zeros).unwrap();

        zip.finish().unwrap();
    }

    let extract_dir = test_dir.join("dest");
    let mut strict_policy = ExtractionPolicy::default();
    strict_policy.max_expansion_ratio = 50.0; // strict ceiling

    let report = UruEngine::extract(&archive_path, &extract_dir, &strict_policy).unwrap();

    // The ratio of ~1000:1 exceeds 50.0 and must be blocked
    assert_eq!(report.files_extracted, 0);
    assert_eq!(report.skipped_hazards.len(), 1);
    assert!(report.skipped_hazards[0].contains("Zip-bomb"));

    let _ = std::fs::remove_dir_all(&test_dir);
}

#[test]
fn test_supply_chain_git_backdoor_detection() {
    let test_dir = create_temp_dir("supply_chain");

    // Initialize temporary git repo
    let repo_dir = test_dir.join("repo");
    std::fs::create_dir_all(&repo_dir).unwrap();

    let run_git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo_dir)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    };

    run_git(&["init"]);
    run_git(&["config", "user.name", "Tester"]);
    run_git(&["config", "user.email", "tester@uru.dev"]);

    std::fs::write(repo_dir.join("main.rs"), b"fn main() {}").unwrap();
    std::fs::write(repo_dir.join("Cargo.toml"), b"[package]\nname = \"pkg\"").unwrap();
    run_git(&["add", "."]);
    run_git(&["commit", "-m", "Initial commit"]);

    // Create release archive containing an extra injected file (simulating CVE-2024-3094 xz backdoor)
    let release_archive = test_dir.join("release-v1.0.0.tar.gz");
    let source_files = vec![repo_dir.join("main.rs"), repo_dir.join("Cargo.toml")];

    // Create authentic base archive
    UruEngine::create(&release_archive, &source_files, ArchiveFormat::TarGz, 6).unwrap();

    // Verify authentic archive against git
    let auth_report = UruEngine::verify_against_git(&release_archive, "HEAD", &repo_dir).unwrap();
    assert!(auth_report.is_authentic);
    assert_eq!(auth_report.injected_files.len(), 0);

    // Now tamper with archive by adding backdoor script
    let backdoor_archive = test_dir.join("backdoored-v1.0.0.tar.gz");
    let backdoor_file = test_dir.join("m4_inject.sh");
    std::fs::write(&backdoor_file, b"#!/bin/sh\n# backdoor injection").unwrap();

    let tampered_sources = vec![
        repo_dir.join("main.rs"),
        repo_dir.join("Cargo.toml"),
        backdoor_file,
    ];
    UruEngine::create(
        &backdoor_archive,
        &tampered_sources,
        ArchiveFormat::TarGz,
        6,
    )
    .unwrap();

    // Audit tampered archive against git
    let audit_report = UruEngine::verify_against_git(&backdoor_archive, "HEAD", &repo_dir).unwrap();
    assert!(!audit_report.is_authentic);
    assert_eq!(audit_report.injected_files.len(), 1);
    assert_eq!(audit_report.injected_files[0], "m4_inject.sh");

    let _ = std::fs::remove_dir_all(&test_dir);
}

#[test]
fn test_keyed_fastcdc_adversarial_boundary_invariance() {
    use zur_core::{FastCdc, KeyedGearTable};

    // Adversarial chosen-plaintext stream attempting to probe fixed boundary masks
    let mut chosen_stream = Vec::with_capacity(512 * 1024);
    let mut state = 0xdeadbeefcafebabeu64;
    for _ in 0..(512 * 1024) {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        chosen_stream.push((state >> 33) as u8);
    }

    let key_alice = [0xAAu8; 32];
    let key_bob = [0xBBu8; 32];
    let key_attacker = [0x00u8; 32];

    let table_alice = KeyedGearTable::from_key(&key_alice);
    let table_bob = KeyedGearTable::from_key(&key_bob);
    let table_attacker = KeyedGearTable::from_key(&key_attacker);

    let chunks_alice: Vec<usize> = FastCdc::with_gear_table(&chosen_stream, table_alice.as_ref())
        .map(|c| c.length)
        .collect();
    let chunks_bob: Vec<usize> = FastCdc::with_gear_table(&chosen_stream, table_bob.as_ref())
        .map(|c| c.length)
        .collect();
    let chunks_attacker: Vec<usize> =
        FastCdc::with_gear_table(&chosen_stream, table_attacker.as_ref())
            .map(|c| c.length)
            .collect();

    // Verify all chunkings cover the full data
    assert_eq!(chunks_alice.iter().sum::<usize>(), chosen_stream.len());
    assert_eq!(chunks_bob.iter().sum::<usize>(), chosen_stream.len());
    assert_eq!(chunks_attacker.iter().sum::<usize>(), chosen_stream.len());

    // Verify cross-key unpredictability: attacker cannot predict Alice's or Bob's cut points
    assert_ne!(
        chunks_alice, chunks_bob,
        "Different vaults must have decorrelated boundaries"
    );
    assert_ne!(
        chunks_alice, chunks_attacker,
        "Attacker key cannot predict authentic vault boundaries"
    );
    assert_ne!(
        chunks_bob, chunks_attacker,
        "Attacker key cannot predict authentic vault boundaries"
    );
}
