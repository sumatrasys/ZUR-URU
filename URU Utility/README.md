# URU (Universal aRchiving Utility)

[![License: MIT or Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen.svg)]()
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange.svg)]()

> **The Trustworthy, High-Performance Systems Archiver**  
> Engineered in Rust with hardware-saturating asynchronous I/O, inline SIMD cryptographic verification, and safe-by-default execution.

---

## ⚓ Overview

URU is an ultra-modern systems archive utility designed to replace legacy tools (7-Zip, WinRAR, bsdtar). It saturates PCIe 4.0/5.0 NVMe drives, blocks archive-borne exploits by default, computes inline multi-hash cryptographic checksums in a single pass, and serves as the official host engine for the upcoming [`.zur` format](../ZUR%20Format/ARCHITECTURE_AND_PROJECT_PLAN.md).

---

## 🚀 Key Features

* **Safe-by-Default Extraction:** Tokenized canonical path parsing neutralizes Zip Slip (`..`, `.`), absolute path escapes (`/`, `C:\`), and NTFS Alternate Data Streams (`:`) before filesystem allocation.
* **Zip-Bomb & Ratio Defenses:** Enforces dynamic expansion ratios and memory ceilings, preventing decompression memory exhaustion attacks.
* **Single-Pass Multi-Hash Tee:** Computes `BLAKE3`, `SHA-256`, and `XXH64` simultaneously in CPU cache during a single I/O pass.
* **Silicon Topology Probing (`uru probe`):** Interrogates host CPU vector capabilities (AVX2, AVX-512, ARM NEON) and recommends hardware acceleration packs (`.npack`).
* **Clean-Room & Zero-Copyleft:** Built 100% in safe Rust under permissive dual licenses (Apache-2.0 / MIT) with zero copyleft dependencies.

---

## 📦 Workspace Architecture

```
URU Utility/
├── crates/
│   ├── uru-policy/     # Security envelope, path sanitization, Zip Slip rejection, ratio limits
│   ├── uru-crypto/     # SIMD Multi-Hash Tee (BLAKE3, SHA-256, XXH64) and verification
│   ├── uru-codec/      # CompressionEngine trait & pluggable backends (Store, Deflate, Zstd)
│   ├── uru-hardware/   # CPUID vectoring & hardware topology prober
│   ├── uru-core/       # Core orchestrator, safe archive parsers (ZIP, TAR, GZ, ZST)
│   └── uru-cli/        # High-performance terminal CLI (uru executable)
├── Cargo.toml          # Virtual workspace root
├── .deny.toml          # Automated copyleft rejection gatekeeper
├── LICENSE-MIT         # Permissive MIT License
└── LICENSE-APACHE      # Permissive Apache-2.0 License
```

---

## 🛠️ Building & Running

### Prerequisites
* Rust toolchain (1.80+): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`

### Build
```bash
# Build release binary
cargo build --release --bin uru

# The binary will be available at target/release/uru
```

### Run Tests
```bash
cargo test
```

---

## 💻 CLI Usage Examples

### 1. Safe Extraction (`uru x`)
```bash
# Extract with safe-by-default sanitization (neutralizes traversal attacks)
uru x archive.zip -o ./destination
```

### 2. Create an Archive (`uru a`)
```bash
# Create a high-performance archive with inline hash verification
uru a backup.tar.zst ./data -l 6
uru a project.zip ./src ./Cargo.toml -l 9
```

### 3. List Archive Contents (`uru l`)
```bash
# Human-readable table
uru l dataset.zip

# Machine-readable JSON for CI/CD pipelines
uru l dataset.zip --json
```

### 4. Supply-Chain & Hash Verification (`uru verify`)
```bash
# Verify release archive against Git commit (CVE-2024-3094 backdoor detection)
uru verify release.tar.gz --against git:v1.0.0

# Verify single-pass cryptographic hash (BLAKE3, SHA-256, or XXH64)
uru verify release.tar.gz --hash 7e44a0fc9db13b741dda375a77f0b423f0a9d7d195609e96b96b660911518e45
```

### 5. Hardware Topology Prober (`uru probe`)
```bash
uru probe
```

---

## 📚 Documentation & Project Plans
* [URU Systems Architecture Blueprint & Technical Plan](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/URU%20Utility/ARCHITECTURE_AND_PROJECT_PLAN.md)
* [Dual-Track IP & Licensing Strategy](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/LICENSING_AND_IP_STRATEGY.md)
* [ZUR Format Specification & Roadmap](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/ZUR%20Format/ARCHITECTURE_AND_PROJECT_PLAN.md)
