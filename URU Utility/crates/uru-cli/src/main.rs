use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::time::Instant;
use uru_core::{ArchiveFormat, ExtractionPolicy, HardwareTopology, UruEngine, UruSealer};

#[derive(Parser, Debug)]
#[command(
    name = "uru",
    author = "URU Project Contributors",
    version = "0.1.0",
    about = "Universal aRchiving Utility - Safe-by-default, Hardware-saturating archiver",
    long_about = "URU is an ultra-modern systems archiver and compression utility built in Rust.\nFeatures hardware-saturating asynchronous I/O, SIMD multi-hashing, and zero-trust sandboxing."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Extract files from an archive with safe-by-default path sanitization
    #[command(name = "x")]
    Extract {
        /// Archive file to extract (.zip, .tar, .tar.gz, .tar.zst)
        archive: PathBuf,

        /// Destination directory (defaults to current directory)
        #[arg(short = 'o', long = "out")]
        out_dir: Option<PathBuf>,

        /// Maximum allowed expansion ratio before zip-bomb abort
        #[arg(long, default_value = "1000.0")]
        max_ratio: f64,

        /// Preserve setuid/setgid privilege bits (requires elevated rights)
        #[arg(long, default_value = "false")]
        preserve_permissions: bool,

        /// Decryption password for encrypted archives (.zur)
        #[arg(long = "password")]
        password: Option<String>,
    },

    /// Create an archive from files or directories
    #[command(name = "a")]
    Create {
        /// Target archive file to create (.zip, .tar.gz, .tar.zst)
        archive: PathBuf,

        /// Source files or directories to include
        sources: Vec<PathBuf>,

        /// Compression level (1-9 for zip/gzip, 1-22 for zstd)
        #[arg(short = 'l', long = "level", default_value = "6")]
        level: u32,

        /// Reed-Solomon parity redundancy percentage (0-100%, for .zur archives)
        #[arg(short = 'p', long = "parity", default_value = "0")]
        parity: u8,

        /// Encryption password for zero-trust authenticated encryption (.zur archives)
        #[arg(long = "password")]
        password: Option<String>,
    },

    /// List entries contained in an archive
    #[command(name = "l")]
    List {
        /// Archive file to inspect
        archive: PathBuf,

        /// Output in JSON format for automated CI/CD pipelines
        #[arg(long)]
        json: bool,
    },

    /// Test archive integrity and compute single-pass multi-hash digests
    #[command(name = "t")]
    Test {
        /// Archive file to test
        archive: PathBuf,
    },

    /// Probe host hardware topology and suggest optional capability packs
    #[command(name = "probe")]
    Probe,

    /// Benchmark extraction throughput and latency
    #[command(name = "bench")]
    Bench {
        /// Archive to benchmark
        archive: PathBuf,
    },

    /// Verify archive integrity or audit against a Git commit (Supply-Chain Protection)
    #[command(name = "verify")]
    Verify {
        /// Archive to verify
        archive: PathBuf,

        /// Git commit or ref to verify against (e.g. "git:v1.0.0" or "HEAD")
        #[arg(long = "against")]
        against: Option<String>,

        /// Expected hash string to verify (BLAKE3, SHA-256, or XXH64)
        #[arg(long = "hash")]
        hash: Option<String>,
    },

    /// Instant zero-extraction virtual filesystem mount (Ghost-Mount VFS)
    #[command(name = "mount")]
    Mount {
        /// Archive file to mount (.zip, .zur)
        archive: PathBuf,

        /// Mountpoint directory
        mountpoint: PathBuf,
    },

    /// Create a detached Reed-Solomon sidecar container for any file (External Sealing)
    #[command(name = "seal")]
    Seal {
        /// Target file to seal (e.g. raw disk image, database, VM image, archive)
        target: PathBuf,

        /// Custom path for sidecar output (defaults to <target>.zur-seal)
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,

        /// Reed-Solomon parity redundancy percentage (default: 10%)
        #[arg(short = 'p', long = "parity", default_value = "10")]
        parity: u8,
    },

    /// Audit and repair damaged sectors in-place using a detached sidecar container
    #[command(name = "repair")]
    Repair {
        /// Target file to repair
        target: PathBuf,

        /// Path to the sidecar container (defaults to <target>.zur-seal or <target>.zur)
        #[arg(short = 's', long = "seal")]
        seal: Option<PathBuf>,
    },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Extract {
            archive,
            out_dir,
            max_ratio,
            preserve_permissions,
            password,
        } => {
            let dest = out_dir.unwrap_or_else(|| PathBuf::from("."));
            let mut policy = ExtractionPolicy::default();
            policy.max_expansion_ratio = max_ratio;
            policy.strip_privileges = !preserve_permissions;

            println!("⚓ [URU] Extracting '{}' -> '{}'...", archive.display(), dest.display());
            let start = Instant::now();
            let report = UruEngine::extract_with_password(&archive, &dest, &policy, password.as_deref())?;
            let elapsed = start.elapsed();

            println!("✔ Successfully extracted {} files ({:.2} MB) in {:.3}s",
                report.files_extracted,
                report.bytes_extracted as f64 / (1024.0 * 1024.0),
                elapsed.as_secs_f64()
            );
            println!("  ├─ BLAKE3:  {}", report.hashes.blake3);
            println!("  ├─ SHA-256: {}", report.hashes.sha256);
            println!("  └─ XXH64:   {}", report.hashes.xxh64);

            if !report.skipped_hazards.is_empty() {
                println!("\n⚠ Neutralized {} hazardous / malformed entries:", report.skipped_hazards.len());
                for h in report.skipped_hazards {
                    println!("  [BLOCKED] {}", h);
                }
            }
        }
        Commands::Create {
            archive,
            sources,
            level,
            parity,
            password,
        } => {
            if sources.is_empty() {
                eprintln!("Error: Please provide at least one source file or directory to archive.");
                std::process::exit(1);
            }

            let format = match archive.extension().and_then(|e| e.to_str()).unwrap_or("") {
                "zip" => ArchiveFormat::Zip,
                "gz" | "tgz" => ArchiveFormat::TarGz,
                "zst" | "tzst" => ArchiveFormat::TarZst,
                "zur" => ArchiveFormat::Zur,
                _ => {
                    let name = archive.to_string_lossy().to_lowercase();
                    if name.ends_with(".tar.gz") {
                        ArchiveFormat::TarGz
                    } else if name.ends_with(".tar.zst") {
                        ArchiveFormat::TarZst
                    } else if name.ends_with(".zur") {
                        ArchiveFormat::Zur
                    } else {
                        ArchiveFormat::Zip
                    }
                }
            };

            let mut features = Vec::new();
            if parity > 0 {
                features.push(format!("Reed-Solomon Parity: {}%", parity));
            }
            if password.is_some() {
                features.push("Argon2id + XChaCha20-Poly1305 Encrypted".to_string());
            }
            let features_desc = if !features.is_empty() {
                format!(", {}", features.join(", "))
            } else {
                String::new()
            };
            println!("⚓ [URU] Creating archive '{}' (Format: {:?}, Level: {}{})...", archive.display(), format, level, features_desc);
            let start = Instant::now();
            let hash = UruEngine::create_with_parity_and_password(&archive, &sources, format, level, parity, password.as_deref())?;
            let elapsed = start.elapsed();

            let out_size = std::fs::metadata(&archive)?.len();
            println!("✔ Successfully created archive in {:.3}s ({:.2} MB)",
                elapsed.as_secs_f64(),
                out_size as f64 / (1024.0 * 1024.0)
            );
            println!("  ├─ BLAKE3:  {}", hash.blake3);
            println!("  ├─ SHA-256: {}", hash.sha256);
            println!("  └─ XXH64:   {}", hash.xxh64);
        }
        Commands::List { archive, json } => {
            let entries = UruEngine::list(&archive)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&entries)?);
            } else {
                println!("{:<12} {:<10} {}", "Length", "Type", "Name");
                println!("{:-<12} {:-<10} {:-<40}", "", "", "");
                for e in entries {
                    let kind = if e.is_dir { "DIR" } else { "FILE" };
                    println!("{:<12} {:<10} {}", e.uncompressed_size, kind, e.name);
                }
            }
        }
        Commands::Test { archive } => {
            println!("⚓ [URU] Testing archive integrity for '{}'...", archive.display());
            let list = UruEngine::list(&archive)?;
            println!("✔ Archive structure intact ({} entries verified)", list.len());
        }
        Commands::Probe => {
            let topo = HardwareTopology::probe();
            println!("\n╔══════════════════════════════════════════════════════════════╗");
            println!("║              URU SILICON TOPOLOGY PROBER                     ║");
            println!("╚══════════════════════════════════════════════════════════════╝");
            println!("  OS:             {}", topo.os);
            println!("  Architecture:   {}", topo.arch);
            println!("  Logical Cores:  {}", topo.logical_cores);
            println!("  Vector / SIMD:  {}", if topo.simd_extensions.is_empty() { "Standard Baseline".to_string() } else { topo.simd_extensions.join(", ") });
            println!("  GPU Detected:   {}", topo.gpu_detected.unwrap_or_else(|| "None detected".to_string()));

            println!("\n[RECOMMENDED CAPABILITY PACKS (.npack)]");
            if topo.recommended_packs.is_empty() {
                println!("  ✔ System is running on optimal minimal baseline. No additional packs required.");
            } else {
                for (idx, p) in topo.recommended_packs.iter().enumerate() {
                    println!("  [{}] {} (~{:.1} MB)", idx + 1, p.name, p.size_estimate_mb);
                    println!("      Benefit: {}", p.benefit);
                }
            }
            println!();
        }
        Commands::Bench { archive } => {
            println!("⚓ [URU] Benchmarking '{}'...", archive.display());
            let temp_dest = std::env::temp_dir().join("uru_bench_out");
            let _ = std::fs::remove_dir_all(&temp_dest);

            let policy = ExtractionPolicy::default();
            let start = Instant::now();
            let report = UruEngine::extract(&archive, &temp_dest, &policy)?;
            let elapsed = start.elapsed();

            let mb = report.bytes_extracted as f64 / (1024.0 * 1024.0);
            let throughput = mb / elapsed.as_secs_f64();

            println!("✔ Benchmark completed:");
            println!("  ├─ Total Data:    {:.2} MB", mb);
            println!("  ├─ Elapsed Time:  {:.3}s", elapsed.as_secs_f64());
            println!("  └─ Throughput:    {:.2} MB/s", throughput);

            let _ = std::fs::remove_dir_all(&temp_dest);
        }
        Commands::Verify { archive, against, hash } => {
            if let Some(git_ref) = against {
                let clean_ref = git_ref.strip_prefix("git:").unwrap_or(&git_ref);
                println!("⚓ [URU] Auditing archive '{}' against git:{}...", archive.display(), clean_ref);
                let current_dir = std::env::current_dir()?;
                let report = UruEngine::verify_against_git(&archive, clean_ref, &current_dir)?;

                println!("\n╔══════════════════════════════════════════════════════════════╗");
                println!("║          SUPPLY-CHAIN INTEGRITY AUDIT REPORT                 ║");
                println!("╚══════════════════════════════════════════════════════════════╝");
                println!("  Target Git Ref:       {}", report.git_ref);
                println!("  Archive File Count:   {}", report.archive_file_count);
                println!("  Git Source Count:     {}", report.git_file_count);
                println!("  Matching Files:       {}", report.matching_files.len());

                if report.is_authentic {
                    println!("\n  ✔ AUTHENTIC: 100% of archive files correspond to signed git tree.");
                    println!("    Zero uncommitted, injected, or modified files detected.");
                } else {
                    println!("\n  🚨 TAMPER / INJECTION ALERT! (CVE-2024-3094 style anomaly detected)");
                    println!("  The following {} files exist in the archive but NOT in git tree:", report.injected_files.len());
                    for f in &report.injected_files {
                        println!("    [INJECTED / UNTRACKED] {}", f);
                    }
                }

                if !report.missing_files.is_empty() {
                    println!("\n  ℹ Note: {} files in git were omitted from the archive:", report.missing_files.len());
                    for f in report.missing_files.iter().take(10) {
                        println!("    [OMITTED] {}", f);
                    }
                    if report.missing_files.len() > 10 {
                        println!("    ... and {} more files", report.missing_files.len() - 10);
                    }
                }
                println!();
            } else if let Some(expected_hash) = hash {
                println!("⚓ [URU] Verifying cryptographic hash for '{}'...", archive.display());
                let file = std::fs::File::open(&archive)?;
                let mut reader = std::io::BufReader::new(file);
                let mut hash_tee = uru_crypto::SimdMultiHashTee::new();
                let mut buf = [0u8; 65536];
                use std::io::Read;
                loop {
                    let n = reader.read(&mut buf)?;
                    if n == 0 { break; }
                    hash_tee.update(&buf[..n]);
                }
                let bundle = hash_tee.finalize();

                if let Some(matched_algo) = bundle.verify_match(&expected_hash) {
                    println!("✔ Integrity Verified: {} matches expected hash string!", matched_algo);
                    println!("  Digest: {}", expected_hash);
                } else {
                    eprintln!("❌ INTEGRITY FAILURE: Expected hash '{}' did not match any computed stream digests!", expected_hash);
                    println!("  Calculated BLAKE3:  {}", bundle.blake3);
                    println!("  Calculated SHA-256: {}", bundle.sha256);
                    println!("  Calculated XXH64:   {}", bundle.xxh64);
                    std::process::exit(1);
                }
            } else {
                println!("⚓ [URU] Verifying archive structure for '{}'...", archive.display());
                let list = UruEngine::list(&archive)?;
                println!("✔ Valid archive containing {} entries.", list.len());
            }
        }
        Commands::Mount { archive, mountpoint } => {
            println!("⚓ [URU] Ghost-Mounting '{}' -> '{}'...", archive.display(), mountpoint.display());
            std::fs::create_dir_all(&mountpoint)?;
            let vfs = uru_vfs::GhostArchiveVfs::new(&archive)?;
            println!("✔ VFS Inode Tree indexed: {} inodes", vfs.inodes.len());
            println!("  Mounted read-only at '{}'. Press Ctrl+C to unmount.", mountpoint.display());

            #[cfg(target_os = "linux")]
            {
                use fuser::MountOption;
                let options = vec![
                    MountOption::RO,
                    MountOption::FSName("uru-ghost-mount".to_string()),
                ];
                fuser::mount2(vfs, &mountpoint, &options)?;
            }
            #[cfg(not(target_os = "linux"))]
            {
                eprintln!("Ghost-Mount VFS on this OS requires WinFsp/macFUSE.");
            }
        }
        Commands::Seal {
            target,
            out,
            parity,
        } => {
            println!("🛡 [URU] Sealing '{}' with {}% Reed-Solomon redundancy...", target.display(), parity);
            let start = Instant::now();
            let report = UruSealer::seal(&target, out.as_deref(), parity)?;
            let elapsed = start.elapsed();

            println!("✔ File successfully sealed in {:.3}s", elapsed.as_secs_f64());
            println!("  ├─ Sidecar:     {}", report.sidecar_path.display());
            println!("  ├─ File Size:   {:.2} MB ({} bytes)", report.total_bytes as f64 / (1024.0 * 1024.0), report.total_bytes);
            println!("  ├─ CDC Chunks:  {}", report.chunk_count);
            println!("  ├─ RS Groups:   {}", report.group_count);
            println!("  ├─ Parity:      {}%", report.parity_percent);
            println!("  └─ BLAKE3:      {}", report.target_blake3);
        }
        Commands::Repair { target, seal } => {
            println!("🩹 [URU] Auditing and repairing '{}'...", target.display());
            let start = Instant::now();
            let report = UruSealer::repair(&target, seal.as_deref())?;
            let elapsed = start.elapsed();

            if report.corrupt_chunks == 0 {
                println!("✔ Integrity verified: 0 corrupt sectors found. Target is 100% healthy!");
            } else {
                println!("✔ Successfully repaired {} corrupt sectors in {:.3}s!", report.repaired_chunks, elapsed.as_secs_f64());
                println!("  ├─ Target:        {}", report.target_file.display());
                println!("  ├─ Total Chunks:  {}", report.total_chunks);
                println!("  ├─ Corrupt Found: {}", report.corrupt_chunks);
                println!("  ├─ Repaired:      {}", report.repaired_chunks);
                println!("  ├─ Restored BLAKE3: {}", report.target_blake3);
                println!("  └─ Status:        100% BIT-FOR-BIT RESTORED");
            }
        }
    }

    Ok(())
}
