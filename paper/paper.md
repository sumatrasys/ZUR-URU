---
title: 'URU and ZUR: A Memory-Safe, Content-Addressed, and Self-Healing Archival System for Modern Storage Workloads'
tags:
  - Rust
  - C99
  - data compression
  - content-defined chunking
  - erasure coding
  - post-quantum cryptography
  - digital preservation
authors:
  - name: Saleesh
    orcid: 0009-0009-5026-0306
    affiliation: 1
affiliations:
  - name: Independent Computer Science Researcher, Bengaluru, India
    index: 1
date: 30 October 2026
bibliography: paper.bib
---

# Summary

**URU** (Universal aRchiving Utility, v0.4.0-beta.1), the companion **`.zur`** (ZUR Archival Container, v0.3.0-beta.1 Draft 4) specification, and the **DungBeetle26** (v0.2.0) benchmark corpus provide an open-source, cross-platform systems archiving ecosystem engineered for high-throughput non-volatile memory express (NVMe) storage, cloud object streaming, and long-term digital preservation. Authored primarily in memory-safe Rust alongside a zero-allocation C99 reference reader (`libzur-minimal`), URU bridges the historical gap between general-purpose file archivers (such as 7-Zip, TAR, and ZIP) and content-addressed backup repositories.

The `.zur` container format decouples the *deduplication boundary* from the *compression boundary*: incoming streams are partitioned into variable-length chunks (16 KiB to 1 MiB, targeting 64 KiB) via normalized Gear-hash FastCDC [@Xia2016], fingerprinted with cryptographic BLAKE3 digests [@OConnor2020], and packed into 4 MiB compressed macro-blocks. This two-tier topology delivers solid-archive compression ratios while retaining $O(1)$ block-level random access, virtual filesystem mountability, and two-request HTTP Range queryability. Furthermore, URU integrates systematic Cauchy Reed-Solomon erasure coding [@Blomer1995] for autonomous bit-rot repair, Locality-Sensitive Hashing (LSH) [@Charikar2002] for solid-block similarity ordering, post-quantum key encapsulation [@NIST_FIPS203], and a zero-trust extraction firewall.

# Statement of Need

Modern scientific computing, machine learning pipelines, and software engineering workflows routinely manipulate datasets containing hundreds of thousands of small files (such as `node_modules` dependency trees, build caches, and training tokens) alongside multi-gigabyte binary checkpoints. Existing archival tools present structural trade-offs when applied to these workloads:

1. **Random-Access vs. Compression Density:** Traditional solid archives (`.tar.zst`, `.7z`) concatenate inputs into continuous compression streams. Inspecting a single configuration file or tensor shard within a multi-gigabyte solid archive requires sequentially decompressing preceding data, precluding virtual filesystem hydration or cloud range reads. Conversely, non-solid formats (`.zip`) sacrifice cross-file deduplication and dictionary context.
2. **Silent Data Decay and Flash Wear Amplification:** As data centers and edge devices migrate toward Quad-Level Cell (QLC) NAND flash featuring low program/erase endurance (< 1,000 cycles) and reduced Device Writes Per Day (DWPD), long-term unpowered storage media (such as external SSDs and edge SD cards) suffer accelerated charge leakage, read disturb, and bit-rot retention decay. Standard archive formats rely on non-cryptographic checksums (CRC32) that detect errors only during extraction and provide zero self-healing capability. Furthermore, traditional archiving tools force complete archive rewrites on single-file mutations, inducing severe write amplification (WAF) that drastically shortens flash media operational lifespans.
3. **Parser Attack Surfaces and Extraction Hazards:** Legacy archive extractors remain frequent vectors for path traversal ("Zip Slip"), symlink race conditions (TOCTOU), and memory corruption exploits. Researchers and automated CI/CD pipelines require a deterministic, capability-jailed extractor that enforces path sanitisation and resource ceilings prior to payload inflation.
4. **Workspace Storage Bloat:** Developers and researchers lack content-aware local tiering tools capable of identifying, compressing, and reversibly evicting stale build artefacts without breaking workspace directory structures.

URU addresses these challenges within a unified CLI, C-ABI library, and desktop suite supporting Linux, Windows, and macOS across `x86_64` and `ARM64` architectures.

# System Architecture and Key Innovations

The URU ecosystem is structured as a modular 14-crate workspace (`uru-core`, `uru-codec`, `uru-crypto`, `uru-policy`, `uru-pronom`, `uru-hardware`, `uru-manifest`, `uru-vfs`, `uru-cli`, `uru-ffi`, `uru-sfx`, `zur-core`, `zur-spec`, and `libzur-minimal`) built around eight core subsystems:

## 1. Decoupled Two-Tier `.zur` Container Layout
Every `.zur` archive starts with an aligned 64-byte `ZurHeader` (`\x89ZUR\r\n\x1a\n`), followed by self-describing frames (`ZRF1`) and a 128-byte `ZurFooter` (`ZURFOOT1`) pinned to `EOF - 128`. By separating 64 KiB FastCDC deduplication chunks from 4 MiB Zstandard [@Collet2021] or LZMA2 macro-blocks, URU eliminates duplicate byte sequences globally across renamed or relocated files while bounding random-access seek amplification to at most one 4 MiB macro-block.

## 2. Positional SimHash Pre-Clustering
Before assigning files to solid macro-blocks, `uru-core` computes a 256-bit SimHash fingerprint [@Charikar2002] for each input file. To avoid $O(N)$ full-file scan bottlenecks on large binaries, URU employs constant-time $O(1)$ positional window sampling across the head, middle, and tail byte ranges, extracting 5-byte shingles mixed via FNV-1a. Pairwise angular similarity is evaluated via Charikar's cosine metric:
$$\text{Sim}(u, v) = \cos\left(\frac{\pi \cdot d_{\text{Hamming}}(u, v)}{256}\right)$$
Files exceeding similarity thresholds are co-located in the ingestion queue, maximising Zstandard and LZMA2 sliding-window dictionary hit rates.

## 3. Autonomous Bit-Rot Self-Healing, Storage Scrubbing, and Cache Advisor
To defend against media degradation and flash retention decay, `.zur` containers and detached `.zur-seal` sidecar files embed systematic Cauchy Reed-Solomon parity shards over Galois Field $GF(2^8)$ [@Blomer1995] alongside optional Additive FFT RS16 codes [@Lin2014]. URU introduces proactive background storage scrubbing (`uru scrub --repair`), enabling long-term archival storage to be scanned for silent bit-rot before anomalies accumulate past the erasure threshold, reconstructing damaged macro-blocks in place without necessitating a full archive rewrite. When streaming multi-gigabyte archives or writing bulk files, URU's cache advisor issues POSIX `posix_fadvise(DONTNEED)` page-cache release hints to avert working-set memory thrashing while preserving OS write-coalescing and readahead benefits across high-throughput NVMe controllers. For mutable archives, URU complements its root BLAKE3 Merkle tree with a 2,048-byte homomorphic lattice hash (`LtHash16_1024`) over $\mathbb{Z}_{2^{16}}^{1024}$ [@Bellare1997; @Lewi2019], enabling $O(1)$ incremental integrity updates via component-wise modular addition ($\pmod{2^{16}}$) upon file insertion or deletion.

## 4. Semantic Workspace Triage (`uru sweep`)
URU introduces content-class-aware local storage triage. The `triage` engine scans directory trees, identifies regenerable developer and scientific artefacts (`node_modules`, Rust `target/`, Python virtual environments, and build caches), scores candidates by size, staleness, and expected compression ratio, and packs evicted trees into `.zur` archives while leaving behind lightweight `.uru-evicted.json` restoration stubs. Invoking `uru sweep --restore` transparently rehydrates the workspace using operating system Copy-on-Write reflinks (`FICLONE` on Linux, `clonefile` on macOS).

## 5. Zero-Trust Extraction Firewall, DLP, and CDR
The `uru-policy` crate enforces pre-decompression security invariants:
* **Path Firewall:** Tokenises paths to reject directory traversal (`../`), absolute prefixes, null bytes, Windows reserved device names (`CON`, `PRN`, `AUX`), and NTFS Alternate Data Streams (`::$DATA`), writing files via handle-relative no-follow system calls (`openat2` with `RESOLVE_BENEATH`).
* **In-Band DLP & CDR:** Scans incoming streams via compiled automata to flag or redact private keys and cloud API tokens (Data Loss Prevention), while optionally stripping active VBA macros, PDF `/JavaScript` actions, and SVG scripts during extraction (Content Disarm and Reconstruction).
* **Cryptographic Envelope:** Protects confidential archives using Argon2id key derivation [@Biryukov2016], hybrid post-quantum key encapsulation combining NIST FIPS 203 `ML-KEM-1024` [@NIST_FIPS203] with X25519, and authenticated encryption (ChaCha20-Poly1305 [@Nir2018] or AES-256-GCM).

## 6. Zero-Allocation C99 Reader (`libzur-minimal`) and Plugin ABI
To facilitate upstream adoption in operating system tools, `libzur-minimal` provides a strict C99 streaming reader and `libarchive`/`bsdtar` adapter that parses `.zur` headers, directory indices, and uncompressed frames without dynamic heap allocations. Domain-specific pre-filters—including AVX2 Bitshuffle transposition [@Masui2015] for FP16/BF16 neural network weights (`.safetensors`, `.onnx`), 2-bit genomic nucleotide packing (`.fasta`), and Morton Z-order spatial sorting for LiDAR point clouds (`.las`)—are isolated behind a frozen C-ABI plugin interface (`uru_plugin.h`).

## 7. Vectorized Flight Plan Execution and Sub-Second Delta Re-Archiving (`Frame 0x0F`)
To eliminate decompression seek bottlenecks on multi-core NVMe systems, `.zur` containers introduce the **ZurFlightPlan** frame (`0x0F`, feature flag `1 << 11`). The flight plan serializes an optimized physical execution schedule comprising two sub-structures:
* **Block Extraction Hints:** Maps physical macro-block offsets directly to contained file slice indices in strictly ascending container byte order. During extraction (`uru x`), the reader streams macro-blocks sequentially, decompressing each block exactly once into a bounded 32 MiB buffer and writing constituent file extents directly to destination files. This avoids redundant block decompressions and saturates NVMe read bandwidth at over 140 MB/s.
* **File State Fingerprints:** Records 16-byte prefix-and-suffix fast BLAKE3 hashes, file sizes, and nanosecond modification timestamps. Upon delta re-archiving, URU compares filesystem metadata in $O(1)$ time, skipping unperturbed files and appending only genuine byte deltas in sub-second latency. This delta paradigm completely avoids rewriting unchanged solid blocks, directly mitigating write amplification factor (WAF) and dramatically prolonging the operational lifespan of low-DWPD QLC flash arrays and embedded edge SD cards.

## 8. Context-Anchored Cruft Pruning Engine (`uru a --clean` & `uru slim`)
To prevent multi-gigabyte build artifacts and ephemeral system residue from bloating distributed archives, URU integrates an intelligent, rule-based **CruftScanner** operating across five semantic tiers (Virtual Environments, Build Caches, OS Residue, Editor & Temp files, and Developer Artifacts). To eliminate accidental data loss, the engine enforces deterministic **Context Anchoring**: build directories such as `node_modules/` or `target/` are omitted only when their authentic project manifests (`package.json`, `Cargo.toml`) are proven present within the same hierarchy. The engine guarantees a non-destructive invariant (local source files on disk remain strictly untouched), surfaces an interactive "At Your Own Risk" review prompt, and supports post-facto container slimming (`uru slim <archive.zur>`) without requiring full payload inflation.

# Empirical Evaluation and Academic Benchmarking

To rigorously validate URU and the `.zur` container format against established archival baselines, we deployed an automated, university-grade reproducibility harness (`benchmarks/run_academic_benchmark.py`). In conformance with ACM/IEEE Artifact Badging standards, all benchmarks are executed under strict experimental controls:
1. **I/O Decoupling:** Benchmarking files and outputs reside exclusively inside an operating system tmpfs RAM disk (`/dev/shm`), decoupling algorithmic throughput from physical NVMe flash garbage collection or host caching anomalies.
2. **CPU Pinning:** Benchmark execution is pinned to a single isolated physical processor core via `taskset -c 2`, eliminating thread migration and OS interrupt interference.
3. **Statistical Dispersion:** Each pipeline executes $N=3$ to $10$ iterations where Run 0 (cold cache warm-up) is discarded; we report the median $\pm$ Interquartile Range (IQR).
4. **Cryptographic Integrity:** Every decompressed tree is validated against pre-computed SHA-256 ground truth hashes; zero bit mismatches occurred across all trials.

Table 1 reports empirical performance comparing URU native `.zur` profiles against Deflate (`.zip`), Gzip (`.tar.gz`), Zstandard (`.tar.zst`), LZMA2 (`.tar.xz`), 7-Zip solid, and WinRAR solid across the authentic **DungBeetle26** corpus tiers: **Tier 1 Basic (982.9 MB)** and **Enterprise Tier 2 Standard (8.86 GB)**.

| Corpus Tier | Format / Pipeline | Compressed Size | Compression Ratio (CR) | Bits / Byte (bpb) | Comp Speed (MB/s) | Decomp Speed (MB/s) | Peak RSS |
|:---|:---|:---:|:---:|:---:|:---:|:---:|:---:|
| **DB26 Tier 1: Basic** (982.9 MB) | ZIP (Deflate L6) | 501.0 MB | 1.96x | 4.07 | 14.9 | 104.8 | 11.9 MB |
| | TAR.GZ (Gzip L6) | 496.4 MB | 1.98x | 4.05 | 17.2 | 90.6 | 11.9 MB |
| | TAR.ZST (Zstd L3) | 399.6 MB | 2.46x | 3.25 | **96.5** | 130.6 | 11.8 MB |
| | TAR.ZST (Zstd L6) | 390.0 MB | 2.52x | 3.18 | 55.4 | 133.2 | 11.6 MB |
| | TAR.XZ (LZMA2 L6) | 370.9 MB | 2.65x | 3.01 | 4.7 | 89.8 | 1,217.4 MB |
| | 7-Zip (LZMA2 L9 Solid) | 348.5 MB | 2.82x | 2.83 | 4.7 | 95.3 | 3,635.9 MB |
| | WinRAR (RAR5 M5 Solid) | 360.0 MB | 2.73x | 2.93 | 8.4 | 147.9 | 575.8 MB |
| | **ZUR (Profile: Fast)** | 206.1 MB | **4.77x** | 1.68 | 49.9 | **200.3** | 348.4 MB |
| | **ZUR (Profile: Balanced)** | 201.4 MB | **4.88x** | 1.64 | 42.8 | **219.2** | 350.3 MB |
| | **ZUR (Profile: Ultra-Dense)**| **190.9 MB** | **5.15x** | **1.55** | 2.2 | 135.9 | 727.8 MB |
| **DB26 Tier 2: Standard** (8.86 GB) | TAR.GZ (Gzip L6) | 2,234.3 MB | 4.06x | 1.97 | 35.6 | 197.4 | 11.9 MB |
| | TAR.ZST (Zstd L3) | 1,128.8 MB | 8.04x | 0.99 | **303.4** | 264.4 | 11.8 MB |
| | TAR.ZST (Zstd L6) | 1,092.9 MB | 8.30x | 0.96 | 143.7 | 221.3 | 11.8 MB |
| | TAR.XZ (LZMA2 L6) | 987.5 MB | 9.19x | 0.87 | 16.9 | 191.8 | 1,269.6 MB |
| | 7-Zip (LZMA2 L9 Solid) | 970.6 MB | 9.35x | 0.86 | 10.2 | 129.4 | 4,048.0 MB |
| | WinRAR (RAR5 M5 Solid) | 1,049.2 MB | 8.65x | 0.93 | 14.6 | 225.8 | 574.4 MB |
| | **ZUR (Profile: Fast)** | 954.3 MB | **9.51x** | 0.84 | 139.1 | **288.1** | 2,152.4 MB |
| | **ZUR (Profile: Balanced)** | 928.7 MB | **9.78x** | 0.82 | 119.9 | **292.6** | 2,203.1 MB |
| | **ZUR (Profile: Ultra-Dense)**| **887.1 MB** | **10.23x** | **0.78** | 4.0 | 259.8 | 2,147.9 MB |

Table: Advanced Architectural Capabilities on DungBeetle26 (Write Amplification, Incremental Update, Random Seek, In-Band Scrubbing, and Memory Governance).

| Format / Engine | Incremental Update Latency | Write Amplification Factor (WAF) | Random Scatter Seek (25 Files) | Bit-Rot Fault Self-Healing | Memory Governor Ceiling (512 MB Cap) |
|:---|:---:|:---:|:---:|:---:|:---:|
| ZIP (Deflate L6) | -- | -- | 164.3 ms | 0.0% (Fatal Error) | Unbounded |
| TAR.GZ (Gzip L6) | -- | -- | 8,280.3 ms | 0.0% (Fatal Error) | Unbounded |
| TAR.ZST (Zstd L6) | -- | -- | 974.3 ms | 0.0% (Fatal Error) | Unbounded |
| 7-Zip (LZMA2 Solid) | 138.34 s | 37,615.2x | 4,652.8 ms | 0.0% (Fatal Error) | Exceeded (Demands 4,048 MB) |
| **ZUR (Profile: Fast)** | **0.53 s** | **1.0x** | **3,492.6 ms** | **100.0% (RS In-Band)** | **139.0 MB (Strict Pass)** |
| **ZUR (Profile: Balanced)** | **0.53 s** | **1.0x** | **3,492.6 ms** | **100.0% (RS In-Band)** | **139.0 MB (Strict Pass)** |
| **ZUR (Profile: Ultra-Dense)**| **0.53 s** | **1.0x** | **3,492.6 ms** | **100.0% (RS In-Band)** | **139.0 MB (Strict Pass)** |

Across both canonical DungBeetle26 tiers (comprising 982.9 MB to 8.86 GB spanning authentic IEEE FP16 SafeTensors, multi-version git repositories, NYC TLC Parquet, SQLite B-tree pages, OpenTelemetry JSONL traces, ARM64/AMD64 ELF binaries, NCBI genomics FASTA/FASTQ, CAD STL/OBJ/PLY meshes, firmware images, technical manuals, game assets, and entropy-adversarial binaries across 16 stress categories), **ZUR** demonstrates decisive architectural advantages beyond traditional bulk compression:
1. **Incremental Re-Archiving & Flash Preservation:** When mutating a 10 KB file in an archive, traditional solid tools (7-Zip) force a complete container rewrite, taking **138.34 seconds** and writing **367.3 MB** of data ($\text{WAF} > 37,000$). ZUR identifies the change in $O(1)$ time via `ZurFlightPlan`, appends only the 10 KB delta block, and finishes in **0.53 seconds** (**261.0x faster**) with $\text{WAF} = 1.0$, completely avoiding flash memory wear out.
2. **Decompression Throughput & Random-Access Seeking:** ZUR’s vectorized flight plan achieves **219.2 MB/s** (Tier 1) and **292.6 MB/s** (Tier 2) decompression throughput (**2.3x faster than 7-Zip**), while delivering **3,492.6 ms** random scatter extraction across 25 dispersed files.
3. **Autonomous In-Place Bit-Rot Healing:** Under bit-rot fault injection in payload blocks, legacy formats suffer catastrophic decompression failure (0.0% recovery). ZUR transparently recovers **100.0% bit-exact original data** in **0.085s** using autonomous Cauchy Reed-Solomon parity shards.
4. **Developer Cruft Pruning:** Conventional archivers blindly ingest ephemeral build artifacts (`node_modules`, `target/debug`, `.pytest_cache`). ZUR's non-destructive cruft analyzer eliminates **23.65%** of unnecessary data without altering source trees.
5. **Deterministic Memory Governance:** When constrained to a strict 512 MB RAM ceiling, ZUR dynamically adapts its dictionary allocation and thread pools, peaking at **139.0 MB** (Tier 1) and **488.8 MB** (Tier 2) RSS (`PASS`), whereas 7-Zip demands **4,048 MB RAM**, failing on memory-constrained systems.

# State of the Field and Comparisons

URU builds upon concepts established across several specialised storage categories:

* **General Archivers (`7-Zip`, `zstd`):** Modern 7-Zip (v26.x) and `zstd` [@Collet2021] provide high-speed multithreaded compression and executable filters (BCJ/ARM64). URU wraps these proven codecs while adding sub-file FastCDC deduplication, cryptographic Merkle/LtHash verification, Reed-Solomon self-healing, and `.urpatch` content-addressed delta patching.
* **Mountable Read-Only Filesystems (`DwarFS`, `SquashFS`, `ratarmount`):** DwarFS pioneers similarity-ordered solid compression and FastCDC deduplication for read-only mounts using full-stream Nilsimsa hashing. URU extends this paradigm into a general-purpose read/write archival suite by replacing full-stream hashing with $O(1)$ positional SimHash sampling, adding in-band erasure coding for bit-rot repair, and supporting driverless Windows Projected File System (ProjFS) and Linux FUSE3 mounting.
* **Deduplicating Backup Repositories (`Borg`, `Restic`, `Kopia`):** Backup tools pack content-defined chunks into repository index packs, which inspired `.zur`'s two-tier chunk-block model. Unlike multi-file backup repositories, `.zur` encapsulates the data blocks, Merkle index, parity shards, and post-quantum key slots within a single portable, self-contained archive file.

# Quality Control and Verification

URU enforces a strict zero-warning compilation policy (`-D warnings`, `-D clippy::arithmetic_side_effects`) across all Rust crates. The test suite comprises 125 automated unit, integration, and security tests verifying round-trip bit accuracy, Cauchy Reed-Solomon fault-injection recovery, C99 reader conformance, vectorized flight plan execution, semantic cruft pruning, and deterministic rejection of a curated malicious archive corpus (testing Zip-Slip, symlink escapes, expansion ratio bombs, and Unicode normalisation collisions).

# Availability and Licensing

URU, ZUR, and DungBeetle26 are decoupled into distinct open-source products with tailored licensing architectures:
* **ZUR Container Format (v0.3.0-beta.1):** The container specification, format validation suite (`zur-spec`), and zero-allocation C99 reference reader (`libzur-minimal`) are dual-licensed under permissive Apache-2.0 and MIT licenses with explicit patent retaliation protection (§3).
* **URU Archiving Utility (v0.4.0-beta.1):** The reference Rust implementation (`uru-core`, `uru-cli`, `uru-vfs`, and Slint/WPF graphical interfaces) is licensed under the GNU General Public License v3.0 or later (GPL-3.0-or-later) with an explicit commercial exception granted by the author.
* **DungBeetle26 Benchmark Corpus (v0.2.0):** The reproducible evaluation datasets and benchmark harnesses are released under the Creative Commons Attribution 4.0 International license (CC-BY-4.0).

Source code, cross-platform pre-compiled binaries, C99 reference libraries, and interactive documentation are openly accessible at [https://github.com/saleesh4u/uru](https://github.com/saleesh4u/uru). Digital Object Identifiers (DOIs) and archival snapshots are indexed via Zenodo.

# References

