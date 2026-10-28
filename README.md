# URU — Universal aRchiving Utility

<p align="center">
  <img src="docs/logo.png" alt="URU Logo" width="180">
</p>

<p align="center">
  <strong>The Next-Generation Systems Archiving Suite & ZUR Container Engine</strong><br>
  <em>Hardware-saturating SIMD compression, content-defined chunking (FastCDC), BLAKE3 Merkle integrity verification, Reed-Solomon self-healing erasure coding, zero-trust security quarantine, and fluent desktop integration.</em>
</p>

<p align="center">
  <a href="URU%20Utility/LICENSE-MIT"><img src="https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg" alt="License"></a>
  <img src="https://img.shields.io/badge/Rust-1.80%2B-orange.svg" alt="Rust Edition 2021">
  <img src="https://img.shields.io/badge/.NET-10.0%20WPF-purple.svg" alt=".NET 10 WPF">
  <img src="https://img.shields.io/badge/C-C99%20Standard-brightgreen.svg" alt="Pure C99">
  <img src="https://img.shields.io/badge/Tests-114%2F114%20Passing-success.svg" alt="114 Tests Passing">
  <img src="https://img.shields.io/badge/Platform-Windows%2011%20%7C%20Linux-informational.svg" alt="Platforms">
  <img src="https://img.shields.io/badge/Security-Safe--by--Default-success.svg" alt="Security Safe by Default">
</p>

---

## 🧭 Repository Structure

```
URU/
├── URU Utility/              # Rust workspace — Core Systems Archiving Suite (10 crates)
│   ├── crates/
│   │   ├── uru-core/         # Universal format engine, SFX generator, and Git auditor
│   │   ├── uru-codec/        # CompressionEngine (Store, Deflate, Zstd, LZ4, LZMA2, Columnar)
│   │   ├── uru-crypto/       # Single-pass SIMD multi-hash tee (BLAKE3 + SHA-256 + XXH64, LtHash)
│   │   ├── uru-hardware/     # Genuine CPUID prober (AVX-512/AVX2/AES-NI), GPU & RAM Governor
│   │   ├── uru-policy/       # Zero-trust security: Zip Slip defense, DLP secrets, CDR sanitization
│   │   ├── uru-pronom/       # PRONOM signature format identifier & cloaked executable detector
│   │   ├── uru-vfs/          # Virtual Filesystem engine (ProjFS / FUSE / WinFsp)
│   │   ├── uru-plugin-abi/   # Frozen C-ABI v1 plugin loader & signed .npack capability packs
│   │   ├── uru-manifest/     # Desktop lifecycle manager & zero-residue system uninstallation
│   │   ├── uru-ffi/          # C dynamic library (liburu.so / uru.dll, include/uru.h)
│   │   └── uru-cli/          # High-performance native CLI binary (`uru`) with 14 subcommands
│   └── bindings/python/      # uru-py universal Python ctypes wrapper
│
├── ZUR Format/               # Next-Generation ZUR Container Engine
│   ├── crates/
│   │   ├── zur-spec/         # Container specification, frame constants, and binary schemas
│   │   └── zur-core/         # FastCDC content chunking, BLAKE3 Merkle tree, Cauchy RS16 self-healing
│   └── libzur-minimal/       # Zero-allocation, zero-heap C99 reader library + libarchive adapter
│
├── platforms/
│   ├── windows/              # Native Windows 10 & Windows 11 Subsystem
│   │   ├── Uru.App/          # Modern WPF .NET 10 Desktop Application (Dual-pane, SpaceLens, MasterKey)
│   │   ├── Uru.ShellExt/     # Dual COM Shell Extension (IExplorerCommand + IContextMenu3)
│   │   └── installer/        # Inno Setup 7 single-file installer & Authenticode signing scripts
│   └── linux/                # Linux Packaging & Desktop Integration
│       ├── build_deb.sh      # Automated Debian / Ubuntu package builder (.deb)
│       └── debian/           # Desktop entries, icons, man pages, and shell completions
│
├── pdk/                      # Plugin Development Kit (PDK)
│   ├── include/uru_plugin.h  # Frozen C-ABI header (ABI Version 1)
│   ├── packages/             # Pre-compiled .npack capability packs (DNA, Audio, Fin, LiDAR, Scrub, Tensor)
│   ├── plugins/              # Source code for reference capability packages
│   └── examples/             # C, C++, Rust, and NVIDIA CUDA starter templates
│
├── scripts/                  # Cross-platform installation and setup scripts
│   ├── install.sh            # Linux/macOS one-line installer
│   ├── install.ps1           # Windows PowerShell automated setup
│   └── clean_uru_residues.bat# Standalone zero-residue registry/cache purge script
│
├── docs/                     # Public Technical Specifications & Developer Guides
│   ├── ZUR_CONTAINER_SPECIFICATION.md   # Complete ZUR binary container wire format
│   ├── PLUGIN_DEVELOPMENT_GUIDE.md      # Writing external capability packs in C/Rust/CUDA
│   ├── WINDOWS_INTEGRATION_AND_INSTALLER.md # Windows shell extension & installer architecture
│   ├── DISTRIBUTED_COMPUTING_SPEC.md   # Distributed CAS & cluster compression specification
│   └── packaging/                       # pkg-config definitions (liburu.pc, libzur.pc)
│
├── CONTRIBUTING.md           # Contribution guidelines, coding standards, and PR process
├── CHANGELOG.md              # Historical version release notes (Keep a Changelog format)
└── README.md                 # Public ecosystem overview and documentation index
```

---

## ⚡ Architectural Highlights & Capabilities

| Capability | Legacy Archivers (7-Zip, WinRAR, Tar, Zip) | URU & ZUR Ecosystem |
|---|---|---|
| **Container Deduplication** | Coarse solid blocks (requires full recompression) | **FastCDC Stream Deduplication:** Fine-grained content-defined chunking (16KB–64KB) |
| **Bitrot Resilience** | None (1-bit corruption ruins entire solid stream) | **Reed-Solomon RS16 Self-Healing:** Cauchy & Additive FFT parity repairs damaged blocks in-place |
| **Integrity Verification** | End-of-file CRC-32 (prone to hash collisions) | **BLAKE3 Merkle Tree:** Per-chunk multi-hash tree verified concurrently across all CPU threads |
| **Path Traversal Defense** | Historical vulnerabilities to Zip-Slip & null bytes | **Safe-by-Default Quarantine:** Strict path sanitization, sets permissions, rejects NTFS ADSs |
| **Format Auditing** | Extension-based guessing | **PRONOM Binary Identification:** DROID-compliant byte signature scanning & cloaked executable alerts |
| **File Lock Diagnostics** | Generic "File in Use" OS dialogs | **MasterKey Win32 Handle Unlocker:** Diagnoses and safely terminates processes holding locks |
| **Disk Space Analytics** | Requires separate utility (TreeSize / WizTree) | **SpaceLens Analyzer:** Integrated treemap and space consumption visualizer for archives |
| **RAM Governance** | Vulnerable to Out-Of-Memory thrashing / zip-bombs | **Dynamic RAM Governor:** Continuously tracks physical RAM & throttles threads to prevent freezing |
| **Hardware Acceleration** | Basic multithreading | **Hardware SIMD Prober:** Automatic CPUID vector extension dispatch (AVX-512, AVX2, AES-NI) |
| **Desktop Experience** | Cluttered legacy Win32 dialogs | **Modern Windows 11 GUI:** Fluent dark/light theme switcher, dual-pane view, high-DPI scaling |
| **Modular Extensibility**| Closed source / monolithic builds | **PDK Capability Packs (.npack):** Load external plugins (NVIDIA CUDA, Intel QAT, Neural filters) |
| **Binary Delta Patching** | Full archive replacements | **FastCDC Binary Diff (.urpatch):** Generates bit-exact delta patches across versioned releases |

---

## 📚 Technical Specifications & Documentation Index

The following specifications provide detailed documentation for users, integrators, and developers:

| Document | Description |
|---|---|
| **[docs/DEVELOPER_HANDBOOK.md](docs/DEVELOPER_HANDBOOK.md)** | **Master Developer Handbook & Resumption Bible:** Quick-start runbooks, zero-tolerance release build commands, prerequisites, test suites, key source file maps, and architectural gotchas. |
| **[docs/PROJECT_STATUS_AND_ROADMAP.md](docs/PROJECT_STATUS_AND_ROADMAP.md)** | **Project Status & Engineering Roadmap:** Operational control log, release status (v0.3.3), solved bugs/RCAs, technical debt, and 4-tier future development roadmap. |
| **[docs/SYSTEMS_ARCHITECTURE.md](docs/SYSTEMS_ARCHITECTURE.md)** | **Systems Architecture Blueprint:** 10-crate modular workspace, asynchronous I/O engine, dynamic RAM governor, and safe-by-default threat model. |
| **[docs/ZUR_CONTAINER_SPECIFICATION.md](docs/ZUR_CONTAINER_SPECIFICATION.md)** | **ZUR Container Specification:** Complete binary layout, frame headers, FastCDC chunking parameters, BLAKE3 Merkle trees, Cauchy Reed-Solomon parity matrices, and the pure C99 reader API (`libzur-minimal`). |
| **[docs/PLUGIN_DEVELOPMENT_GUIDE.md](docs/PLUGIN_DEVELOPMENT_GUIDE.md)** | **Plugin Development Guide (PDK):** Frozen C-ABI (`uru_plugin.h`), ABI v1 memory ownership model, `.npack` packaging, reference capability packs, and tutorials for C, Rust, and NVIDIA CUDA plugins. |
| **[docs/WINDOWS_INTEGRATION_AND_INSTALLER.md](docs/WINDOWS_INTEGRATION_AND_INSTALLER.md)** | **Windows Integration & Packaging Architecture:** Dual COM Shell Extension (`UruShellExt.dll`), dynamic 16x16 icon generation, silent CLI execution, WPF .NET 10 GUI, and Inno Setup 7 single-file installer. |
| **[docs/DISTRIBUTED_COMPUTING_SPEC.md](docs/DISTRIBUTED_COMPUTING_SPEC.md)** | **Distributed Computing Specification:** Clustered CAS storage, demand-paged tiered caching, and parallel distributed compression across network nodes. |
| **[docs/LICENSING_AND_IP_STRATEGY.md](docs/LICENSING_AND_IP_STRATEGY.md)** | **Strategic Licensing & IP Strategy:** Open-source dual MIT / Apache-2.0 governance, zero-copyleft invariants, and corporate monetization readiness. |
| **[CONTRIBUTING.md](CONTRIBUTING.md)** | **Contribution Guidelines:** Development environment setup, Git branching, Conventional Commits, code formatting standards, and pull request verification. |
| **[CHANGELOG.md](CHANGELOG.md)** | **Version Changelog:** Detailed historical release notes adhering to the Keep a Changelog standard. |

---

## 💻 Desktop Application Features (Windows GUI)

The URU Desktop GUI is a native, self-contained **.NET 10 WPF** application optimized for Windows 10 and Windows 11:

* **Dual-Pane File Manager:** Toggle between single-pane explorer and dual-pane side-by-side view for rapid archiving, comparing, and extraction.
* **Dynamic Theme Switcher:** Seamlessly switch between Dark Theme (Deep Slate `#0F172A`) and Light Theme (Clean Slate `#F8FAFC`). Synchronizes with Windows 11 immersive DWM title bar styling.
* **Customizable Columns & Preflight Analysis:**
  - **Packed Size:** Physical compressed container size on disk for archives; estimated target size (`~X MB`) for loose files.
  - **Unpacked Size:** Exact uncompressed byte size probed from archive index headers; disk size for loose files.
  - **Ratio:** True compression percentage (`X%`) for archives; preflight entropy estimate (`~X%`) for loose files.
  - Right-click column header customizer to toggle visibility of any column.
* **SpaceLens Space Consumption Visualizer:** Integrated tree-size analyzer displaying archive contents by disk footprint, highlighting oversized items to optimize archive space.
* **MasterKey Handle Unlocker:** Built-in Win32 tool to diagnose locked files and release blocking handles without rebooting.
* **Instant In-Archive Quick Look:** Render images, view documents, inspect code syntax, and audit PRONOM format signatures directly from archive streams without extracting to disk.

---

## ⌨️ Command-Line Interface (CLI Reference)

The `uru` CLI provides a unified systems interface for all storage, compression, and diagnostic operations:

```bash
# Compress directory into next-generation ZUR container
uru a backup.zur ./source_dir --profile ultra-dense

# Extract with safe-by-default sanitization (Zip-Slip defense & quarantine)
uru x backup.zur -o ./output --sanitize

# List archive contents with PRONOM format identification & security status
uru l backup.zur

# Verify archive integrity via parallel BLAKE3 Merkle tree validation
uru t backup.zur

# Real-time hardware SIMD and system topology probe
uru probe

# Analyze entropy distribution of a file or archive
uru entropy target_file.bin

# Semantic diff between two archives (similarity percentage, deltas, format migration)
uru diff v1.0.zur v2.0.zur --emit-patch update.urpatch

# Apply FastCDC binary delta patch (.urpatch)
uru patch v1.0.zur update.urpatch -o v2.0_restored.zur

# Benchmarking suite comparing algorithms (FastCDC, Zstd, LZ4, Deflate)
uru bench ./sample_data

# Diagnose and unlock file handles held by active processes (MasterKey)
uru unlock "C:\Path\To\LockedFile.dat"

# Storage Triage: Find bloated folders and compress & evict to .zur with restoration stubs
uru sweep ./large_folder --evict
uru sweep --restore ./large_folder/item.uru-evicted.json

# Seal an existing archive with Reed-Solomon RS16 self-healing parity
uru seal backup.zur --parity-percent 10

# Repair a bitrot-damaged archive using RS16 erasure recovery
uru repair corrupted.zur -o repaired.zur
```

---

## 📊 Format Support Matrix

| Format | Extension | Container Engine | Read Support | Write Support | Deduplication | Self-Healing | Integrity Verification |
|---|---|---|---|---|---|---|---|
| **ZUR** | `.zur` | Native (`zur-core`) | ✅ Full | ✅ Full | ✅ FastCDC | ✅ Reed-Solomon (RS16) | BLAKE3 Merkle Tree |
| **ZIP** | `.zip` | `uru-core` / Deflate | ✅ Full | ✅ Full | ❌ N/A | ❌ N/A | CRC-32 |
| **TAR** | `.tar` | `uru-core` | ✅ Full | ✅ Full | ❌ N/A | ❌ N/A | POSIX Checksum |
| **TAR.ZST**| `.tar.zst`, `.tzst` | `uru-codec` / Zstandard | ✅ Full | ✅ Full | ❌ N/A | ❌ N/A | XXH64 / BLAKE3 |
| **TAR.GZ** | `.tar.gz`, `.tgz` | `uru-codec` / Gzip | ✅ Full | ✅ Full | ❌ N/A | ❌ N/A | CRC-32 |
| **7-Zip** | `.7z` | External / FFI | ✅ Read-only | ⏳ Planned | ⚠️ Solid stream | ❌ N/A | CRC-32 / CRC-64 |
| **RAR** | `.rar` | External / FFI | ✅ Read-only | ❌ Proprietary | ⚠️ Solid stream | ⚠️ Parity volumes | CRC-32 / BLAKE2sp |

---

## 🛠️ Building & Packaging from Source

### Prerequisites
* **Rust:** 1.80+ (`rustup toolchain install stable`)
* **.NET SDK:** 10.0+ (for building `Uru.App` GUI)
* **C/C++ Compiler:** MSVC 2022 (`cl.exe`) or Clang (`clang-cl`)
* **Inno Setup:** Inno Setup 7+ (for building Windows installer)
* **Linux:** `build-essential`, `cargo`, `libzstd-dev`

### Windows Single-Command Master Release Build
The entire Windows release pipeline (Rust MSVC binaries, C++ COM shell extension, self-contained .NET 10 WPF GUI, multi-DPI asset generation, and Inno Setup 7 compilation) is automated in a single script:

```bash
cd "platforms/windows/installer"
bash build_all_release.sh
```
> **Output:** Built, packaged, and Authenticode SHA256 code-signed installer saved to `dist_installer/UruSetup-v0.3.0-win64.exe` (76 MB).

### Running Test Suites (114 Tests Passing)
```bash
# 1. Test URU Systems Utility (68 unit & integration tests)
cd "URU Utility" && CARGO_INCREMENTAL=0 cargo test --workspace

# 2. Test ZUR Container Format Crates (44 specification & engine tests)
cd "../ZUR Format" && CARGO_INCREMENTAL=0 cargo test --workspace

# 3. Test Minimal C99 Reader Library
cd "libzur-minimal" && make clean && make
```

---

## 📜 Licensing

The URU Project is dual-licensed under:
* **MIT License** ([LICENSE-MIT](URU%20Utility/LICENSE-MIT))
* **Apache License 2.0** ([LICENSE-APACHE](URU%20Utility/LICENSE-APACHE))

Clean-room engineered with zero copyleft dependencies.

---

## 👤 Project Architect & Maintainer

* **Project Architect:** Saleesh
* **GitHub Profile:** [https://github.com/saleesh4u](https://github.com/saleesh4u)
* **Sponsor & Support:** [https://github.com/sponsors/saleesh4u](https://github.com/sponsors/saleesh4u)
