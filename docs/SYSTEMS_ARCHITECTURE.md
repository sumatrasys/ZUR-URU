# URU (Universal aRchiving Utility)
## Systems Architecture Blueprint & Technical Project Plan

**Document Version:** 1.0.0-Draft  
**Date:** 2026-10-14  
**Project:** URU Utility  
**Repository Path:** `URU Utility/`  
**Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
**Project Contact:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  

---

## 1. Executive Summary & Mission

### 1.1 The Challenge
For over three decades, the archive and compression ecosystem has been dominated by legacy utilities: **7-Zip** (1999), **WinRAR** (1993), and standard Unix tools (**tar**, **gzip**, **bsdtar**). While battle-tested, their architectures reflect the hardware constraints of the 1990s:
* **The NVMe Bottleneck:** Legacy single-threaded or coarse-grained threading models choke on modern NVMe drives (5–7+ GB/s read/write) when extracting or archiving directories with hundreds of thousands of small files (e.g., `node_modules`, git repositories, build caches).
* **Vulnerability-Prone Parsers:** Manual memory management in C/C++ format decoders has repeatedly caused severe vulnerabilities (e.g., CVE-2023-38831 in WinRAR, CVE-2022-29072 in 7-Zip, pervasive Zip-Slip directory traversal exploits).
* **Passive "File Tombs":** Legacy formats lock data in cold storage. Accessing a 10 KB file inside a 50 GB solid archive requires decompressing gigabytes of preceding data, preventing instant mounting, cloud streaming, or random access.
* **Integrity as an Afterthought:** CRC32 provides zero cryptographic assurance. SHA-256 validation requires awkward separate utilities (`sha256sum`) and redundant disk I/O passes.

### 1.2 The URU Mission
**URU (Universal aRchiving Utility)** is an ultra-modern, high-throughput, memory-safe systems utility engineered in Rust. URU operates on two fundamental fronts:
1. **The Ultimate Drop-In Archiver for Legacy Formats:** Radically accelerates reading, writing, and testing standard `.zip`, `.tar` (`.gz`, `.zst`, `.xz`, `.bz2`), and `.7z` archives using kernel-bypass asynchronous I/O, SIMD vectorization, and work-stealing parallelism while guaranteeing complete safety by default.
2. **The Flagship Host for the `.zur` Container Format:** Introduces next-generation capabilities including instant virtual filesystem mounting (Ghost-Mount), supply-chain attestation (`uru verify --against git:<commit>`), inline single-pass multi-hashing, and optional hardware acceleration packs.

---

## 2. Threat Model & Safe-by-Default Architecture

Unlike legacy archivers where security checks are optional or post-extraction, URU enforces a **Zero-Trust Parsing and Extraction Envelope**.

```
Untrusted Archive Stream
          │
          ▼
┌────────────────────────────────────────────────────────┐
│  Phase 1: Pre-Decompression Bounds & Grammar Check     │
│  • Memory ceiling validation (RSS Hard-Cap)           │
│  • Strict Little-Endian integer bounds (No Varints)   │
│  • Cycle detection in directory DAGs                  │
│  • Expansion Ratio Budget (< 1000:1, non-sparse)      │
└────────────────────────────────┬───────────────────────┘
                                 │ Pass
                                 ▼
┌────────────────────────────────────────────────────────┐
│  Phase 2: In-Line Hash & Signature Verification        │
│  • Single-pass SIMD Multi-Hash (BLAKE3 / SHA-256/XXH3)│
│  • AEAD Poly1305 / AES-GCM verification before decode  │
│  • Ed25519 manifest signature check                   │
└────────────────────────────────┬───────────────────────┘
                                 │ Pass
                                 ▼
┌────────────────────────────────────────────────────────┐
│  Phase 3: Micro-Sandboxed OS Extraction Layer          │
│  • Linux Landlock / Seccomp-BPF / Windows AppContainer │
│  • Open directory handle relative writes (openat2)     │
│  • Canonical tokenized path array resolution           │
│  • Mark-of-the-Web (Zone.Identifier) propagation      │
│  • Sanitization of reserved names (CON, NUL, COM1-9)   │
└────────────────────────────────┬───────────────────────┘
                                 │
                                 ▼
                   Validated Destination Files
```

### 2.1 Addressing Real Vulnerabilities (Beyond Language Safety)
A critical insight established in the project review is that major archiver exploits (such as WinRAR CVE-2023-38831) were **logic flaws, ambiguous path parsing, and shell handling defects**, not simple C/C++ buffer overflows. URU addresses these structural hazards directly:

1. **Strict Path Sanitization & Tokenized Path Parsing:**
   * Paths are decomposed into strict arrays of UTF-8 tokens (e.g., `["usr", "local", "bin", "tool"]`).
   * Forward slashes, backslashes, absolute prefixes (`/`, `C:\`), dot-segments (`.`, `..`), and null bytes (`\0`) are rejected syntactically by the grammar validator before reaching the filesystem.
2. **Handle-Relative No-Follow File Creation:**
   * Files are created relative to an existing open directory handle using kernel-level no-follow semantics:
     * **Linux:** `openat2` with `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS` (Linux 5.6+).
     * **Windows:** NtCreateFile using relative handle bounds and `FILE_OPEN_REPARSE_POINT` rejection.
     * **macOS:** `openat` with `O_NOFOLLOW_ANY`.
   * This completely neutralizes symlink race conditions (TOCTOU) and directory-traversal "Zip Slip" attacks.
3. **Symlink and Hardlink Containment:**
   * Symlinks are deferred until all target files are extracted.
   * Symlinks pointing outside the target directory root or resolving into recursive loops are discarded by default, with a forensic alert issued.
4. **Mark-of-the-Web (MotW) Preservation:**
   * Standard utilities often strip `Zone.Identifier` (Windows) or `com.apple.quarantine` (macOS), weakening OS protections. URU explicitly propagates MotW tags from the archive container to every extracted file.
5. **Zip-Bomb and Ratio Defenses:**
   * Standard decompression engines fail when handling petabyte expansion ratios.
   * URU enforces an absolute declared memory budget and tracks dynamically expanding streams against uncompressed limits.
   * Legitimate zero-filled disk images are handled via specialized sparse `ZERO` frames and filesystem hole punching (`fallocate` / `FSCTL_SET_SPARSE`) rather than decompression loops.
6. **Operating System Privilege Clamping:**
   * Setuid, setgid, and sticky bits are stripped by default unless an explicit `--preserve-permissions` override is passed with verified root privileges.
   * Windows Alternate Data Streams (ADS, e.g. `file.txt:evil.exe`) and reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`) are remapped deterministically with clear audit notices.

---

## 3. High-Throughput Engine & Storage Architecture

URU is designed from the ground up to saturate PCIe 4.0/5.0 NVMe storage bandwidth (5–7+ GB/s) and modern multi-core processors.

### 3.1 Kernel-Bypass Asynchronous I/O Pipeline
Legacy tools issue synchronous, blocking `read()` and `write()` calls, forcing CPU worker threads to stall on filesystem metadata updates and lock contention.

* **Linux Engine (`io_uring`):** Uses submission (SQ) and completion (CQ) ring buffers mapped into user memory via `tokio-uring`. Batches thousands of small directory and file writes in a single system transition.
* **Windows Engine (IOCP & DirectStorage):** Employs I/O Completion Ports combined with asynchronous memory mapping (`CreateFileMappingW`) and overlapped write buffers.
* **macOS Engine (`kqueue`):** Thread-isolated `preadv` and `pwritev` queues with thread affinity.
* **Direct I/O (`O_DIRECT`):** For massive archives (> 10 GB), URU bypasses operating system page caches, avoiding RAM pollution and page eviction of active processes.

### 3.2 Memory Governor & Dynamic Ceiling Controller
Power users can set a strict memory ceiling (e.g., `--max-memory 4GB`). If the user requests an ultra-dense compression level that would normally consume 16 GB of RAM, URU dynamically scales dictionary window sizes and worker thread counts to operate right at the hardware limit without crashing into Out-Of-Memory (OOM) termination.

```
Available Physical RAM: 16 GB
User Memory Ceiling:    --max-memory 4GB
          │
          ▼
┌────────────────────────────────────────────────────────┐
│               URU Dynamic Memory Governor              │
│                                                        │
│  [Codec Dictionary Allocation]  =  1.5 GB              │
│  [Async I/O Ring Buffers]       =  512 MB              │
│  [Work-Stealing Rayon Pool]     =  1.5 GB (16 Threads) │
│  [Safety Headroom Buffer]       =  500 MB              │
└────────────────────────────────────────────────────────┘
```

---

## 4. Abstract Hardware Fabric (AHF) & Codec Architecture

URU avoids vendor lock-in and bloated static binaries by adopting a **Rust-Centered Pragmatic Hybrid Architecture**.

### 4.1 Trait Abstraction & Pure-Rust Migration Path
The core data engine interacts strictly with the `CompressionEngine` trait abstraction:

```rust
pub trait CompressionEngine: Send + Sync {
    fn algorithm(&self) -> Algorithm;
    fn compress(&self, input: &[u8], output: &mut [u8], params: &CodecParams) -> Result<usize, CodecError>;
    fn decompress(&self, input: &[u8], output: &mut [u8]) -> Result<usize, CodecError>;
    fn stream_decompress<'a>(
        &self, 
        reader: Box<dyn Read + 'a>, 
        writer: Box<dyn Write + 'a>
    ) -> Result<u64, CodecError>;
    fn is_hardware_accelerated(&self) -> bool;
}
```

This design allows backends to be toggled via Cargo feature flags and swapped over time without modifying business logic:
* **`backend-hybrid` (Default for x86_64, Windows, macOS):** Links hardware-vectorized C/Assembly routines (`libdeflate-sys`, `zstd-sys`, `fast-lzma2`) for maximum throughput.
* **`backend-pure-rust` (Default for RISC-V, WebAssembly, Embedded):** Statically compiles pure, 100% memory-safe Rust crates (`zlib-rs`, `lzma-rs`, `zstd-safe`), requiring zero C/C++ compiler toolchains.

### 4.2 Universal Silicon Acceleration Matrix

| Target Architecture | Primary Silicon Units | Acceleration Strategy | Dispatch Mechanism |
| :--- | :--- | :--- | :--- |
| **x86_64 Desktop/Server** | AVX-512, AVX2, AMX | SIMD rolling hash, vectorized match-finding, parallel CRC32/SHA-NI | Runtime CPUID dynamic vectoring at process boot |
| **Enterprise Servers** | Intel Xeon w/ QAT PCIe | Intel QuickAssist Technology offloading streaming Deflate and SHA hashing at 100+ Gbps | Kernel-bypass user-space device mapping (`libqat`) |
| **Apple Silicon (M1–M4)** | Unified CPU + GPU + ANE | Libcompression hardware decompressor hooks, zero-copy unified memory buffers | Baked directly into macOS distribution |
| **ARM64 / Snapdragon** | Kryo CPU, Hexagon NPU | ARM NEON and SVE2 bitstream reading; NPU token classification | Dynamic loading of `pack-ai-neural` via QNN |
| **Discrete GPUs** | NVIDIA RTX / Datacenter | Massive multi-gigabyte deduplication, parallel chunk hashing | Dynamic loading of `pack-accel-cuda` via C-ABI |
| **RISC-V Systems** | RV64GC + Vector (RVV 1.0) | Pure-Rust SIMD auto-vectorization and integer intrinsics (Zbb/Zbkb) | Feature-flag static compilation (`backend-pure-rust`) |
| **SBCs / Raspberry Pi** | Cortex-A72/A76 | Cache-aligned ARM NEON assembly, zero-allocation buffers | Auto-detected low-memory mode (< 2 GB ceiling) |

---

## 5. Cryptographic Verification & Supply-Chain Security

Legacy archivers treat checksums as an afterthought. URU treats cryptographic integrity as an inline, zero-latency subsystem.

```
Incoming Stream
      │
      ▼
┌────────────────────────────────────────────────────────┐
│           SIMD Multi-Hash Tee Engine (AVX-512)         │
├───────────────┬────────────────┬───────────────────────┤
│    BLAKE3     │    SHA-256     │       XXH3-128        │
│ (Merkle Root) │(NIST Standards)│(Raw Bus Speed Check)  │
└───────┬───────┴────────┬───────┴───────────┬───────────┘
        │                │                   │
        ▼                ▼                   ▼
  Supply Chain     FIPS Compliance    Internal Transport
```

### 5.1 Single-Pass Stream Tapping (Multi-Hash Tee)
Instead of decompressing a 100 GB archive to disk and then issuing a secondary read for `sha256sum`, URU taps the CPU cache stream during decompression or compression. In a single pass, it calculates:
* **BLAKE3 Tree Hash:** Merkle-tree validation for per-chunk integrity.
* **SHA-256 / SHA-512:** Cryptographic compliance for FIPS/NIST standards.
* **XXH3-128:** Ultra-fast checksum (exceeding 15 GB/s per core).

### 5.2 Supply-Chain Protection: `uru verify --against git:<commit>`
Directly addressing supply-chain attacks like the 2024 xz backdoor (CVE-2024-3094), where malicious files were injected into release tarballs but excluded from Git repositories:
```bash
# Compares release tarball contents directly against a git commit tree
uru verify release.tar.gz --against git:v1.2.0
```
URU flags any file present in the archive that is missing from, modified within, or renamed from the signed Git repository.

### 5.3 Smart Clipboard Sniffer ("Match-on-Drop")
When opening or extracting an archive, URU checks the system clipboard for 32-, 64-, or 128-character hexadecimal hashes. If a user copied a SHA-256 hash from GitHub Releases, URU automatically compares it against the calculated stream and highlights:
```
✔ Integrity Verified: SHA-256 matches system clipboard string [8a73f8a2...]
```

### 5.4 The `.zur` Sidecar Container (`uru seal`)
Organizations that cannot immediately migrate legacy `.tar.gz` or `.zip` archives can use URU's sidecar format:
```bash
uru seal release.tar.gz
# Creates release.tar.gz.zur containing:
# - BLAKE3 Merkle tree
# - Reed-Solomon parity shards
# - Ed25519 author signature
# - FastCDC seekable index
```
This replaces fragile collections of `.sha256`, `.sig`, and `.par2` files with a single authenticated sidecar.

---

## 6. Virtual Filesystem & "Ghost-Mount" Engine

URU provides instantaneous, zero-extraction browsing of archive files:

```
OS Filesystem Read Request [Offset: 0x4A0000, Length: 64KB]
                          │
                          ▼
             FUSE (Linux/macOS) / WinFsp (Windows)
                          │
                          ▼
             URU Virtual Filesystem Router
                          │
         ┌────────────────┴────────────────┐
         ▼                                 ▼
   Indexed Archive                   Solid Stream
  (ZIP, .zur, 7z non-solid)         (tar.gz, 7z solid)
         │                                 │
Locate chunk offset via            Seek to nearest sync
Central Directory Merkle Map       checkpoint (16 MB window)
         │                                 │
         └────────────────┬────────────────┘
                          ▼
Zero-copy decode into OS kernel buffer in RAM (< 100ms)
```

* **Instant Virtual Drive:** Users can double-click a 50 GB archive and open it in under 100 milliseconds as a mounted drive letter or directory.
* **Selective In-Memory Decompression:** Applications can stream a 4K video, run portable binaries, or search code directly from inside the archive without writing a single uncompressed byte to disk.

---

## 7. Dynamic Capability Packs (`.npack`)

To keep the core download lightweight (~12–15 MB) while allowing hardware specialization, platform-heavy features are delivered as signed capability packs:

```
[Base Tier: uru-cli (~12 MB)]
           │
           ▼  (uru probe --suggest-packs)
┌──────────────────────┬──────────────────────┬──────────────────────┐
▼                      ▼                      ▼                      ▼
[pack-accel-cuda]      [pack-accel-qat]       [pack-ai-neural]       [uru-desktop]
NVIDIA GPU Dedup &     Intel QAT PCIe         INT8 ONNX Search &     GPU Slint GUI
DirectStorage (~80MB)  Offloading (~8MB)      Repair Models (~45MB)  Interface (~25MB)
```

### 7.1 The `.npack` Binary Specification
Each `.npack` file is a self-verifying package:
1. **Magic Header:** `ASCII "NPK1"` (0x4E 0x50 0x4B 0x31).
2. **Version & Metadata Size:** 4 bytes.
3. **Ed25519 Public Key ID & Signature:** 72 bytes cryptographically validating the payload against embedded project release keys.
4. **Manifest JSON:** Defines minimum URU core version, target CPU/ABI, dynamic exports.
5. **Payload:** Zstandard-compressed dynamic library (`.so`, `.dll`, `.dylib`) and frozen model weights.

### 7.2 Stable C-ABI Plugin Boundary (`uru-plugin-abi`)
To avoid Rust compiler ABI drift between compiler versions:
```rust
#[repr(C)]
pub struct UruPluginInterface {
    pub abi_version: u32,
    pub plugin_name: *const libc::c_char,
    pub init: extern "C" fn() -> i32,
    pub shutdown: extern "C" fn() -> i32,
    pub process_chunk: extern "C" fn(
        input: *const u8,
        input_len: usize,
        output: *mut u8,
        output_capacity: usize,
        out_written: *mut usize,
    ) -> i32,
}
```

---

## 8. Presentation Tier & Dual-Persona User Experience

URU separates its presentation layer into two distinct operational modes:

### 8.1 Mode A: "Frictionless" Simple Mode
Designed for zero cognitive load and everyday users:
* **Drag-and-Drop Surface:** Dropping an archive displays clear, plain actions: **Extract Here**, **Open as Virtual Drive (Ghost-Mount)**, and **Inspect**.
* **AI/Semantic Context Card:** Clear natural-language summaries (e.g., *"Archive contains 42 Figma exports, 12 audio stems, 3 Python scripts. Zero path-traversal risks detected. Authentic signature verified."*).
* **One-Click "Clean Pack":** Automatically strips OS clutter (`.DS_Store`, `Thumbs.db`, `.git`), applies optimal compression ratios, and verifies checksums transparently.

### 8.2 Mode B: "Power Cockpit" Mode
Designed for systems engineers, security researchers, and data hoarders:
* **Silicon Allocation Matrix:** Real-time visualization of CPU cores, GPU shader engines, and NPU threads executing match-finding, hashing, and decompression.
* **Interactive Zoomable Entropy Heatmap:** Maps byte distribution and compression efficiency down to 4 KB pages, instantly revealing uncompressed bloat or corrupt boundaries.
* **Granular Algorithm Sliders:** Direct control over LZMA2/Zstd dictionary buffers (4 KB to 64 GB), match-finders (BT4, HC4, Radix), and worker thread affinity.
* **Integrated Rhai/WASM Scripting REPL:** Live terminal interface for automated file-filtering and batch processing.

```
URU v1.0.0 [BUILD: x86_64-avx512] | Target: ~/datasets/imagenet_shards.tar.zst
───────────────────────────────────────────────────────────────────────────────
[I/O THROUGHPUT]  NVMe Read: 5.12 GB/s ─── Queue Depth: 64 ─── io_uring
[CPU UTILIZATION] 16 Cores [96%] ████████████████████ AVX-512 Vectorized
[RAM ALLOCATION]  7.84 GB / 12.00 GB (Hard Cap Protected)
───────────────────────────────────────────────────────────────────────────────
[HASH TEE]        BLAKE3: e3b0c442... | SHA-256: 8a73f8a2... [Inline Pass]
[COMPRESSION]     Processed: 148.2 GB ── Out: 41.6 GB (3.56:1 Ratio / 71.9% Savings)
───────────────────────────────────────────────────────────────────────────────
[ENTROPY MAP]     [Page 00000000] ■■■■■■■■■■■■■■■■■■■■ (0.998 - High Entropy)
                  [Page 00001000] □□□□□□□□□□□□□□□□□□□□ (0.012 - Zero Padding)
```

---

## 9. Zero-Residue Lifecycle & Configuration Engine

To eliminate installer bloat and persistent registry clutter, URU implements a strictly deterministic lifecycle:

* **Signed Installation Manifest (`install-manifest.json`):** Tracks every file written, registry key added, file association registered, and PATH modification made.
* **Two-Tier Uninstallation:**
  * `uru uninstall` (Standard): Removes binaries, dynamic modules, shell hooks, and registry entries, preserving user settings in `uru.toml` for future reinstalls.
  * `uru uninstall --purge` (Complete Wipe): Erases all binaries, registry keys, downloaded capability packs, cache directories, and user settings, returning the host OS to its exact pre-installation state.
* **Hermetic Portable Mode:** Placing an empty `uru.portable` sentinel file in the executable root runs URU in 100% self-contained mode (disabling registry modifications, writing temporary buffers strictly to volatile RAM or local directories).
* **Declarative Configuration (`uru.toml`):** Complete export and import of user settings, thread topologies, memory ceilings, and custom file filters for dotfile sync (`chezmoi`, `nix`).

---

## 10. Workspace Crate Architecture

The URU utility codebase is organized as a modular Rust workspace:

```
URU/
├── Cargo.toml                    # Root workspace definition & release profiles
├── crates/
│   ├── uru-core/                 # High-level engine, archive router, policy validator
│   ├── uru-codec/                # CompressionEngine trait & dynamically switched backends
│   ├── uru-crypto/               # SIMD Multi-Hash Tee, Merkle verifier, Ed25519 signer
│   ├── uru-hardware/             # CPUID vectoring, topology discovery, silicon prober
│   ├── uru-vfs/                  # FUSE & WinFsp Ghost-Mount virtual filesystem
│   ├── uru-policy/               # Landlock/AppContainer sandbox, path sanitization
│   ├── uru-plugin-abi/           # Frozen C-ABI definitions for external .npack modules
│   ├── uru-manifest/             # install-manifest.json & zero-residue rollback engine
│   ├── uru-pyo3/                 # Python bindings and zero-copy shared memory IPC
│   ├── uru-cli/                  # Terminal UI, Clap CLI, and Ratatui telemetry dashboard
│   └── uru-desktop/              # Slint-based native GPU-accelerated desktop application
├── plugins/
│   ├── pack-accel-cuda/          # NVIDIA GPU deduplication & password testing
│   ├── pack-accel-qat/           # Intel QAT kernel-bypass acceleration
│   └── pack-ai-neural/           # ONNX Runtime INT8 neural repair & semantic search
└── tests/
    ├── malicious-corpus/         # Zip Slip, path traversal, bombs, Unicode collisions
    └── conformance/              # Differential fuzzing against 7zz, bsdtar, unzip
```

---

## 11. Technical Project Plan & Milestones

URU follows a strict **benchmark-driven, falsifiable engineering roadmap**. Each milestone must satisfy predefined gates before proceeding.

### 11.1 The Falsifiable MVP Claim
> **Thesis:** URU reads and writes ZIP, TAR (`.gz`, `.zst`, `.xz`) and 7z archives with safe-by-default extraction, and is measurably faster than 7-Zip (`7zz`), `bsdtar`, and single-purpose tools on realistic workloads on the same hardware.

**Pass Criteria:**
1. **Safety:** 100% of malicious test archives are blocked or neutralized; 0 writes outside target root; 0 crashes after 24 hours of fuzzing.
2. **Small Files Throughput:** $\ge 2\times$ faster than `7zz` extracting a `node_modules` tree (100k+ files) on NVMe.
3. **Large Files:** Within 10% of `zstd -T0` and `pigz` on gigabyte-scale files.
4. **Memory:** Peak RSS stays strictly beneath user-configured ceiling (`--max-memory`).

---

### 11.2 Phase-by-Phase Roadmap

```mermaid
gantt
    title URU Utility Implementation Roadmap
    dateFormat  YYYY-MM-DD
    section Phase 0: Baseline & Corpora
    Harness & Malicious Corpus (M0)    :2026-11-01, 30d
    section Phase 1: Safe Core & CLI
    uru-core & Safe Extractor (M1)      :2026-12-01, 45d
    section Phase 2: High Throughput
    io_uring, IOCP & Concurrency (M2)   :2027-01-15, 45d
    section Phase 3: Optimal Encoders
    Zopfli-grade ZIP & zstd (M3)       :2027-03-01, 45d
    section Phase 4: VFS & Ecosystem
    Ghost-Mount FUSE & CI Action (M4)  :2027-04-15, 60d
    section Phase 5: ZUR Format & Sidecar
    .zur v0 Reader/Writer (M5)         :2027-06-15, 60d
    section Phase 6: GUI & Capability Packs
    Slint Desktop & Hardware Packs (M6):2027-08-15, 90d
```

#### Phase 0: Foundations & Benchmark Harness (Month 1 / Milestone M0)
* **Deliverable:** Workspace initialization, CI matrices (Ubuntu x86_64, Windows x64, macOS ARM64).
* **Corpora Curation:** Download and hash Silesia corpus (211 MB), Linux kernel source releases, and a real `node_modules` tree (100k+ files).
* **Malicious Corpus Construction:** 20+ weaponized test archives (Zip Slip, Unicode case folding, ADS, symlink escapes, zero bombs).
* **Baseline Measurements:** Automated `hyperfine` benchmarks of `7zz`, `bsdtar`, `unzip`, `pigz`.
* **Gate:** Baseline performance results published and committed.

#### Phase 1: Safe Extractor & Policy Engine (Months 2–3 / Milestone M1)
* **Deliverable:** `uru-core`, `uru-policy`, and `uru-crypto`.
* **Features:** Safe extraction of ZIP and TAR archives. Enforcement of Landlock/AppContainer, `openat2` no-follow writes, MotW propagation. In-line BLAKE3/SHA-256 multi-hash tee.
* **Gate A:** 100% of malicious corpus blocked or sanitized with zero crashes.

#### Phase 2: High-Throughput I/O Engine (Months 3–4 / Milestone M2)
* **Deliverable:** Integration of `io_uring` (Linux) and IOCP (Windows) asynchronous I/O engines.
* **Features:** Batched directory and file writing. Work-stealing Rayon pipeline. Dynamic memory governor.
* **Gate:** $\ge 2\times$ extraction speedup versus `7zz` on 100k+ file tree on NVMe.

#### Phase 3: High-Density Creation & Format Optimization (Months 5–6 / Milestone M3)
* **Deliverable:** Advanced archive creation (`uru a`).
* **Features:** Optimal graph-based ZIP parsing, dynamic zstd dictionary training (`uru train-dict`), and `uru verify --against git:<commit>`.
* **Gate B (Go / No-Go Review):** Verify creation speed and size against `7zz`. If speed targets fail across all platforms, pivot positioning to safety-first extraction.

#### Phase 4: Virtual Filesystem & CI Acceleration (Months 6–8 / Milestone M4)
* **Deliverable:** `uru-vfs` and official GitHub Action.
* **Features:** Linux FUSE and Windows WinFsp Ghost-Mount drivers. Instant sub-100ms archive mounting. Drop-in CI caching layer cutting artifact transfer times.
* **Gate:** Measurable 50%+ reduction in CI/CD artifact cache steps.

#### Phase 5: `.zur` Format Reference Engine & Sidecars (Months 8–10 / Milestone M5)
* **Deliverable:** Complete `.zur` v0 reading, writing, and `.zur` sidecar generator (`uru seal`).
* **Features:** FastCDC chunking, 4 MiB compression blocks, Cauchy Reed-Solomon erasure coding, XChaCha20-Poly1305 encryption, and ML-KEM hybrid key slots.
* **Gate C:** Dual independent readers (Rust and C99) agree on all conformance vectors.

#### Phase 6: Desktop GUI & Modular Ecosystem (Months 10–12 / Milestone M6)
* **Deliverable:** `uru-desktop` (Slint GPU interface with Simple and Cockpit modes), `uru-manifest` zero-residue uninstaller, and initial capability packs (`pack-accel-cuda`, `pack-ai-neural`).
* **Beta Launch:** Public GitHub release, Homebrew formula, Arch AUR package, and Windows installer.

---

## 12. Verification, Conformance & Testing Strategy

To eliminate regressions and vulnerabilities:
1. **Continuous Differential Fuzzing:** Continuous execution under `cargo-fuzz` and OSS-Fuzz feeding mutated bitstreams into URU, `7zz`, and `bsdtar` simultaneously to guarantee parser parity.
2. **Corruption Test Suite:** Systematic bit-flip injection, sector truncation, and header erasure verifying that the journal-first recovery engine either restores authentic files or fails cleanly with specific diagnostics.
3. **Miri & Sanitizer Verification:** Entire codebase validated under AddressSanitizer (ASan), MemorySanitizer (MSan), and Miri to ensure pointer provenance, lack of undefined behavior, and safe C-ABI dynamic loading.

---

## 13. Open Platform Licensing, Attribution & Brand Architecture

URU implements a clean **2-Layer Open Platform + Trademark Shield** architecture (detailed in [`docs/LICENSING_AND_IP_STRATEGY.md`](https://github.com/sumatrasys/ZUR-URU/blob/main/docs/LICENSING_AND_IP_STRATEGY.md) and [`TRADEMARKS.md`](https://github.com/sumatrasys/ZUR-URU/blob/main/TRADEMARKS.md)):

### 13.1 Zero-Friction Open Adoption (`Apache-2.0` + `NOTICE`)
* **Permissive Platform Foundation:** Core crates (`zur-spec`, `zur-core`, `libzur-minimal`, `uru-core`, `uru-codec`, `uru-crypto`, `uru-hardware`, `uru-vfs`, `uru-ffi`, `uru-cli`, `uru-app-state`), Python bindings, and `pdk/` are uniformly licensed under **Apache-2.0**, enabling frictionless enterprise, OS, and third-party integration with express contributor patent protection (§3).
* **Mandatory Attribution (`NOTICE` §4(d)):** All redistributions—open-source or commercial—must retain copyright and `NOTICE` credits to **Saleesh** and **Sumatra Singularity**, and modified files must carry change notices (§4(b)).
* **Zero CLA Friction:** Contributions follow GitHub's **Inbound = Outbound** model without separate CLA barriers.

### 13.2 Copyleft Protection for Official GUIs & Clean Dependency Boundaries
* **Flagship UI Protection (`GPL-3.0-or-later`):** Official desktop GUIs (`uru-gui-linux`, `uru-gui-macos`, `Uru.App`) and `UruShellExt` use **GPL-3.0-or-later** (aligned cleanly with Slint's `GPL-3.0-only` terms), preventing closed-source rebranded replicas of the flagship UI.
* **Core Dependency Hygiene:** `cargo-deny` (`deny.toml`) forbids copyleft dependencies across all core `Apache-2.0` crates, keeping copyleft strictly isolated to the UI layer.
* **The RAR Boundary:** URU prohibits creating proprietary `.rar` archives (`rars` crate is Apache-2.0); optional `UnRAR` behavior never infects core licensing.

### 13.3 Trademark & Anti-Replica Governance
* **Reserved Marks (`TRADEMARKS.md`):** While code is open-source, the names **"URU"**, **"ZUR"** (as brand marks), **"Sumatra Singularity"**, and official logos/icons remain reserved trademarks so modified or unverified forks must rename their products and remove official branding.

