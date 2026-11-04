# Canonical Academic Benchmark Report: URU & ZUR Format

**Host Architecture:** `Intel(R) Core(TM) i5-8350U CPU @ 1.70GHz` (8 cores) | `Linux` `6.6.87.2-microsoft-standard-WSL2`
**RAM:** `11.62 GB` | **RAM Disk Isolation:** Active (`/dev/shm`) | **CPU Pinning:** Core isolated
**Benchmark Date:** `2026-11-04T17:15:07Z` | **Suite Version:** `v0.4.2-beta`

## Summary Results Table

| Corpus | Method / Format | Compressed Size | CR | bpb | Comp Speed (MB/s) | Decomp Speed (MB/s) | Peak RSS | SHA256 Integrity |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :---: |
| **canterbury** | ZIP (Deflate L6) | 733,033 B | **3.83x** | 2.09 | 1.3 ± 0.1 | 1.9 ± 0.6 | 19.1 MB | PASS |
| **canterbury** | TAR.GZ (Gzip L6) | 740,736 B | **3.79x** | 2.11 | 1.6 ± 0.4 | 2.5 ± 1.4 | 19.1 MB | PASS |
| **canterbury** | TAR.ZST (Zstd L3) | 632,855 B | **4.44x** | 1.80 | 2.4 ± 0.0 | 2.7 ± 1.1 | 19.1 MB | PASS |
| **canterbury** | TAR.ZST (Zstd L6) | 602,242 B | **4.67x** | 1.71 | 2.6 ± 1.3 | 1.8 ± 4.4 | 19.1 MB | PASS |
| **canterbury** | TAR.XZ (LZMA2 L6) | 487,368 B | **5.77x** | 1.39 | 0.3 ± 0.1 | 18.2 ± 8.1 | 46.2 MB | PASS |
| **canterbury** | 7-Zip (LZMA2 L9 Solid) | 483,854 B | **5.81x** | 1.38 | 0.4 ± 0.1 | 23.0 ± 16.2 | 46.2 MB | PASS |
| **canterbury** | WinRAR (RAR5 M5 Solid) | 502,970 B | **5.59x** | 1.43 | 0.7 ± 0.1 | 14.7 ± 1.0 | 147.5 MB | PASS |
| **canterbury** | ZUR (Profile: Fast) | 643,095 B | **4.37x** | 1.83 | 1.2 ± 1.8 | 2.0 ± 2.9 | 147.5 MB | PASS |
| **canterbury** | ZUR (Profile: Balanced) | 612,203 B | **4.59x** | 1.74 | 1.6 ± 1.6 | 1.8 ± 1.1 | 147.5 MB | PASS |
| **canterbury** | ZUR (Profile: Ultra-Dense) | 530,008 B | **5.30x** | 1.51 | 0.2 ± 0.1 | 2.1 ± 2.1 | 147.5 MB | PASS |
| **workspace_versions** | ZIP (Deflate L6) | 27,691 B | **110.45x** | 0.07 | 2.4 ± 4.5 | 2.2 ± 3.7 | 147.5 MB | PASS |
| **workspace_versions** | TAR.GZ (Gzip L6) | 27,282 B | **112.11x** | 0.07 | 1.8 ± 4.9 | 2.3 ± 1.1 | 147.5 MB | PASS |
| **workspace_versions** | TAR.ZST (Zstd L3) | 2,506 B | **1220.45x** | 0.01 | 2.0 ± 0.3 | 2.4 ± 0.5 | 147.5 MB | PASS |
| **workspace_versions** | TAR.ZST (Zstd L6) | 1,512 B | **2022.78x** | 0.00 | 5.7 ± 5.6 | 3.4 ± 2.4 | 147.5 MB | PASS |
| **workspace_versions** | TAR.XZ (LZMA2 L6) | 1,728 B | **1769.94x** | 0.01 | 2.1 ± 0.1 | 30.3 ± 2.2 | 147.5 MB | PASS |
| **workspace_versions** | 7-Zip (LZMA2 L9 Solid) | 1,704 B | **1794.86x** | 0.00 | 1.9 ± 0.4 | 37.3 ± 19.3 | 147.5 MB | PASS |
| **workspace_versions** | WinRAR (RAR5 M5 Solid) | 2,523 B | **1212.23x** | 0.01 | 1.6 ± 0.2 | 23.5 ± 14.5 | 147.5 MB | PASS |
| **workspace_versions** | ZUR (Profile: Fast) | 9,585 B | **319.09x** | 0.03 | 0.4 ± 0.0 | 2.5 ± 0.5 | 147.5 MB | PASS |
| **workspace_versions** | ZUR (Profile: Balanced) | 9,342 B | **327.39x** | 0.02 | 0.4 ± 0.1 | 2.4 ± 0.4 | 147.5 MB | PASS |
| **workspace_versions** | ZUR (Profile: Ultra-Dense) | 9,350 B | **327.11x** | 0.02 | 0.4 ± 0.0 | 2.8 ± 2.7 | 147.5 MB | PASS |

## Methodology Notes
1. **Zero Disk Latency:** All compression operations, tempfiles, and decompressions occur exclusively within `/dev/shm` tmpfs RAM disk.
2. **Cache Warm-Up Discard:** Run 0 is unconditionally dropped from all statistics to eliminate initial cache cold-start penalties.
3. **Physical Core Isolation:** All runs pinned to dedicated physical CPU core via `taskset` to eliminate context switching and hyperthread contention.
4. **Full Cryptographic Verification:** Extracted files are checked against pre-computed SHA-256 trees on every trial.
