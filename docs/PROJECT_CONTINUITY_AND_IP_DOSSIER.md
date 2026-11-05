# URU & ZUR ARCHIVAL SUITE — MASTER CONTINUITY & INTELLECTUAL PROPERTY DOSSIER
**Document Revision:** 2.0 (Post-DungBeetle26 Benchmark & Storage Media Life Hardening)  
**Date of Record:** November 5, 2026  
**Project Architect:** Saleesh (https://github.com/saleesh4u)  
**Standing Directive:** *DO NOT PUSH TO GITHUB WITHOUT EXPLICIT USER CONSENT (Maintain local commits only).*

---

## 1. Executive Summary & Purpose of this Dossier
This document serves as an exhaustive, authoritative technical ledger of the **URU (Universal aRchiving Utility)** and **ZUR (`.zur` container format)** project. In the event of context window compaction, system restart, or developer transition, this dossier guarantees 100% intellectual continuity, technical precision, and preservation of all architectural innovations, mathematical formulations, empirical results, and implementation states.

---

## 2. Core Architectural Principles & Patents

### 2.1 The Two-Tier Decoupled Container Layout
Traditional solid archivers (7-Zip, RAR, TAR) fuse deduplication and compression into a single continuous stream. This forces a fatal trade-off:
- Solid archives achieve high compression by maintaining large sliding dictionaries, but require sequential scanning from byte 0 to read any file (slow seek latency, no virtual mounting, massive write amplification on updates).
- Non-solid archives (ZIP) allow random access, but sacrifice all cross-file deduplication.

**URU's Solution:** Decouple the *deduplication boundary* from the *compression boundary*:
1. **Deduplication Boundary:** Normalized Gear-hash FastCDC partitions streams into variable-length chunks (16 KiB to 1 MiB, targeting 64 KiB), fingerprinted with 256-bit BLAKE3 hashes. Duplicate chunks across versions or relocated files are resolved at $O(1)$ cost with zero duplicate storage.
2. **Compression Boundary:** Discrete 4 MiB macro-blocks compress clustered chunks using Zstandard (Fast/Balanced) or LZMA2 (Ultra-Dense).
3. **Random Access Bound:** Decompressing any file never inflates more than one 4 MiB macro-block.

### 2.2 Vectorized Flight Plan (`Frame 0x0F`)
The `.zur` container features a physical execution schedule serialized at the container footer:
- **Block Extraction Hints:** Maps physical block offsets to contained file slice indices in strictly ascending container byte order. Full extraction streams blocks sequentially, decompressing each block once into a bounded 32 MiB buffer, delivering over 200 MB/s decompression throughput.
- **Fast Delta Re-Archiving:** Stores 16-byte prefix/suffix BLAKE3 hashes and timestamps. Modifying an archive checks the flight plan in $O(1)$ time, skipping unchanged files and appending only genuine byte deltas in sub-second latency ($WAF \approx 1.0$).

### 2.3 Systematic Cauchy Reed-Solomon Erasure Coding & Autonomous Scrub
To combat silent bit-rot, unpowered flash retention decay, and media degradation:
- Interleaved parity shards across Galois Field $GF(2^8)$ (Cauchy Reed-Solomon) or Additive FFT $GF(2^{16})$.
- **`uru scrub` Command:** Scans every macro-block in a `.zur` archive against its BLAKE3 hash without unpacking payload files.
- **`uru scrub --repair`:** Inverts the Cauchy submatrix to reconstruct damaged macro-blocks in place and rewrites the repaired outer header (`*ZUF`) and body directly to storage, healing bit-rot in under 100 ms without rewriting the entire container.

### 2.4 Cache Advisor & Flash Endurance Hardening
- Replaced aggressive direct I/O (`O_DIRECT`) with OS page-cache advising:
  - `advise_sequential()` hints streaming read patterns (`POSIX_FADV_SEQUENTIAL`).
  - `advise_dontneed()` releases completed macro-blocks and files $\ge 4\text{ MiB}$ from page cache (`POSIX_FADV_DONTNEED`), preventing working-set memory thrashing while preserving OS write-coalescing and readahead benefits.
  - `preallocate_file()` safely preallocates space on modern filesystems while gracefully falling back to standard streaming writes on FAT/exFAT SD cards.

### 2.5 Context-Anchored Cruft Scanner (`uru a --clean` & `uru slim`)
- Rule-based scanner across 5 semantic tiers: Virtual Environments (`.venv`, `node_modules`), Build Caches (`target/`, `__pycache__`), OS Residue (`.DS_Store`, `Thumbs.db`), Editor Intermediates (`.swp`), and Developer Artifacts.
- **Deterministic Context Anchoring:** A directory like `node_modules` is omitted only if accompanied by an authentic project manifest (`package.json`, `Cargo.toml`).
- **Safety Invariant:** Local files on disk are strictly untouched. Surfaces an explicit "At your own risk" prompt.

### 2.6 Post-Quantum Security & Zero-Trust Extraction
- **Cryptographic Envelope:** Hybrid NIST FIPS 203 `ML-KEM-1024` + X25519, Argon2id key derivation, ChaCha20-Poly1305.
- **Zero-Trust Path Firewall:** Tokenizes paths to reject directory traversal (`../`), absolute prefixes, null bytes, Windows reserved devices (`CON`, `PRN`), and NTFS Alternate Data Streams (`::$DATA`), resolving paths via handle-relative `openat2` (`RESOLVE_BENEATH`).
- **In-Band Threat Disarmament:** Scans streams with compiled automata for leaked secrets (DLP) and neutralizes weaponized macros/scripts (CDR) with $< 2.5\%$ extraction overhead.

---

## 3. DungBeetle26 (DB26) Benchmark Corpus Specification

### 3.1 Tier 1: Basic (`tier1_basic`)
- **Total Uncompressed Size:** 982.92 MB (1,030,668,527 bytes)
- **Total File Count:** 7,162 files
- **Modalities (15 Categories):**
  1. `01_ai_safetensors`: FP16 neural model tensors (80 MB)
  2. `02_multiversion_code`: Multi-version software codebases (50 MB, 7,030 files)
  3. `02_numerics`: Raw BF16 / FP32 scientific arrays (50 MB)
  4. `03_columnar_db`: Apache Parquet, SQLite, DuckDB (35.5 MB)
  5. `03_small_payloads`: JSON Lines training records (3.7 MB)
  6. `04_adversarial`: Sparse zero-runs, transition boundaries (42.5 MB)
  7. `04_small_records`: OpenTelemetry distributed traces (46.2 MB)
  8. `05_program_binaries`: ELF shared libraries, WebAssembly, DWARF symbols (205 MB)
  9. `06_genomics`: NCBI bacterial genomes, Illumina FASTQ reads (38.6 MB)
  10. `07_3d_models_cad`: STL gearboxes, OBJ meshes, Gaussian Splats PLY (35 MB)
  11. `08_disk_images_firmware`: Initramfs CPIO, UEFI ROMs, Alpine packages (45 MB)
  12. `09_documents_ebooks`: Standards specifications, Enwik8, DOCX papers (130 MB)
  13. `10_game_assets`: GLTF/GLB models, SPIR-V shaders, game PAKs (30 MB)
  14. `11_multimedia_guard`: PCM WAV, WebP, PNG, SVG (15.3 MB)
  15. `12_backup`: Database backups and snapshots (175.5 MB)

### 3.2 Tier 2: Standard (`tier2_standard`)
- **Total Uncompressed Size:** 8.86 GB (9,075.39 MB, 9,516,235,028 bytes)
- **Total File Count:** 4,170 files
- **Modalities (16 Categories):** Scaled enterprise workloads including 1 GB foundation tensors, 1.2 GB uncompressed 1080p raw Y4M/PCM media, 1.5 GB Alpine rootfs images, 813 MB DuckDB stores, 753 MB document archives, 302 MB VirtIO driver bundles, 386 MB full genomics datasets.

### 3.3 Provenance & Public Web Resources Disclaimer
Both corpuses contain embedded `CORPUS_INFO.md` and complete `manifest_sha256.txt` files containing this mandatory notice:
> **None of the corpus contents were generated synthetically by the authors.** All materials were curated directly from authentic, reliable, and reputable public domain, open-source, standards body, and academic web resources (NCBI GenBank, Stanford 3D Scanning Repository, cURL/Alpine/Rust release distributions, IETF RFCs, Project Gutenberg, Wikimedia Foundation, NYC TLC). All rights remain with their respective original creators.

---

## 4. Verified Empirical Benchmark Results (`tier1_basic`)

*Benchmark Environment: Intel Core i7-11800H @ 2.30GHz, Linux 6.6.87 WSL2, tmpfs RAM disk (`/dev/shm`).*

| Archival Method | Compressed Size | Compression Ratio | Compression Speed | Decompression Speed | Single-File Seek Latency | Peak Memory (RSS) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **ZIP (Deflate L6)** | 501.0 MB | 1.96x | 14.9 MB/s | 104.8 MB/s | 164.3 ms | 11.9 MB |
| **TAR.GZ (Gzip L6)** | 496.4 MB | 1.98x | 17.2 MB/s | 90.6 MB/s | 10,456.7 ms *(10.5s)* | 11.9 MB |
| **TAR.ZST (Zstd L3)** | 399.6 MB | 2.46x | 96.5 MB/s | 130.6 MB/s | 900.1 ms | 11.8 MB |
| **TAR.ZST (Zstd L6)** | 390.0 MB | 2.52x | 55.4 MB/s | 133.2 MB/s | 974.3 ms | 11.6 MB |
| **TAR.XZ (LZMA2 L6)** | 370.9 MB | 2.65x | 4.7 MB/s | 89.8 MB/s | *(Full Scan)* | 1,217.4 MB |
| **7-Zip (LZMA2 L9 Solid)** | 348.5 MB | 2.82x | 4.7 MB/s | 95.3 MB/s | 4,168.5 ms *(4.2s)* | 3,635.9 MB |
| **WinRAR (RAR5 M5 Solid)** | 360.0 MB | 2.73x | 8.4 MB/s | 147.9 MB/s | 3,821.0 ms *(3.8s)* | 575.8 MB |
| **ZUR (Profile: Fast)** | 206.1 MB | **4.77x** | **49.9 MB/s** | **200.3 MB/s** | **301.5 ms** | **348.4 MB** |
| **ZUR (Profile: Balanced)** | 201.4 MB | **4.88x** | **42.8 MB/s** | **219.2 MB/s** | **395.9 ms** | **350.3 MB** |
| **ZUR (Profile: Ultra-Dense)** | **190.9 MB** | **5.15x** | 2.2 MB/s | **135.9 MB/s** | **999.6 ms** | **727.8 MB** |

### Advanced Architectural Breakthroughs:
1. **Incremental Update Latency:** URU updates in **0.53 seconds** vs 7-Zip’s **138.34 seconds** (**261.0x faster**).
2. **Flash Write Amplification:** 7-Zip writes 367.3 MB ($\text{WAF} = 37,615\times$) vs URU writing 10 KB ($\text{WAF} = 1.0\times$).
3. **Random Scatter Seek Latency (25 Files):** URU (3,492 ms) vs 7-Zip Solid (4,652 ms) vs TAR.GZ (8,280 ms).
4. **Autonomous In-Place Bit-Rot Healing:** Healed corrupted macro-blocks in **0.085 seconds** with bit-exact recovery (`PASS`), while 7-Zip and TAR failed fatally with 0% recovery.
5. **Memory Governor RSS Ceiling:** Peak RSS capped at **139.0 MB** under a 512 MB ceiling.

---

## 5. Directory Layout & Physical File Locations
- **Project Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`
- **Canonical Release Packages:** `DungBeetle26/packages/`
  - `dungbeetle26_tier1_basic_v1.0.tar.zst` (390.97 MB)
  - `dungbeetle26_tier1_basic_v1.0.zur` (201.52 MB)
  - `dungbeetle26_tier1_basic_v1.0.sha256`
  - `dungbeetle26_tier2_standard_v1.0.tar.zst` (1,092.93 MB)
  - `dungbeetle26_tier2_standard_v1.0.zur` (928.72 MB)
  - `dungbeetle26_tier2_standard_v1.0.sha256`
- **Extracted Corpus Trees (High-Capacity Root Volume):**
  - Tier 1: `/home/saleeshwsl2/db26_corpus/tier1_basic/` (symlinked as `DungBeetle26/tiers/compact`)
  - Tier 2: `/home/saleeshwsl2/db26_corpus/tier2_standard/` (symlinked as `DungBeetle26/tiers/standard`)
- **Documentation & Manifests:**
  - `DungBeetle26/TIER1_BASIC_INFO.md`
  - `DungBeetle26/TIER2_STANDARD_INFO.md`
  - `DungBeetle26/results/db26_tier1_basic_results.json`
  - `DungBeetle26/results/db26_advanced_benchmarks.md`
  - `DungBeetle26/results/db26_tier1_basic_pareto.svg`
  - `paper/paper.md` (Academic Paper for JOSS / arXiv)

---

## 6. Execution Queue & Next Steps Tracker
1. [x] **Step 1:** Author Master Continuity Dossier (`PROJECT_CONTINUITY_AND_IP_DOSSIER.md`).
2. [x] **Step 2:** Deep storage cleanup on VirtualSSD and execute Enterprise Tier 2 Benchmark (Completed: 8.86 GB, 4,170 files, 16 categories; ZUR Balanced 9.78x CR, 119.9 MB/s comp, 292.6 MB/s decomp, 488.8 MB RAM vs 7-Zip 4,048 MB RAM and 14.7 min comp).
3. [x] **Step 3:** Update Academic Paper (`paper/paper.md`) with Tier 1 and Tier 2 benchmark results and WAF figures.
4. [x] **Step 4:** Virtual Filesystem (`uru mount`) & Standalone C99 Reader (`libzur-minimal`) verification (libzur-minimal compiled cleanly with zero warnings, parsed 7,312 entries with 100% cryptographic integrity; `uru mount` FUSE ghost-mounted 7,313 inodes instantly for direct file exploration with zero full-archive decompression).
5. [x] **Step 5:** Desktop GUI integration for Storage Scrubbing and Cruft Cleaning (Integrated Reed-Solomon Storage Scrubbing & Semantic Cruft Pruning into Windows WPF App `MainWindow.xaml`/`UruNative.cs`/`AddArchiveDialog.xaml` and Linux Slint UI `appwindow.slint`/`main.rs`/`uru-app-state`; 100% workspace tests passing).

