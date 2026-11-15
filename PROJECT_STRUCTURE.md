# URU Project Structure & Navigation Guide

> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Project Contact & Organization:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
> **Target Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)  

This document serves as an authoritative architectural roadmap and LLM navigation guide for the **URU** and **ZUR** ecosystem. When inspecting, building, or modifying this repository, consult this index to locate files quickly and avoid unnecessary token consumption.

---

## 📁 Repository Overview

```
.
├── URU Utility/         # 15 modular Rust crates powering the URU archiving engine, CLI, & GUI
├── ZUR Format/          # ZUR container format: C99 reference reader & Rust zur-core crate
├── platforms/           # Platform-specific shells (Windows WPF, Linux Slint, macOS bundle)
├── pdk/                 # Plugin Development Kit (APIs in C/Rust/Python + official plugins)
├── Academic Research/   # Scientific manuscripts (JOSS, DCC, FAST), telemetry, & reproduction suite
├── DungBeetle26/        # Standardized benchmarking corpus harness & measurement suite
├── dist/                # Pre-packaged distributions, native installers, and SHA-256 sums
├── scripts/             # Release automation, packaging, telemetry, & validation scripts
├── docs/                # Canonical documentation center (specs, handbooks, web portal, archives)
├── release_windows/     # Ephemeral Windows x86_64 installer build staging directory (git-ignored)
├── release_windows_arm64/# Ephemeral Windows ARM64 installer build staging directory (git-ignored)
├── CHANGELOG.md         # Full project version history
├── LICENSE              # PolyForm Noncommercial 1.0.0 (Master's) + Apache 2.0 (Community)
└── PROJECT_STRUCTURE.md # This guide
```

---

## 🛠️ Directory Breakdown & Ownership

### 1. `URU Utility/` (Core Rust Engine & Workspaces)
The multi-crate Rust workspace comprising the core functionality:
- `uru-core/`: Core compression, extraction, deduplication, solid archive grouping, and streaming pipeline.
- `uru-cli/`: The unified command-line tool `uru` (commands: `a`, `x`, `t`, `l`, `d`, `b`, `ablate`, `calibrate`).
- `uru-gui/`: Native cross-platform GUI implementation powered by Slint.
- `uru-vfs/`: Virtual File System abstraction allowing transparent archive navigation and mount points.
- `uru-crypto/`: AES-256-GCM, Argon2id key derivation, and content-hash verification.
- `uru-policy/`: Dynamic licensing, telemetry governor, and policy enforcement (Free vs Master's edition).
- `uru-pronom/`: PRONOM file format identification database integration (signature matching).
- `uru-sparse/`: Sparse-file handling, block-level holes, and filesystem hole-punching.
- `Cargo.toml`: Root workspace configuration connecting all 15 crates.

> **LLM Note**: Always compile using `CARGO_TARGET_DIR=/home/saleeshwsl2/.cache/cargo_target` to keep the workspace free of compilation intermediates.

### 2. `ZUR Format/` (Zero-Overhead Container Standard)
The reference specifications and implementations for the `.zur` format:
- `zur-core/`: Pure Rust library for zero-copy parsing, block addressing, and random-access reading of ZUR files.
- `libzur-minimal/`: Zero-dependency C99 reference reader library with C header `zur.h`.
- `spec/`: Formal byte-level specification of headers, trailer indexes, and stream envelopes.

### 3. `platforms/` (Native OS Shells & Packaging)
Platform-native shell integrations and installer packages:
- `windows/`:
  - `Uru.App/`: Native Windows WPF application (.NET 9 / Fluent Design UI).
  - `installer/uru_setup.iss`: Inno Setup 7 compilation script generating `Uru-Setup-v0.4.0.exe`.
- `linux/`:
  - `debian/`: Debian package definitions (`control`, changelog, rules).
  - `desktop/`: `.desktop` entries and MIME type associations.
- `macos/`:
  - `Uru.app/`: Scaffolding for macOS application bundles.

### 4. `pdk/` (Plugin Development Kit)
SDK and plugins for extending URU with external algorithms and archive formats:
- `include/`: C/C++ ABI headers (`uru_plugin.h`).
- `crates/`: Rust plugin development support library.
- `python/`: Python binding wrappers.
- `plugins/`: Official plugins (e.g., `uru_vfs_macos`, custom format parsers).

### 5. `Academic Research/` (Papers & Reproducibility)
Scientific manuscripts, benchmark telemetry, and ablation suites:
- `Papers/`:
  - `JOSS_URU_Software_Paper.md`: Journal of Open Source Software paper.
  - `DCC_Paper_2026.tex`: IEEE Data Compression Conference LaTeX manuscript.
  - `FAST_Paper_2026.tex`: USENIX File and Storage Technologies LaTeX manuscript.
  - `Transactions_on_Storage_Paper_2026.tex`: ACM Transactions on Storage manuscript.
- `Benchmarks_And_Data/`:
  - `db26_tier1_basic_results.json`: Frozen empirical benchmark data across Tier 1 corpus.
  - `ablate_density_gap.py`: Canonical 4-stage empirical ablation test script.
  - `generate_joss_tables.py`: Synchronizer for markdown & LaTeX benchmark tables.
- `Methodology/`: Formal experimental setup and validation criteria.

### 6. `DungBeetle26/` (Benchmark Suite)
Standardized benchmarking corpus management:
- `benchmark_db26.py`: Comprehensive automated runner comparing URU against 7-Zip, Zstandard, and XZ.
- `fetch_dungbeetle.py`: Script to download standardized public datasets.
- `TIER1_BASIC_INFO.md`, `TIER2_STANDARD_INFO.md`: Corpus composition and byte counts.

### 7. `dist/` (Release Distribution Archives)
Authoritative output directory containing all frozen production binaries, installer executables, and `SHA256SUMS.txt`.
> **LLM Note**: Do not delete or recreate arbitrary `dist_*` directories. All release artifacts live here.

### 8. `scripts/` (DevOps & Release Pipeline)
- `package_distributions.py`: Full multi-platform packaging pipeline.
- `generate_joss_tables.py`: Table generation and manuscript synchronization.
- `io_calibrate.py`: I/O calibrator measuring sequential NVMe throughput for academic benchmarks.
- `sync_versions.py`: Synchronizes semantic version strings across all crates, scripts, and docs.

### 9. `docs/` (Canonical Documentation & Knowledge Center)
The **sole authoritative documentation hub** for the entire project:
- `docs/README.md`: Master documentation index and navigation directory.
- **Core Specifications:**
  - `SYSTEMS_ARCHITECTURE.md`: Deep architectural dive into memory tiers, thread pool, and I/O channels.
  - `ZUR_CONTAINER_SPECIFICATION.md`: Byte-level container layout, 4 MiB blocks, chunk descriptor tables, and Reed-Solomon parity.
  - `CRYPTOGRAPHIC_SPECIFICATION.md`: Post-quantum Kyber-1024, BLAKE3, ChaCha20-Poly1305, Argon2id.
  - `DISTRIBUTED_COMPUTING_SPEC.md`: P2P mesh distribution, consistent hashing DHT ring, gossip replication.
  - `WINDOWS_INTEGRATION_AND_INSTALLER.md`: ShellExt, sparse packages, Inno Setup engine.
  - `DEVELOPER_HANDBOOK.md`: Contributor guide, build setups, and C-ABI workflows.
  - `PLUGIN_DEVELOPMENT_GUIDE.md` & `INDUSTRY_PLUGIN_GUIDE.md`: C-ABI PDK reference and domain applications.
  - `PROJECT_STATUS_AND_ROADMAP.md`: Release roadmap, sprint milestones, and component statuses.
  - `LICENSING_AND_IP_STRATEGY.md`: Dual-licensing model, commercial terms, and trademark governance.
  - `PROJECT_CONTINUITY_AND_IP_DOSSIER.md`: Master architectural and intellectual property continuity ledger.
  - `PATENT_AND_RESEARCH_SPECIFICATION.md`: Formal patent claims, algorithms, and technical novelties.
- **Packaging Templates (`docs/packaging/`):**
  - `liburu.pc`, `libzur.pc`: Standard pkg-config definitions for Linux/UNIX distribution.
- **Archival Dossiers (`docs/archive/`):**
  - `feedback/`: Technical feedback PDFs, review notes, and storage brainstorms.
  - `presentations/`: `URU_Executive_Showcase.pptx`.
  - `manuals/`: `THE_URU_BIBLE.docx`, `RECENT_UPDATES.docx`.
  - `historical_papers/`: Early whitepapers, patent brainstorms, and historical drafts.
- **Web Portal (GitHub Pages):**
  - `index.html`, `CNAME`, `robots.txt`, `sitemap.xml`, `logo.png`, `sumatra_logo.png`, `sumatra_banner.jpg`.

### 10. `release_windows/` & `release_windows_arm64/` (Ephemeral Build Staging)
Temporary build-staging directories ignored by git (`.gitignore`).
- **Purpose:** Used strictly by `platforms/windows/installer/stage_release.sh` to assemble compiled binaries (`uru.exe`, `UruApp.exe`, `UruShellExt.dll`), icons, and clean docs before invoking Inno Setup (`uru_setup.iss`).
- **Rule:** Never edit, commit, or manually store documents in these directories. All canonical documents reside in `docs/`.

---

## 🔒 Golden Rules for LLM / Vibecoding Agents

1. **Strictly No GitHub Push**: Never run `git push` under any circumstances without explicit user instruction. All commits must remain local on branch `main`.
2. **Target Repository**: The official target repository is `https://github.com/sumatrasys/ZUR-URU` under organization **Sumatra Singularity**.
3. **Project Architect & Contact**: Project Architect is **Saleesh** (`github.com/saleesh4u`); Project Contact is **Sumatra Singularity** (`github.com/sumatrasys`).
4. **No Intermediate Clutter**: Do not leave uncompressed distribution folders (`dist_cli_binaries`, `dist_gui`, `dist_installer`) or extracted corpus trees (`Academic Research/DungBeetle26`) on disk. All frozen release packages live in `dist/`.
5. **Rust Target Directory**: Always specify `CARGO_TARGET_DIR=/home/saleeshwsl2/.cache/cargo_target` during builds to avoid polluting crate directories with intermediate files.

---

## 🔄 Smooth Session Resumption Runbook (For New AI Sessions)

When starting or resuming a chat session:
1. **Check Working State**:
   ```bash
   git status
   ```
   Ensure branch is `main`. All development commits remain local.
2. **Quick Health Check**:
   ```bash
   CARGO_TARGET_DIR=/home/saleeshwsl2/.cache/cargo_target cargo check --workspace --manifest-path "URU Utility/Cargo.toml"
   ```
3. **Academic Data Integrity Check**:
   ```bash
   python3 scripts/generate_joss_tables.py \
     --json "Academic Research/Benchmarks_And_Data/db26_tier1_basic_results.json" \
     --outdir "Academic Research/Benchmarks_And_Data/joss_generated" \
     --expect-trials 5 --manifest-bytes 516266718 \
     --check-text "Academic Research/Papers/JOSS_URU_Software_Paper.md"
   ```
4. **Key Documents to Read**:
   - `PROJECT_STRUCTURE.md` (This file — high-level roadmap)
   - `docs/DEVELOPER_HANDBOOK.md` (Engineering handbook and runbook)
   - `docs/PROJECT_STATUS_AND_ROADMAP.md` (Detailed status and sprint goals)
   - `CHANGELOG.md` (Recent updates and version history)

