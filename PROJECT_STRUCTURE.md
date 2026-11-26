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
├── LICENSE              # Apache-2.0 (Format/Core/CLI/PDK) + GPL-3.0-or-later (Official GUIs)
├── NOTICE               # Mandatory Apache-2.0 §4(d) attribution (Saleesh / Sumatra Singularity)
├── TRADEMARKS.md        # Reserved brand & replica protection policy ("URU", "ZUR", logos)
└── PROJECT_STRUCTURE.md # This guide
```

---

## 🛠️ Directory Breakdown & Ownership

### 1. `URU Utility/` (Core Rust Engine & Workspace)
The 15-crate Rust workspace comprising the core archiving engine, formats, and frontends (`version = "0.4.2-beta1"`):
- `uru-core/`: Core compression, extraction, FastCDC deduplication, solid archive grouping, and streaming pipeline.
- `uru-cli/`: Unified command-line tool `uru` and shell entrypoints.
- `uru-gui-linux/` & `uru-gui-macos/`: Native cross-platform GUIs powered by Slint and shared `uru-app-state/`.
- `uru-vfs/`: Virtual File System abstraction allowing transparent archive navigation and mount points.
- `uru-crypto/`: BLAKE3, ML-KEM-1024, ChaCha20-Poly1305 AEAD, and Argon2id key derivation.
- `uru-policy/`: Dynamic licensing, telemetry governor, and policy enforcement.
- `uru-codec/`, `uru-hardware/`, `uru-manifest/`, `uru-pronom/`, `uru-plugin-abi/`, `uru-ffi/`, `uru-sfx/`: Hardware codecs, PRONOM format detection, C-ABI plugin interface, C FFI library (`liburu`), and self-extracting stub (`uru-sfx`).
- `Cargo.toml`: Root workspace configuration connecting all 15 crates.

> **LLM Note**: Always compile using `CARGO_TARGET_DIR=/home/saleeshwsl2/.cache/cargo_target` to keep the workspace free of compilation intermediates.

### 2. `ZUR Format/` (Zero-Overhead Container Standard)
The reference specifications and implementations for the `.zur` format:
- `crates/`: Rust crates (`zur-core`, etc.) for zero-copy parsing, block addressing, and random-access reading of ZUR files.
- `libzur-minimal/`: Zero-dependency C99 reference reader library with C header `zur.h`.
- `README.md`: Overview of wire-format layout, headers, and trailer indexes (see `docs/ZUR_CONTAINER_SPECIFICATION.md` for full byte-level spec).

### 3. `platforms/` (Native OS Shells & Packaging)
Platform-native shell integrations and installer packages:
- `windows/`:
  - `Uru.App/`: Native Windows WPF application (.NET 10 / Fluent Design UI).
  - `Uru.ShellExt/`: Windows Explorer `IExplorerCommand` shell extension.
  - `installer/`: Inno Setup scripts (`uru_setup.iss`, `uru_setup_arm64.iss`) and staging scripts generating `uru-v0.4.2-beta1-windows-*-setup.exe`.
- `linux/`:
  - `debian/`, `flatpak/`, `snap/`: Linux distribution packaging metadata, desktop entries, and AppImage/Deb builders.
- `macos/`:
  - `Uru.app/`, `Uru.iconset/`, `package_macos.sh`: Scaffolding and packager for macOS application bundles.

### 4. `pdk/` (Plugin Development Kit)
SDK and plugins for extending URU with external algorithms and archive formats:
- `include/`: C/C++ ABI headers (`uru_plugin.h`).
- `rust/`: Rust plugin development support crate (`uru-pdk`).
- `python/`: Python binding wrappers (`uru_pdk`).
- `examples/` & `templates/`: Starter skeletons and domain-specific plugin templates.
- `plugins/` & `packages/`: Official plugins (e.g., `uru_vfs_macos`, `uru_fin_tick`, `uru_lidar_spatial`, `uru_tensor_shuffler`).

### 5. `Academic Research/` (Papers & Reproducibility, git-ignored)
Scientific manuscripts, benchmark telemetry, and research bundles:
- `Papers/`:
  - `JOSS_URU_Software_Paper.md` (plus `.docx`, `pdf/`, `latex/`): Journal of Open Source Software manuscript.
  - `DCC_AI_Tensor_Bitshuffle_Paper.md` (plus `.docx`, `pdf/`, `latex/`): IEEE Data Compression Conference manuscript.
  - `FAST_Storage_Triage_Paper.md` (plus `.docx`, `pdf/`, `latex/`): USENIX FAST Storage Triage manuscript.
- `Benchmarks_And_Data/`: Frozen empirical benchmark results (`db26_tier1_basic_results.json`, `dcc_tensor_results.json`, `triage_results.json`), tensors, ablation scripts, and verification manifests.
- `Methodology/` & `uru_research_papers_and_benchmarks_v1.2.zur`: Experimental methodology and packed research archive.

### 6. `DungBeetle26/` (Benchmark Suite)
Standardized benchmarking corpus management and canonical `.zur` benchmark packages:
- `benchmark_db26.py`, `benchmark_advanced_capabilities.py`: Automated runners comparing URU against 7-Zip, Zstandard, and XZ.
- `fetch_dungbeetle.py`, `verify_dungbeetle.py`, `package_dungbeetle.py`: Corpus acquisition, verification, and `.zur` packaging scripts.
- `packages/`: Frozen `dungbeetle26_tier1_basic_v0.7.1.zur` and `dungbeetle26_tier2_standard_v0.7.1.zur` packages with `SHA256SUMS.txt`.
- `results/`, `TIER1_BASIC_INFO.md`, `TIER2_STANDARD_INFO.md`: Corpus composition, byte counts, and empirical results.

### 7. `dist/` (Release Distribution Archives, git-ignored)
Authoritative output directory containing all 16 frozen production packages (CLI tarballs/zips, `.deb`, `.AppImage`, macOS GUI bundles, Windows setup installers, DungBeetle26 Tier 1 & Tier 2 `.zur` corpora, `uru_research_papers_and_benchmarks_v1.2.zur`, and `URU_STL_files_v0.72.zur`), alongside `DISTRIBUTION_MANIFEST.md`, `README.md`, `DISCLAIMER.txt`, and `SHA256SUMS.txt`.
> **LLM Note**: Do not leave uncompressed distribution folders (`dist_cli_binaries`, `dist_gui`, `dist_installer`) on disk. All frozen release artifacts live in `dist/`.

### 8. `scripts/` (DevOps, Verification & Release Pipeline)
- `package_distributions.py`, `package_all_cli.py`, `package_all_gui.py`, `package_research_bundle.py`: Multi-platform and research packaging scripts.
- `verify_public_cleanliness.py`, `verify_compatibility_harness.py`, `verify_distribution_freshness.py`: Automated IP quarantine, container compatibility, and release verification suites.
- `generate_joss_tables.py`, `io_calibrate.py`, `sync_versions.py`, `update_release_checksums.py`: Benchmark table synchronization, NVMe I/O calibration, version syncing, and checksum tools.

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
  - `LICENSING_AND_IP_STRATEGY.md`: Open platform licensing (`Apache-2.0` + `NOTICE`), `GPL-3.0` GUI terms, `CC-BY-4.0` benchmarks, and trademark governance.
  - `ECOSYSTEM_AND_INTEGRATION.md`: Ecosystem integrations and interoperability specifications.
  - `PROJECT_CONTINUITY_AND_IP_DOSSIER.md` & `PATENT_AND_RESEARCH_SPECIFICATION.md`: Continuity ledger and patent claims (git-ignored).
- **Packaging Templates (`docs/packaging/`):**
  - `liburu.pc`, `libzur.pc`: Standard pkg-config definitions for Linux/UNIX distribution.
- **Reproducibility Harness (`docs/research_papers_and_benchmarks/`):**
  - `REPRODUCIBILITY.md`, `benchmarks/`: Peer-review benchmark scripts, CSV/JSON telemetry, and `Dockerfile.reproduce`.
- **Archival Dossiers (`docs/archive/`, git-ignored):**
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
4. **No Intermediate Clutter**: Do not leave uncompressed distribution staging trees (`dist_cli_binaries`, `dist_gui`, `dist_installer`, `platforms/linux/Uru.AppDir`, `platforms/linux/debian/usr`, `platforms/windows/Uru.App/{bin,obj}`) or extracted corpus/bundle trees (`Academic Research/Benchmarks_And_Data/DungBeetle26`, `Academic Research/uru_research_papers_and_benchmarks_v1.2`) on disk. All frozen release packages live in `dist/`.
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

