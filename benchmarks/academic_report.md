# Canonical Academic Benchmark Report: URU & ZUR Format

**Host Architecture:** `Intel(R) Core(TM) i5-8350U CPU @ 1.70GHz` (8 cores) | `Linux` `6.6.87.2-microsoft-standard-WSL2`
**RAM:** `11.62 GB` | **RAM Disk Isolation:** Active (`/dev/shm`) | **CPU Pinning:** Core isolated
**Benchmark Date:** `2026-11-04T15:34:44Z` | **Suite Version:** `v0.4.2-beta`

## Summary Results Table

| Corpus | Method / Format | Compressed Size | CR | bpb | Comp Speed (MB/s) | Decomp Speed (MB/s) | Peak RSS | SHA256 Integrity |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :---: |
| **canterbury** | ZIP (Deflate L6) | 733,033 B | **3.83x** | 2.09 | 5.9 ± 1.2 | 12.0 ± 2.0 | 18.9 MB | PASS |
| **canterbury** | TAR.GZ (Gzip L6) | 740,736 B | **3.79x** | 2.11 | 5.5 ± 0.6 | 12.9 ± 2.5 | 18.9 MB | PASS |
| **canterbury** | TAR.ZST (Zstd L3) | 632,855 B | **4.44x** | 1.80 | 10.5 ± 3.2 | 12.0 ± 2.5 | 18.9 MB | PASS |
| **canterbury** | TAR.ZST (Zstd L6) | 602,242 B | **4.67x** | 1.71 | 8.2 ± 1.8 | 9.9 ± 3.2 | 18.9 MB | PASS |
| **canterbury** | TAR.XZ (LZMA2 L6) | 487,368 B | **5.77x** | 1.39 | 1.1 ± 0.4 | 46.6 ± 21.4 | 46.2 MB | PASS |
| **canterbury** | ZUR (Profile: Fast) | 606,335 B | **4.64x** | 1.73 | 8.1 ± 0.4 | 14.5 ± 0.9 | 46.2 MB | PASS |
| **canterbury** | ZUR (Profile: Balanced) | 533,275 B | **5.27x** | 1.52 | 2.4 ± 0.5 | 13.2 ± 3.5 | 46.2 MB | PASS |
| **silesia** | ZIP (Deflate L6) | 68,099,749 B | **3.11x** | 2.57 | 12.6 ± 0.5 | 83.1 ± 31.3 | 46.2 MB | PASS |
| **silesia** | TAR.GZ (Gzip L6) | 68,112,322 B | **3.11x** | 2.57 | 12.4 ± 0.3 | 84.2 ± 6.4 | 71.0 MB | PASS |
| **silesia** | TAR.ZST (Zstd L3) | 66,497,959 B | **3.19x** | 2.51 | 49.0 ± 10.8 | 112.5 ± 22.9 | 72.0 MB | PASS |
| **silesia** | TAR.ZST (Zstd L6) | 61,404,236 B | **3.45x** | 2.32 | 27.2 ± 2.5 | 109.4 ± 27.0 | 72.0 MB | PASS |
| **silesia** | TAR.XZ (LZMA2 L6) | 49,612,516 B | **4.27x** | 1.87 | 1.0 ± 0.1 | 42.9 ± 4.7 | 136.4 MB | PASS |
| **silesia** | ZUR (Profile: Fast) | 59,180,396 B | **3.58x** | 2.23 | 12.8 ± 1.3 | 95.7 ± 34.4 | 225.4 MB | PASS |
| **silesia** | ZUR (Profile: Balanced) | 55,198,027 B | **3.84x** | 2.08 | 2.1 ± 0.3 | 113.3 ± 12.5 | 237.6 MB | PASS |

## Methodology Notes
1. **Zero Disk Latency:** All compression operations, tempfiles, and decompressions occur exclusively within `/dev/shm` tmpfs RAM disk.
2. **Cache Warm-Up Discard:** Run 0 is unconditionally dropped from all statistics to eliminate initial cache cold-start penalties.
3. **Physical Core Isolation:** All runs pinned to dedicated physical CPU core via `taskset` to eliminate context switching and hyperthread contention.
4. **Full Cryptographic Verification:** Extracted files are checked against pre-computed SHA-256 trees on every trial.
