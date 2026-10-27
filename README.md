# URU & ZUR Project

[![License: MIT or Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](URU%20Utility/LICENSE-MIT)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange.svg)]()
[![C99](https://img.shields.io/badge/C-C99%20Standard-brightgreen.svg)]()
[![Python](https://img.shields.io/badge/Python-3.9%2B-blue.svg)]()
[![Security](https://img.shields.io/badge/Security-Safe--by--Default-success.svg)]()

> **The Modern Systems Archiving & Storage Ecosystem**  
> High-throughput, hardware-saturating compression, tamper-proof cryptographic verification, resilient self-healing erasure coding, and zero-residue OS integration.

---

## 🧭 Repository Structure

```
URU/
├── URU Utility/              # Rust workspace — Systems Archiving Utility (10 crates)
│   ├── crates/
│   │   ├── uru-policy/       # Security envelope, Zip Slip & path traversal sanitization
│   │   ├── uru-crypto/       # Single-pass SIMD multi-hash tee (BLAKE3 + SHA-256 + XXH64)
│   │   ├── uru-codec/        # CompressionEngine trait (Store, Deflate, Zstd, LZ4, LZMA2)
│   │   ├── uru-hardware/     # CPU/RAM/GPU topology prober & MemoryGovernor
│   │   ├── uru-core/         # Universal format engine, SFX generation, Git auditor
│   │   ├── uru-vfs/          # Ghost-Mount VFS (FUSE / WinFsp) with 64MB LRU cache & cluster mesh
│   │   ├── uru-plugin-abi/   # C-ABI plugin interface and signed .npack loader
│   │   ├── uru-manifest/     # Lifecycle manager, desktop integration, zero-residue uninstall
│   │   ├── uru-ffi/          # C dynamic library (liburu.so / uru.dll, include/uru.h)
│   │   └── uru-cli/          # Command-line binary (`uru`) with 13 subcommands
│   └── bindings/python/      # uru-py universal Python ctypes wrapper
│
├── ZUR Format/               # Next-Generation Archival Container Format
│   ├── crates/
│   │   ├── zur-spec/         # Container specification, frame constants, binary schemas
│   │   └── zur-core/         # Rust encoder/decoder (FastCDC deduplication, Cauchy RS self-healing)
│   └── libzur-minimal/       # Zero-allocation C99 reader library + libarchive adapter
│
├── platforms/windows/        # Native Windows Subsystem
│   ├── Uru.App/              # Modern WPF .NET 10 Desktop Application (dual-pane, theme engine)
│   ├── Uru.ShellExt/         # Dual COM Shell Extension (IExplorerCommand + IContextMenu3 + dynamic icons)
│   └── installer/            # Inno Setup 7 single-file installer & Authenticode signing scripts
│
├── pdk/                      # Plugin Development Kit (PDK)
│   ├── include/uru_plugin.h  # Frozen C-ABI header (ABI Version 1)
│   ├── packages/             # Pre-compiled .npack capability packs (DNA, Audio, Fin, LiDAR, Scrub, Tensor)
│   ├── plugins/              # Source code for official capability packs
│   └── examples/             # C, Rust, and CUDA starter templates
│
├── release_windows/          # Release staging binaries (UruApp.exe, uru.exe, uru.dll, UruShellExt.dll)
├── dist_installer/           # Packaged single-file installer (UruSetup-v0.3.0-win64.exe)
│
└── docs/                     # Comprehensive architectural documentation & specifications
```

---

## 📚 Documentation & Technical Specifications Index

To ensure complete continuity of development, the repository includes exhaustive technical documentation in the project folder:

| Document | Description |
|---|---|
| **[DEVELOPER_HANDBOOK.md](DEVELOPER_HANDBOOK.md)** | **Master Developer Handbook & Resumption Bible:** Complete guide to architecture, build toolchains, exact cross-compilation commands, troubleshooting, and testing procedures. |
| **[PROJECT_STATUS_AND_ROADMAP.md](PROJECT_STATUS_AND_ROADMAP.md)** | **Project Status & Strategic Roadmap:** v0.3.0 release status, detailed record of solved historical bugs/gotchas, known technical debt, and actionable roadmap for v0.3.1, v0.4.0, and v1.0.0 LTS. |
| **[docs/WINDOWS_INTEGRATION_AND_INSTALLER.md](docs/WINDOWS_INTEGRATION_AND_INSTALLER.md)** | **Windows Integration & Packaging Guide:** Deep dive into the Dual COM Shell Extension (`UruShellExt.dll`), dynamic 16x16 icon generation, silent CLI execution, registry layout, WPF .NET 10 GUI, and Inno Setup 7 packaging. |
| **[docs/ZUR_CONTAINER_SPECIFICATION.md](docs/ZUR_CONTAINER_SPECIFICATION.md)** | **ZUR Container Specification:** Complete binary wire format layout, FastCDC chunking parameters, BLAKE3 Merkle tree integrity, Cauchy Reed-Solomon bitrot recovery, and the pure C99 reader API (`libzur-minimal`). |
| **[docs/PDK_ARCHITECTURE_AND_CAPABILITY_PACKS.md](docs/PDK_ARCHITECTURE_AND_CAPABILITY_PACKS.md)** | **Plugin Development Kit (PDK) & Capability Packs:** Frozen C-ABI (`uru_plugin.h`), memory ownership model, `.npack` container distribution format, and deep dive into the 6 official capability packs. |
| **[CONTRIBUTING.md](CONTRIBUTING.md)** | **Contribution Guidelines:** Development environment setup, Git branching, Conventional Commits, code formatting (`cargo fmt`, `clippy`, `dotnet format`), and pull request verification. |
| **[CHANGELOG.md](CHANGELOG.md)** | **Version Changelog:** Detailed historical release notes adhering to the Keep a Changelog standard. |
| **[docs/LICENSING_AND_IP_STRATEGY.md](docs/LICENSING_AND_IP_STRATEGY.md)** | **Licensing & IP Strategy:** Dual MIT/Apache-2.0 commercial licensing structure and clean-room engineering guarantees. |

---

## ⚡ Highlights

| Capability | Legacy Tools (7z, Tar, Zip, WinRAR) | URU + ZUR Ecosystem |
|---|---|---|
| **Path Traversal Security** | Vulnerable to Zip Slip, null bytes, ADSs | **Safe-by-default:** Rejects traversal, ADS, and drops setuid/sticky bits |
| **Integrity & Hashing** | Post-extraction CRC32 or separate hashing | **Single-Pass SIMD Tee:** BLAKE3 + SHA-256 + XXH64 computed in CPU cache |
| **Bit-Rot Self-Healing** | None (corruption is fatal) | **Cauchy Reed-Solomon:** Configurable parity self-heals damaged frames |
| **Instant Mounting** | Full disk extraction required | **Ghost-Mount VFS:** Instant read-only virtual filesystem mount via FUSE/WinFsp |
| **Deduplication** | Coarse solid blocks | **FastCDC:** Content-Defined Chunking deduplicates identical blocks |
| **Memory Governance** | Vulnerable to OOM / zip-bombs | **Dynamic Memory Governor:** Enforces ratio limits and RSS ceiling |
| **Native Windows GUI** | Cluttered legacy dialogs | **Modern Windows 11 UI:** Fluent theme engine, dual-pane view, DWM caption sync |
| **Hardware Plugins** | Static monolithic builds | **C-ABI Capability Packs:** NVIDIA CUDA, Intel QAT, Neural and PQ-Crypto plugins |
| **Supply Chain Audit** | Manual diffs | **Git Auditor:** Directly compares archive contents against Git commits |
| **Distributed Mesh** | Monolithic file copies | **Distributed CAS:** Demand-paged tiered caching across cluster nodes |

---

## 🚀 Installation & Quick Start

### One-Line Installers

**Linux & macOS:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/saleesh4u/URU/main/scripts/install.sh | sh
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/saleesh4u/URU/main/scripts/install.ps1 | iex
```

**From Source / Crates.io:**
```bash
cargo install --locked uru-cli
```

---

### Building from Source
```bash
cd "URU Utility"
cargo build --release --bin uru
./target/release/uru --help
```

### 2. Run Workspace Tests
```bash
# Test URU Utility (all 10 crates)
cd "URU Utility" && cargo test --workspace

# Test ZUR Format (spec and core engine)
cd "../ZUR Format" && cargo test --workspace

# Build and test minimal C99 library
cd "libzur-minimal" && make clean && make
```

### 3. Basic Commands
```bash
# Safe extraction with path traversal defense
uru x archive.tar.zst -o ./output

# Create high-performance archive
uru a backup.tar.zst ./data --profile ultra-dense

# Test archive integrity via decompression
uru t archive.tar.zst

# Instant virtual filesystem mount
uru mount archive.zur /mnt/vfs

# Hardware vector & GPU topology prober
uru probe

# Seal archive with 10% Reed-Solomon self-healing parity
uru seal archive.zur --parity-percent 10

# Repair bit-rot damaged archive
uru repair corrupted.zur -o fixed.zur
```

---

## 📜 Licensing

The URU Project is dual-licensed under:
* **MIT License** ([LICENSE-MIT](URU%20Utility/LICENSE-MIT))
* **Apache License 2.0** ([LICENSE-APACHE](URU%20Utility/LICENSE-APACHE))

Clean-room engineered with zero copyleft dependencies.

---

## 👤 Project Architect & Contact

* **Project Architect:** Saleesh
* **Contact & Profile:** [https://github.com/saleesh4u](https://github.com/saleesh4u)

