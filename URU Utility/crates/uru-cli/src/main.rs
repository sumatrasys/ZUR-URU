// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use clap::{Parser, Subcommand};
use std::io::Read;
use std::path::PathBuf;
use std::time::Instant;
use uru_core::{
    ArchiveFormat, ExtractionPolicy, HardwareTopology, UruEngine, UruSealer, WorkloadProfile,
};

use uru_core::cockpit::{self, calculate_shannon_entropy, render_entropy_blocks};

mod view;
mod easter_eggs;

#[derive(Parser, Debug)]
#[command(
    name = "uru",
    author = "Saleesh (Project Architect, https://github.com/saleesh4u) • Sumatra Singularity (Project Contact, https://github.com/sumatrasys)",
    version = env!("CARGO_PKG_VERSION"),
    long_version = concat!(env!("CARGO_PKG_VERSION"), " (Public Beta — Please retain original files during pre-1.0 evaluation)"),
    about = "Universal aRchiving Utility\nBrought to you by Sumatra Singularity (https://github.com/sumatrasys)",
    long_about = "Universal aRchiving Utility (URU) is an ultra-modern systems utility built in Rust.\nFeatures hardware-saturating asynchronous I/O, SIMD multi-hashing, and zero-trust sandboxing.\n\nProject Architect: Saleesh (https://github.com/saleesh4u)\nProject Contact & Organization: Sumatra Singularity (https://github.com/sumatrasys)\nTarget Repository: https://github.com/sumatrasys/ZUR-URU\n\n⚠️ Pre-1.0 Public Beta Notice: Container formats and features are in active evaluation. Maintain independent copies of critical data.\n\nSupport Open-Source Development: https://github.com/sponsors/saleesh4u",
    after_help = "ORGANIZATION & ARCHITECTURE:\n  Project Architect: Saleesh (https://github.com/saleesh4u)\n  Project Contact & Organization: Sumatra Singularity (https://github.com/sumatrasys)\n  Target Repository: https://github.com/sumatrasys/ZUR-URU\n\nSUPPORT & DONATIONS:\n  URU (Universal aRchiving Utility) is free and open-source software built for high-performance systems.\n  If URU saves you time, hardware bandwidth, or storage, please support ongoing development:\n  👉 https://github.com/sponsors/saleesh4u\n\n  Run 'uru donate' to open the donation page directly."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Extract files from an archive with safe-by-default path sanitization
    #[command(name = "x", alias = "extract")]
    Extract {
        /// Archive file to extract (.zip, .tar, .tar.gz, .tar.zst, .zur)
        archive: PathBuf,

        /// Specific file(s) or entry path(s) to extract (extracts entire archive if omitted)
        #[arg(value_name = "FILES")]
        files: Vec<String>,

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

        /// Dynamic memory governor ceiling (e.g. 512MB, 4GB, 2GiB)
        #[arg(long = "max-memory")]
        max_memory: Option<String>,

        /// Enable Direct I/O (O_DIRECT) bypassing OS page cache for large extractions
        #[arg(long = "direct-io", default_value = "false")]
        direct_io: bool,

        /// Require cryptographic Ed25519 signature verification before extracting
        #[arg(long = "require-signature", default_value = "false")]
        require_signature: bool,

        /// Disarm macros and active scripts in extracted documents (Content Disarm & Reconstruction)
        #[arg(long = "sanitize", default_value = "false")]
        sanitize: bool,
    },

    /// Create an archive from files or directories
    #[command(name = "a", alias = "create", alias = "add")]
    Create {
        /// Target archive file to create (.zip, .tar.gz, .tar.zst, .zur)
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

        /// Dynamic memory governor ceiling (e.g. 512MB, 4GB, 2GiB)
        #[arg(long = "max-memory")]
        max_memory: Option<String>,

        /// Enable Direct I/O (O_DIRECT) bypassing OS page cache for large writes
        #[arg(long = "direct-io", default_value = "false")]
        direct_io: bool,

        /// Path to 32-byte Ed25519 private key file to cryptographically sign .zur archive
        #[arg(long = "sign-key")]
        sign_key: Option<PathBuf>,

        /// Asymmetric workload profile: fast (NVMe saturating), balanced (default), ultra-dense (cold storage)
        #[arg(long = "profile", default_value = "balanced")]
        profile: String,

        /// Alias for --profile ultra-dense (cold archival context mixing)
        #[arg(long = "ultra-dense", default_value = "false")]
        ultra_dense: bool,

        /// Explicit solid compression macro-block size (e.g. 64K, 256K, 1M, 4M, 16M, 64M)
        #[arg(long = "block-size", alias = "solid-block-size")]
        block_size: Option<String>,

        /// Target average FastCDC chunk size for content deduplication (e.g. 4K, 8K, 16K, 32K, 64K, 128K, 256K, 1M)
        #[arg(long = "chunk-size", alias = "cdc-chunk-size")]
        chunk_size: Option<String>,

        /// FastCDC chunking profile: standard (1), vector / simd (2), or jumping (3)
        #[arg(long = "cdc", alias = "cdc-profile")]
        cdc: Option<String>,

        /// File sorting order before chunking: simhash (default), natural (path), or ext (extension)
        #[arg(long = "sort-order", alias = "sort")]
        sort_order: Option<String>,

        /// Enforce reproducible byte-deterministic archive generation (zeroes timestamps and random seeds)
        #[arg(long = "deterministic", default_value = "false")]
        deterministic: bool,

        /// Generate a Self-Extracting POSIX Executable (SFX) that runs on clean machines without URU
        #[arg(long = "sfx", default_value = "false")]
        sfx: bool,

        /// Enable Post-Quantum Cryptographic Envelope (NIST FIPS 203 ML-KEM-768 + X25519)
        #[arg(long = "pq", alias = "post-quantum", default_value = "false")]
        post_quantum: bool,

        /// Dynamic brand/application identifier for the container (e.g. "myco.assets")
        #[arg(long = "brand")]
        brand: Option<String>,

        /// Preferred file extension for custom branded container (e.g. "gpk", "3zp")
        #[arg(long = "ext")]
        ext: Option<String>,

        /// Custom MIME type for branded container
        #[arg(long = "mime")]
        mime: Option<String>,

        /// Custom container metadata key-value pair (format: KEY=VALUE)
        #[arg(long = "meta", value_parser = parse_key_val)]
        meta: Vec<(String, String)>,

        /// Pre-flight security scan: intercept and reject accidental inclusion of private keys or cloud credentials
        #[arg(long = "check-secrets", default_value = "false")]
        check_secrets: bool,

        /// Intelligent semantic cruft pruning: omit virtual environments, build caches, and OS residue
        #[arg(long = "clean", default_value = "false")]
        clean: bool,

        /// Automatically approve semantic cruft pruning without interactive confirmation
        #[arg(short = 'y', long = "yes", default_value = "false")]
        yes: bool,

        /// Middle-Out compression mode (Pied Piper certified)
        #[arg(long = "middle-out", hide = true, default_value = "false")]
        middle_out: bool,

        /// Middle-Out Gilfoyle engineering log commentary
        #[arg(long = "gilfoyle", hide = true, default_value = "false")]
        gilfoyle: bool,

        /// Middle-Out Erlich Bachman philosophical monologue
        #[arg(long = "erlich", hide = true, default_value = "false")]
        erlich: bool,
    },

    /// Data Loss Prevention (DLP): scan directory or file for leaked credentials, tokens, or private keys
    #[command(name = "dlp")]
    Dlp {
        /// Target file or directory to inspect for credentials
        target: PathBuf,

        /// Automatically redact discovered credentials into safe placeholder tokens
        #[arg(long = "redact", default_value = "false")]
        redact: bool,
    },

    /// List entries contained in an archive
    #[command(name = "l", alias = "list")]
    List {
        /// Archive file to inspect
        archive: PathBuf,

        /// Output in JSON format for automated CI/CD pipelines
        #[arg(long)]
        json: bool,
    },

    /// Test archive integrity and compute single-pass multi-hash digests
    #[command(name = "t", alias = "test")]
    Test {
        /// Archive file to test
        archive: PathBuf,
    },

    /// Proactively scrub archive storage against bit-rot and heal corrupted blocks using Reed-Solomon parity
    #[command(name = "scrub")]
    Scrub {
        /// ZUR archive to scrub
        archive: PathBuf,

        /// Proactively heal detected bit-rot by writing recovered blocks back to disk
        #[arg(long = "repair", default_value = "false")]
        repair: bool,

        /// Decryption password for encrypted archives (.zur)
        #[arg(long = "password")]
        password: Option<String>,

        /// Output diagnostic report in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Probe host hardware topology, RAM, and suggest capability packs
    #[command(name = "probe")]
    Probe,

    /// Benchmark extraction throughput and latency
    #[command(name = "bench")]
    Bench {
        /// Archive to benchmark
        archive: PathBuf,

        /// Custom directory for benchmark extraction (default: OS temp directory)
        #[arg(long = "bench-dir")]
        bench_dir: Option<PathBuf>,
    },

    /// Verify archive integrity, audit against Git tree, or verify cryptographic signatures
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

        /// Verify embedded Ed25519 cryptographic signature (.zur)
        #[arg(long = "signature", default_value = "false")]
        signature: bool,

        /// Expected author Ed25519 public key in hexadecimal (64 hex characters)
        #[arg(long = "pubkey")]
        pubkey: Option<String>,
    },

    /// Generate an authentic Ed25519 keypair for archive signing and release attestation
    #[command(name = "keygen")]
    Keygen {
        /// Output file path to store the 32-byte private key seed (defaults to stdout)
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
    },

    /// Instant zero-extraction virtual filesystem mount (Linux FUSE only)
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

        /// Verify embedded or sidecar LtHash16_1024 homomorphic seal
        #[arg(long = "verify", default_value = "false")]
        verify: bool,
    },

    /// Salvage stream recovery: rescue files from truncated, severed, or damaged .zur archives
    #[command(name = "salvage")]
    Salvage {
        /// Damaged or truncated .zur archive to salvage
        archive: PathBuf,

        /// Destination directory for recovered files (defaults to current directory)
        #[arg(short = 'o', long = "out")]
        out_dir: Option<PathBuf>,
    },

    /// Searchable Symmetric Encryption (Blind Index): query encrypted archives in constant time without disclosing plaintext
    #[command(name = "search-blind", alias = "blind-search")]
    SearchBlind {
        /// Encrypted .zur archive to query
        archive: PathBuf,

        /// Query keyword or token (e.g. file name, directory, extension, tag)
        keyword: String,

        /// Container password (if client has decryption authorization)
        #[arg(long = "password")]
        password: Option<String>,

        /// 32-byte hexadecimal search trapdoor key (for delegated untrusted queries without master password)
        #[arg(long = "search-key")]
        search_key: Option<String>,
    },

    /// Generate and inspect Cryptographic Bill of Materials (CBOM) per NIST SP 800-218
    #[command(name = "cbom")]
    Cbom {
        /// .zur archive to inspect
        archive: PathBuf,
    },

    /// Inspect remote cloud archive metadata (S3, GCS, Azure, HTTPS) without full container download
    #[command(name = "cloud-inspect", alias = "inspect-cloud")]
    CloudInspect {
        /// Remote cloud container URL (s3://bucket/key, gs://bucket/key, az://acc/cont/blob, https://...)
        url: String,
    },

    /// List directory hierarchy and files from a remote cloud container via HTTP Range requests
    #[command(name = "cloud-ls", alias = "ls-cloud")]
    CloudLs {
        /// Remote cloud container URL
        url: String,
    },

    /// Extract a single file directly from a remote cloud container via HTTP Range streaming
    #[command(name = "cloud-cat", alias = "cat-cloud")]
    CloudCat {
        /// Remote cloud container URL
        url: String,

        /// Path of the file inside the remote archive
        path: String,

        /// Optional decryption password
        #[arg(long = "password")]
        password: Option<String>,

        /// Output destination file (defaults to stdout if omitted)
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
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

    /// Display real-time telemetry, silicon allocation matrix, and zoomable byte-entropy heatmap
    #[command(name = "cockpit")]
    Cockpit {
        /// Archive or file to inspect in telemetry cockpit
        archive: Option<PathBuf>,

        /// Launch browser-based interactive Cockpit GUI dashboard
        #[arg(long = "gui", short = 'g', default_value = "false")]
        gui: bool,

        /// Port for the interactive Cockpit GUI server (default: 8080)
        #[arg(long = "port", default_value = "8080")]
        port: u16,
    },

    /// Discover near-duplicate files using Locality-Sensitive Hashing (LSH / SimHash)
    #[command(name = "near-dupes")]
    NearDupes {
        /// Target directory to inspect for near-duplicate files
        target: PathBuf,

        /// Minimum similarity percentage threshold (0 to 100, default: 75%)
        #[arg(short = 't', long = "threshold", default_value = "75")]
        threshold: f64,
    },

    /// Zero-residue uninstaller: rollback binaries, dynamic packs, and shell integrations
    #[command(name = "uninstall")]
    Uninstall {
        /// Purge all traces including configuration files and caches
        #[arg(long, default_value = "false")]
        purge: bool,

        /// Path to custom install-manifest.json
        #[arg(long)]
        manifest: Option<PathBuf>,
    },

    /// Hardware accelerator & capability plugin management, packaging, and validation
    #[command(name = "plugin")]
    Plugin {
        #[command(subcommand)]
        subcommand: PluginCommands,
    },

    /// Support and sponsor the open-source developments of URU (https://github.com/sponsors/saleesh4u)
    #[command(name = "donate", alias = "sponsor")]
    Donate,

    /// PRONOM technical registry format identification and anti-cloaking security analysis
    #[command(name = "identify")]
    Identify {
        /// File to identify
        file: PathBuf,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Digital preservation health audit, format obsolescence scoring, and regulatory compliance scan
    #[command(name = "audit")]
    Audit {
        /// Archive to audit
        archive: PathBuf,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Forensic carving: recover recognized files from corrupt archives using PRONOM signatures
    #[command(name = "carve")]
    Carve {
        /// Damaged archive or raw image
        archive: PathBuf,

        /// Destination directory for salvaged files
        #[arg(short = 'o', long = "out")]
        out_dir: PathBuf,
    },

    /// Semantic diff and delta analysis between two archives
    #[command(name = "diff")]
    Diff {
        /// Primary / baseline archive (Archive A)
        archive_a: PathBuf,

        /// Modified / newer archive (Archive B)
        archive_b: PathBuf,

        /// Emit exportable FastCDC binary delta patch (.urpatch)
        #[arg(long = "emit-patch", short = 'p')]
        emit_patch: Option<PathBuf>,

        /// Output in JSON format
        #[arg(long)]
        json: bool,
    },

    /// Apply an incremental binary delta patch (.urpatch) to a base archive to reconstruct target
    #[command(name = "patch")]
    Patch {
        /// Base archive
        base: PathBuf,

        /// Incremental delta patch file (.urpatch)
        patch: PathBuf,

        /// Target reconstructed archive output path
        #[arg(short = 'o', long = "out")]
        out: PathBuf,
    },

    /// Convert an existing archive (.zur or .zip) into a standalone self-extracting executable (SFX)
    #[command(name = "sfx")]
    Sfx {
        /// Archive to convert (.zur or .zip)
        archive: PathBuf,

        /// Output SFX executable path (defaults to <archive>.exe)
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
    },

    /// Intelligent storage triage and "Compress & Evict" engine for reclaiming disk bloat
    #[command(name = "sweep")]
    Sweep {
        /// Target directory to inspect for space hogs (defaults to current directory)
        #[arg(default_value = ".")]
        target: PathBuf,

        /// Number of top largest candidate directories to display (default: 10)
        #[arg(short = 'n', long = "top", default_value = "10")]
        top: usize,

        /// Minimum directory size in megabytes to consider (default: 10 MB)
        #[arg(short = 'm', long = "min-size", default_value = "10")]
        min_size_mb: u64,

        /// Filter folders not modified within the last N days
        #[arg(long = "older-than")]
        older_than_days: Option<u64>,

        /// Automatically compress and evict the top recommended space hogs into .zur archives
        #[arg(long = "evict", default_value = "false")]
        evict: bool,

        /// Specific directory path to evict directly
        #[arg(long = "target-dir")]
        target_dir: Option<PathBuf>,

        /// Restore an evicted directory from its stub (.uru-evicted.json) or archive (.zur)
        #[arg(long = "restore")]
        restore: Option<PathBuf>,

        /// Custom destination path when restoring
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,

        /// Dry run: simulate eviction without modifying or deleting files
        #[arg(long = "dry-run", default_value = "false")]
        dry_run: bool,

        /// Output triage report in JSON format
        #[arg(long = "json", default_value = "false")]
        json: bool,
    },

    /// Content Disarm & Reconstruction (CDR): strip VBA macros, ActiveX, and active scripts from documents
    #[command(name = "cdr")]
    Cdr {
        /// Document file or directory to disinfect (.docx, .xlsx, .pptx, .pdf, .svg)
        target: PathBuf,

        /// Output file or destination directory
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,

        /// Disinfect documents in-place
        #[arg(long = "in-place", default_value = "false")]
        in_place: bool,
    },

    /// Universal In-Terminal QuickLook: preview images and syntax-highlighted code inside archives
    #[command(name = "view", alias = "peek")]
    View {
        /// Archive or file to inspect (.zur, .zip, .png, .bmp, .rs, .py, etc.)
        target: PathBuf,

        /// Path to specific entry inside the archive (optional)
        entry: Option<String>,

        /// Maximum lines to display for text and source code files (default: 100)
        #[arg(short = 'n', long = "lines", default_value = "100")]
        lines: usize,

        /// View all lines without truncating
        #[arg(long = "all", default_value = "false")]
        all: bool,

        /// Maximum terminal columns to use for image rendering (default: 80)
        #[arg(long = "cols", default_value = "80")]
        cols: usize,
    },

    /// Intelligent Semantic Cruft Pruning: shrink an existing archive by removing junk/cached files
    #[command(name = "slim")]
    Slim {
        /// Input archive to prune (.zur)
        input: PathBuf,

        /// Output pruned archive (defaults to <name>_slim.zur)
        #[arg(short = 'o', long = "out")]
        output: Option<PathBuf>,

        /// Automatically approve pruning without interactive confirmation
        #[arg(short = 'y', long = "yes", default_value = "false")]
        yes: bool,
    },

    /// Manage URU configuration, telemetry preferences, and behavioral options
    #[command(name = "config")]
    Config {
        /// Disable playful Easter eggs, celebratory terminal animations, and humor
        #[arg(long = "disable-easter-eggs")]
        disable_easter_eggs: bool,

        /// Enable playful Easter eggs and celebratory terminal animations
        #[arg(long = "enable-easter-eggs")]
        enable_easter_eggs: bool,

        /// Display current configuration preferences and environment status
        #[arg(long = "show")]
        show: bool,
    },

    /// Secret Zion terminal interface
    #[command(name = "neo", hide = true)]
    Neo {
        #[arg(long = "red-pill", hide = true, default_value = "false")]
        red_pill: bool,
        #[arg(long = "force", hide = true, default_value = "false")]
        force: bool,
    },

    /// System stress diagnostics
    #[command(name = "aunt-irma", hide = true)]
    AuntIrma,

    /// Official IT Crowd support protocol
    #[command(name = "turn-it-off-and-on-again", hide = true)]
    TurnItOffAndOnAgain,

    /// Guild of the Uru Maestri elevation
    #[command(name = "upgrade-master", alias = "upgrade", hide = true)]
    UpgradeMaster {
        #[arg(long = "name", hide = true)]
        name: Option<String>,
        #[arg(long = "force", hide = true, default_value = "false")]
        force: bool,
    },

    /// Ship of Theseus zero-copy metaphysical archive entry transformer
    #[command(name = "ship-of-theseus", alias = "theseus", hide = true)]
    ShipOfTheseus {
        /// Source archive path (.zur, .zip, .tar)
        #[arg(hide = true)]
        archive: PathBuf,

        /// Prefix to add to entries
        #[arg(short = 'p', long = "prefix", hide = true, default_value = "")]
        prefix: String,

        /// Suffix to add to entries
        #[arg(short = 's', long = "suffix", hide = true, default_value = "")]
        suffix: String,

        /// Output archive path (defaults to <archive>_theseus.<ext>)
        #[arg(short = 'o', long = "output", hide = true)]
        output: Option<PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
enum PluginCommands {
    /// List installed plugins and display hardware availability status
    #[command(name = "list")]
    List {
        /// Optional custom plugins directory (defaults to ./plugins)
        #[arg(long)]
        dir: Option<PathBuf>,
    },

    /// Scaffold a new plugin starter project from official templates
    #[command(name = "new")]
    New {
        /// Name of the plugin (e.g. 'cuda-accelerator')
        name: String,

        /// Template type: 'c', 'cuda', 'rust', 'fintech', 'healthcare', 'geospatial', 'ai', or 'security'
        #[arg(short = 't', long = "template", default_value = "c")]
        template: String,

        /// Destination output directory
        #[arg(short = 'o', long = "out")]
        out: Option<PathBuf>,
    },

    /// Package a compiled dynamic library into a cryptographically signed .npack container
    #[command(name = "package")]
    Package {
        /// Path to plugin manifest JSON file
        #[arg(short = 'm', long = "manifest")]
        manifest: PathBuf,

        /// Path to raw compiled payload library (.dll, .so, .dylib)
        #[arg(short = 'p', long = "payload")]
        payload: PathBuf,

        /// Path to Ed25519 32-byte private key file for signing
        #[arg(short = 'k', long = "key")]
        key: PathBuf,

        /// Target output .npack file path
        #[arg(short = 'o', long = "out")]
        out: PathBuf,
    },

    /// Cryptographically verify and inspect an .npack capability pack
    #[command(name = "verify")]
    Verify {
        /// Path to .npack file
        npack: PathBuf,

        /// Optional trusted 32-byte Ed25519 public key file or hex string
        #[arg(short = 'k', long = "key")]
        key: Option<String>,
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

    let cmd = match cli.command {
        Some(c) => c,
        None => {
            println!("{}", uru_core::get_uru_cli_banner());
            println!("URU - Universal aRchiving Utility (v{})", env!("CARGO_PKG_VERSION"));
            println!("Brought to you by Sumatra Singularity (https://github.com/sumatrasys)\n");
            println!("Project Architect: Saleesh (https://github.com/saleesh4u)\n");
            println!("Usage: uru <COMMAND> [OPTIONS]\n");
            println!("Common Commands:");
            println!("  create (a)     Create an archive from files or folders (.zur, .zip, .tar)");
            println!("  x              Extract files safely with zero-trust path sanitization");
            println!("  list (l)       List archive contents, metadata, and attributes");
            println!("  test (t)       Verify archive integrity and checksums");
            println!("  bench          Run hardware saturation and memory bandwidth benchmark");
            println!("  probe          Probe CPU cores, vector SIMD, and RAM topology");
            println!("  donate         Support open-source development of URU (GitHub Sponsors)\n");
            println!(
                "❤️  Support Open-Source Development: https://github.com/sponsors/saleesh4u\n"
            );
            println!("Run 'uru --help' for all available commands and flags.");
            return Ok(());
        }
    };

    match cmd {
        Commands::Donate => {
            println!("\x1b[1;33m═══════════════════════════════════════════════════════════════════\x1b[0m");
            println!("\x1b[1;31m ❤️  Support Open-Source Research & Development of URU\x1b[0m");
            println!("\x1b[1;33m═══════════════════════════════════════════════════════════════════\x1b[0m\n");
            println!("URU is engineered as an independent, high-performance, safe-by-default");
            println!("archiving and algorithmic compression system.\n");
            println!("If URU saves you time, CPU/memory cycles, or storage space, please consider");
            println!("supporting its continuous open-source development, algorithm research, and maintenance:\n");
            println!("  👉 \x1b[1;32mhttps://github.com/sponsors/saleesh4u\x1b[0m\n");
            println!("Thank you for powering independent open-source software! 🚀\n");

            // Open payment page in system browser
            #[cfg(target_os = "windows")]
            {
                let _ = std::process::Command::new("rundll32")
                    .args(&[
                        "url.dll,FileProtocolHandler",
                        "https://github.com/sponsors/saleesh4u",
                    ])
                    .status();
            }
            #[cfg(target_os = "linux")]
            {
                let _ = std::process::Command::new("xdg-open")
                    .arg("https://github.com/sponsors/saleesh4u")
                    .status();
            }
            #[cfg(target_os = "macos")]
            {
                let _ = std::process::Command::new("open")
                    .arg("https://github.com/sponsors/saleesh4u")
                    .status();
            }
        }
        Commands::Keygen { out } => {
            use uru_core::Ed25519Keypair;
            let keypair = Ed25519Keypair::generate();
            let priv_bytes = keypair.signing_key.to_bytes();
            let pub_bytes = keypair.public_key_bytes();

            let priv_hex = hex_encode(&priv_bytes);
            let pub_hex = hex_encode(&pub_bytes);

            if let Some(out_path) = out {
                std::fs::write(&out_path, &priv_bytes)?;
                println!("✔ Ed25519 signing key saved to '{}'", out_path.display());
            } else {
                println!("Generated Ed25519 Private Key Seed (hex):");
                println!("  {}", priv_hex);
            }
            println!("Public Key ID (hex):");
            println!("  {}", pub_hex);
        }
        Commands::Extract {
            archive,
            files,
            out_dir,
            max_ratio,
            preserve_permissions,
            password,
            max_memory,
            direct_io,
            require_signature,
            sanitize,
        } => {
            if require_signature {
                match UruEngine::verify_signature(&archive, None) {
                    Ok(true) => println!("✔ Cryptographic signature verified prior to extraction."),
                    Ok(false) => {
                        eprintln!("❌ Aborting extraction: --require-signature specified, but archive has no valid signatures!");
                        std::process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("❌ Signature verification failed: {}", e);
                        std::process::exit(1);
                    }
                }
            }

            if !files.is_empty() {
                let dest_root = out_dir.unwrap_or_else(|| PathBuf::from("."));
                std::fs::create_dir_all(&dest_root)?;
                let start = Instant::now();
                let mut total_bytes = 0u64;
                for entry_name in &files {
                    let file_name = std::path::Path::new(entry_name)
                        .file_name()
                        .unwrap_or_else(|| std::ffi::OsStr::new("extracted_file"));
                    let dest_file = dest_root.join(file_name);
                    let bytes = UruEngine::extract_single_entry(
                        &archive,
                        entry_name,
                        &dest_file,
                        password.as_deref(),
                    )?;
                    total_bytes += bytes;
                    println!(
                        "✔ Extracted '{}' -> '{}' ({} bytes)",
                        entry_name,
                        dest_file.display(),
                        bytes
                    );
                }
                let elapsed = start.elapsed();
                println!(
                    "⚡ Targeted extraction finished in {:.2}ms ({:.2} MB)",
                    elapsed.as_secs_f64() * 1000.0,
                    total_bytes as f64 / (1024.0 * 1024.0)
                );
                return Ok(());
            }

            let governor = max_memory.as_deref().map(|m| {
                let bytes =
                    uru_core::MemoryGovernor::parse_size(m).expect("Invalid --max-memory string");
                let cores = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4);
                let gov = uru_core::MemoryGovernor::new(bytes, cores);
                println!(
                    "🧠 Memory Governor: Ceiling {} MB | Dict {} MB | Workers: {}",
                    gov.max_memory_bytes / (1024 * 1024),
                    gov.codec_dict_bytes / (1024 * 1024),
                    gov.rayon_worker_threads
                );
                gov
            });

            let io_config = if direct_io {
                println!("🚀 Direct I/O (O_DIRECT) enabled: bypassing OS page cache");
                Some(uru_core::IoEngineConfig {
                    direct_io: true,
                    ..Default::default()
                })
            } else {
                None
            };

            let dest = out_dir.unwrap_or_else(|| PathBuf::from("."));
            let mut policy = ExtractionPolicy::default();
            policy.max_expansion_ratio = max_ratio;
            policy.strip_privileges = !preserve_permissions;
            policy.sanitize_documents = sanitize;

            if sanitize {
                println!("🛡 [URU CDR] Content Disarm & Reconstruction active: sanitizing documents on-the-fly");
            }

            println!(
                "⚓ [URU] Extracting '{}' -> '{}'...",
                archive.display(),
                dest.display()
            );
            let start = Instant::now();
            let report = UruEngine::extract_with_options(
                &archive,
                &dest,
                &policy,
                password.as_deref(),
                governor.as_ref(),
                io_config.as_ref(),
            )?;
            let elapsed = start.elapsed();

            println!(
                "✔ Successfully extracted {} files ({:.2} MB) in {:.3}s",
                report.files_extracted,
                report.bytes_extracted as f64 / (1024.0 * 1024.0),
                elapsed.as_secs_f64()
            );
            println!("  ├─ BLAKE3:  {}", report.hashes.blake3);
            println!("  ├─ SHA-256: {}", report.hashes.sha256);
            println!("  └─ XXH64:   {}", report.hashes.xxh64);

            sniff_clipboard_match(&[
                ("BLAKE3", &report.hashes.blake3),
                ("SHA-256", &report.hashes.sha256),
                ("XXH64", &report.hashes.xxh64),
            ]);

            if !report.skipped_hazards.is_empty() {
                println!(
                    "\n⚠ Neutralized {} hazardous / malformed entries:",
                    report.skipped_hazards.len()
                );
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
            max_memory,
            direct_io,
            sign_key,
            profile,
            ultra_dense,
            block_size,
            chunk_size,
            cdc,
            sort_order,
            deterministic,
            sfx,
            post_quantum,
            brand,
            ext,
            mime,
            meta,
            check_secrets,
            clean,
            yes,
            middle_out,
            gilfoyle,
            erlich,
        } => {
            if sources.is_empty() {
                eprintln!(
                    "Error: Please provide at least one source file or directory to archive."
                );
                std::process::exit(1);
            }

            let raw_input_bytes = if middle_out && easter_eggs::are_easter_eggs_enabled() {
                easter_eggs::MiddleOutEngine::render_header();
                easter_eggs::calculate_sources_byte_size(&sources)
            } else {
                0
            };

            let pruned_paths = if clean {
                println!("🔍 [Cruft Scanner] Evaluating sources for cached/regenerable dependencies and residue...");
                let report = uru_core::CruftScanner::scan_sources(&sources, None);
                if report.is_empty() {
                    println!("✨ [Cruft Scanner] Workspace is clean: 0 cruft files identified.");
                    None
                } else {
                    println!("\n🧹 [Cruft Scanner] Identified disposable / regenerable cruft:");
                    for (tier, count, bytes) in report.summary_by_tier() {
                        println!(
                            "   • {:<32} {:>5} items ({:>6.2} MB)",
                            tier.description(),
                            count,
                            bytes as f64 / (1024.0 * 1024.0)
                        );
                    }
                    println!(
                        "   Total Reclaimable: {:.2} MB across {} files / directories.\n",
                        report.total_bytes_pruned as f64 / (1024.0 * 1024.0),
                        report.total_files_pruned + report.total_dirs_pruned
                    );
                    println!("⚠️  WARNING - AT YOUR OWN RISK:");
                    println!("   Cruft pruning will omit these cached and generated files from the archive.");
                    println!("   Your original files on disk will NEVER be modified or deleted.");
                    println!(
                        "   Omitted dependencies can be reinstalled later via npm/cargo/pip.\n"
                    );

                    let proceed = if yes {
                        true
                    } else {
                        print!("Proceed with omitting these files from the archive? [y/N]: ");
                        use std::io::Write;
                        let _ = std::io::stdout().flush();
                        let mut line = String::new();
                        if std::io::stdin().read_line(&mut line).is_ok() {
                            line.trim().eq_ignore_ascii_case("y")
                                || line.trim().eq_ignore_ascii_case("yes")
                        } else {
                            false
                        }
                    };

                    if proceed {
                        println!(
                            "✔ Cruft pruning confirmed. Omitting {} items from archive stream.\n",
                            report.candidates.len()
                        );
                        let set: std::collections::HashSet<PathBuf> =
                            report.candidates.iter().map(|c| c.path.clone()).collect();
                        Some(set)
                    } else {
                        println!("ℹ Cruft pruning skipped by user. Archiving all files without pruning.\n");
                        None
                    }
                }
            } else {
                None
            };

            if check_secrets {
                println!("🛡 [URU DLP] Running pre-flight credential and secret scan...");
                let mut leaks_found = 0usize;
                for src in &sources {
                    fn scan_recursive(p: &std::path::Path, leaks: &mut usize) {
                        if p.is_dir() {
                            if let Ok(entries) = std::fs::read_dir(p) {
                                for e in entries.flatten() {
                                    scan_recursive(&e.path(), leaks);
                                }
                            }
                        } else if p.is_file() {
                            if let Ok(findings) = uru_policy::DlpScanner::scan_file(p) {
                                for f in findings {
                                    *leaks += 1;
                                    eprintln!(
                                        "  ⚠️  [EXPOSED SECRET] {}: Line {} -> {} ({})",
                                        p.display(),
                                        f.line_number,
                                        f.kind,
                                        f.masked_snippet
                                    );
                                }
                            }
                        }
                    }
                    scan_recursive(src, &mut leaks_found);
                }

                if leaks_found > 0 {
                    eprintln!("❌ Aborting archival: {} secret(s) or sensitive credential(s) detected. Remove or redact them before archiving.", leaks_found);
                    std::process::exit(1);
                } else {
                    println!("✔ Pre-flight scan clean: 0 credentials detected.");
                }
            }

            let workload_profile = if ultra_dense
                || profile.to_lowercase() == "ultra-dense"
                || profile.to_lowercase() == "cold"
            {
                WorkloadProfile::UltraDense
            } else if profile.to_lowercase() == "fast" || profile.to_lowercase() == "nvme" {
                WorkloadProfile::Fast
            } else {
                WorkloadProfile::Balanced
            };

            let effective_level = match workload_profile {
                WorkloadProfile::Fast => 1,
                WorkloadProfile::Balanced => level,
                WorkloadProfile::UltraDense => {
                    println!("⚡ [ASYMMETRIC DISPATCH] Ultra-Dense Cold Storage Profile Active (Max Density, Compute-Heavy)");
                    level.max(19)
                }
            };

            let app_identity =
                if brand.is_some() || ext.is_some() || mime.is_some() || !meta.is_empty() {
                    let chosen_brand = brand.unwrap_or_else(|| "zur.generic".to_string());
                    let chosen_ext = ext.unwrap_or_else(|| {
                        archive
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("zur")
                            .to_string()
                    });
                    let chosen_mime =
                        mime.unwrap_or_else(|| format!("application/x-{}", chosen_ext));
                    Some(uru_core::AppIdentityRecord {
                        brand: chosen_brand,
                        version: [0, 1, 0],
                        preferred_extension: chosen_ext,
                        mime_type: chosen_mime,
                        schema_hash: [0u8; 32],
                        metadata: meta,
                    })
                } else {
                    None
                };

            let format = if app_identity.is_some() {
                ArchiveFormat::Zur
            } else {
                match archive.extension().and_then(|e| e.to_str()).unwrap_or("") {
                    "zip" => ArchiveFormat::Zip,
                    "tar" => ArchiveFormat::Tar,
                    "gz" | "tgz" => ArchiveFormat::TarGz,
                    "zst" | "tzst" => ArchiveFormat::TarZst,
                    "zur" => ArchiveFormat::Zur,
                    "7z" => ArchiveFormat::SevenZip,
                    "rar" => ArchiveFormat::Rar,
                    _ => {
                        let name = archive.to_string_lossy().to_lowercase();
                        if name.ends_with(".tar.gz") {
                            ArchiveFormat::TarGz
                        } else if name.ends_with(".tar.zst") {
                            ArchiveFormat::TarZst
                        } else if name.ends_with(".tar") {
                            ArchiveFormat::Tar
                        } else if name.ends_with(".zur") {
                            ArchiveFormat::Zur
                        } else if name.ends_with(".7z") {
                            ArchiveFormat::SevenZip
                        } else if name.ends_with(".rar") {
                            ArchiveFormat::Rar
                        } else {
                            ArchiveFormat::Zip
                        }
                    }
                }
            };

            let governor = max_memory.as_deref().map(|m| {
                let bytes =
                    uru_core::MemoryGovernor::parse_size(m).expect("Invalid --max-memory string");
                let cores = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4);
                let gov = uru_core::MemoryGovernor::new(bytes, cores);
                println!(
                    "🧠 Memory Governor: Ceiling {} MB | Dict {} MB | Workers: {}",
                    gov.max_memory_bytes / (1024 * 1024),
                    gov.codec_dict_bytes / (1024 * 1024),
                    gov.rayon_worker_threads
                );
                gov
            });

            let io_config = if direct_io {
                println!("🚀 Direct I/O (O_DIRECT) enabled: bypassing OS page cache");
                Some(uru_core::IoEngineConfig {
                    direct_io: true,
                    ..Default::default()
                })
            } else {
                None
            };

            let signing_key_bytes = if let Some(key_path) = sign_key {
                let raw = std::fs::read(&key_path).map_err(|e| {
                    anyhow::anyhow!(
                        "Failed to read private key from '{}': {}",
                        key_path.display(),
                        e
                    )
                })?;
                if raw.len() == 32 {
                    let mut arr = [0u8; 32];
                    arr.copy_from_slice(&raw);
                    Some(arr)
                } else if raw.len() >= 64 {
                    let s = String::from_utf8_lossy(&raw);
                    let arr = decode_hex_32(&s).ok_or_else(|| {
                        anyhow::anyhow!(
                            "Private key file must contain 32 raw bytes or 64 hex characters"
                        )
                    })?;
                    Some(arr)
                } else {
                    anyhow::bail!(
                        "Private key file '{}' has invalid length ({})",
                        key_path.display(),
                        raw.len()
                    );
                }
            } else {
                None
            };

            let mut features = Vec::new();
            if parity > 0 {
                features.push(format!("Reed-Solomon Parity: {}%", parity));
            }
            if password.is_some() {
                if post_quantum {
                    features
                        .push("Argon2id + ML-KEM-768 + X25519 Post-Quantum Encrypted".to_string());
                } else {
                    features.push("Argon2id + XChaCha20-Poly1305 Encrypted".to_string());
                }
            } else if post_quantum {
                features.push("NIST FIPS 203 ML-KEM-768 Post-Quantum Envelope".to_string());
            }
            if signing_key_bytes.is_some() {
                features.push("Ed25519 Cryptographically Signed".to_string());
            }

            if let Some(ref id) = app_identity {
                features.push(format!(
                    "Brand: '{}', Ext: '.{}'",
                    id.brand, id.preferred_extension
                ));
            }

            if let Some(ref bs) = block_size {
                features.push(format!("Block-Size: {}", bs));
            }
            if let Some(ref cs) = chunk_size {
                features.push(format!("Chunk-Size: {}", cs));
            }
            if let Some(ref c) = cdc {
                features.push(format!("CDC: {}", c));
            }
            if let Some(ref s) = sort_order {
                features.push(format!("Sort: {}", s));
            }
            if deterministic {
                features.push("Deterministic / Reproducible".to_string());
                if std::env::var("SOURCE_DATE_EPOCH").is_err() {
                    std::env::set_var("SOURCE_DATE_EPOCH", "1700000000");
                }
            }

            let features_desc = if !features.is_empty() {
                format!(", {}", features.join(", "))
            } else {
                String::new()
            };

            let parsed_block_size = block_size.as_deref().map(|s| {
                uru_core::MemoryGovernor::parse_size(s).expect("Invalid --block-size parameter") as usize
            });
            let parsed_chunk_size = chunk_size.as_deref().map(|s| {
                uru_core::MemoryGovernor::parse_size(s).expect("Invalid --chunk-size parameter") as usize
            });
            let parsed_cdc = cdc.as_deref().map(|s| match s.to_lowercase().trim() {
                "vector" | "simd" | "2" => uru_core::zur_spec::cdc_profiles::VECTORCDC_SIMD,
                "standard" | "fastcdc" | "1" => uru_core::zur_spec::cdc_profiles::FASTCDC_STANDARD,
                "jumping" | "ultra" | "3" => uru_core::zur_spec::cdc_profiles::ULTRACDC_JUMPING,
                _ => panic!("Invalid --cdc profile: '{}'. Choose standard, vector, or jumping", s),
            });
            let parsed_sort: Option<uru_core::SortOrder> = sort_order.as_deref().map(|s| s.parse().expect("Invalid --sort-order parameter"));

            let archival_knobs = uru_core::ArchivalKnobs {
                solid_block_size: parsed_block_size,
                cdc_profile: parsed_cdc,
                chunk_size: parsed_chunk_size,
                sort_order: parsed_sort,
            };

            println!(
                "⚓ [URU] Creating archive '{}' (Format: {:?}, Profile: {:?}, Level: {}{})...",
                archive.display(),
                format,
                workload_profile,
                effective_level,
                features_desc
            );
            let start = Instant::now();
            let hash = UruEngine::create_with_brand_and_pq_and_clean_and_knobs(
                &archive,
                &sources,
                format,
                effective_level,
                parity,
                password.as_deref(),
                governor.as_ref(),
                io_config.as_ref(),
                signing_key_bytes.as_ref(),
                app_identity,
                post_quantum,
                pruned_paths.as_ref(),
                Some(&archival_knobs),
            )?;
            let elapsed = start.elapsed();

            let out_size = std::fs::metadata(&archive)?.len();
            println!(
                "✔ Successfully created archive in {:.3}s ({:.2} MB)",
                elapsed.as_secs_f64(),
                out_size as f64 / (1024.0 * 1024.0)
            );
            println!("  ├─ BLAKE3:  {}", hash.blake3);
            println!("  ├─ SHA-256: {}", hash.sha256);
            println!("  └─ XXH64:   {}", hash.xxh64);

            if sfx {
                let sfx_path = archive.with_extension("exe");
                let sfx_size = UruEngine::convert_to_sfx(&archive, &sfx_path)?;
                println!(
                    "✔ Created Self-Extracting Executable (SFX): '{}' ({:.2} MB)",
                    sfx_path.display(),
                    sfx_size as f64 / (1024.0 * 1024.0)
                );
            }

            if middle_out && easter_eggs::are_easter_eggs_enabled() {
                easter_eggs::MiddleOutEngine::render_summary(raw_input_bytes, out_size, gilfoyle, erlich);
            }

            sniff_clipboard_match(&[
                ("BLAKE3", &hash.blake3),
                ("SHA-256", &hash.sha256),
                ("XXH64", &hash.xxh64),
            ]);
        }
        Commands::List { archive, json } => {
            let entries = UruEngine::list(&archive)?;
            let app_identity = UruEngine::read_app_identity(&archive).unwrap_or(None);

            if json {
                if let Some(id) = app_identity {
                    let resp = serde_json::json!({
                        "brand": id.brand,
                        "version": id.version,
                        "preferred_extension": id.preferred_extension,
                        "mime_type": id.mime_type,
                        "metadata": id.metadata,
                        "entries": entries,
                    });
                    println!("{}", serde_json::to_string_pretty(&resp)?);
                } else {
                    println!("{}", serde_json::to_string_pretty(&entries)?);
                }
            } else {
                if let Some(id) = app_identity {
                    println!(
                        "🏷 Brand Identity: {} v{}.{}.{} [Extension: .{}] (MIME: {})",
                        id.brand,
                        id.version[0],
                        id.version[1],
                        id.version[2],
                        id.preferred_extension,
                        id.mime_type
                    );
                    if !id.metadata.is_empty() {
                        print!("  Metadata: ");
                        for (i, (k, v)) in id.metadata.iter().enumerate() {
                            if i > 0 {
                                print!(", ");
                            }
                            print!("{}={}", k, v);
                        }
                        println!();
                    }
                    println!();
                }
                println!(
                    "{:<12} {:<10} {:<12} {}",
                    "Length", "Type", "Attributes", "Name"
                );
                println!("{:-<12} {:-<10} {:-<12} {:-<40}", "", "", "", "");
                for e in entries {
                    let kind = if e.is_dir { "DIR" } else { "FILE" };
                    let attr_summary = if e.attributes.is_empty() {
                        "-".to_string()
                    } else {
                        format!("{} attrs", e.attributes.len())
                    };
                    println!(
                        "{:<12} {:<10} {:<12} {}",
                        e.uncompressed_size, kind, attr_summary, e.name
                    );
                }
            }
        }
        Commands::Test { archive } => {
            println!(
                "⚓ [URU] Testing archive integrity for '{}'...",
                archive.display()
            );
            let temp_dest = std::env::temp_dir().join(format!("uru_test_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&temp_dest);
            let policy = ExtractionPolicy::default();
            let start = Instant::now();
            let report = UruEngine::extract(&archive, &temp_dest, &policy).map_err(|e| {
                let _ = std::fs::remove_dir_all(&temp_dest);
                e
            })?;
            let elapsed = start.elapsed();
            let _ = std::fs::remove_dir_all(&temp_dest);

            println!(
                "✔ Archive integrity verified: {} entries, {:.2} MB decompressed in {:.3}s",
                report.files_extracted,
                report.bytes_extracted as f64 / (1024.0 * 1024.0),
                elapsed.as_secs_f64()
            );
            println!("  ├─ BLAKE3:  {}", report.hashes.blake3);
            println!("  ├─ SHA-256: {}", report.hashes.sha256);
            println!("  └─ XXH64:   {}", report.hashes.xxh64);

            if !report.skipped_hazards.is_empty() {
                println!(
                    "\n⚠ {} hazardous entries neutralized during test:",
                    report.skipped_hazards.len()
                );
                for h in &report.skipped_hazards {
                    println!("  [BLOCKED] {}", h);
                }
            }
        }
        Commands::Scrub {
            archive,
            repair,
            password,
            json,
        } => {
            if !json {
                println!(
                    "🩺 [URU] Proactive Storage Scrub on '{}' (Repair: {})...",
                    archive.display(),
                    repair
                );
            }
            let start = Instant::now();
            let report = UruEngine::scrub(&archive, repair, password.as_deref())?;
            let elapsed = start.elapsed();

            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("╔══════════════════════════════════════════════════════════════╗");
                println!("║               STORAGE MEDIA SCRUB REPORT                     ║");
                println!("╚══════════════════════════════════════════════════════════════╝");
                println!("  Duration:             {:.3}s", elapsed.as_secs_f64());
                println!("  Total Macro-Blocks:   {}", report.total_blocks);
                println!("  Healthy Blocks:       {}", report.healthy_blocks);
                println!("  Corrupted Blocks:     {}", report.corrupted_blocks);
                println!("  Parity-Healed Blocks: {}", report.repaired_blocks);
                println!("  Unrecoverable Blocks: {}", report.unrecoverable_blocks);

                if !report.corrupted_offsets.is_empty() {
                    println!("\n  Bit-Rot Anomalies Detected at Offsets:");
                    for off in &report.corrupted_offsets {
                        let status = if report.repaired_offsets.contains(off) {
                            "HEALED (Reed-Solomon in-place rewrite)"
                        } else if repair {
                            "UNRECOVERABLE (insufficient parity shards)"
                        } else {
                            "DETECTED (run with --repair to heal)"
                        };
                        println!("    • 0x{:08X}: {}", off, status);
                    }
                }

                if report.corrupted_blocks == 0 {
                    println!("\n✔ Archive integrity is 100% pristine. Zero bit-rot or degradation detected.");
                } else if report.unrecoverable_blocks == 0
                    && (repair || report.repaired_blocks == report.corrupted_blocks)
                {
                    if repair {
                        println!(
                            "\n✔ All {} corrupted block(s) successfully healed via Reed-Solomon parity.",
                            report.repaired_blocks
                        );
                    } else {
                        println!(
                            "\n⚠ Bit-rot detected, but all {} block(s) are fully recoverable. Run with `--repair` to heal.",
                            report.repaired_blocks
                        );
                    }
                } else {
                    println!(
                        "\n✖ Severe corruption detected: {} block(s) exceed parity recovery threshold.",
                        report.unrecoverable_blocks
                    );
                }
            }
        }
        Commands::Probe => {
            let topo = HardwareTopology::probe();
            println!("{}", uru_core::get_uru_cli_banner());
            println!("╔══════════════════════════════════════════════════════════════╗");
            println!("║              URU SILICON TOPOLOGY PROBER                     ║");
            println!("╚══════════════════════════════════════════════════════════════╝");
            println!("Brought to you by Sumatra Singularity (https://github.com/sumatrasys)\n");
            println!("  CPU Model:      {}", topo.cpu_model);
            println!(
                "  Architecture:   {} ({} Physical Cores, {} Logical Cores)",
                topo.arch, topo.physical_cores, topo.logical_cores
            );
            println!("  OS Platform:    {}", topo.os);
            println!(
                "  RAM Topology:   {:.2} GB Total | {:.2} GB Available",
                topo.total_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0),
                topo.available_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
            );
            println!(
                "  Vector / SIMD:  {}",
                if topo.simd_extensions.is_empty() {
                    "Standard Baseline".to_string()
                } else {
                    topo.simd_extensions.join(", ")
                }
            );
            println!(
                "  GPU Detected:   {}",
                topo.gpu_detected
                    .unwrap_or_else(|| "Integrated / None detected".to_string())
            );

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
        Commands::Bench { archive, bench_dir } => {
            println!("⚓ [URU] Benchmarking '{}'...", archive.display());
            let temp_dest = bench_dir.unwrap_or_else(|| std::env::temp_dir().join("uru_bench_out"));
            let _ = std::fs::remove_dir_all(&temp_dest);

            let policy = ExtractionPolicy::default();
            let start = Instant::now();
            let report = UruEngine::extract(&archive, &temp_dest, &policy)?;
            let elapsed = start.elapsed();

            let mb = report.bytes_extracted as f64 / (1024.0 * 1024.0);
            let throughput = mb / elapsed.as_secs_f64();

            println!("✔ Benchmark completed:");
            println!("  ├─ Target Dir:    {}", temp_dest.display());
            println!("  ├─ Total Data:    {:.2} MB", mb);
            println!("  ├─ Elapsed Time:  {:.3}s", elapsed.as_secs_f64());
            println!("  └─ Throughput:    {:.2} MB/s", throughput);

            let _ = std::fs::remove_dir_all(&temp_dest);
        }
        Commands::Verify {
            archive,
            against,
            hash,
            signature,
            pubkey,
        } => {
            if signature || pubkey.is_some() {
                println!(
                    "⚓ [URU] Auditing Ed25519 cryptographic signature for '{}'...",
                    archive.display()
                );
                let pubkey_bytes = if let Some(ref pk_hex) = pubkey {
                    let arr = decode_hex_32(pk_hex).ok_or_else(|| {
                        anyhow::anyhow!(
                            "Ed25519 public key must be exactly 64 hex characters (32 bytes)"
                        )
                    })?;
                    Some(arr)
                } else {
                    None
                };

                match UruEngine::verify_signature(&archive, pubkey_bytes.as_ref()) {
                    Ok(true) => {
                        println!("✔ Cryptographic Signature Verified: Archive payload is authentic and untampered.");
                    }
                    Ok(false) => {
                        eprintln!("❌ Signature Verification FAILED: Archive has no valid signatures or key mismatch!");
                        std::process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("❌ Signature Verification Error: {}", e);
                        std::process::exit(1);
                    }
                }
            } else if let Some(git_ref) = against {
                let clean_ref = git_ref.strip_prefix("git:").unwrap_or(&git_ref);
                println!(
                    "⚓ [URU] Auditing archive '{}' against git:{}...",
                    archive.display(),
                    clean_ref
                );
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
                    println!(
                        "\n  ✔ AUTHENTIC: 100% of archive files correspond to signed git tree."
                    );
                    println!("    Zero uncommitted, injected, or modified files detected.");
                } else {
                    println!(
                        "\n  🚨 TAMPER / INJECTION ALERT! (CVE-2024-3094 style anomaly detected)"
                    );
                    println!(
                        "  The following {} files exist in the archive but NOT in git tree:",
                        report.injected_files.len()
                    );
                    for f in &report.injected_files {
                        println!("    [INJECTED / UNTRACKED] {}", f);
                    }
                }

                if !report.missing_files.is_empty() {
                    println!(
                        "\n  ℹ Note: {} files in git were omitted from the archive:",
                        report.missing_files.len()
                    );
                    for f in report.missing_files.iter().take(10) {
                        println!("    [OMITTED] {}", f);
                    }
                    if report.missing_files.len() > 10 {
                        println!("    ... and {} more files", report.missing_files.len() - 10);
                    }
                }
                println!();
            } else if let Some(expected_hash) = hash {
                println!(
                    "⚓ [URU] Verifying cryptographic hash for '{}'...",
                    archive.display()
                );
                let file = std::fs::File::open(&archive)?;
                let mut reader = std::io::BufReader::new(file);
                let mut hash_tee = uru_crypto::SimdMultiHashTee::new();
                let mut buf = [0u8; 65536];
                loop {
                    let n = reader.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    hash_tee.update(&buf[..n]);
                }
                let bundle = hash_tee.finalize();

                if let Some(matched_algo) = bundle.verify_match(&expected_hash) {
                    println!(
                        "✔ Integrity Verified: {} matches expected hash string!",
                        matched_algo
                    );
                    println!("  Digest: {}", expected_hash);
                } else {
                    eprintln!("❌ INTEGRITY FAILURE: Expected hash '{}' did not match any computed stream digests!", expected_hash);
                    println!("  Calculated BLAKE3:  {}", bundle.blake3);
                    println!("  Calculated SHA-256: {}", bundle.sha256);
                    println!("  Calculated XXH64:   {}", bundle.xxh64);
                    std::process::exit(1);
                }

                sniff_clipboard_match(&[
                    ("BLAKE3", &bundle.blake3),
                    ("SHA-256", &bundle.sha256),
                    ("XXH64", &bundle.xxh64),
                ]);
            } else {
                println!(
                    "⚓ [URU] Verifying archive structure for '{}'...",
                    archive.display()
                );
                let list = UruEngine::list(&archive)?;
                println!("✔ Valid archive containing {} entries.", list.len());
            }
        }
        Commands::Mount {
            archive,
            mountpoint,
        } => {
            println!(
                "⚓ [URU] Ghost-Mounting '{}' -> '{}'...",
                archive.display(),
                mountpoint.display()
            );
            std::fs::create_dir_all(&mountpoint)?;
            let vfs = uru_vfs::GhostArchiveVfs::new(&archive)?;
            println!("✔ VFS Inode Tree indexed: {} inodes", vfs.inodes.len());
            println!(
                "  Mounted read-only at '{}'. Press Ctrl+C to unmount.",
                mountpoint.display()
            );

            #[cfg(target_os = "linux")]
            {
                use fuser::MountOption;
                let options = vec![
                    MountOption::RO,
                    MountOption::FSName("uru-ghost-mount".to_string()),
                ];
                fuser::mount2(vfs, &mountpoint, &options)?;
            }
            #[cfg(target_os = "macos")]
            {
                eprintln!(
                    "Notice: On macOS, Virtual File System and Ghost-Mount is available as an optional PDK plugin (uru_vfs_macos.npack)."
                );
                eprintln!(
                    "Install the macOS VFS plugin from the URU Plugin Catalog, or extract archives directly using 'uru x'."
                );
                return Ok(());
            }
            #[cfg(target_os = "windows")]
            {
                eprintln!(
                    "Notice: On Windows, use the built-in Windows Cloud Files Virtual Folder via the URU GUI (File -> Virtual File System & Ghost Mount), or extract archives directly using 'uru x'."
                );
                return Ok(());
            }
        }
        Commands::Seal {
            target,
            out,
            parity,
            verify,
        } => {
            if verify {
                println!(
                    "🛡 [URU] Verifying LtHash16_1024 homomorphic seal on '{}'...",
                    target.display()
                );
                let file = std::fs::File::open(&target)?;
                let reader = match uru_core::zur_core::ZurReader::open(file) {
                    Ok(r) => r,
                    Err(e) => {
                        eprintln!("✖ Failed to open as .zur container: {}", e);
                        return Ok(());
                    }
                };

                if let Some(seal) = reader.lthash_seal() {
                    println!("✔ LtHash16_1024 Homomorphic Seal Detected:");
                    println!("  ├─ Fingerprint: {}", seal.to_hex());
                    let is_valid = reader.verify_lthash().unwrap_or(false);
                    if is_valid {
                        println!("  └─ Verification: 100% BIT-FOR-BIT INTACT (Lattice Verified)");
                    } else {
                        eprintln!("  └─ Verification: FAILED (Container Tampered or Corrupted)");
                    }
                } else {
                    println!("ℹ No embedded LtHash16_1024 seal found in this archive.");
                }
                return Ok(());
            }

            println!(
                "🛡 [URU] Sealing '{}' with {}% Reed-Solomon redundancy...",
                target.display(),
                parity
            );
            let start = Instant::now();
            let report = UruSealer::seal(&target, out.as_deref(), parity)?;
            let elapsed = start.elapsed();

            println!(
                "✔ File successfully sealed in {:.3}s",
                elapsed.as_secs_f64()
            );
            println!("  ├─ Sidecar:     {}", report.sidecar_path.display());
            println!(
                "  ├─ File Size:   {:.2} MB ({} bytes)",
                report.total_bytes as f64 / (1024.0 * 1024.0),
                report.total_bytes
            );
            println!("  ├─ CDC Chunks:  {}", report.chunk_count);
            println!("  ├─ RS Groups:   {}", report.group_count);
            println!("  ├─ Parity:      {}%", report.parity_percent);
            println!("  └─ BLAKE3:      {}", report.target_blake3);

            sniff_clipboard_match(&[("BLAKE3", &report.target_blake3)]);
        }
        Commands::Repair { target, seal } => {
            println!("🩹 [URU] Auditing and repairing '{}'...", target.display());
            let start = Instant::now();
            let report = UruSealer::repair(&target, seal.as_deref())?;
            let elapsed = start.elapsed();

            if report.corrupt_chunks == 0 {
                println!("✔ Integrity verified: 0 corrupt sectors found. Target is 100% healthy!");
            } else {
                println!(
                    "✔ Successfully repaired {} corrupt sectors in {:.3}s!",
                    report.repaired_chunks,
                    elapsed.as_secs_f64()
                );
                println!("  ├─ Target:        {}", report.target_file.display());
                println!("  ├─ Total Chunks:  {}", report.total_chunks);
                println!("  ├─ Corrupt Found: {}", report.corrupt_chunks);
                println!("  ├─ Repaired:      {}", report.repaired_chunks);
                println!("  ├─ Restored BLAKE3: {}", report.target_blake3);
                println!("  └─ Status:        100% BIT-FOR-BIT RESTORED");
            }

            sniff_clipboard_match(&[("BLAKE3", &report.target_blake3)]);
        }
        Commands::Cockpit { archive, gui, port } => {
            if gui || archive.is_none() {
                cockpit::run_cockpit_server(port, archive)?;
                return Ok(());
            }

            let archive_path = archive.unwrap();
            let topo = HardwareTopology::probe();
            let file = std::fs::File::open(&archive_path)?;
            let total_size = file.metadata()?.len();

            println!(
                "\n╔═════════════════════════════════════════════════════════════════════════════╗"
            );
            println!(
                "║              URU TELEMETRY POWER COCKPIT & ENTROPY HEATMAP                  ║"
            );
            println!(
                "╚═════════════════════════════════════════════════════════════════════════════╝"
            );
            println!("[TARGET ARCHIVE]   {}", archive_path.display());
            println!(
                "[TOTAL SIZE]       {:.2} MB ({} bytes)",
                total_size as f64 / (1024.0 * 1024.0),
                total_size
            );
            println!(
                "───────────────────────────────────────────────────────────────────────────────"
            );
            println!(
                "[SILICON MATRIX]   {} Logical Cores [Active] | Vector: {}",
                topo.logical_cores,
                if topo.simd_extensions.is_empty() {
                    "Standard".to_string()
                } else {
                    topo.simd_extensions.join(", ")
                }
            );
            println!(
                "[RAM GOVERNOR]     {:.2} GB Available | RSS Hard-Cap Protection Active",
                topo.available_ram_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
            );
            println!(
                "───────────────────────────────────────────────────────────────────────────────"
            );
            println!("[ENTROPY HEATMAP]  (4 KiB Page Sampling)");

            // Read up to 12 pages across file
            let mut reader = std::io::BufReader::new(file);
            let mut page_buf = [0u8; 4096];
            let mut page_idx = 0;

            while let Ok(n) = reader.read(&mut page_buf) {
                if n == 0 || page_idx >= 12 {
                    break;
                }
                let entropy = calculate_shannon_entropy(&page_buf[..n]);
                let blocks = render_entropy_blocks(entropy);
                let label = if entropy > 0.85 {
                    "High Entropy (Compressed/Encrypted Data)"
                } else if entropy > 0.40 {
                    "Medium Entropy (Structured Code/Text)"
                } else {
                    "Low Entropy / Zero-Filled Sparse Holes"
                };

                println!(
                    "  Page {:08x}  {}  ({:.3}) - {}",
                    page_idx * 4096,
                    blocks,
                    entropy,
                    label
                );
                page_idx += 1;
            }
            println!(
                "───────────────────────────────────────────────────────────────────────────────\n"
            );
        }
        Commands::NearDupes { target, threshold } => {
            println!(
                "🔍 [URU] Scanning '{}' for near-duplicate files (threshold: {:.0}%)...",
                target.display(),
                threshold
            );
            let start = Instant::now();
            let mut items = Vec::new();

            fn collect_files(
                dir: &std::path::Path,
                items: &mut Vec<uru_core::lsh::FileClusterItem>,
            ) {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            collect_files(&path, items);
                        } else if path.is_file() {
                            if let Ok(fp) = uru_core::lsh::LshFingerprint::compute_from_path(&path)
                            {
                                let ext = path
                                    .extension()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                                items.push(uru_core::lsh::FileClusterItem {
                                    path: path.clone(),
                                    relative_path: path.to_string_lossy().to_string(),
                                    size: fp.file_size,
                                    fingerprint: fp,
                                    extension: ext,
                                });
                            }
                        }
                    }
                }
            }

            if target.is_file() {
                println!("Please specify a directory containing multiple files to compare.");
                return Ok(());
            }

            collect_files(&target, &mut items);
            println!(
                "  ├─ Scanned: {} files in {:.2}s",
                items.len(),
                start.elapsed().as_secs_f64()
            );

            let min_sim = threshold / 100.0;
            let dupes = uru_core::lsh::LshClusterer::find_near_duplicates(&items, min_sim);

            if dupes.is_empty() {
                println!(
                    "  └─ No near-duplicate file pairs found above {:.0}% similarity.",
                    threshold
                );
            } else {
                println!("  └─ Found {} near-duplicate file pair(s):", dupes.len());
                for (idx, pair) in dupes.iter().enumerate().take(20) {
                    println!(
                        "     {}. [{:.1}% match | Hamming dist: {}]",
                        idx + 1,
                        pair.similarity_pct,
                        pair.hamming_distance
                    );
                    println!(
                        "        ├─ File A: {} ({:.1} KB)",
                        pair.file_a.display(),
                        pair.size_a as f64 / 1024.0
                    );
                    println!(
                        "        └─ File B: {} ({:.1} KB)",
                        pair.file_b.display(),
                        pair.size_b as f64 / 1024.0
                    );
                }
                if dupes.len() > 20 {
                    println!("     ... (and {} more pairs)", dupes.len() - 20);
                }
            }
        }
        Commands::Uninstall { purge, manifest } => {
            #[cfg(target_os = "windows")]
            {
                let mut uninst_candidate = None;
                if let Ok(exe) = std::env::current_exe() {
                    if let Some(parent) = exe.parent() {
                        let local_uninst = parent.join("unins000.exe");
                        if local_uninst.exists() {
                            uninst_candidate = Some(local_uninst);
                        }
                    }
                }
                if uninst_candidate.is_none() {
                    let pf_uninst = PathBuf::from(r"C:\Program Files\URU\unins000.exe");
                    if pf_uninst.exists() {
                        uninst_candidate = Some(pf_uninst);
                    }
                }

                if let Some(uninstaller) = uninst_candidate {
                    println!(
                        "⚓ [URU] Initiating Windows uninstaller: {}",
                        uninstaller.display()
                    );
                    let mut cmd = std::process::Command::new(&uninstaller);
                    if purge {
                        cmd.arg("/SILENT");
                    }
                    match cmd.spawn() {
                        Ok(_) => {
                            println!("✔ Uninstaller process launched.");
                            return Ok(());
                        }
                        Err(e) => {
                            eprintln!("Failed to launch uninstaller: {}", e);
                        }
                    }
                }
            }

            let manifest_path = manifest.unwrap_or_else(|| {
                PathBuf::from("/etc/uru").join(uru_manifest::DEFAULT_MANIFEST_FILENAME)
            });

            if !manifest_path.exists() {
                println!(
                    "No install manifest found at '{}'. Searching current directory...",
                    manifest_path.display()
                );
            }

            match uru_manifest::LifecycleManager::uninstall(&manifest_path, purge) {
                Ok(report) => {
                    println!(
                        "✔ Uninstallation successful (Purged: {})",
                        report.purged_completely
                    );
                    println!("  ├─ Removed {} files:", report.files_removed.len());
                    for f in &report.files_removed {
                        println!("     - {}", f.display());
                    }
                    if !report.files_preserved.is_empty() {
                        println!(
                            "  └─ Preserved {} configuration files:",
                            report.files_preserved.len()
                        );
                        for f in &report.files_preserved {
                            println!("     - {}", f.display());
                        }
                    }
                }
                Err(e) => {
                    println!("Uninstallation status: {}", e);
                }
            }
        }
        Commands::Plugin { subcommand } => match subcommand {
            PluginCommands::List { dir } => {
                let plugin_dir = dir.unwrap_or_else(|| {
                    let local = PathBuf::from("plugins");
                    if local.exists() {
                        local
                    } else if PathBuf::from("release_windows/plugins").exists() {
                        PathBuf::from("release_windows/plugins")
                    } else {
                        local
                    }
                });

                println!("📦 URU Plugin Directory: {}", plugin_dir.display());
                if !plugin_dir.exists() {
                    println!("   (Directory does not exist yet. No plugins currently installed.)");
                    return Ok(());
                }

                let mut count = 0;
                println!("───────────────────────────────────────────────────────────────────────────────");
                println!(
                    "{:<28} {:<16} {:<18} {}",
                    "PLUGIN FILE", "TYPE", "ABI VERSION", "STATUS"
                );
                println!("───────────────────────────────────────────────────────────────────────────────");

                for entry in std::fs::read_dir(&plugin_dir)? {
                    let entry = entry?;
                    let path = entry.path();
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
                    let file_name = path.file_name().unwrap_or_default().to_string_lossy();

                    if ext == "npack" {
                        count += 1;
                        if let Ok(bytes) = std::fs::read(&path) {
                            if let Ok((manifest, _)) =
                                uru_plugin_abi::NPackLoader::verify_and_unpack(&bytes, None)
                            {
                                println!(
                                    "{:<28} {:<16} {:<18} ✔ Signed ({})",
                                    file_name,
                                    "NPack Container",
                                    "v1 (Frozen C-ABI)",
                                    manifest.name
                                );
                                continue;
                            }
                        }
                        println!(
                            "{:<28} {:<16} {:<18} ⚠ Unverified Pack",
                            file_name, "NPack Container", "v1"
                        );
                    } else if ext == "dll" || ext == "so" || ext == "dylib" {
                        count += 1;
                        println!(
                            "{:<28} {:<16} {:<18} ✔ Native C-ABI Dynamic Library",
                            file_name, "Dynamic Lib", "v1 (Frozen C-ABI)"
                        );
                    }
                }

                if count == 0 {
                    println!("   No dynamic plugins (.dll, .so, .npack) found in this directory.");
                }
                println!("───────────────────────────────────────────────────────────────────────────────");
                println!("Total installed plugins: {}\n", count);
            }
            PluginCommands::New {
                name,
                template,
                out,
            } => {
                let target_dir = out.unwrap_or_else(|| PathBuf::from(&name));
                std::fs::create_dir_all(&target_dir)?;

                let manifest = uru_plugin_abi::NPackManifest {
                    name: name.clone(),
                    version: "1.0.0".to_string(),
                    author: "Developer Name <developer@example.com>".to_string(),
                    license: "MIT OR Apache-2.0".to_string(),
                    homepage: "https://example.com/my-plugin".to_string(),
                    target_os: std::env::consts::OS.to_string(),
                    target_arch: std::env::consts::ARCH.to_string(),
                    capabilities: vec!["CHUNK_TRANSFORM".to_string(), format!("{}_ACCEL", template.to_uppercase())],
                    description: format!("URU {} acceleration plugin for {}", template.to_uppercase(), name),
                    detailed_description: format!("Detailed explanation of what {} does, its underlying transform algorithm, and compression/speed impact.", name),
                    how_to_use: format!("Step-by-step instructions: 1. Place or install into plugins directory. 2. Use with supported extensions or CLI flag --plugin {}.", name),
                    supported_extensions: vec![".dat".to_string(), ".bin".to_string()],
                    payload_hash_blake3: String::new(),
                };

                let manifest_json = serde_json::to_string_pretty(&manifest)?;
                std::fs::write(target_dir.join("manifest.json"), manifest_json)?;

                match template.to_lowercase().as_str() {
                    "cuda" => {
                        let cu_src =
                            include_str!("../../../../pdk/examples/cuda_starter/cuda_plugin.cu");
                        let cmake_src =
                            include_str!("../../../../pdk/examples/cuda_starter/CMakeLists.txt");
                        std::fs::write(target_dir.join("cuda_plugin.cu"), cu_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding CUDA starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, cuda_plugin.cu, CMakeLists.txt");
                    }
                    "rust" => {
                        let cargo_toml =
                            include_str!("../../../../pdk/examples/rust_starter/Cargo.toml")
                                .replace("uru-sample-rust-plugin", &name);
                        let lib_rs =
                            include_str!("../../../../pdk/examples/rust_starter/src/lib.rs")
                                .replace("uru-rust-starter-plugin", &name);
                        let src_dir = target_dir.join("src");
                        std::fs::create_dir_all(&src_dir)?;
                        std::fs::write(target_dir.join("Cargo.toml"), cargo_toml)?;
                        std::fs::write(src_dir.join("lib.rs"), lib_rs)?;
                        println!(
                            "✔ Scaffolding Rust cdylib starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created Cargo.toml, src/lib.rs, manifest.json");
                    }
                    "fintech" | "finance" => {
                        let c_src =
                            include_str!("../../../../pdk/templates/fintech_orderbook_tick/plugin_main.c")
                                .replace("uru-fin-orderbook", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/templates/fintech_orderbook_tick/CMakeLists.txt")
                                .replace("uru_fin_orderbook", &name);
                        std::fs::write(target_dir.join("plugin_main.c"), c_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding FinTech / HFT order book starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.c, CMakeLists.txt");
                    }
                    "healthcare" | "medical" | "dicom" => {
                        let c_src =
                            include_str!("../../../../pdk/templates/healthcare_dicom_imaging/plugin_main.c")
                                .replace("uru-med-dicom", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/templates/healthcare_dicom_imaging/CMakeLists.txt")
                                .replace("uru_med_dicom", &name);
                        std::fs::write(target_dir.join("plugin_main.c"), c_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding Healthcare DICOM imaging starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.c, CMakeLists.txt");
                    }
                    "geospatial" | "gis" | "lidar" => {
                        let c_src =
                            include_str!("../../../../pdk/templates/geospatial_lidar_las/plugin_main.c")
                                .replace("uru-geo-lidar", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/templates/geospatial_lidar_las/CMakeLists.txt")
                                .replace("uru_geo_lidar", &name);
                        std::fs::write(target_dir.join("plugin_main.c"), c_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding Geospatial LiDAR point cloud starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.c, CMakeLists.txt");
                    }
                    "ai" | "tensors" | "ml" => {
                        let c_src =
                            include_str!("../../../../pdk/templates/ai_tensor_quantizer/plugin_main.c")
                                .replace("uru-ai-tensor-shuffler", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/templates/ai_tensor_quantizer/CMakeLists.txt")
                                .replace("uru_ai_tensor_shuffler", &name);
                        std::fs::write(target_dir.join("plugin_main.c"), c_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding AI / Safetensors neural weight starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.c, CMakeLists.txt");
                    }
                    "security" | "hsm" => {
                        let c_src =
                            include_str!("../../../../pdk/templates/security_hsm_signer/plugin_main.c")
                                .replace("uru-sec-hsm", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/templates/security_hsm_signer/CMakeLists.txt")
                                .replace("uru_sec_hsm", &name);
                        std::fs::write(target_dir.join("plugin_main.c"), c_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding Security HSM & PKCS#11 starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.c, CMakeLists.txt");
                    }
                    "cpp" | "c++" => {
                        let cpp_src =
                            include_str!("../../../../pdk/examples/cpp_starter/plugin_main.cpp")
                                .replace("uru-fin-tick", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/examples/cpp_starter/CMakeLists.txt")
                                .replace("uru_fin_tick", &name);
                        std::fs::write(target_dir.join("plugin_main.cpp"), cpp_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding Modern C++20 (std::span & RAII) starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.cpp, CMakeLists.txt");
                    }
                    "python" | "py" => {
                        let py_src =
                            include_str!("../../../../pdk/examples/python_starter/genomics_plugin.py")
                                .replace("uru-bio-genomics", &name);
                        std::fs::write(target_dir.join("plugin.py"), py_src)?;
                        println!(
                            "✔ Scaffolding Python rapid prototyping plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin.py");
                    }
                    _ => {
                        let c_src =
                            include_str!("../../../../pdk/examples/c_starter/plugin_main.c")
                                .replace("uru-c-starter-transform", &name);
                        let cmake_src =
                            include_str!("../../../../pdk/examples/c_starter/CMakeLists.txt")
                                .replace("uru_sample_c_plugin", &name);
                        std::fs::write(target_dir.join("plugin_main.c"), c_src)?;
                        std::fs::write(target_dir.join("CMakeLists.txt"), cmake_src)?;
                        println!(
                            "✔ Scaffolding C starter plugin in '{}'",
                            target_dir.display()
                        );
                        println!("  - Created manifest.json, plugin_main.c, CMakeLists.txt");
                    }
                }

                println!("\nNext Steps:");
                println!("  1. cd {}", target_dir.display());
                println!(
                    "  2. Edit manifest.json to describe what your plugin does and how to use it"
                );
                println!("  3. Build dynamic library (.dll / .so)");
                println!("  4. Run 'uru plugin package -m manifest.json -p <library> -k <key.pem> -o {}.npack'\n", name);
            }
            PluginCommands::Package {
                manifest,
                payload,
                key,
                out,
            } => {
                let manifest_content = std::fs::read_to_string(&manifest)?;
                let mut manifest_obj: uru_plugin_abi::NPackManifest =
                    serde_json::from_str(&manifest_content)?;

                let payload_bytes = std::fs::read(&payload)?;
                let hash_hex = blake3::hash(&payload_bytes).to_hex().to_string();
                manifest_obj.payload_hash_blake3 = hash_hex.clone();

                let key_bytes = std::fs::read(&key)?;
                let key_slice: [u8; 32] = if key_bytes.len() == 32 {
                    let mut b = [0u8; 32];
                    b.copy_from_slice(&key_bytes);
                    b
                } else if key_bytes.len() >= 64 {
                    let hex_str = String::from_utf8_lossy(&key_bytes);
                    decode_hex_32(&hex_str).ok_or_else(|| {
                        anyhow::anyhow!(
                            "Private key file must contain 32 raw bytes or 64 hex characters"
                        )
                    })?
                } else {
                    anyhow::bail!("Invalid private key length: expected 32 bytes");
                };

                let signing_key = ed25519_dalek::SigningKey::from_bytes(&key_slice);
                let npack_bytes = uru_plugin_abi::NPackBuilder::build(
                    &manifest_obj,
                    &payload_bytes,
                    &signing_key,
                )?;

                if let Some(parent) = out.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&out, &npack_bytes)?;

                let pubkey_hex = hex_encode(&signing_key.verifying_key().to_bytes());
                println!("✔ Successfully packaged signed .npack capability container:");
                println!("  ├─ Output: {}", out.display());
                println!(
                    "  ├─ Name: {} (v{})",
                    manifest_obj.name, manifest_obj.version
                );
                println!("  ├─ Payload Blake3: {}", hash_hex);
                println!(
                    "  ├─ Container Size: {} bytes (Raw: {} bytes)",
                    npack_bytes.len(),
                    payload_bytes.len()
                );
                println!("  └─ Signed With Public Key: {}\n", pubkey_hex);
            }
            PluginCommands::Verify { npack, key } => {
                let npack_bytes = std::fs::read(&npack)?;
                let pubkey_bytes = match key {
                    Some(k_str) => {
                        let k_path = PathBuf::from(&k_str);
                        if k_path.exists() {
                            let raw = std::fs::read(&k_path)?;
                            if raw.len() == 32 {
                                let mut arr = [0u8; 32];
                                arr.copy_from_slice(&raw);
                                Some(arr)
                            } else {
                                decode_hex_32(&String::from_utf8_lossy(&raw))
                            }
                        } else {
                            decode_hex_32(&k_str)
                        }
                    }
                    None => None,
                };

                let (manifest, payload) = uru_plugin_abi::NPackLoader::verify_and_unpack(
                    &npack_bytes,
                    pubkey_bytes.as_ref(),
                )?;

                println!(
                    "✔ Cryptographic signature & hash integrity VERIFIED for '{}':",
                    npack.display()
                );
                println!("  ├─ Name: {}", manifest.name);
                println!("  ├─ Version: {}", manifest.version);
                if !manifest.author.is_empty() {
                    println!("  ├─ Author: {}", manifest.author);
                }
                if !manifest.license.is_empty() {
                    println!("  ├─ License: {}", manifest.license);
                }
                if !manifest.homepage.is_empty() {
                    println!("  ├─ Homepage: {}", manifest.homepage);
                }
                println!(
                    "  ├─ Target OS / Arch: {} / {}",
                    manifest.target_os, manifest.target_arch
                );
                println!("  ├─ Capabilities: [{}]", manifest.capabilities.join(", "));
                if !manifest.supported_extensions.is_empty() {
                    println!(
                        "  ├─ Supported Extensions: [{}]",
                        manifest.supported_extensions.join(", ")
                    );
                }
                println!("  ├─ Summary: {}", manifest.description);
                if !manifest.detailed_description.is_empty() {
                    println!(
                        "  ├─ What It Does:\n     {}",
                        manifest.detailed_description.replace('\n', "\n     ")
                    );
                }
                if !manifest.how_to_use.is_empty() {
                    println!(
                        "  ├─ How To Use:\n     {}",
                        manifest.how_to_use.replace('\n', "\n     ")
                    );
                }
                println!("  ├─ Payload Blake3: {}", manifest.payload_hash_blake3);
                println!("  └─ Unpacked Payload Size: {} bytes\n", payload.len());
            }
        },
        Commands::Identify { file, json } => {
            let res = uru_pronom::PronomMatcher::identify_file(&file)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&res)?);
            } else {
                println!("\x1b[1;36m═══════════════════════════════════════════════════════════════════\x1b[0m");
                println!("\x1b[1;33m 🔍 URU PRONOM FORMAT IDENTIFICATION REPORT\x1b[0m");
                println!("\x1b[1;36m═══════════════════════════════════════════════════════════════════\x1b[0m");
                println!("Target File:     {}", file.display());
                println!("PUID:            \x1b[1;32m{}\x1b[0m", res.puid);
                println!("Format Name:     {}", res.format_name);
                println!("MIME Type:       {}", res.mime_type);
                println!("Taxonomy:        {:?}", res.category);
                println!("Risk Level:      {:?}", res.risk_level);
                println!("Confidence:      {:?}", res.confidence);
                println!("Precompressed:   {}", res.is_precompressed);
                println!("Codec Recom.:    {:?}", res.recommended_codec);
                if res.extension_mismatch {
                    println!("\x1b[1;31m⚠️  WARNING: Extension mismatch detected! (True format != declared extension)\x1b[0m");
                }
                if res.is_cloaked {
                    println!("\x1b[1;41;37m 🚨 CRITICAL SECURITY ALERT: Cloaked executable disguised as document/media! 🚨 \x1b[0m");
                }
                if res.is_polyglot {
                    println!("\x1b[1;33m⚠️  Polyglot detected! Multiple container formats match this bitstream.\x1b[0m");
                }
                if res.slack_space_detected {
                    println!("\x1b[1;33m⚠️  Slack space detected! {} trailing bytes beyond logical EOF.\x1b[0m", res.slack_bytes_count);
                }
                if let Some(ref succ) = res.successor_name {
                    println!("Recommended Migration Target: \x1b[1;36m{}\x1b[0m", succ);
                }
                println!();
            }
        }
        Commands::Audit { archive, json } => {
            let rep = UruEngine::audit_archive(&archive)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&rep)?);
            } else {
                println!("\x1b[1;36m═══════════════════════════════════════════════════════════════════\x1b[0m");
                println!("\x1b[1;33m 🏛️  URU ARCHIVE INTELLIGENCE & PRESERVATION AUDIT\x1b[0m");
                println!("\x1b[1;36m═══════════════════════════════════════════════════════════════════\x1b[0m");
                println!("Archive:                 {}", rep.archive_path);
                println!("Files Audited:           {}", rep.total_files);
                println!(
                    "Uncompressed Payload:    {} bytes",
                    rep.total_uncompressed_bytes
                );
                let health_color = if rep.preservation.health_score >= 80 {
                    "\x1b[1;32m"
                } else if rep.preservation.health_score >= 50 {
                    "\x1b[1;33m"
                } else {
                    "\x1b[1;31m"
                };
                println!(
                    "Preservation Score:      {}{}/100\x1b[0m",
                    health_color, rep.preservation.health_score
                );
                println!(
                    "  ├─ Low Risk (Archival):  {}",
                    rep.preservation.low_risk_count
                );
                println!(
                    "  ├─ Medium Risk:          {}",
                    rep.preservation.medium_risk_count
                );
                println!(
                    "  ├─ High Risk (Obsolete): {}",
                    rep.preservation.high_risk_count
                );
                println!(
                    "  └─ Critical Hazards:     {}",
                    rep.preservation.critical_risk_count
                );

                if !rep.compliance.alerts.is_empty() {
                    println!("\n\x1b[1;31mRegulatory Compliance Findings:\x1b[0m");
                    for alert in &rep.compliance.alerts {
                        println!(
                            "  🚨 [{}] {}: {}",
                            alert.severity, alert.title, alert.description
                        );
                        for f in alert.affected_files.iter().take(3) {
                            println!("     - {}", f);
                        }
                        if alert.affected_files.len() > 3 {
                            println!("     - ... and {} more", alert.affected_files.len() - 3);
                        }
                    }
                } else {
                    println!("\n\x1b[1;32m✔ No regulatory compliance violations or cloaked threats found.\x1b[0m");
                }

                if !rep.preservation.migration_advisories.is_empty() {
                    println!("\n\x1b[1;33mFormat Migration & Obsolescence Advisories:\x1b[0m");
                    for adv in &rep.preservation.migration_advisories {
                        println!(
                            "  • {} ({}) -> Recommend: \x1b[1;36m{}\x1b[0m",
                            adv.file_name, adv.current_format, adv.recommended_successor
                        );
                    }
                }
                println!();
            }
        }
        Commands::Carve { archive, out_dir } => {
            println!(
                "Scanning raw sectors for PRONOM signatures in '{}'...",
                archive.display()
            );
            let salvaged = UruEngine::salvage_corrupt_archive(&archive, &out_dir)?;
            println!("\x1b[1;32m✔ Forensic file carving complete!\x1b[0m");
            println!("  ├─ Total Files Salvaged: {}", salvaged.len());
            println!("  └─ Output Directory:     {}\n", out_dir.display());
            for file in salvaged.iter().take(10) {
                println!(
                    "  • [{}] {} (offset 0x{:x}, ~{} bytes)",
                    file.puid, file.suggested_filename, file.offset, file.length
                );
            }
            if salvaged.len() > 10 {
                println!(
                    "  • ... and {} additional salvaged files.",
                    salvaged.len() - 10
                );
            }
        }
        Commands::Dlp { target, redact } => {
            println!(
                "🛡 [URU DLP] Auditing '{}' for credentials, tokens, and private keys...",
                target.display()
            );
            let start = Instant::now();
            let mut total_findings = 0usize;

            fn audit_path(p: &std::path::Path, redact: bool, total: &mut usize) {
                if p.is_dir() {
                    if let Ok(entries) = std::fs::read_dir(p) {
                        for e in entries.flatten() {
                            audit_path(&e.path(), redact, total);
                        }
                    }
                } else if p.is_file() {
                    let file_name = p.file_name().unwrap_or_default().to_string_lossy();
                    if let Ok(content) = std::fs::read(p) {
                        let findings = uru_policy::DlpScanner::scan_content(&file_name, &content);
                        if !findings.is_empty() {
                            println!("\n  📄 File: {}", p.display());
                            for f in &findings {
                                *total += 1;
                                println!(
                                    "     Line {:4} [{:?}] {}: {}",
                                    f.line_number, f.confidence, f.kind, f.masked_snippet
                                );
                            }
                            if redact {
                                let (redacted_bytes, count) =
                                    uru_policy::DlpScanner::redact_secrets(&file_name, &content);
                                if count > 0 {
                                    if let Ok(()) = std::fs::write(p, &redacted_bytes) {
                                        println!(
                                            "     ✔ Redacted {} sensitive token(s) in place.",
                                            count
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }

            audit_path(&target, redact, &mut total_findings);
            println!(
                "\n───────────────────────────────────────────────────────────────────────────────"
            );
            if total_findings == 0 {
                println!(
                    "✔ Audit Complete: 0 sensitive credentials or private keys detected ({:.2}s).",
                    start.elapsed().as_secs_f64()
                );
            } else {
                println!(
                    "⚠️  Audit Complete: Found {} potential secret(s) across target ({:.2}s).",
                    total_findings,
                    start.elapsed().as_secs_f64()
                );
            }
        }
        Commands::Diff {
            archive_a,
            archive_b,
            emit_patch,
            json,
        } => {
            let diff = UruEngine::diff_archives(&archive_a, &archive_b)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&diff)?);
            } else {
                println!("\x1b[1;36m═══════════════════════════════════════════════════════════════════\x1b[0m");
                println!("\x1b[1;33m 🔍 URU ARCHIVE SEMANTIC DIFF & DELTA REPORT\x1b[0m");
                println!("\x1b[1;36m═══════════════════════════════════════════════════════════════════\x1b[0m");
                println!("Baseline (A):       {}", diff.archive_a);
                println!("Target   (B):       {}", diff.archive_b);
                println!(
                    "Files:              {} in A -> {} in B",
                    diff.total_files_a, diff.total_files_b
                );
                println!(
                    "Payload Size:       {} bytes -> {} bytes (Net Delta: {:+} bytes)",
                    diff.total_bytes_a, diff.total_bytes_b, diff.net_byte_delta
                );
                println!(
                    "Content Similarity: \x1b[1;32m{:.1}%\x1b[0m",
                    diff.content_similarity_percentage
                );
                println!("Identical Unchanged: {}", diff.unchanged_entries_count);

                if !diff.added_entries.is_empty() {
                    println!(
                        "\n\x1b[1;32m+ ADDED ENTRIES ({}):\x1b[0m",
                        diff.added_entries.len()
                    );
                    for e in diff.added_entries.iter().take(8) {
                        println!(
                            "  + {} ({} bytes, format: {})",
                            e.name,
                            e.uncompressed_size,
                            e.format_name.as_deref().unwrap_or("?")
                        );
                    }
                    if diff.added_entries.len() > 8 {
                        println!(
                            "  + ... and {} more added entries",
                            diff.added_entries.len() - 8
                        );
                    }
                }

                if !diff.removed_entries.is_empty() {
                    println!(
                        "\n\x1b[1;31m- REMOVED ENTRIES ({}):\x1b[0m",
                        diff.removed_entries.len()
                    );
                    for e in diff.removed_entries.iter().take(8) {
                        println!("  - {} ({} bytes)", e.name, e.uncompressed_size);
                    }
                    if diff.removed_entries.len() > 8 {
                        println!(
                            "  - ... and {} more removed entries",
                            diff.removed_entries.len() - 8
                        );
                    }
                }

                if !diff.modified_entries.is_empty() {
                    println!(
                        "\n\x1b[1;33m~ MODIFIED & EVOLVED ENTRIES ({}):\x1b[0m",
                        diff.modified_entries.len()
                    );
                    for e in diff.modified_entries.iter().take(10) {
                        if e.is_format_migration {
                            println!(
                                "  ⚡ {} ({:+} bytes) -> \x1b[1;36m{}\x1b[0m",
                                e.name,
                                e.size_delta,
                                e.migration_note.as_deref().unwrap_or("migrated")
                            );
                        } else {
                            println!(
                                "  ~ {} ({} -> {} bytes, delta: {:+} bytes)",
                                e.name, e.size_a, e.size_b, e.size_delta
                            );
                        }
                    }
                    if diff.modified_entries.len() > 10 {
                        println!(
                            "  ~ ... and {} more modified entries",
                            diff.modified_entries.len() - 10
                        );
                    }
                }
                println!();
            }

            if let Some(patch_path) = emit_patch {
                println!("📦 [URU] Synthesizing incremental binary delta patch (.urpatch)...");
                let start = Instant::now();
                let report =
                    uru_core::patch::UruPatcher::create_patch(&archive_a, &archive_b, &patch_path)?;
                let elapsed = start.elapsed();
                println!(
                    "✔ Delta patch generated successfully in {:.3}s",
                    elapsed.as_secs_f64()
                );
                println!("  ├─ Patch File:    {}", report.patch_path);
                println!(
                    "  ├─ Patch Size:    {:.2} KB ({} bytes)",
                    report.patch_size_bytes as f64 / 1024.0,
                    report.patch_size_bytes
                );
                println!("  ├─ Novel Chunks:  {}", report.novel_chunks);
                println!("  ├─ Reused Chunks: {}", report.reused_chunks);
                println!(
                    "  └─ Reuse Ratio:   \x1b[1;32m{:.1}%\x1b[0m of blocks reused from base",
                    report.reuse_ratio_pct
                );
            }
        }
        Commands::Patch { base, patch, out } => {
            println!(
                "🩹 [URU] Applying delta patch '{}' to base '{}'...",
                patch.display(),
                base.display()
            );
            let start = Instant::now();
            let report = uru_core::patch::UruPatcher::apply_patch(&base, &patch, &out)?;
            let elapsed = start.elapsed();
            println!(
                "✔ Target archive successfully reconstructed in {:.3}s",
                elapsed.as_secs_f64()
            );
            println!("  ├─ Output File:   {}", report.target_path);
            println!("  ├─ Files Built:   {}", report.total_files_reconstructed);
            println!(
                "  ├─ Total Bytes:   {:.2} MB ({} bytes)",
                report.total_bytes_reconstructed as f64 / (1024.0 * 1024.0),
                report.total_bytes_reconstructed
            );
            println!("  └─ BLAKE3 Hash:   {}", report.verified_blake3);
        }
        Commands::Sfx { archive, out } => {
            let sfx_path = out.clone().unwrap_or_else(|| archive.with_extension("exe"));
            println!(
                "⚙ [URU] Converting '{}' into standalone SFX executable...",
                archive.display()
            );
            let total_size = UruEngine::convert_to_sfx(&archive, &sfx_path)?;
            println!(
                "✔ Successfully created Self-Extracting Executable (SFX): '{}' ({:.2} MB)",
                sfx_path.display(),
                total_size as f64 / (1024.0 * 1024.0)
            );
        }
        Commands::Sweep {
            target,
            top,
            min_size_mb,
            older_than_days,
            evict,
            target_dir,
            restore,
            out,
            dry_run,
            json,
        } => {
            if let Some(restore_path) = restore {
                println!(
                    "📦 [URU SWEEP] Restoring evicted directory from '{}'...",
                    restore_path.display()
                );
                let start = Instant::now();
                let restored_bytes =
                    uru_core::TriageScanner::restore_evicted(&restore_path, out.as_deref())?;
                println!(
                    "✔ Restoration complete in {:.2}s: restored {:.2} MB ({} bytes)",
                    start.elapsed().as_secs_f64(),
                    restored_bytes as f64 / (1024.0 * 1024.0),
                    restored_bytes
                );
                return Ok(());
            }

            if let Some(specific_dir) = target_dir {
                let archive_out = specific_dir.with_extension("zur");
                println!(
                    "🧹 [URU SWEEP] Evicting specific directory '{}' -> '{}'...",
                    specific_dir.display(),
                    archive_out.display()
                );
                let report = uru_core::TriageScanner::compress_and_evict(
                    &specific_dir,
                    &archive_out,
                    dry_run,
                )?;
                println!(
                    "✔ Eviction complete: reclaimed {:.2} MB ({:.1}% disk savings)",
                    report.savings_bytes as f64 / (1024.0 * 1024.0),
                    report.savings_percent
                );
                println!("  ├─ Archive:  {}", report.archive_path.display());
                println!("  └─ Stub:     {}", report.stub_path.display());
                return Ok(());
            }

            println!(
                "🧹 [URU SWEEP] Triaging storage bloat under '{}'...",
                target.display()
            );
            let options = uru_core::SweepOptions {
                top_n: top,
                min_size_bytes: min_size_mb * 1024 * 1024,
                older_than: older_than_days.map(|d| std::time::Duration::from_secs(d * 86400)),
                max_depth: 5,
            };

            let report = uru_core::TriageScanner::scan(&target, &options)?;

            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }

            println!("\x1b[1;36m════════════════════════════════════════════════════════════════════════════════════════\x1b[0m");
            println!("\x1b[1;33m 🧹 URU STORAGE TRIAGE & SPACE-HOG SWEEP REPORT\x1b[0m");
            println!("\x1b[1;36m════════════════════════════════════════════════════════════════════════════════════════\x1b[0m");
            println!("  Root Target:          {}", report.target_root.display());
            println!(
                "  Scanned Footprint:    {:.2} MB across {} files & {} directories",
                report.total_bytes as f64 / (1024.0 * 1024.0),
                report.scanned_files,
                report.scanned_dirs
            );
            println!(
                "  Potential Savings:    \x1b[1;32m{:.2} MB\x1b[0m across top {} space hogs\n",
                report.potential_savings_bytes as f64 / (1024.0 * 1024.0),
                report.top_candidates.len()
            );

            if report.top_candidates.is_empty() {
                println!(
                    "  ✔ No directories exceeded threshold of {} MB.",
                    min_size_mb
                );
                return Ok(());
            }

            println!(
                "  {:<12} {:<10} {:<20} {:<6} {}",
                "SIZE", "FILES", "CATEGORY", "EVICT?", "PATH"
            );
            println!("  {}", "─".repeat(84));
            for c in &report.top_candidates {
                let size_str = format!("{:.1} MB", c.size_bytes as f64 / (1024.0 * 1024.0));
                let evict_rec = if c.is_recommended {
                    "\x1b[1;32m[YES]\x1b[0m"
                } else {
                    " [NO]"
                };
                println!(
                    "  {:<12} {:<10} {:<20} {:<6} {}",
                    size_str,
                    c.file_count,
                    c.category.to_string(),
                    evict_rec,
                    c.relative_path
                );
            }
            println!("  {}", "─".repeat(84));

            if evict {
                println!("\n🚀 Evicting recommended space hogs into .zur archives...");
                let mut total_reclaimed = 0u64;
                for c in &report.top_candidates {
                    if c.is_recommended {
                        let archive_out = c.path.with_extension("zur");
                        print!("  • Evicting {} ... ", c.relative_path);
                        match uru_core::TriageScanner::compress_and_evict(
                            &c.path,
                            &archive_out,
                            dry_run,
                        ) {
                            Ok(ev) => {
                                println!(
                                    "\x1b[1;32mDONE\x1b[0m (saved {:.1} MB, {:.0}%)",
                                    ev.savings_bytes as f64 / (1024.0 * 1024.0),
                                    ev.savings_percent
                                );
                                total_reclaimed += ev.savings_bytes;
                            }
                            Err(e) => {
                                println!("\x1b[1;31mFAILED\x1b[0m: {}", e);
                            }
                        }
                    }
                }
                println!(
                    "\n✔ Total reclaimed disk space: \x1b[1;32m{:.2} MB\x1b[0m",
                    total_reclaimed as f64 / (1024.0 * 1024.0)
                );
            } else {
                println!("\n💡 Tip: Run with `\x1b[1;36muru sweep --evict\x1b[0m` to compress & evict recommended directories,");
                println!("        or `\x1b[1;36muru sweep --target-dir <path> --evict\x1b[0m` to evict a specific folder.");
            }
        }
        Commands::Cdr {
            target,
            out,
            in_place,
        } => {
            println!(
                "🛡 [URU CDR] Content Disarm & Reconstruction: auditing '{}'...",
                target.display()
            );
            let start = Instant::now();
            let mut total_threats = 0usize;
            let mut total_files = 0usize;

            fn sanitize_recursive(
                p: &std::path::Path,
                out: Option<&std::path::Path>,
                in_place: bool,
                threats: &mut usize,
                files: &mut usize,
            ) -> anyhow::Result<()> {
                if p.is_dir() {
                    for entry in std::fs::read_dir(p)? {
                        let e = entry?;
                        sanitize_recursive(&e.path(), out, in_place, threats, files)?;
                    }
                } else if p.is_file() {
                    *files += 1;
                    let file_name = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let raw = std::fs::read(p)?;
                    let (clean_bytes, report) =
                        uru_policy::CdrSanitizer::sanitize_document(&file_name, &raw)
                            .map_err(|e| anyhow::anyhow!("CDR error: {}", e))?;

                    if report.disarmed {
                        println!("  📄 Document: {}", p.display());
                        for t in &report.threats {
                            *threats += 1;
                            println!(
                                "     \x1b[1;31m⚠ [{}]\x1b[0m {}",
                                t.threat_type, t.description
                            );
                        }

                        let dest_path = if in_place {
                            p.to_path_buf()
                        } else if let Some(out_dir) = out {
                            if out_dir.is_dir() {
                                out_dir.join(&file_name)
                            } else {
                                out_dir.to_path_buf()
                            }
                        } else {
                            let stem = p.file_stem().unwrap_or_default().to_string_lossy();
                            let ext = p.extension().unwrap_or_default().to_string_lossy();
                            p.with_file_name(format!("{}.clean.{}", stem, ext))
                        };

                        std::fs::write(&dest_path, &clean_bytes)?;
                        println!(
                            "     \x1b[1;32m✔ Disarmed document written to '{}'\x1b[0m\n",
                            dest_path.display()
                        );
                    }
                }
                Ok(())
            }

            sanitize_recursive(
                &target,
                out.as_deref(),
                in_place,
                &mut total_threats,
                &mut total_files,
            )?;
            println!(
                "───────────────────────────────────────────────────────────────────────────────"
            );
            if total_threats == 0 {
                println!("✔ CDR Scan Complete: 0 active macros, ActiveX, or script threats detected across {} file(s) ({:.2}s).", total_files, start.elapsed().as_secs_f64());
            } else {
                println!("✔ CDR Complete: Neutralized \x1b[1;32m{}\x1b[0m malicious/active threat(s) across {} document(s) ({:.2}s).", total_threats, total_files, start.elapsed().as_secs_f64());
            }
        }
        Commands::Salvage { archive, out_dir } => {
            println!(
                "🚨 [URU] Engaging dual-anchor stream salvage on '{}'...",
                archive.display()
            );
            let start = Instant::now();
            let file = std::fs::File::open(&archive)?;
            let mut salvage_reader = uru_core::zur_core::ZurReader::open_salvage(file)?;
            let destination = out_dir.clone().unwrap_or_else(|| PathBuf::from("."));
            std::fs::create_dir_all(&destination)?;

            let mut recovered_count = 0usize;
            let mut recovered_bytes = 0u64;

            for entry in salvage_reader.entries().to_vec() {
                if entry.entry_type == 0 {
                    // FILE
                    let rel_path = salvage_reader
                        .get_path(entry.entry_id)
                        .unwrap_or(&entry.name)
                        .to_string();
                    let target_path = destination.join(&rel_path);
                    if let Some(parent) = target_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let mut data = Vec::new();
                    if salvage_reader.read_entry(&entry, &mut data).is_ok() {
                        if std::fs::write(&target_path, &data).is_ok() {
                            recovered_count += 1;
                            recovered_bytes += data.len() as u64;
                            println!(
                                "  ✔ Recovered: {} ({:.1} KB)",
                                rel_path,
                                data.len() as f64 / 1024.0
                            );
                        }
                    }
                }
            }

            let elapsed = start.elapsed();
            println!(
                "\n✔ Stream salvage completed in {:.3}s",
                elapsed.as_secs_f64()
            );
            println!("  ├─ Rescued Files: {}", recovered_count);
            println!(
                "  ├─ Total Payload: {:.2} MB ({} bytes)",
                recovered_bytes as f64 / (1024.0 * 1024.0),
                recovered_bytes
            );
            println!("  └─ Destination:   {}", destination.display());
        }
        Commands::SearchBlind {
            archive,
            keyword,
            password,
            search_key,
        } => {
            println!(
                "🔍 [SSE] Executing Blind Index search on '{}'...",
                archive.display()
            );
            let start = Instant::now();
            let file = std::fs::File::open(&archive)?;
            let reader = if let Some(ref pwd) = password {
                uru_core::zur_core::ZurReader::open_with_password(file, pwd)?
            } else {
                uru_core::zur_core::ZurReader::open(file)?
            };

            let matching_ids = if let Some(ref hex_key) = search_key {
                let clean = hex_key.trim();
                if clean.len() != 64 {
                    return Err(anyhow::anyhow!(
                        "Search key must be exactly 64 hex characters (32 bytes)"
                    ));
                }
                let mut key = [0u8; 32];
                for i in 0..32 {
                    key[i] = u8::from_str_radix(&clean[i * 2..i * 2 + 2], 16)
                        .map_err(|e| anyhow::anyhow!("Invalid hex digit in search key: {}", e))?;
                }
                reader.query_blind_index(&key, &keyword)
            } else {
                reader.search_blind(&keyword)
            };

            let elapsed = start.elapsed();
            println!(
                "✔ Search completed in {:.3} ms (Matched {} entries):",
                elapsed.as_secs_f64() * 1000.0,
                matching_ids.len()
            );

            for id in matching_ids {
                if let Some(entry) = reader.get_entry(id) {
                    let rel_path = reader.get_path(id).unwrap_or(&entry.name);
                    println!(
                        "  ├─ Entry #{}: {} ({:.1} KB)",
                        id,
                        rel_path,
                        entry.file_size as f64 / 1024.0
                    );
                } else {
                    println!("  ├─ Entry #{} (Encrypted)", id);
                }
            }
        }
        Commands::Cbom { archive } => {
            let file = std::fs::File::open(&archive)?;
            let mut reader = uru_core::zur_core::ZurReader::open(file)?;
            let cbom = reader.cbom()?;
            let json = serde_json::to_string_pretty(&cbom)?;
            println!("{}", json);
        }
        Commands::CloudInspect { url } => {
            println!("🌐 [Cloud Direct] Connecting to remote endpoint: {}", url);
            let start = Instant::now();
            let mut reader = uru_vfs::HttpRangeReader::connect(&url)?;
            let summary = reader.inspect_archive()?;
            let elapsed = start.elapsed();

            println!(
                "✔ Remote Archive Inspected in {:.2} ms (Transferred only metadata):",
                elapsed.as_secs_f64() * 1000.0
            );
            println!("  ├─ Endpoint: {}", summary.url);
            println!(
                "  ├─ Remote Size: {:.2} MB ({} bytes)",
                summary.total_size as f64 / (1024.0 * 1024.0),
                summary.total_size
            );
            println!("  ├─ Total Entries: {}", summary.entry_count);
            println!(
                "  ├─ Uncompressed Content: {:.2} MB",
                summary.total_raw_bytes as f64 / (1024.0 * 1024.0)
            );
            println!("  ├─ Chunking Engine: {}", summary.cdc_profile);
            println!(
                "  ├─ Encrypted: {}",
                if summary.encrypted {
                    "YES (XChaCha20-Poly1305 / ML-KEM)"
                } else {
                    "NO (Plaintext blocks)"
                }
            );
            println!(
                "  ├─ Homomorphic Seal (LtHash16): {}",
                if summary.has_lthash {
                    "Present (O(1) verified)"
                } else {
                    "None"
                }
            );
            println!(
                "  ├─ Blind Index (SSE): {}",
                if summary.has_blind_index {
                    "Active (Searchable)"
                } else {
                    "None"
                }
            );
            println!(
                "  └─ Vortex Columnar (FSST/ALP): {}",
                if summary.has_vortex_columnar {
                    "Enabled (Transcoded)"
                } else {
                    "None"
                }
            );
        }
        Commands::CloudLs { url } => {
            println!("🌐 [Cloud Direct] Hydrating remote index for: {}", url);
            let mut reader = uru_vfs::HttpRangeReader::connect(&url)?;
            let summary = reader.inspect_archive()?;

            println!("Index of {}:", summary.url);
            println!("{:<8} {:<12} {}", "TYPE", "SIZE", "PATH");
            println!("{:-<8} {:-<12} {:-<40}", "", "", "");
            for e in summary.entries {
                let kind = if e.is_dir { "DIR" } else { "FILE" };
                let sz_str = if e.is_dir {
                    "-".to_string()
                } else {
                    format!("{:.1} KB", e.size as f64 / 1024.0)
                };
                println!("{:<8} {:<12} {}", kind, sz_str, e.path);
            }
        }
        Commands::CloudCat {
            url,
            path,
            password,
            out,
        } => {
            println!("🌐 [Cloud Direct] Streaming file '{}' from: {}", path, url);
            let start = Instant::now();
            let mut reader = uru_vfs::HttpRangeReader::connect(&url)?;
            let data = reader.fetch_file(&path, password.as_deref())?;
            let elapsed = start.elapsed();

            println!(
                "✔ Retrieved {} bytes in {:.2} ms with zero full-archive download!",
                data.len(),
                elapsed.as_secs_f64() * 1000.0
            );
            if let Some(out_path) = out {
                std::fs::write(&out_path, &data)?;
                println!("✔ Saved to: {}", out_path.display());
            } else {
                if let Ok(text) = std::str::from_utf8(&data) {
                    println!("{}", text);
                } else {
                    println!(
                        "Binary data ({} bytes). Specify -o <out_file> to save.",
                        data.len()
                    );
                }
            }
        }
        Commands::View {
            target,
            entry,
            lines,
            all,
            cols,
        } => {
            let max_lines = if all { usize::MAX } else { lines };
            view::run_quicklook(&target, entry.as_deref(), max_lines, cols)?;
        }
        Commands::Slim { input, output, yes } => {
            if !input.exists() {
                anyhow::bail!("Input archive '{}' does not exist", input.display());
            }

            let out_path = output.unwrap_or_else(|| {
                let stem = input.file_stem().unwrap_or_default().to_string_lossy();
                input.with_file_name(format!("{}_slim.zur", stem))
            });

            println!(
                "🔍 [Cruft Scanner] Inspecting archive '{}' for disposable cruft...",
                input.display()
            );
            let file = std::fs::File::open(&input)?;
            let reader = uru_core::zur_core::ZurReader::open(file)
                .map_err(|e| anyhow::anyhow!("Failed to open .zur archive: {}", e))?;

            let active_tiers: std::collections::HashSet<uru_core::CruftTier> = [
                uru_core::CruftTier::VirtualEnvs,
                uru_core::CruftTier::BuildCaches,
                uru_core::CruftTier::OsResidue,
                uru_core::CruftTier::EditorAndTemp,
                uru_core::CruftTier::DevArtifacts,
            ]
            .into_iter()
            .collect();

            let entries = reader.entries().to_vec();
            let mut all_archive_paths = std::collections::HashSet::new();
            for entry in &entries {
                if let Some(p) = reader.get_path(entry.entry_id) {
                    all_archive_paths.insert(p.to_string());
                }
            }

            let mut preview_count = 0;
            let mut preview_bytes = 0u64;
            for entry in &entries {
                if let Some(p) = reader.get_path(entry.entry_id) {
                    if uru_core::CruftScanner::evaluate_archive_path(
                        p,
                        entry.entry_type == 1,
                        &all_archive_paths,
                        &active_tiers,
                    )
                    .is_some()
                    {
                        preview_count += 1;
                        preview_bytes += entry.file_size;
                    }
                }
            }

            if preview_count == 0 {
                println!("✨ Archive is already slim and clean: 0 cruft entries found.");
                return Ok(());
            }

            println!("\n🧹 [Cruft Scanner] Identified {} disposable cruft entries ({:.2} MB reclaimable).",
                preview_count,
                preview_bytes as f64 / (1024.0 * 1024.0)
            );
            println!("⚠️  WARNING - AT YOUR OWN RISK:");
            println!(
                "   Pruned dependencies will be omitted from '{}'.",
                out_path.display()
            );
            println!(
                "   Your original archive '{}' will NEVER be modified or deleted.\n",
                input.display()
            );

            let proceed = if yes {
                true
            } else {
                print!("Proceed with writing slimmed archive? [y/N]: ");
                use std::io::Write;
                let _ = std::io::stdout().flush();
                let mut line = String::new();
                if std::io::stdin().read_line(&mut line).is_ok() {
                    line.trim().eq_ignore_ascii_case("y") || line.trim().eq_ignore_ascii_case("yes")
                } else {
                    false
                }
            };

            if !proceed {
                println!("Slimming cancelled by user.");
                return Ok(());
            }

            let start = Instant::now();
            let _report = UruEngine::slim_zur_archive(&input, &out_path, None)?;
            let elapsed = start.elapsed();

            let in_size = std::fs::metadata(&input)?.len();
            let out_size = std::fs::metadata(&out_path)?.len();
            let savings = in_size.saturating_sub(out_size);

            println!(
                "\n✔ Successfully generated slimmed archive in {:.3}s:",
                elapsed.as_secs_f64()
            );
            println!(
                "  ├─ Original: {:.2} MB",
                in_size as f64 / (1024.0 * 1024.0)
            );
            println!(
                "  ├─ Slimmed:  {:.2} MB",
                out_size as f64 / (1024.0 * 1024.0)
            );
            println!(
                "  ├─ Reclaimed Space: {:.2} MB ({:.1}%)",
                savings as f64 / (1024.0 * 1024.0),
                (savings as f64 / in_size.max(1) as f64) * 100.0
            );
            println!("  └─ Output:   {}", out_path.display());
        }
        Commands::Config {
            disable_easter_eggs,
            enable_easter_eggs,
            show: _,
        } => {
            if disable_easter_eggs {
                easter_eggs::set_easter_eggs_enabled(false)?;
                println!("  \x1b[1;32m✔\x1b[0m Playful Easter eggs and celebratory animations have been \x1b[1;31mdisabled\x1b[0m.");
                println!("    CLI output will remain strictly professional and quiet.");
            } else if enable_easter_eggs {
                easter_eggs::set_easter_eggs_enabled(true)?;
                println!("  \x1b[1;32m✔\x1b[0m Playful Easter eggs and celebratory animations have been \x1b[1;32menabled\x1b[0m.");
            } else {
                let enabled = easter_eggs::are_easter_eggs_enabled();
                let state = easter_eggs::load_user_state();
                println!("\x1b[1mURU System Configuration:\x1b[0m");
                println!(
                    "  • Easter Eggs & Novelty Animations: {}",
                    if enabled {
                        "\x1b[1;32mEnabled\x1b[0m"
                    } else {
                        "\x1b[1;31mDisabled\x1b[0m"
                    }
                );
                println!(
                    "  • Master Guild Edition:             {}",
                    if state.is_master_edition {
                        "\x1b[1;33mActive\x1b[0m"
                    } else {
                        "Standard"
                    }
                );
                println!("  • User State Directory:             {}", easter_eggs::get_uru_user_dir().display());
            }
        }
        Commands::Neo { red_pill, force } => {
            if !easter_eggs::are_easter_eggs_enabled() {
                println!("  \x1b[1;33m[URU]\x1b[0m Playful Easter eggs and novelty animations are currently disabled.");
                println!("  To re-enable: \x1b[1muru config --enable-easter-eggs\x1b[0m (or unset URU_NO_EASTER_EGGS).");
                return Ok(());
            }
            easter_eggs::MatrixEngine::run(red_pill, force)?;
        }
        Commands::AuntIrma => {
            if !easter_eggs::are_easter_eggs_enabled() {
                println!("  \x1b[1;33m[URU]\x1b[0m Playful Easter eggs and novelty animations are currently disabled.");
                println!("  To re-enable: \x1b[1muru config --enable-easter-eggs\x1b[0m (or unset URU_NO_EASTER_EGGS).");
                return Ok(());
            }
            easter_eggs::ItCrowdEngine::run_aunt_irma();
        }
        Commands::TurnItOffAndOnAgain => {
            if !easter_eggs::are_easter_eggs_enabled() {
                println!("  \x1b[1;33m[URU]\x1b[0m Playful Easter eggs and novelty animations are currently disabled.");
                println!("  To re-enable: \x1b[1muru config --enable-easter-eggs\x1b[0m (or unset URU_NO_EASTER_EGGS).");
                return Ok(());
            }
            easter_eggs::ItCrowdEngine::run_turn_it_off_and_on_again();
        }
        Commands::UpgradeMaster { name, force } => {
            if !easter_eggs::are_easter_eggs_enabled() {
                println!("  \x1b[1;33m[URU]\x1b[0m Playful Easter eggs and novelty animations are currently disabled.");
                println!("  To re-enable: \x1b[1muru config --enable-easter-eggs\x1b[0m (or unset URU_NO_EASTER_EGGS).");
                return Ok(());
            }
            easter_eggs::MastersGuildEngine::run_upgrade(name, force)?;
        }
        Commands::ShipOfTheseus {
            archive,
            prefix,
            suffix,
            output,
        } => {
            if !easter_eggs::are_easter_eggs_enabled() {
                println!("  \x1b[1;33m[URU]\x1b[0m Playful Easter eggs and novelty animations are currently disabled.");
                println!("  To re-enable: \x1b[1muru config --enable-easter-eggs\x1b[0m (or unset URU_NO_EASTER_EGGS).");
                return Ok(());
            }
            easter_eggs::TheseusEngine::transform_archive(
                &archive,
                &prefix,
                &suffix,
                output.as_deref(),
            )?;
        }
    }

    Ok(())
}

fn sniff_clipboard_match(hashes: &[(&str, &str)]) {
    if let Some(text) = get_clipboard_text() {
        let trimmed = text.trim();
        for (algo, expected) in hashes {
            if trimmed.eq_ignore_ascii_case(expected) {
                let display_hex = if expected.len() > 16 {
                    format!("{}...", &expected[..16])
                } else {
                    expected.to_string()
                };
                println!(
                    "  ✔ Integrity Verified: {} matches system clipboard string [{}]",
                    algo, display_hex
                );
                return;
            }
        }
    }
}

fn get_clipboard_text() -> Option<String> {
    if let Ok(val) = std::env::var("URU_CLIPBOARD") {
        if !val.trim().is_empty() {
            return Some(val);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = std::process::Command::new("wl-paste").output() {
            if output.status.success() {
                if let Ok(s) = String::from_utf8(output.stdout) {
                    if !s.trim().is_empty() {
                        return Some(s);
                    }
                }
            }
        }
        if let Ok(output) = std::process::Command::new("xclip")
            .args(["-o", "-selection", "clipboard"])
            .output()
        {
            if output.status.success() {
                if let Ok(s) = String::from_utf8(output.stdout) {
                    if !s.trim().is_empty() {
                        return Some(s);
                    }
                }
            }
        }
    }

    None
}

fn decode_hex_32(s: &str) -> Option<[u8; 32]> {
    let s = s.trim();
    if s.len() != 64 {
        return None;
    }
    let mut arr = [0u8; 32];
    for i in 0..32 {
        let byte = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
        arr[i] = byte;
    }
    Some(arr)
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn parse_key_val(s: &str) -> Result<(String, String), String> {
    s.split_once('=')
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .ok_or_else(|| format!("Invalid metadata format: '{}'. Expected KEY=VALUE", s))
}
