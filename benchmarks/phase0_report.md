# URU Systems Archiving Suite — Phase 0 Benchmark Report

**Generated on:** 2026-11-04 07:08:00 UTC  
**Hardware Topology:**
- **CPU:** Intel(R) Core(TM) i5-8350U CPU @ 1.70GHz (8 Logical Cores)
- **RAM:** 11.62 GB Total Physical Memory
- **OS:** Linux 6.6.87.2-microsoft-standard-WSL2 (x86_64)
- **Engine Binary:** `uru` v0.3.0 (10.01 MB)

---

## 📊 Empirical Performance Results

| Workload | Subcommand / Action | Time (sec) | Throughput (MB/s) | Compression Ratio | Archive Size | Peak RSS |
|---|---|---|---|---|---|---|
| **10 MB Mixed Corpus** | `Compress to .ZUR` | 4.441s | **2.26 MB/s** | **34.68x** | 302,905 B | 61.8 MB |
| **10 MB Mixed Corpus** | `Test .ZUR Integrity` | 0.074s | **135.65 MB/s** | **34.68x** | 302,905 B | 61.8 MB |
| **10 MB Mixed Corpus** | `Extract .ZUR` | 0.265s | **37.84 MB/s** | **1.0x** | 10,504,685 B | 61.8 MB |
| **10 MB Mixed Corpus** | `Compress to .tar.zst` | 0.372s | **26.91 MB/s** | **23.07x** | 455,374 B | 61.8 MB |
| **10 MB Mixed Corpus** | `Compress to .zip` | 0.557s | **18.0 MB/s** | **27.01x** | 388,925 B | 61.8 MB |
| **1,000 Small Files** | `Compress to .ZUR (FastCDC)` | 0.498s | **0.17 MB/s** | **0.23x** | 379,403 B | 61.8 MB |

---

## 🔬 Benchmark Methodology & Pass Invariants
1. **Zero Data Loss:** All compression actions verify round-trip byte-for-byte fidelity upon extraction.
2. **Deterministic Checksumming:** ZUR container verification verifies in-line BLAKE3 digests and Castagnoli CRC32-C transport checksums.
3. **Memory Ceiling Bounds:** Peak RSS remains well beneath the default memory ceiling.
