# URU (Universal aRchiving Utility)

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE-APACHE)
[![GUI License: GPL-3.0](https://img.shields.io/badge/GUI%20License-GPL--3.0--or--later-orange.svg)](../LICENSE-GPL)
[![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen.svg)]()
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange.svg)]()
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows-blue.svg)]()

> **The Trustworthy, High-Performance Systems Archiver**  
> Engineered in safe Rust with hardware-saturating asynchronous I/O, inline SIMD cryptographic verification, memory governance, zero-residue OS integration, and safe-by-default execution.

---

## ⚓ Overview

URU is a next-generation systems archive utility engineered to surpass legacy archivers (7-Zip, WinRAR, bsdtar). It saturates PCIe 4.0/5.0 NVMe drives via Direct I/O (`O_DIRECT`), blocks archive-borne exploits by default, computes inline multi-hash cryptographic checksums in a single pass, provides instant read-only Ghost-Mount virtual filesystem access, and serves as the reference host implementation for the next-generation [`.zur` format](../docs/ZUR_CONTAINER_SPECIFICATION.md).

---

## 🚀 Key Features

* **Safe-by-Default Security Envelope (`uru-policy`):** Tokenized canonical path parsing neutralizes Zip Slip (`..`, `.`), absolute path escapes (`/`, `C:\`), NTFS Alternate Data Streams (`:`), and null byte injection before filesystem allocation. Strips elevated Unix permissions (`setuid`, `setgid`, `sticky`).
* **Decompression Bomb & Memory Governor (`uru-hardware`):** Strictly enforces expansion ratio ceilings (default 1000:1) and caps decompression RAM consumption via `/proc/meminfo` and RSS tracking.
* **Single-Pass SIMD Multi-Hash Tee (`uru-crypto`):** Computes `BLAKE3`, `SHA-256`, and `XXH64` concurrently in CPU cache during a single streaming pass—zero extra I/O overhead.
* **Silicon Topology Probing (`uru probe`):** Probes CPU SIMD extensions (AVX2, AVX-512, ARM NEON), host memory budget, and GPUs (NVIDIA CUDA, AMD ROCm, Intel OneAPI, Apple Metal).
* **Ghost-Mount VFS (`uru mount` / `uru-vfs`):** Instant zero-extraction mount via FUSE (Linux) and WinFsp (Windows) backed by a 64 MiB LRU block cache and HTTP Range cloud support.
* **Resilient Bit-Rot Self-Healing (`uru seal` / `uru repair`):** Cauchy Reed-Solomon erasure coding enables recovery from physical storage bit-rot and partial file corruption.
* **Cryptographic Signatures (`uru keygen` / `uru verify`):** Ed25519 asymmetric signatures and Argon2id / XChaCha20-Poly1305 authenticated encryption.
* **Zero-Residue Lifecycle Management (`uru-manifest`):** Clean uninstall support, transactional manifest logging, and atomic shell/registry integration.
* **Cross-Language Integration:** First-class C ABI shared library (`uru-ffi` / `liburu.so`) and high-level Python bindings (`uru-py`).
* **Permissive Core & Dependency Hygiene:** Built 100% in safe Rust under **Apache-2.0** (+ `NOTICE`) with zero copyleft dependencies in core crates (enforced by `cargo-deny`), while flagship desktop GUIs (`uru-gui-linux`, `uru-gui-macos`) use **GPL-3.0-or-later** alongside Slint.

---

## 📦 Workspace Architecture

The `URU Utility` workspace is organized into modular crates:

| Crate | Responsibility |
|---|---|
| [`uru-policy`](crates/uru-policy/) | Security envelope, tokenized path sanitization, Zip Slip rejection, Pre-flight DLP scanner & CDR document sanitizer |
| [`uru-crypto`](crates/uru-crypto/) | SIMD multi-hash tee (BLAKE3 + SHA-256 + XXH64), clipboard hash sniffing |
| [`uru-codec`](crates/uru-codec/) | `CompressionEngine` trait with Store, Deflate, Zstandard, LZMA2, Numeric, and Tensor bitshuffle engines |
| [`uru-hardware`](crates/uru-hardware/) | Silicon topology probing, MemoryGovernor, Direct I/O (`O_DIRECT`) aligned buffers |
| [`uru-core`](crates/uru-core/) | Universal format orchestrator (ZIP, TAR, TAR.GZ, TAR.ZST, ZUR), LSH clustering, FastCDC patch, Triage/Sweep, SFX, Reflink |
| [`uru-vfs`](crates/uru-vfs/) | Ghost-Mount VFS engine (Driverless ProjFS / WinFsp / FUSE), 64MB LRU cache, HTTP Range reader, cluster mesh |
| [`uru-plugin-abi`](crates/uru-plugin-abi/) | Stable C-ABI plugin interface and signed `.npack` hardware acceleration loader |
| [`uru-manifest`](crates/uru-manifest/) | Transactional installation manifest, OS desktop/shell integration, clean uninstall |
| [`uru-ffi`](crates/uru-ffi/) | C-compatible dynamic library (`liburu.so` / `uru.dll`) for third-party embedding |
| [`uru-cli`](crates/uru-cli/) | Production command-line binary (`uru`) with 16 subcommands and 24-bit ANSI QuickLook |
| [`bindings/python`](bindings/python/) | `uru-py` universal Python bindings with native `liburu` dynamic loading |

---

## 🛠️ Building & Testing

### Prerequisites
* Rust toolchain (1.80+): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
* C Compiler (optional, for C ABI tests and `libzur-minimal`): `gcc` or `clang`

### Build Release Binaries
```bash
# Build the CLI executable
cargo build --release --bin uru

# Build the C-compatible dynamic library (target/release/liburu.so)
cargo build --release -p uru-ffi
```

### Run Comprehensive Test Suite
```bash
# Run all workspace unit, integration, and security tests
cargo test --workspace
```

---

## 💻 CLI Commands & Usage

URU provides 13 high-performance commands:

### 1. Extract Archives (`uru x`)
Safely unpacks archives with automatic directory traversal rejection and privilege sanitization.
```bash
# Basic safe extraction
uru x archive.tar.zst -o ./destination

# Constrain extraction to 512 MB RAM ceiling
uru x archive.zip -o ./destination --max-memory 512MB

# Enable Direct I/O for maximum PCIe NVMe throughput
uru x large_dataset.zur -o /mnt/nvme --direct-io

# Require valid Ed25519 signature before extracting
uru x package.zur -o ./out --require-signature
```

### 2. Create Archives (`uru a`)
Compress files or directories into high-performance archives.
```bash
# Standard archive creation (Zstandard level 6)
uru a backup.tar.zst ./data

# Using workload profiles (fast, balanced, ultra-dense)
uru a release.tar.zst ./build --profile ultra-dense

# Create self-extracting archive (SFX executable)
uru a installer ./src --sfx

# Cryptographically sign a .zur archive
uru a secure_dist.zur ./assets --sign-key release.key
```

### 3. List Archive Contents (`uru l`)
Inspect file listings without extracting to disk.
```bash
# Human-readable table
uru l archive.zur

# Machine-readable JSON output for automated CI/CD pipelines
uru l archive.zip --json
```

### 4. Test Archive Integrity (`uru t`)
Performs decompression verification and block integrity checks.
```bash
uru t archive.tar.zst
```

### 5. Probe Silicon & Hardware (`uru probe`)
Discovers CPU SIMD extensions, system RAM topology, and GPU acceleration.
```bash
uru probe
```

### 6. Benchmark Performance (`uru bench`)
Measures decompression throughput and latency on disk or target directories.
```bash
uru bench archive.tar.zst --bench-dir /mnt/nvme/bench
```

### 7. Audit & Verify Integrity (`uru verify`)
Verify cryptographic hashes, embedded Ed25519 signatures, or audit release archives against Git commits.
```bash
# Check against Git commit (detects supply-chain backdoors e.g. CVE-2024-3094)
uru verify release.tar.gz --against git:v1.0.0

# Verify against expected hash (BLAKE3, SHA-256, or XXH64)
uru verify release.tar.gz --hash <HASH>

# Verify embedded Ed25519 signature in .zur container
uru verify package.zur --signature --pubkey <64-HEX-PUBKEY>
```

### 8. Generate Ed25519 Keypairs (`uru keygen`)
Generates Ed25519 private keys and displays public key IDs.
```bash
uru keygen -o release.key
```

### 9. Instant Ghost-Mount VFS (`uru mount`)
Mounts an archive as a read-only filesystem without extracting it to disk.
```bash
uru mount archive.zur /mnt/archive
```

### 10. Seal with Erasure Coding (`uru seal`)
Injects Cauchy Reed-Solomon parity data into an archive for bit-rot immunity.
```bash
# Seal with 10% parity overhead (recovers up to 10% damaged bytes)
uru seal archive.zur --parity-percent 10
```

### 11. Repair Corrupted Archives (`uru repair`)
Scans and reconstructs corrupted or truncated archives using Reed-Solomon parity frames.
```bash
uru repair corrupted.zur -o repaired.zur
```

### 12. Interactive Telemetry Cockpit (`uru cockpit`)
Displays real-time silicon capabilities and Shannon entropy heatmaps for binary data analysis.
```bash
uru cockpit firmware.bin
```

### 13. Zero-Residue Uninstall (`uru uninstall`)
Purges shell extensions, OS context menus, and registry entries without leaving orphaned files.
```bash
uru uninstall --purge-config
```

### 14. Near-Duplicate Clustering (`uru near-dupes`)
Uses 256-bit SimHash locality-sensitive hashing and Charikar cosine similarity to find and cluster similar files:
```bash
uru near-dupes ./codebase --threshold 75
```

### 15. FastCDC Binary Delta Patching (`uru diff` & `uru patch`)
Computes content-defined binary delta patches between archives and applies them bit-exactly:
```bash
# Generate .urpatch container
uru diff base_v1.zur target_v2.zur --emit-patch update.urpatch

# Reconstruct target archive from base + patch
uru patch base_v1.zur update.urpatch -o reconstructed_v2.zur
```

### 16. Pre-Flight Secret & PII Interception (`uru dlp`)
Scans for AWS, GitHub, Stripe, Slack, GCP tokens, private keys, and high-entropy passwords with optional in-place redaction:
```bash
# Standalone scan
uru dlp ./configs --redact

# Pre-archive verification (aborts if secrets found)
uru a backup.zur ./project --check-secrets
```

### 17. Storage Triage & "Compress & Evict" (`uru sweep`)
Finds space hogs (`node_modules`, `target`, caches) and compresses them into `.zur` leaving restoration stubs:
```bash
# Analyze and evict space hogs
uru sweep ./workspace --top 10 --min-size 10 --evict

# Restore evicted directory
uru sweep --restore ./workspace/build.uru-evicted.json
```

### 18. Content Disarm & Reconstruction (`uru cdr`)
Strips weaponized VBA macros, ActiveX controls, PDF JavaScript/Launch actions, and SVG scripts:
```bash
# Disarm files in-place
uru cdr ./downloads --in-place

# Sanitize documents on extraction
uru x untrusted_archive.zip -o ./safe_out --sanitize
```

### 19. Universal In-Terminal QuickLook (`uru view`)
Renders 24-bit Truecolor ANSI images and syntax-highlighted code directly in the terminal:
```bash
# View image or code inside an archive
uru view backup.zur images/logo.png
uru view backup.tar.gz src/main.rs -n 40

# View local file directly
uru view screenshot.png --cols 100
```

---

## 🐍 Python Bindings (`uru-py`)

Install or use Python bindings directly:
```python
import uru

# Probe silicon topology
info = uru.probe_hardware()
print(f"Cores: {info['logical_cores']}, RAM: {info['total_ram_bytes']}")

# Safe archive extraction
uru.extract("dataset.tar.zst", "./output", max_memory="1GB")

# Create signed .zur archive
uru.create("data.zur", ["file1.txt", "file2.csv"], codec="zstd", level=6)

# Verify archive integrity
root_hash = uru.verify("data.zur")
print(f"Verified Root Hash: {root_hash}")
```

---

## 📄 License

The `URU Utility` core crates (`uru-core`, `uru-codec`, `uru-crypto`, `uru-hardware`, `uru-policy`, `uru-pronom`, `uru-vfs`, `uru-ffi`, `uru-sfx`, `uru-cli`, `uru-app-state`) and Python bindings are licensed under:
* **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE)) with mandatory attribution under [NOTICE](NOTICE).

The official Slint desktop GUIs (`crates/uru-gui-linux`, `crates/uru-gui-macos`) are licensed under:
* **GNU General Public License v3.0 or later** ([../LICENSE-GPL](../LICENSE-GPL)).

Free for open-source and commercial integration of the core engine, CLI, and C-ABI libraries while preserving [NOTICE](NOTICE) and respecting [../TRADEMARKS.md](../TRADEMARKS.md).

---

## 👤 Project Architect & Contact

* **Project Architect:** Saleesh
* **Contact & Profile:** [https://github.com/saleesh4u](https://github.com/saleesh4u)

