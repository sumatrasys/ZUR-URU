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
[![Release](https://img.shields.io/badge/Release-v0.4.2--beta1-00E5FF?style=for-the-badge&logo=rocket&logoColor=black)](https://github.com/sumatrasys/ZUR-URU/releases/tag/v0.4.2-beta1)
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
> URU is currently in active Public Beta: CLI Engine (**v0.4.2-beta1**), Windows GUI (**v0.3.5-beta1**), Linux GUI (**v0.1.5-alpha1**), macOS GUI (**v0.1.3-alpha1**), ZUR Container Format (**v0.8.3-beta.1**), and DungBeetle26 Benchmark Corpus (**v0.7.1**). While extensively benchmarked across the multi-gigabyte DungBeetle26 corpus, users are advised to retain primary copies of critical data during the pre-1.0 evaluation period.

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

*Benchmarked on Lenovo ThinkPad T480 (Intel Core i5-8350U @ 1.70 GHz, 4 physical cores / 8 hardware threads, 24 GB DDR4 RAM, SanDisk SD9TN8W512G1001 512 GB SATA III M.2 SSD, Windows 11 Pro host / WSL2 Debian 13 guest, pinned via `taskset -c 2` on tmpfs). Dataset: DungBeetle26 Tier 1 Basic (frozen mixed-provenance corpus combining authentic upstream assets and deterministic synthetic workloads; 516,266,718 bytes / 492.35 MiB uncompressed, 7,151 files across 12 categories).*

| Metric / Capability | TAR.GZ (Gzip L6) | 7-Zip (LZMA2 Solid L9) | Zstandard (L3 -T4) | **URU (Balanced)** | **URU (Fast)** |
|:---|:---:|:---:|:---:|:---:|:---:|
| **Compression Ratio (Tier 1)** | 3.21x (153.4 MiB) | **10.55x (46.7 MiB)** | 8.62x (57.1 MiB) | 8.67x (56.8 MiB) | 8.18x (60.2 MiB) |
| **Compression Speed** | 26.5 MB/s | 10.1 MB/s | **447.9 MB/s** | 108.5 MB/s | 150.2 MB/s |
| **Decompression Speed** | 140.1 MB/s | 175.0 MB/s | 376.1 MB/s | 425.3 MB/s | **584.6 MB/s** 🚀 |
| **Single-File Random Seek** | 3,305.4 ms *(3.3s)* | 1,608.3 ms *(1.6s)* | 793.2 ms | **90.1 ms (17.9x faster)** ⚡ | **93.3 ms (17.2x faster)** ⚡ |
| **Decompression RAM** | 11.0 MB | 1,662.0 MB | 103.5 MB | 236.0 MB *(7.0x lower)* | **133.2 MB (12.5x lower)** |
| **Stream Chunk Deduplication** | ❌ None | ⚠️ Solid-only | ❌ None | **✅ FastCDC (Content-Defined)** | **✅ FastCDC (Content-Defined)** |
| **Bit-Rot Self-Healing** | ❌ None | ❌ None | ❌ None | **✅ Autonomous Cauchy RS16** | **✅ Autonomous Cauchy RS16** |
| **Integrity Architecture** | ❌ CRC-32 | ⚠️ CRC-32 / SHA-256 | ⚠️ XXH64 | **✅ BLAKE3 Merkle Tree** | **✅ BLAKE3 Merkle Tree** |
| **Post-Quantum Encryption** | ❌ None | ❌ AES-256 only | ❌ None | **✅ FIPS 203 ML-KEM + Argon2id** | **✅ FIPS 203 ML-KEM + Argon2id** |
| **Driverless Virtual Mount** | ❌ Requires Archivemount | ❌ None | ❌ None | **✅ Native Windows ProjFS & FUSE3** | **✅ Native Windows ProjFS & FUSE3** |
| **Security DLP & Macro CDR** | ❌ None | ❌ None | ❌ None | **✅ Automated Secret & Malware Scan** | **✅ Automated Secret & Malware Scan** |
| **Terminal Truecolor Preview** | ❌ None | ❌ None | ❌ None | **✅ Kitty / iTerm2 / Sixel / ANSI** | **✅ Kitty / iTerm2 / Sixel / ANSI** |

---

<a id="visual-terminal-cockpit"></a><a id="-visual-terminal-cockpit"></a>
## 💻 Visual Terminal Cockpit

URU features a hardware-monitoring terminal dashboard designed for system engineers, datacenter operators, and forensic analysts:

```
┌─ URU v0.4.2-beta1 TERMINAL COCKPIT ──────────────────────────────────────────┐
│ Target: /srv/data/archive_dataset.zur                     Format: ZUR v0.8.3 │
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

Official release packages are hosted on [GitHub Releases](https://github.com/sumatrasys/ZUR-URU/releases/tag/v0.4.2-beta1) with unified suite versioning (`v0.4.2-beta1`) and cryptographically verified via SHA-256.

> [!TIP]
> **Prefer an Interactive Web Selector?**  
> Use the 3-stage dropdown picker on [**sumatrasys.github.io/ZUR-URU/#download-picker**](https://sumatrasys.github.io/ZUR-URU/#download-picker) for automatic OS detection, instant package matching, and one-click SHA-256 copy.

### 🎯 3-Stage Cascading Download Selector

<details open>
<summary><b>🪟 Windows Distributions (x86-64 / ARM64)</b></summary>
<br>

<details open>
<summary><b>&nbsp;&nbsp;&nbsp;&nbsp;🖥️ Windows x86-64 (Standard Intel / AMD 64-bit PC)</b></summary>
<br>

| Package Type | Artifact Filename | Size | Description & Quick Install |
|---|---|---|---|
| **💾 GUI Installer (Recommended)** | [`uru-v0.4.2-beta1-windows-x64-setup.exe`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-windows-x64-setup.exe) | ~64 MB | WPF Fluent GUI + Windows 11 Shell Context Menu + CLI engine. Double-click to install. |
| **📁 GUI Portable (No Install)** | [`uru-v0.4.2-beta1-windows-x64-gui.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-windows-x64-gui.zip) | ~160 MB | Standalone portable bundle. Extract & run `UruApp.exe` directly from USB without admin rights. |
| **⚡ CLI Only (Headless Engine)** | [`uru-cli-v0.4.2-beta1-windows-x64.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-v0.4.2-beta1-windows-x64.zip) | ~5 MB | Lightweight terminal-only engine (`uru.exe`) + `install.bat` for PowerShell / Command Prompt. |

</details>

<details>
<summary><b>&nbsp;&nbsp;&nbsp;&nbsp;📱 Windows ARM64 (Snapdragon X Elite / Surface Pro X)</b></summary>
<br>

| Package Type | Artifact Filename | Size | Description & Quick Install |
|---|---|---|---|
| **💾 GUI Installer (Recommended)** | [`uru-v0.4.2-beta1-windows-arm64-setup.exe`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-windows-arm64-setup.exe) | ~61 MB | Native ARM64 installer: WPF GUI, Windows 11 ARM64 shell extension, and CLI. |
| **📁 GUI Portable (No Install)** | [`uru-v0.4.2-beta1-windows-arm64-gui.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-windows-arm64-gui.zip) | ~137 MB | Native ARM64 standalone folder. Extract and run `UruApp.exe`. |
| **⚡ CLI Only (Headless Engine)** | [`uru-cli-v0.4.2-beta1-windows-arm64.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-v0.4.2-beta1-windows-arm64.zip) | ~4 MB | Native ARM64 terminal engine (`uru.exe`) + `install.bat`. |

</details>

</details>

<details open>
<summary><b>🐧 Linux Distributions (Universal / Debian / Ubuntu / Fedora / Arch)</b></summary>
<br>

<details open>
<summary><b>&nbsp;&nbsp;&nbsp;&nbsp;🚀 Universal (All Linux Distros)</b></summary>
<br>

| Package Type | Artifact Filename | Size | Description & Quick Install |
|---|---|---|---|
| **🚀 Standalone AppImage (GUI + CLI)** | [`uru-v0.4.2-beta1-linux-x86_64.AppImage`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-linux-x86_64.AppImage) | ~23 MB | Universal desktop application: Slint native GUI + embedded CLI. `chmod +x` and run. |
| **📁 Desktop GUI Bundle** | [`uru-v0.4.2-beta1-linux-x86_64-gui.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-linux-x86_64-gui.tar.gz) | ~43 MB | Native desktop tree with launcher, desktop shortcut, icons, and `install.sh`. |
| **⚡ CLI Only (x86_64 Tarball)** | [`uru-cli-v0.4.2-beta1-linux-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-v0.4.2-beta1-linux-x86_64.tar.gz) | ~10 MB | Headless engine `bin/uru`, `liburu.so`, and `install.sh`. |
| **⚡ CLI Only (ARM64 Tarball)** | [`uru-cli-v0.4.2-beta1-linux-arm64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-v0.4.2-beta1-linux-arm64.tar.gz) | ~9 MB | Native ARM64 (aarch64) headless terminal engine for Raspberry Pi / Cloud ARM. |

</details>

<details>
<summary><b>&nbsp;&nbsp;&nbsp;&nbsp;📦 Native Distro Packages (Debian / RPM / Arch)</b></summary>
<br>

| Package Type | Artifact Filename | Size | Install Command |
|---|---|---|---|
| **Debian amd64 Package** | [`uru-cli_0.4.2~beta1_amd64.deb`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli_0.4.2~beta1_amd64.deb) | ~16 MB | `sudo dpkg -i uru-cli_*.deb` |
| **Debian arm64 Package** | [`uru-cli_0.4.2~beta1_arm64.deb`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli_0.4.2~beta1_arm64.deb) | ~6 MB | `sudo dpkg -i uru-cli_*.deb` |
| **RPM x86_64 Package** | [`uru-cli-0.4.2~beta1-1.x86_64.rpm`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-0.4.2~beta1-1.x86_64.rpm) | ~4 MB | `sudo rpm -i uru-cli-*.x86_64.rpm` |
| **RPM aarch64 Package** | [`uru-cli-0.4.2~beta1-1.aarch64.rpm`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-0.4.2~beta1-1.aarch64.rpm) | ~4 MB | `sudo rpm -i uru-cli-*.aarch64.rpm` |
| **Pacman Package** | [`uru-cli-0.4.2beta1-1-x86_64.pkg.tar.zst`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-0.4.2beta1-1-x86_64.pkg.tar.zst) | ~17 MB | `sudo pacman -U uru-cli-*.pkg.tar.zst` |
| **Arch Build Recipe** | [`PKGBUILD`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/PKGBUILD) | ~2 KB | `makepkg -si` |

</details>

</details>

<details open>
<summary><b>🍎 macOS Distributions (Apple Silicon & Intel)</b></summary>
<br>

<details open>
<summary><b>&nbsp;&nbsp;&nbsp;&nbsp;🍏 Apple Silicon (M1 / M2 / M3 / M4 Macs)</b></summary>
<br>

| Package Type | Artifact Filename | Size | Description & Quick Install |
|---|---|---|---|
| **🖥️ Complete Uru.app GUI Bundle** | [`uru-v0.4.2-beta1-macos-arm64-gui.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-macos-arm64-gui.tar.gz) | ~18 MB | Native macOS application bundle (`Uru.app`). Drag to `/Applications`. |
| **⚡ Terminal CLI Only** | [`uru-cli-v0.4.2-beta1-macos-arm64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-v0.4.2-beta1-macos-arm64.tar.gz) | ~5 MB | Standalone Mach-O `bin/uru` + `install.sh` for `/usr/local/bin`. |

</details>

<details>
<summary><b>&nbsp;&nbsp;&nbsp;&nbsp;💻 Intel Silicon (x86_64 Intel Macs)</b></summary>
<br>

| Package Type | Artifact Filename | Size | Description & Quick Install |
|---|---|---|---|
| **🖥️ Complete Uru.app GUI Bundle** | [`uru-v0.4.2-beta1-macos-x86_64-gui.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-v0.4.2-beta1-macos-x86_64-gui.tar.gz) | ~18 MB | Native Intel macOS application bundle (`Uru.app`). Drag to `/Applications`. |
| **⚡ Terminal CLI Only** | [`uru-cli-v0.4.2-beta1-macos-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru-cli-v0.4.2-beta1-macos-x86_64.tar.gz) | ~5 MB | Intel Mac headless CLI `bin/uru` + `install.sh`. |

</details>

</details>

<details>
<summary><b>🔬 Others (Research Corpora &amp; Benchmarks)</b></summary>
<br>

| Asset Name | Artifact Filename | Size | Scope & Description |
|---|---|---|---|
| **DungBeetle26 Tier 1 Basic** | [`dungbeetle26_tier1_basic_v0.7.1.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.7.1/dungbeetle26_tier1_basic_v0.7.1.zip) | ~157 MB | Canonical frozen benchmark suite (982.9 MB uncompressed, 7,151 files). |
| **DungBeetle26 Tier 2 Standard** | [`dungbeetle26_tier2_standard_v0.7.1.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.7.1/dungbeetle26_tier2_standard_v0.7.1.zip) | ~2.2 GB | Comprehensive enterprise test workload (8.86 GB uncompressed, 4,170 files). |
| **Research Preprints & Papers** | [`uru_research_papers_and_benchmarks_v1.2.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/uru_research_papers_and_benchmarks_v1.2.zip) | ~50 MB | Academic paper drafts, raw telemetry, methodology docs. |

</details>

---

## 🔒 Cryptographic Checksums (`SHA-256`)

Verify download integrity directly via:
```bash
curl -sLO https://github.com/sumatrasys/ZUR-URU/releases/download/v0.4.2-beta1/SHA256SUMS.txt && sha256sum -c SHA256SUMS.txt
```

<details>
<summary><strong>📋 Official SHA-256 Fingerprints (v0.4.2-beta1)</strong></summary>

```
6cc2b517801f1040cdefb677d30cd6c1d165bd4624f91429c91a7db0fbc24c93  uru-v0.4.2-beta1-windows-x64-setup.exe
41a4c5291d15744bfb82c728b2b1bc2c70126c9158b12a2473e76ce41d0b6902  uru-v0.4.2-beta1-windows-x64-gui.zip
017b79d9ea67b4a1aa6a07477c46422d836497f3da9eadc62e9d848933046cf6  uru-cli-v0.4.2-beta1-windows-x64.zip
852855bb00f5ab3e2a1387ab55efffb5c727282f7daf16625d1783df49b525bf  uru-v0.4.2-beta1-windows-arm64-setup.exe
d188c9dbb115378a4750db58a24dedaeba6e8b9301bf5ddcdc5494ff819d5875  uru-v0.4.2-beta1-windows-arm64-gui.zip
804008ad1f4e93025e117f30fc954567fe4c7804a5d73a149fd173591c8eacde  uru-cli-v0.4.2-beta1-windows-arm64.zip
ac7c6d1b7f6098f7836f2e706881fac09b7df57783114d4c3d890dd0110f4d57  uru-v0.4.2-beta1-linux-x86_64.AppImage
57a2c30cb900f4ae85354ff6ef3384622ba3c15ef4f4803b03708655bf28eb40  uru-v0.4.2-beta1-linux-x86_64-gui.tar.gz
ecfcee4ee893a39e47763215cd1b4ff484879fcee8377e4a3c72dfd34e4256f9  uru-cli-v0.4.2-beta1-linux-x86_64.tar.gz
8f97124801353c558f15e624ca7709d6a1dca19fa16bc21d1eddae2497b6dcaa  uru-cli-v0.4.2-beta1-linux-arm64.tar.gz
4d053e732ca74f5edbaf14615666bed2a21f529e2bde299bdfd77af58480799e  uru-cli_0.4.2~beta1_amd64.deb
080cd06d9177c660d165c30929b6549238b48cd09ce0c61424f89cd021d7669b  uru-cli_0.4.2~beta1_arm64.deb
33cd0ada074fd33ea682829c9d3b3bafeb31ceb18328f0b89d638ff9761f17e9  uru-cli-0.4.2~beta1-1.x86_64.rpm
ab4b0bb09ffaed593959e8ed919c370537a4b6d2bddc219c4e4e6c60ec1d1a6a  uru-cli-0.4.2~beta1-1.aarch64.rpm
24ac44e8cecc8667e58dde13793ccf55f211446049f77ee27aed02be21531759  uru-cli-0.4.2beta1-1-x86_64.pkg.tar.zst
bed7e16886b3abeb924bb17a9d9fea911f098f51920d703d594180b66cebd035  uru-v0.4.2-beta1-macos-arm64-gui.tar.gz
35c9ab80e0203c3b3f463ba3f507532ded7e7f599949267915e6350bbeaa5c10  uru-cli-v0.4.2-beta1-macos-arm64.tar.gz
d72ef517d948196f56b2faa7cff6a4589460488e9527674456502cd9dc5a0b9d  uru-v0.4.2-beta1-macos-x86_64-gui.tar.gz
9a20b33d52b3e2f7426e57bbbfdae1c7e9884252365c1de5ac2e96482cb11661  uru-cli-v0.4.2-beta1-macos-x86_64.tar.gz
46aa7e930e04942816a45769fea107dfd21a0e3b4c6a3c103dd1f90ade20ff02  dungbeetle26_tier1_basic_v0.7.1.zip
b7ba68aea3e4e99621a3466e3e01064a81957dbe29c50f3e50e73e794c90b2fa  dungbeetle26_tier2_standard_v0.7.1.zip
8968c73a8620bd982113e683b2e73e57a217b977d8eaec67ee2987af46b614cb  uru_research_papers_and_benchmarks_v1.2.zip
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

# Research ablation & fine-grained tuning (block size, CDC target chunk size, sort order)
uru create benchmark.zur /path/to/data/ --block-size 16M --chunk-size 32K --sort-order natural --deterministic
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

Comprehensive engineering manuals and architectural specifications are maintained in the [`docs/`](docs) directory (see [**Documentation Master Index**](docs/README.md)):

| Specification / Guide | Scope & Architectural Focus | Direct Link |
|:---|:---|:---:|
| **Documentation Master Index** | Exhaustive directory and index of all specifications, handbooks, and archives | [📖 Read Guide](docs/README.md) |
| **Systems Architecture** | Hardware SIMD pipeline, FastCDC chunking engine & virtual filesystem | [📖 Read Guide](docs/SYSTEMS_ARCHITECTURE.md) |
| **ZUR Container Specification** | Byte-level container format, Reed-Solomon RS16 framing & Merkle roots | [📖 Read Guide](docs/ZUR_CONTAINER_SPECIFICATION.md) |
| **Project Continuity & IP Dossier** | Comprehensive engineering ledger, mathematical models & system invariants | [📖 Read Guide](docs/PROJECT_CONTINUITY_AND_IP_DOSSIER.md) |
| **Academic Research & Methodology** | Publication trilogy (JOSS, FAST, DCC), benchmark data & experimental rigor | [📖 Read Guide](Academic%20Research/README.md) |
| **Developer Handbook** | Contributor setup, test harnesses, libFuzzer fuzzing & CI/CD workflows | [📖 Read Guide](docs/DEVELOPER_HANDBOOK.md) |
| **Plugin Development Guide (PDK)** | C-ABI dynamic capability packs, OEM hardware acceleration & domain codecs | [📖 Read Guide](docs/PLUGIN_DEVELOPMENT_GUIDE.md) |
| **Industry Innovation Guide** | FinTech tick streams, DICOM medical imaging & AI foundation model tensor packing | [📖 Read Guide](docs/INDUSTRY_PLUGIN_GUIDE.md) |
| **Windows Shell Integration** | Windows 11 `IExplorerCommand` context menu & Inno Setup scripts | [📖 Read Guide](docs/WINDOWS_INTEGRATION_AND_INSTALLER.md) |
| **Distributed Computing Spec** | Peer-to-peer cluster backup, chunk swarms & Raft consensus | [📖 Read Guide](docs/DISTRIBUTED_COMPUTING_SPEC.md) |
| **Licensing & IP Strategy** | Dual-licensing model, commercial terms, patents & trademarks | [📖 Read Guide](docs/LICENSING_AND_IP_STRATEGY.md) |
| **R&D Focus & 7 Research Frontiers** | Active research tracks: near-duplicate CDC, reversible recompression, AI tensors, and verifiable custody | [📖 Read Guide](docs/RESEARCH_AND_DEVELOPMENT.md) |
| **Third-Party GUI & Ecosystem Guide** | Building independent GUIs, C-ABI integration, bundling rights, and attribution | [📖 Read Guide](docs/ECOSYSTEM_AND_INTEGRATION.md) |
| **Community Governance Standard** | Decentralized democracy, zero certification liability, and automated CI test standards | [📖 Read Guide](docs/COMMUNITY_GOVERNANCE.md) |
| **Project Sponsorship & R&D Funding** | Sponsoring independent open-source research and algorithmic development | [📖 Read Guide](SPONSORS.md) |
| **Patent & Research Spec** | Deep technical patent claim specifications & academic publication designs | [📖 Read Guide](docs/PATENT_AND_RESEARCH_SPECIFICATION.md) |
| **Project Status & Roadmap** | Production milestone tracker, readiness checklist & v1.0.0 roadmap | [📖 Read Guide](docs/PROJECT_STATUS_AND_ROADMAP.md) |
| **Archival Dossiers & Manuals** | Executive slide decks, reviewer feedback, and historical reference works | [📖 Read Guide](docs/archive) |

---

<a id="license--compliance"></a><a id="-license--compliance"></a><a id="license"></a>
## 📜 License & Compliance

URU and the ZUR Container Format use a **Decoupled 3-Tier Licensing Architecture**:

* **Tier 1 (The Open Format & Reader):** The `.zur` specification and the zero-allocation C99 decompressor library (`libzur-minimal`) are licensed under the **Apache License, Version 2.0** ([`LICENSE-APACHE`](LICENSE-APACHE)) or **MIT License** ([`LICENSE-MIT`](LICENSE-MIT)) with express patent protection grants to ensure friction-free universal ecosystem adoption across operating systems, `libarchive`, and kernel tools.
* **Tier 2 (The Core Engine & Archiver):** The `uru` archiving engine, deduplication core, and GUI suites are licensed under the **GNU General Public License, Version 3.0 or later** ([`LICENSE-GPL`](LICENSE-GPL)). Commercial entities requiring closed-source embedding may purchase a commercial dual-licensing exemption from the copyright holder.
* **Tier 3 (Brand, Trademarks & Educational IP):** The "URU"™ and "ZUR"™ trademarks, conformance test suite, and definitive engineering textbooks are **All Rights Reserved** (Proprietary Author Copyright).

See [`LICENSE`](LICENSE) and [`docs/LICENSING_AND_IP_STRATEGY.md`](docs/LICENSING_AND_IP_STRATEGY.md) for full legal frameworks and grant eligibility.

*Project Architect: Saleesh (https://github.com/saleesh4u) • Project Contact: Sumatra Singularity (https://github.com/sumatrasys)*
