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

**URU** (Universal aRchiving Utility) and the companion **`.zur`** (ZUR Archival Container) specification provide an open-source, cross-platform systems archiving suite engineered for high-throughput non-volatile memory express (NVMe) storage, cloud object streaming, and long-term digital preservation. Authored primarily in memory-safe Rust alongside a zero-allocation C99 reference reader (`libzur-minimal`), URU bridges the historical gap between general-purpose file archivers (such as 7-Zip, TAR, and ZIP) and content-addressed backup repositories.

The `.zur` container format decouples the *deduplication boundary* from the *compression boundary*: incoming streams are partitioned into variable-length chunks (16 KiB to 1 MiB, targeting 64 KiB) via normalized Gear-hash FastCDC [@Xia2016], fingerprinted with cryptographic BLAKE3 digests [@OConnor2020], and packed into 4 MiB compressed macro-blocks. This two-tier topology delivers solid-archive compression ratios while retaining $O(1)$ block-level random access, virtual filesystem mountability, and two-request HTTP Range queryability. Furthermore, URU integrates systematic Cauchy Reed-Solomon erasure coding [@Blomer1995] for autonomous bit-rot repair, Locality-Sensitive Hashing (LSH) [@Charikar2002] for solid-block similarity ordering, post-quantum key encapsulation [@NIST_FIPS203], and a zero-trust extraction firewall.

# Statement of Need

Modern scientific computing, machine learning pipelines, and software engineering workflows routinely manipulate datasets containing hundreds of thousands of small files (such as `node_modules` dependency trees, build caches, and training tokens) alongside multi-gigabyte binary checkpoints. Existing archival tools present structural trade-offs when applied to these workloads:

1. **Random-Access vs. Compression Density:** Traditional solid archives (`.tar.zst`, `.7z`) concatenate inputs into continuous compression streams. Inspecting a single configuration file or tensor shard within a multi-gigabyte solid archive requires sequentially decompressing preceding data, precluding virtual filesystem hydration or cloud range reads. Conversely, non-solid formats (`.zip`) sacrifice cross-file deduplication and dictionary context.
2. **Silent Data Decay (Bit-Rot):** Standard archive formats rely on non-cryptographic checksums (CRC32) that detect errors only during extraction and offer no self-healing mechanism. A single flipped bit or degraded flash sector in a solid stream corrupts all downstream data.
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

## 3. Autonomous Bit-Rot Self-Healing and $O(1)$ Homomorphic Integrity
To defend against media degradation, `.zur` containers and detached `.zur-seal` sidecar files embed systematic Cauchy Reed-Solomon parity shards over Galois Field $GF(2^8)$ [@Blomer1995] alongside optional Additive FFT RS16 codes [@Lin2014]. When a frame fails BLAKE3 verification, the recovery engine inverts the corresponding Cauchy submatrix to reconstruct corrupted sectors in place. For mutable archives, URU complements its root BLAKE3 Merkle tree with a 2,048-byte homomorphic lattice hash (`LtHash16_1024`) over $\mathbb{Z}_{2^{16}}^{1024}$ [@Bellare1997; @Lewi2019], enabling $O(1)$ incremental integrity updates via component-wise modular addition ($\pmod{2^{16}}$) upon file insertion or deletion.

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
* **File State Fingerprints:** Records 16-byte prefix-and-suffix fast BLAKE3 hashes, file sizes, and nanosecond modification timestamps. Upon delta re-archiving, URU compares filesystem metadata in $O(1)$ time, skipping unperturbed files and appending only genuine byte deltas in sub-second latency.

## 8. Context-Anchored Cruft Pruning Engine (`uru a --clean` & `uru slim`)
To prevent multi-gigabyte build artifacts and ephemeral system residue from bloating distributed archives, URU integrates an intelligent, rule-based **CruftScanner** operating across five semantic tiers (Virtual Environments, Build Caches, OS Residue, Editor & Temp files, and Developer Artifacts). To eliminate accidental data loss, the engine enforces deterministic **Context Anchoring**: build directories such as `node_modules/` or `target/` are omitted only when their authentic project manifests (`package.json`, `Cargo.toml`) are proven present within the same hierarchy. The engine guarantees a non-destructive invariant (local source files on disk remain strictly untouched), surfaces an interactive "At Your Own Risk" review prompt, and supports post-facto container slimming (`uru slim <archive.zur>`) without requiring full payload inflation.

# Empirical Evaluation and Academic Benchmarking

To rigorously validate URU and the `.zur` container format against established archival baselines, we deployed an automated, university-grade reproducibility harness (`benchmarks/run_academic_benchmark.py`). In conformance with ACM/IEEE Artifact Badging standards, all benchmarks are executed under strict experimental controls:
1. **I/O Decoupling:** Benchmarking files and outputs reside exclusively inside an operating system tmpfs RAM disk (`/dev/shm`), decoupling algorithmic throughput from physical NVMe flash garbage collection or host caching anomalies.
2. **CPU Pinning:** Benchmark execution is pinned to a single isolated physical processor core via `taskset -c 2`, eliminating thread migration and OS interrupt interference.
3. **Statistical Dispersion:** Each pipeline executes $N=3$ to $10$ iterations where Run 0 (cold cache warm-up) is discarded; we report the median $\pm$ Interquartile Range (IQR).
4. **Cryptographic Integrity:** Every decompressed tree is validated against pre-computed SHA-256 ground truth hashes; zero bit mismatches occurred across all trials.

Table 1 reports empirical performance comparing URU native `.zur` profiles against Deflate (`.zip`), Gzip (`.tar.gz`), Zstandard (`.tar.zst`), and LZMA2 (`.tar.xz`) on the canonical Silesia (211.9 MB) and Canterbury (2.81 MB) corpora.

| Corpus | Format / Pipeline | Compressed Size | Compression Ratio (CR) | Bits / Byte (bpb) | Comp Speed (MB/s) | Decomp Speed (MB/s) | Peak RSS |
|:---|:---|:---:|:---:|:---:|:---:|:---:|:---:|
| **Silesia** (211.9 MB) | ZIP (Deflate L6) | 68,099,749 B | 3.11x | 2.57 | 12.6 ± 0.5 | 83.1 ± 31.3 | 46.2 MB |
| | TAR.GZ (Gzip L6) | 68,112,322 B | 3.11x | 2.57 | 12.4 ± 0.3 | 84.2 ± 6.4 | 71.0 MB |
| | TAR.ZST (Zstd L3) | 66,497,959 B | 3.19x | 2.51 | **49.0 ± 10.8** | 112.5 ± 22.9 | 72.0 MB |
| | TAR.ZST (Zstd L6) | 61,404,236 B | 3.45x | 2.32 | 27.2 ± 2.5 | 109.4 ± 27.0 | 72.0 MB |
| | TAR.XZ (LZMA2 L6) | 49,612,516 B | **4.27x** | 1.87 | 1.0 ± 0.1 | 42.9 ± 4.7 | 136.4 MB |
| | **ZUR (Profile: Fast)** | 59,180,396 B | 3.58x | 2.23 | 12.8 ± 1.3 | 95.7 ± 34.4 | 225.4 MB |
| | **ZUR (Profile: Balanced)** | 55,198,027 B | 3.84x | 2.08 | 2.1 ± 0.3 | **113.3 ± 12.5** | 237.6 MB |
| **Canterbury** (2.81 MB) | ZIP (Deflate L6) | 733,033 B | 3.83x | 2.09 | 5.9 ± 1.2 | 12.0 ± 2.0 | 18.9 MB |
| | TAR.GZ (Gzip L6) | 740,736 B | 3.79x | 2.11 | 5.5 ± 0.6 | 12.9 ± 2.5 | 18.9 MB |
| | TAR.ZST (Zstd L3) | 632,855 B | 4.44x | 1.80 | **10.5 ± 3.2** | 12.0 ± 2.5 | 18.9 MB |
| | TAR.ZST (Zstd L6) | 602,242 B | 4.67x | 1.71 | 8.2 ± 1.8 | 9.9 ± 3.2 | 18.9 MB |
| | TAR.XZ (LZMA2 L6) | 487,368 B | **5.77x** | 1.39 | 1.1 ± 0.4 | **46.6 ± 21.4** | 46.2 MB |
| | **ZUR (Profile: Fast)** | 606,335 B | 4.64x | 1.73 | 8.1 ± 0.4 | 14.5 ± 0.9 | 46.2 MB |
| | **ZUR (Profile: Balanced)** | 533,275 B | 5.27x | 1.52 | 2.4 ± 0.5 | 13.2 ± 3.5 | 46.2 MB |
| **DungBeetle26** (100.1 MB) | ZIP (Deflate L6) | 30,619,072 B | 2.56x | 3.13 | 11.9 ± 3.7 | 95.0 ± 31.8 | 21.1 MB |
| | TAR.GZ (Gzip L6) | 30,091,331 B | 2.60x | 3.07 | 16.1 ± 0.2 | 90.5 ± 1.0 | 34.8 MB |
| | TAR.ZST (Zstd L3) | 16,839,435 B | 4.65x | 1.72 | **100.5 ± 9.6** | 129.0 ± 48.9 | 34.8 MB |
| | TAR.ZST (Zstd L6) | 16,289,835 B | 4.81x | 1.66 | 61.3 ± 4.0 | 144.0 ± 27.0 | 34.8 MB |
| | TAR.XZ (LZMA2 L6) | 14,678,260 B | 5.34x | 1.50 | 4.5 ± 0.0 | 91.9 ± 3.7 | 416.4 MB |
| | 7-Zip (LZMA2 L9) | 14,178,681 B | **5.53x** | 1.45 | 4.3 ± 0.2 | 69.0 ± 5.3 | 656.8 MB |
| | WinRAR (RAR5 M5) | 14,689,984 B | 5.33x | 1.50 | 9.8 ± 0.1 | 133.7 ± 25.6 | 656.8 MB |
| | **ZUR (Profile: Fast)** | 16,034,181 B | 4.89x | 1.64 | 13.2 ± 0.5 | **147.6 ± 21.9** | 656.8 MB |
| | **ZUR (Profile: Balanced)** | 15,715,602 B | 4.99x | 1.60 | 16.5 ± 1.2 | 133.8 ± 1.6 | 656.8 MB |
| | **ZUR (Profile: Ultra-Dense)**| 14,794,610 B | 5.30x | 1.51 | 2.9 ± 0.1 | 140.4 ± 6.4 | 656.8 MB |

On the modern multi-industry **DungBeetle26** corpus (spanning authentic IEEE FP16 SafeTensors, multi-version C source trees, NYC TLC Parquet, SQLite B-tree pages, OpenTelemetry JSONL traces, ARM64 DWARF binaries, NCBI genomes, LiDAR PLY point clouds, and multilingual corpora across 756 files and 10 canonical stress categories), **ZUR (Fast)** established the fastest decompression throughput of all evaluated archivers at **147.6 MB/s**—outperforming 7-Zip LZMA2 (69.0 MB/s) by **113.9%**, Deflate/ZIP (95.0 MB/s) by **55.4%**, and Gzip (90.5 MB/s) by **63.1%**. With archive-wide global LSH SimHash clustering and multithreaded `zstdmt` execution, **ZUR (Balanced)** achieved a **4.99x** compression ratio (15.71 MB) at **16.5 MB/s compression throughput**, beating both Deflate and Gzip compression speeds and delivering 95% higher density. Furthermore, **ZUR (Ultra-Dense)** achieved a **5.30x** compression ratio, matching WinRAR (5.33x) and TAR.XZ (5.34x) while preserving full block-level $O(1)$ random accessibility, in-band erasure self-healing, and sub-file FastCDC deduplication.

On the canonical Silesia mixed corpus, **ZUR (Balanced)** yields a **3.84x** compression ratio (2.08 bpb), outperforming ZIP/Deflate (3.11x) by **23.5%** and Zstandard Level 6 (3.45x) by **11.3%**, while maintaining superior decompression throughput (**113.3 MB/s** vs. 42.9 MB/s for LZMA2 and 83.1 MB/s for Deflate). Meanwhile, **ZUR (Fast)** achieves **3.58x** compression ratio at 12.8 MB/s compression throughput, establishing a highly favorable trade-off on the Pareto efficiency frontier.

# State of the Field and Comparisons

URU builds upon concepts established across several specialised storage categories:

* **General Archivers (`7-Zip`, `zstd`):** Modern 7-Zip (v26.x) and `zstd` [@Collet2021] provide high-speed multithreaded compression and executable filters (BCJ/ARM64). URU wraps these proven codecs while adding sub-file FastCDC deduplication, cryptographic Merkle/LtHash verification, Reed-Solomon self-healing, and `.urpatch` content-addressed delta patching.
* **Mountable Read-Only Filesystems (`DwarFS`, `SquashFS`, `ratarmount`):** DwarFS pioneers similarity-ordered solid compression and FastCDC deduplication for read-only mounts using full-stream Nilsimsa hashing. URU extends this paradigm into a general-purpose read/write archival suite by replacing full-stream hashing with $O(1)$ positional SimHash sampling, adding in-band erasure coding for bit-rot repair, and supporting driverless Windows Projected File System (ProjFS) and Linux FUSE3 mounting.
* **Deduplicating Backup Repositories (`Borg`, `Restic`, `Kopia`):** Backup tools pack content-defined chunks into repository index packs, which inspired `.zur`'s two-tier chunk-block model. Unlike multi-file backup repositories, `.zur` encapsulates the data blocks, Merkle index, parity shards, and post-quantum key slots within a single portable, self-contained archive file.

# Quality Control and Verification

URU enforces a strict zero-warning compilation policy (`-D warnings`, `-D clippy::arithmetic_side_effects`) across all Rust crates. The test suite comprises 125 automated unit, integration, and security tests verifying round-trip bit accuracy, Cauchy Reed-Solomon fault-injection recovery, C99 reader conformance, vectorized flight plan execution, semantic cruft pruning, and deterministic rejection of a curated malicious archive corpus (testing Zip-Slip, symlink escapes, expansion ratio bombs, and Unicode normalisation collisions).

# Availability

URU and the `.zur` specification are dual-licensed under the permissive MIT and Apache-2.0 licences. Source code, cross-platform binaries, C99 reference code, and documentation are available at [https://github.com/saleesh4u/uru](https://github.com/saleesh4u/uru).

# References

