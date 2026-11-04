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

The URU ecosystem is structured as a modular 14-crate workspace (`uru-core`, `uru-codec`, `uru-crypto`, `uru-policy`, `uru-pronom`, `uru-hardware`, `uru-manifest`, `uru-vfs`, `uru-cli`, `uru-ffi`, `uru-sfx`, `zur-core`, `zur-spec`, and `libzur-minimal`) built around six core subsystems:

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

# State of the Field and Comparisons

URU builds upon concepts established across several specialised storage categories:

* **General Archivers (`7-Zip`, `zstd`):** Modern 7-Zip (v26.x) and `zstd` [@Collet2021] provide high-speed multithreaded compression and executable filters (BCJ/ARM64). URU wraps these proven codecs while adding sub-file FastCDC deduplication, cryptographic Merkle/LtHash verification, Reed-Solomon self-healing, and `.urpatch` content-addressed delta patching.
* **Mountable Read-Only Filesystems (`DwarFS`, `SquashFS`, `ratarmount`):** DwarFS pioneers similarity-ordered solid compression and FastCDC deduplication for read-only mounts using full-stream Nilsimsa hashing. URU extends this paradigm into a general-purpose read/write archival suite by replacing full-stream hashing with $O(1)$ positional SimHash sampling, adding in-band erasure coding for bit-rot repair, and supporting driverless Windows Projected File System (ProjFS) and Linux FUSE3 mounting.
* **Deduplicating Backup Repositories (`Borg`, `Restic`, `Kopia`):** Backup tools pack content-defined chunks into repository index packs, which inspired `.zur`'s two-tier chunk-block model. Unlike multi-file backup repositories, `.zur` encapsulates the data blocks, Merkle index, parity shards, and post-quantum key slots within a single portable, self-contained archive file.

# Quality Control and Verification

URU enforces a strict zero-warning compilation policy (`-D warnings`, `-D clippy::arithmetic_side_effects`) across all Rust crates. The test suite comprises 114 automated unit, integration, and security tests verifying round-trip bit accuracy, Cauchy Reed-Solomon fault-injection recovery, C99 reader conformance, and deterministic rejection of a curated malicious archive corpus (testing Zip-Slip, symlink escapes, expansion ratio bombs, and Unicode normalisation collisions).

# Availability

URU and the `.zur` specification are dual-licensed under the permissive MIT and Apache-2.0 licences. Source code, cross-platform binaries, C99 reference code, and documentation are available at [https://github.com/saleesh4u/uru](https://github.com/saleesh4u/uru).

# References

