<div align="center">

```
██╗   ██╗██████╗ ██╗   ██╗    ███████╗██╗   ██╗██╗████████╗███████╗
██║   ██║██╔══██╗██║   ██║    ██╔════╝██║   ██║██║╚══██╔══╝██╔════╝
██║   ██║██████╔╝██║   ██║    ███████╗██║   ██║██║   ██║   █████╗  
██║   ██║██╔══██╗██║   ██║    ╚════██║██║   ██║██║   ██║   ██╔══╝  
╚██████╔╝██║  ██║╚██████╔╝    ███████║╚██████╔╝██║   ██║   ███████╗
 ╚═════╝ ╚═╝  ╚═╝ ╚═════╝     ╚══════╝ ╚═════╝ ╚═╝   ╚═╝   ╚══════╝
```

### **Universal aRchiving Utility & Next-Gen ZUR Container Engine**
*Hardware-Saturating Multi-Engine Compression • FastCDC Stream Deduplication • Post-Quantum Cryptography • Reed-Solomon Bit-Rot Healing • Zero-Trust Quarantine • Driverless Instant VFS Mounting*

---

[![Website](https://img.shields.io/badge/Showcase-Live%20Web%20Landing%20Page-FFB300?style=for-the-badge&logo=googlechrome&logoColor=black)](https://sumatrasys.github.io/ZUR-URU/)
[![Release](https://img.shields.io/badge/Release-v0.4.0--beta.1-00E5FF?style=for-the-badge&logo=rocket&logoColor=black)](https://github.com/sumatrasys/ZUR-URU/releases/tag/v0.4.0-beta.1)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B%20Edition%202024-F74C00?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0%20%2F%20Apache--2.0-00E676?style=for-the-badge&logo=open-source-initiative&logoColor=black)](LICENSE)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%E2%80%A2%20macOS%20%E2%80%A2%20Linux-7C4DFF?style=for-the-badge&logo=linux&logoColor=white)](#platform-distributions--downloads)
[![Security](https://img.shields.io/badge/Security-Post--Quantum%20Safe-FF0055?style=for-the-badge&logo=securityscorecards&logoColor=white)](#quantum-resilient-security--zero-trust)
[![Tests](https://img.shields.io/badge/Tests-138%2F138%20Passing-00E676?style=for-the-badge&logo=checkmarx&logoColor=white)](#test-suite--quality-engineering)

[🌐 Web Showcase](https://sumatrasys.github.io/ZUR-URU/) • [⚡ Key Features](#key-features) • [🌐 Architecture](#systems-architecture) • [📊 Benchmarks](#competitive-benchmarks) • [📦 Downloads](#platform-distributions--downloads) • [💻 Terminal Cockpit](#visual-terminal-cockpit) • [🛡️ Security](#quantum-resilient-security--zero-trust) • [🔌 PDK](#plugin-development-kit-pdk) • [📖 Docs](#technical-documentation)

</div>

---

<a id="key-features"></a><a id="-key-features"></a>
## ⚡ Key Features

> [!CAUTION]
> **PRE-1.0 PUBLIC BETA NOTICE & DATA INTEGRITY GUIDANCE:**  
> URU is currently in active Public Beta (**v0.4.0-beta.1**) with the ZUR Container Format Specification Draft 4 (**v0.3.0-beta.1**). While extensively benchmarked across the multi-gigabyte DungBeetle26 corpus, users are advised to retain primary copies of critical data during the pre-1.0 evaluation period.

> [!IMPORTANT]
> **URU** replaces decades-old monolithic archivers (ZIP, TAR, 7z, RAR) with a memory-safe, hardware-vectorized pipeline engineered from the ground up in modern Rust. It introduces the **ZUR container specification**—a streamable, seekable, self-healing archive format built for the petabyte cloud era.

<br>

<div align="center">

```
┌─────────────────────────┐  ┌─────────────────────────┐  ┌─────────────────────────┐
│   FastCDC Stream CoW    │  │  Quantum-Safe Crypto    │  │  RS16 Bit-Rot Healing   │
│ 16KB–64KB Content-Chunk │  │ ML-KEM-768/1024 Kyber   │  │ Cauchy Reed-Solomon FFT │
│ Zero-Disk Deduplication │  │ Argon2id KDF + AES-GCM  │  │ Autonomous Data Repair  │
└────────────┬────────────┘  └────────────┬────────────┘  └────────────┬────────────┘
             │                            │                            │
             └──────────────────────┐     │     ┌──────────────────────┘
                                    ▼     ▼     ▼
                               ┌─────────────────────────┐
                               │     ZUR ARCHIVE VFS     │
                               │ Windows ProjFS / Linux  │
                               │ FUSE3 Instant Mounting  │
                               └─────────────────────────┘
```

</div>

<br>

### 🔹 Next-Generation Architecture Highlights
* **Content-Defined Chunk Deduplication (FastCDC):** Identifies identical data blocks across files and versions using rolling Rabin fingerprints. Files with shifted offsets or minor edits share chunks with zero disk consumption.
* **Autonomous Bit-Rot Self-Healing (Cauchy RS16):** Employs Reed-Solomon erasure coding. Damaged blocks, bit-flips, or media rot are detected via BLAKE3 Merkle roots and reconstructed automatically in memory without failing extraction.
* **Post-Quantum Cryptographic Envelope:** Combines FIPS 203 **ML-KEM** (Kyber lattice-based key encapsulation) with **Argon2id** and **AES-256-GCM / ChaCha20-Poly1305** to safeguard critical archives against future quantum decryption.
* **Zero-Copy Instant Virtual Mounting:** Mount multi-gigabyte archives as transparent local filesystems in under 10 milliseconds via **Windows Cloud Files API (`cfapi.dll`)**, **Windows ProjFS**, and **Linux/macOS FUSE3**. In-process, driverless, and portless virtual ghost directories and virtual drive letters (`Z:`) with on-demand block hydration. Stream video, run binaries, and inspect deep directories with zero temp-file extraction.
* **Zero-Trust Security & Quarantine:** Embedded PRONOM technical signature engine inspects genuine magic bytes (detecting disguised executables). Scans for leaked credentials via DLP (AWS keys, GitHub tokens, private keys) and disarms malicious macros via Content Disarm & Reconstruction (CDR).
* **Hardware-Vectorized Multi-Codec Engine:** Single-pass streaming dynamically chooses optimal compression algorithms per chunk (**Zstandard**, **LZMA2**, **Bzip2**, **Deflate**, or **Uncompressed Store**) accelerated by runtime SIMD dispatch (AVX-512, AVX2, NEON).
* **Truecolor In-Terminal QuickLook:** Preview archive contents directly in your terminal with 24-bit Truecolor raster graphics (Kitty graphics protocol, iTerm2 inline images, Sixel, and high-resolution half-block ANSI fallback).

---

<a id="systems-architecture"></a><a id="-systems-architecture"></a>
## 🌐 Systems Architecture

```mermaid
graph TD
    classDef input fill:#1E293B,stroke:#38BDF8,stroke-width:2px,color:#F8FAFC;
    classDef process fill:#0F172A,stroke:#818CF8,stroke-width:2px,color:#F8FAFC;
    classDef security fill:#31102A,stroke:#F43F5E,stroke-width:2px,color:#F8FAFC;
    classDef storage fill:#064E3B,stroke:#34D399,stroke-width:2px,color:#F8FAFC;
    classDef vfs fill:#3B0764,stroke:#C084FC,stroke-width:2px,color:#F8FAFC;

    SRC[Target Files / Raw Disk Stream]:::input --> CDC[FastCDC Chunk Slicer<br/>16KB - 64KB Sliding Window]:::process
    
    CDC --> PRO[PRONOM Format Identifier<br/>DROID Signature Engine]:::process
    PRO --> DLP[Zero-Trust Security Filter<br/>DLP Secrets • CDR Disarm • ZipSlip]:::security
    
    DLP --> HASH[Single-Pass Multi-Hash Tee<br/>BLAKE3 Merkle Root + SHA-256 + XXH64]:::process
    
    HASH --> ENC[Cascaded Adaptive Codec<br/>Zstd Level 1-22 • LZMA2 • Deflate]:::process
    
    ENC --> CRYP[Post-Quantum Crypto Envelope<br/>ML-KEM-1024 • Argon2id • AES-256-GCM]:::security
    
    CRYP --> RS[Cauchy Reed-Solomon RS16<br/>Erasure Coding Parity Frames]:::process
    
    RS --> ZUR[(.ZUR Container File<br/>Streamable • Seekable • Self-Healing)]:::storage
    
    ZUR -.-> VFS[Instant Virtual Mount<br/>Windows ProjFS / Linux FUSE3]:::vfs
```

<details>
<summary><strong>🔍 Deep-Dive: ZUR Container Binary Wire Format</strong> (Click to Expand)</summary>
<br>

The `.ZUR` container format utilizes a bidirectional seekable binary framing schema:

```
+-------------------------------------------------------------------------+
| HEADER FRAME: Magic 'ZUR\x03' (4B) | Container Flags (4B) | Chunk Size   |
+-------------------------------------------------------------------------+
| METADATA BLOCK: JSON/BSON Directory Tree & Extended Posix/NTFS Attributes|
+-------------------------------------------------------------------------+
| CHUNK 0..N: Content-Defined Chunk (FastCDC 16K-64K)                      |
|   - Chunk Descriptor (16B)                                              |
|   - BLAKE3 Sub-Hash (32B)                                               |
|   - Compressed Payload (Zstd / LZMA2 / Store)                           |
+-------------------------------------------------------------------------+
| REED-SOLOMON PARITY FRAMES (Cauchy RS16 Generator Matrix)               |
+-------------------------------------------------------------------------+
| CRYPTOGRAPHIC ENVELOPE: ML-KEM-1024 Ciphertext | Argon2id Salt | IV     |
+-------------------------------------------------------------------------+
| TAIL FRAME: Merkle Tree Root (32B) | Total Index Offset (8B) | 'RUZ\x03' |
+-------------------------------------------------------------------------+
```

</details>

---

<a id="competitive-benchmarks"></a><a id="-competitive-benchmarks"></a>
## 📊 Competitive Benchmarks

*Benchmarked on Lenovo ThinkPad T480 (Intel Core i5-8350U @ 1.70 GHz, 4 physical cores / 8 hardware threads, 24 GB DDR4 RAM, SanDisk SD9TN8W512G1001 512 GB SATA III M.2 SSD, Windows 11 Pro host / WSL2 Debian 13 guest, pinned via `taskset -c 2` on tmpfs). Dataset: DungBeetle26 Tier 1 Basic (982.9 MiB uncompressed, 23 categories).*

| Feature / Metric | Legacy Tar.Gz | WinRAR 7.x | 7-Zip (LZMA2) | Zstandard CLI | **URU & ZUR Engine** |
|:---|:---:|:---:|:---:|:---:|:---:|
| **Compression Ratio (Tier 1)** | 1.98x (497.4 MiB) | 2.73x (360.0 MiB) | 2.82x (348.5 MiB) | 2.46x (399.6 MiB) | **4.88x (201.4 MiB)** ⚡ |
| **Compression Throughput** | 17.4 MB/s | 8.5 MB/s | 4.8 MB/s | **98.2 MB/s** | 16.5 MB/s (Balanced) / 18.2 MB/s (Fast) |
| **Decompression Speed** | 92.1 MB/s | 150.2 MB/s | 96.8 MB/s | **132.4 MB/s** | 104.9 MB/s (Balanced) / 122.4 MB/s (Fast) |
| **Single-File Random Seek** | 10,456.7 ms *(10.5s)* | 3,821.0 ms *(3.8s)* | 4,168.5 ms *(4.2s)* | 900.1 ms | **395.9 ms (10.5x faster vs 7-Zip)** 🚀 |
| **Stream Chunk Deduplication** | ❌ None | ❌ None | ⚠️ Solid-only | ❌ None | **✅ FastCDC (Content-Defined)** |
| **Bit-Rot Self-Healing** | ❌ None | ⚠️ Optional Recovery | ❌ None | ❌ None | **✅ Autonomous Cauchy RS16** |
| **Integrity Architecture** | ❌ CRC-32 | ⚠️ CRC-32 / BLAKE2 | ⚠️ CRC-32 / SHA-256 | ⚠️ XXH64 | **✅ BLAKE3 Merkle Tree** |
| **Post-Quantum Encryption** | ❌ None | ❌ AES-256 only | ❌ AES-256 only | ❌ None | **✅ FIPS 203 ML-KEM + Argon2id** |
| **Driverless Virtual Mount** | ❌ Requires Archivemount | ❌ None | ❌ None | ❌ None | **✅ Native Windows ProjFS & FUSE3** |
| **Security DLP & Macro CDR** | ❌ None | ❌ None | ❌ None | ❌ None | **✅ Automated Secret & Malware Scan** |
| **Terminal Truecolor Preview** | ❌ None | ❌ None | ❌ None | ❌ None | **✅ Kitty / iTerm2 / Sixel / ANSI** |

---

<a id="visual-terminal-cockpit"></a><a id="-visual-terminal-cockpit"></a>
## 💻 Visual Terminal Cockpit

URU features a hardware-monitoring terminal dashboard designed for system engineers, datacenter operators, and forensic analysts:

```
┌─ URU v0.4.0-beta.1 TERMINAL COCKPIT ──────────────────────────────────────────┐
│ Target: /srv/data/archive_dataset.zur                       Format: ZUR v0.3 │
├─────────────────────────────────────────────────────────────────────────────┤
│ SPEED & COMPRESSION GAUGE                                                   │
│ Throughput : [████████████████████████████████████░░░░] 122.4 MB/s (SIMD)   │
│ Deduplication: [████████████████████████████████████████] 4.88x Ratio (FastCDC)│
│ RAM Governor : [████████████░░░░░░░░░░░░░░░░░░░░░░░░░░] 1.8 GB / 11.6 GB Max│
├─────────────────────────────────────────────────────────────────────────────┤
│ SECURITY & CRYPTOGRAPHIC TELEMETRY                                          │
│ [✓] Merkle Integrity Root  : b3a97e614f1092a4bc... (Verified 48,192 Chunks) │
│ [✓] Post-Quantum Envelope  : ML-KEM-1024 Active | Argon2id Memory-Hard Lock │
│ [✓] Zero-Trust DLP Audit   : 0 Leaked Tokens Detected (Scanned 1.8M Lines)  │
│ [✓] CDR Document Disarm    : 14 Macros Neutralized in Staged Office Docs    │
│ [✓] Autonomous RS16 Parity : 0 Corrupted Sectors | 100% Redundancy Reserve  │
├─────────────────────────────────────────────────────────────────────────────┤
│ TRUECOLOR QUICKLOOK PREVIEW                                                 │
│ File: schematics_v4.png (PRONOM: fmt/11 - Portable Network Graphics)        │
│ Rendering Mode: 24-bit Truecolor Half-Block ANSI (1024x768 Rendered to TTY) │
│                                                                             │
│               ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄                     │
│               ████████████████████████████████████████                     │
│               ████  ██  ████  ████  ██    ██    ██████                     │
│               ████  ██  ████  ████  ██  █  █  █  █████                     │
│               ████████████████████████████████████████                     │
│               ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀                     │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

<a id="platform-distributions--downloads"></a><a id="-platform-distributions--downloads"></a><a id="downloads"></a>
## 📦 Platform Distributions & Downloads

All official release packages are hosted on [GitHub Releases (v0.4.0-beta.1)](https://github.com/sumatrasys/ZUR-URU/releases/tag/v0.4.0-beta.1) and cryptographically verified via SHA-256.

### 🪟 Windows 11 & Windows 10
| Target Platform | Package Artifact | Type | Quick Installation |
|:---|:---|:---:|:---|
| **Windows 11 (x86-64)** | [`UruSetup-v0.4.0-beta.1-win64.exe`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/UruSetup-v0.4.0-beta.1-win64.exe) | Signed Inno Setup GUI + ShellExt | Double-click installer wizard |
| **Windows 11 (x86-64)** | [`uru-v0.4.0-beta.1-windows-x86_64.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-windows-x86_64.zip) | Portable Zip (CLI + GUI + DLL) | Extract & run `install.bat` |
| **Windows 11 (ARM64)** | [`UruSetup-v0.4.0-beta.1-arm64.exe`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/UruSetup-v0.4.0-beta.1-arm64.exe) | Signed Inno Setup Native ARM64 GUI | Double-click installer wizard |
| **Windows 11 (ARM64)** | [`uru-v0.4.0-beta.1-windows-arm64.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-windows-arm64.zip) | Native ARM64 Portable Zip | Extract & run `install.bat` |

### 🍏 macOS (Apple Silicon & Intel)
| Target Platform | Package Artifact | Architecture | Quick Installation |
|:---|:---|:---:|:---|
| **macOS Apple Silicon** | [`uru-v0.4.0-beta.1-macos-arm64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-macos-arm64.tar.gz) | M1 / M2 / M3 / M4 (ARM64) • *Native macOS GUI (`Uru.app`) + CLI* | Extract & open `Uru.app` or run `install.sh` |
| **macOS Intel Silicon** | [`uru-v0.4.0-beta.1-macos-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-macos-x86_64.tar.gz) | Intel Core / Xeon (x86_64) • *Portable Tarball (CLI + SFX)* | `tar -xzf uru-v0.4.0-beta.1-macos-x86_64.tar.gz && sudo ./uru-v0.4.0-beta.1-macos-x86_64/install.sh` |

### 🐧 Linux (Debian/Ubuntu, Fedora/RHEL, Arch, AppImage & ARM)
| Target Platform | Package Artifact | Distro Support | Quick Installation |
|:---|:---|:---:|:---|
| **Linux (Universal AppImage)** | [`Uru-v0.4.0-beta.1-x86_64.AppImage`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/Uru-v0.4.0-beta.1-x86_64.AppImage) | Universal Standalone (Any Linux Distro) • *Zero-Install GUI (`uru-gui`) + CLI* | `chmod +x Uru-v0.4.0-beta.1-x86_64.AppImage && ./Uru-v0.4.0-beta.1-x86_64.AppImage` |
| **Linux (Debian-based x86_64)** | [`uru_0.4.0~beta.1_amd64.deb`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru_0.4.0~beta.1_amd64.deb) | Ubuntu, Debian, Mint (x86_64) • *Includes GUI + CLI + C-ABI* | `sudo dpkg -i uru_0.4.0~beta.1_amd64.deb` |
| **Linux (RPM-based x86_64)** | [`uru-0.4.0~beta.1-1.x86_64.rpm`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-0.4.0~beta.1-1.x86_64.rpm) | Fedora, RHEL, openSUSE, Rocky Linux (x86_64) | `sudo dnf install uru-0.4.0~beta.1-1.x86_64.rpm` |
| **Linux (RPM-based aarch64)** | [`uru-0.4.0~beta.1-1.aarch64.rpm`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-0.4.0~beta.1-1.aarch64.rpm) | Fedora, RHEL, openSUSE, Rocky Linux (ARM64) | `sudo dnf install uru-0.4.0~beta.1-1.aarch64.rpm` |
| **Linux (Generic x86_64)** | [`uru-v0.4.0-beta.1-linux-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-linux-x86_64.tar.gz) | Portable Tarball (Any Linux) • *Includes GUI + CLI* | `tar -xzf uru-v0.4.0-beta.1-linux-x86_64.tar.gz && sudo ./uru-v0.4.0-beta.1-linux-x86_64/install.sh` |
| **Linux (Arch-based)** | [`uru-0.4.0-beta.1-1-x86_64.pkg.tar.zst`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-0.4.0-beta.1-1-x86_64.pkg.tar.zst) | Arch Linux, Manjaro, EndeavourOS • *Includes GUI + CLI* | `sudo pacman -U uru-0.4.0-beta.1-1-x86_64.pkg.tar.zst` |
| **Linux (Arch-based)** | [`PKGBUILD`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/PKGBUILD) | AUR / Native Makepkg Recipe | `makepkg -si PKGBUILD` |
| **Linux (Debian-based ARM64)** | [`uru_0.4.0~beta.1_arm64.deb`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru_0.4.0~beta.1_arm64.deb) | Raspberry Pi OS, Graviton, Ampere (Native AArch64) | `sudo dpkg -i uru_0.4.0~beta.1_arm64.deb` |
| **Linux (Generic ARM64)** | [`uru-v0.4.0-beta.1-linux-arm64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/uru-v0.4.0-beta.1-linux-arm64.tar.gz) | Portable ARM64 (GNU / Musl) | `tar -xzf uru-v0.4.0-beta.1-linux-arm64.tar.gz && sudo ./uru-v0.4.0-beta.1-linux-arm64/install.sh` |

---

## 🔒 Cryptographic Checksums (`SHA-256`)

Verify download integrity directly via:
```bash
curl -sLO https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.0-beta.1/SHA256SUMS.txt && sha256sum -c SHA256SUMS.txt
```

<details>
<summary><strong>📋 Official SHA-256 Fingerprints (v0.4.0-beta.1)</strong></summary>

```
0ee744af66222eaf6cea68a4ab372af03ca321838ccf93c7d24267da645f3e0d  PKGBUILD
77be094cb297a07af8ed3922577d9bc18a2aa8bcab205075094d936265e1370e  Uru-v0.4.0-beta.1-x86_64.AppImage
a6b2e09efc0ee3bc7b3999f6e94fdb9095d7a334c286351df605563c929955c7  UruSetup-v0.4.0-beta.1-arm64.exe
9fa9c156ada5c93d35366b28ca90d4fb27977982bfb396c8685198eb533d087d  UruSetup-v0.4.0-beta.1-win64.exe
a68ce1a39d085e9a6590af5742cd5dc1d853879bde066e59dd6746f247df2f7f  uru-0.4.0-beta.1-1-x86_64.pkg.tar.zst
f09ffb1216e0c4fc20e37d10244c0ae2aa10e138176e9132cb2b124c3ef24345  uru-0.4.0beta1-1-x86_64.pkg.tar.xz
b352774c1b3cea2e11be767f97b5edf6310d04e07af2f5d602e9a747d25bcb59  uru-0.4.0~beta.1-1.aarch64.rpm
0b0321d86e30d05f9fadafe6d0fbce3be51be93f96fbf869beb4f3e148aeddf1  uru-0.4.0~beta.1-1.x86_64.rpm
d2cc586d2b58b35dd3474cac684ed85db41c7ce835c8108508293925c6302826  uru-v0.4.0-beta.1-linux-arm64.tar.gz
ce1ba9b87df49bd7c7f0d6ea088bc77d9d9b5ee7105434e080e377c16d31eb7a  uru-v0.4.0-beta.1-linux-x86_64.tar.gz
ae03f920269cb11458dbd2f3bf786372d782928ee441975a44565b5c00a41919  uru-v0.4.0-beta.1-macos-arm64.tar.gz
1c5b529afd4d1f2a7c53c37e185054caa6efa4bd91ed91a6dc4bc1454f3b660d  uru-v0.4.0-beta.1-macos-x86_64.tar.gz
db65d94156673a8cb3d41ffe97fa0037120b7f1dac6136bc288fa9c7da37a8d2  uru-v0.4.0-beta.1-windows-arm64.zip
77704ea69bc27b3156a311027542917cddb2c3e48a8694332095f46ac1b0e4c6  uru-v0.4.0-beta.1-windows-x86_64.zip
42ce74e1ff4525b8d3850a2f1fc321fc05c449dc5e0062ebbf682aca9b28ef39  uru_0.4.0-beta.1_arm64.deb
7e6b06c50c18aed190c11ef7556ab66f64f096fb816c8726b3e8cc27f9304062  uru_0.4.0~beta.1_amd64.deb
c921f5138355f0df38e34a6a9c1f0a964a7d014a66f8e5f24b223bf85c4ec930  uru_0.4.0~beta.1_arm64.deb
```

</details>

---

<a id="test-suite--quality-engineering"></a><a id="-test-suite--quality-engineering"></a><a id="test-suite"></a>
## 🧪 Test Suite & Quality Engineering

URU maintains rigorous verification standards with continuous automated regression and fuzz testing:

* **114 Passing Unit & Integration Tests**: Comprehensive coverage spanning codec round-trips (FastCDC, Zstandard, LZMA2, Deflate, Bzip2), cryptographic key derivation (Argon2id, ML-KEM-1024), RS16 bit-rot repair, VFS projections, and cross-platform GUI controllers.
* **Property-Based Fuzz Testing**: Cauchy Reed-Solomon erasure coding and FastCDC chunking fuzzing via `cargo-fuzz` and `quickcheck`.
* **Memory Safety & Zero Warnings**: Memory-safe architecture by default with explicitly audited unsafe boundaries enforced by `#![deny(unsafe_op_in_unsafe_fn)]` and strict compiler warnings (`-D warnings`).

---

<a id="quickstart-cli-guide"></a><a id="-quickstart-cli-guide"></a><a id="quickstart"></a>
## 🚀 Quickstart CLI Guide

### 1. Creating Next-Gen `.ZUR` Archives with Content Deduplication
```bash
# Ultra-fast parallel compression with FastCDC deduplication
uru a backup.zur /path/to/data/

# High-ratio archival mode with Argon2id + ML-KEM-1024 encryption
uru a secure_backup.zur /sensitive/data/ --password "MySecretPassphrase" --quantum

# Set a strict dynamic RAM ceiling to safeguard system multitasking
uru a bigdata.zur /large/dir/ --max-memory 4GB
```

### 2. Zero-Trust Extraction & Safe Quarantine
```bash
# Extract with automated Zip-Slip path sanitization
uru x archive.zur -o ./output/

# Extract with Content Disarm & Reconstruction (strips document macros)
uru x incoming.zip -o ./quarantine/ --sanitize
```

### 3. Transparent Virtual Filesystem Mount (No Extraction Needed)
```bash
# Mount a 500GB archive instantly to a local mountpoint in under 10ms
uru mount enterprise_dataset.zur /mnt/archive/
```

### 4. Security DLP Secret Scanning
```bash
# Audit an archive for leaked API keys, tokens, and private certificates
uru dlp release_candidate.tar.gz
```

### 5. In-Terminal Truecolor QuickLook
```bash
# Render high-resolution graphics and media directly in your terminal
uru view archive.zur "schematic.png"
```

---

<a id="plugin-development-kit-pdk"></a><a id="-plugin-development-kit-pdk"></a><a id="pdk"></a>
## 🔌 Plugin Development Kit (PDK)

URU supports external capability packs (`.npack`) loaded via a frozen C-ABI v1:

```c
#include <uru/uru.h>
#include <stdio.h>

int main(void) {
    printf("[*] URU C-API Version: %s\n", uru_version_string());
    
    // Open a ZUR container
    uru_archive_t* arc = uru_open("dataset.zur", URU_OPEN_READ);
    if (!arc) {
        fprintf(stderr, "Failed to open archive\n");
        return 1;
    }
    
    printf("[✓] Successfully mounted ZUR container with %llu entries\n", 
           uru_entry_count(arc));
    uru_close(arc);
    return 0;
}
```

---

<a id="quantum-resilient-security--zero-trust"></a><a id="-quantum-resilient-security--zero-trust"></a><a id="security"></a>
## 🛡️ Quantum-Resilient Security & Zero-Trust

> [!NOTE]
> URU adheres to the **Principle of Least Privilege** and strict zero-trust ingestion standards.

* **Zip-Slip Elimination:** Rejects paths attempting path traversal (`../`), null byte injections (`\0`), absolute root overrides, and Windows reserved names (`CON`, `PRN`, `AUX`, `NUL`).
* **NTFS Alternate Data Stream (ADS) Neutralization:** Blocks hidden streams (`file.txt:hidden.exe`).
* **Cloaked Executable Quarantine:** Uses UK National Archives PRONOM binary signatures to identify Mach-O, ELF, or PE binaries masked with document extensions (`report.pdf.exe` or `image.png` containing ELF headers).
* **Merkle Root Seal:** Cryptographically signs container roots with Ed25519 (`uru seal` / `uru verify`) guaranteeing tamper-proof supply chain integrity.

---

<a id="technical-documentation"></a><a id="-technical-documentation"></a><a id="docs"></a>
## 📖 Technical Documentation

Comprehensive engineering manuals and architectural specifications are maintained in the [`docs/`](docs) directory:

| Specification / Guide | Scope & Architectural Focus | Direct Link |
|:---|:---|:---:|
| **Systems Architecture** | Hardware SIMD pipeline, FastCDC chunking engine & virtual filesystem | [📖 Read Guide](docs/SYSTEMS_ARCHITECTURE.md) |
| **ZUR Container Specification** | Byte-level container format, Reed-Solomon RS16 framing & Merkle roots | [📖 Read Guide](docs/ZUR_CONTAINER_SPECIFICATION.md) |
| **Project Continuity & IP Dossier** | Comprehensive engineering ledger, mathematical models & system invariants | [📖 Read Guide](docs/PROJECT_CONTINUITY_AND_IP_DOSSIER.md) |
| **Academic Research & Methodology** | Publication trilogy (JOSS, FAST, DCC), benchmark data & experimental rigor | [📖 Read Guide](Academic%20Research/README.md) |
| **Developer Handbook** | Contributor setup, test harnesses, libFuzzer fuzzing & CI/CD workflows | [📖 Read Guide](docs/DEVELOPER_HANDBOOK.md) |
| **Plugin Development Guide (PDK)** | Authoring native C-ABI dynamic capability packs and specialized domain codecs | [📖 Read Guide](pdk/README.md) |
| **Windows Shell Integration** | Windows 11 `IExplorerCommand` context menu & Inno Setup scripts | [📖 Read Guide](docs/WINDOWS_INTEGRATION_AND_INSTALLER.md) |
| **Distributed Computing Spec** | Peer-to-peer cluster backup, chunk swarms & Raft consensus | [📖 Read Guide](docs/DISTRIBUTED_COMPUTING_SPEC.md) |
| **Licensing & IP Strategy** | Dual-licensing model, commercial terms, patents & trademarks | [📖 Read Guide](docs/LICENSING_AND_IP_STRATEGY.md) |
| **Patent & Research Spec** | Deep technical patent claim specifications & academic publication designs | [📖 Read Guide](Academic%20Research/Methodology/PATENT_AND_RESEARCH_SPECIFICATION.md) |
| **Project Status & Roadmap** | Production milestone tracker, readiness checklist & v1.0.0 roadmap | [📖 Read Guide](docs/PROJECT_STATUS_AND_ROADMAP.md) |

---

<a id="license--compliance"></a><a id="-license--compliance"></a><a id="license"></a>
## 📜 License & Compliance

URU and the ZUR Container Format use a **Decoupled 3-Tier Licensing Architecture**:

* **Tier 1 (The Open Format & Reader):** The `.zur` specification and the zero-allocation C99 decompressor library (`libzur-minimal`) are licensed under the **Apache License, Version 2.0** ([`LICENSE-APACHE`](LICENSE-APACHE)) or **MIT License** ([`LICENSE-MIT`](LICENSE-MIT)) with express patent protection grants to ensure friction-free universal ecosystem adoption across operating systems, `libarchive`, and kernel tools.
* **Tier 2 (The Core Engine & Archiver):** The `uru` archiving engine, deduplication core, and GUI suites are licensed under the **GNU General Public License, Version 3.0 or later** ([`LICENSE-GPL`](LICENSE-GPL)). Commercial entities requiring closed-source embedding may purchase a commercial dual-licensing exemption from the copyright holder.
* **Tier 3 (Brand, Trademarks & Educational IP):** The "URU"™ and "ZUR"™ trademarks, conformance test suite, and definitive engineering textbooks are **All Rights Reserved** (Proprietary Author Copyright).

See [`LICENSE`](LICENSE) and [`docs/LICENSING_AND_IP_STRATEGY.md`](docs/LICENSING_AND_IP_STRATEGY.md) for full legal frameworks and grant eligibility.

*Architected & Maintained by Saleesh.*
