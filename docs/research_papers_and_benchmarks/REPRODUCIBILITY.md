# URU & ZUR Academic Benchmarking & Reproducibility Guide

> **Target Venues:** IEEE Data Compression Conference (DCC), USENIX Conference on File and Storage Technologies (FAST), Journal of Open Source Software (JOSS).

---

## 1. System Specifications & Hardware Isolation

To ensure empirical measurements conducted across different laboratories, reviewers, and virtualized guest environments produce statistically consistent results, adhere to the verified hardware and virtualization topology:

### Verified Test System Specifications
- **System Model:** Lenovo ThinkPad T480
- **CPU:** Intel Core i5-8350U @ 1.70 GHz (1 physical socket, 4 physical cores, 8 hardware threads, 6 MB SmartCache, AVX2, FMA3)
- **Host Operating System:** Microsoft Windows 11 Pro (Build 26300, x86_64)
- **Virtualization Technology:** Windows Subsystem for Linux 2 (WSL2 / Microsoft Hyper-V)
- **Guest Operating System:** Debian GNU/Linux 13 (*trixie*), kernel `6.6.87.2-microsoft-standard-WSL2`
- **Guest Memory Allocation:** 11.62 GiB (out of 24 GB physical DDR4 SO-DIMM)
- **Primary Storage:** SanDisk SD9TN8W512G1001 512 GB SATA III M.2 2280 SSD (SATA 6.0 Gb/s)
- **Guest Root Filesystem:** ext4 on `/dev/sdd` (WSL2 virtual hard disk, VHDX)
- **Telemetry Record:** Archival machine metrics recorded in `ENVIRONMENT.json`.

### Controlled Execution Guidelines
1. **CPU Pinning:**
   Benchmarking scripts utilize `taskset -c 2` to pin single-vCPU evaluation to Hyper-V virtual CPU 2. *Note: Due to dynamic host hypervisor time-slicing and shared physical L3 cache lines, virtualized CPU pinning does not guarantee physical core cache isolation.*
2. **Storage Tiering:**
   - **Tier 1 (RAM Disk):** Resides inside a 5.8 GiB `tmpfs` RAM disk mounted at `/tmp/db26_bench/`, isolating algorithmic compression throughput from physical drive wear, ext4 VHDX journal overhead, and OS page-cache spikes.
   - **Tier 2 (SATA SSD Scratch):** Because the 8.86 GiB Tier 2 corpus exceeds available RAM disk capacity, Tier 2 is staged on internal ext4 storage (`/dev/sdd`) backed by the physical SanDisk SATA III SSD.
   - **Triage Scratch:** Located on the ext4 virtual drive; page-cache state is warm following directory instantiation.
3. **Statistical Dispersion & Warm-Up:**
   - **DB26 Archiving Suite:** Evaluates $N = 5$ trials. Run 0 (cold disk cache / branch predictor warm-up) is discarded; runs 1..5 are recorded.
   - **FAST Storage Triage:** Evaluates $N = 5$ recorded trials per workload component and failpoint.
   - **IEEE DCC Neural Tensor Compression:** Evaluates $N = 5$ recorded trials for Zstandard Level 3; $N = 3$ trials for Zstandard Level 19 on tensors $\le 16$ MiB; and $N = 1$ exploratory trial for Level 19 on the 32 MiB Mistral tensor.
   - **Native SIMD Scaling:** Evaluates $N = 10$ recorded iterations per buffer size.
   Reported metrics represent the **Median $\pm$ Interquartile Range (IQR)** alongside 95% confidence intervals.
4. **Dynamic Bit-Exact Integrity Verification:**
   Every extraction run dynamically computes and verifies SHA-256 digests across all rehydrated files against the ground-truth manifest. Nanosecond file modification timestamps (`mtime`) are checked within $1\,\mu\text{s}$ tolerance.

---

## 2. Canonical Corpora Manifest: DungBeetle26 (DB26)

All empirical compression measurements use the standardized **DungBeetle26** corpus:

| Corpus Tier | Raw Uncompressed Size | File Count | Categories | Storage Tier | Primary Workloads |
|:---|:---:|:---:|:---:|:---|:---|
| **Tier 1 Basic** | 492.35 MiB (516,266,718 B) | 7,151 | 12 categories | In-Memory `tmpfs` (5.8 GiB) | Source code, JSON, logs, documentation, mixed binaries |
| **Tier 2 Standard** | 8.86 GiB (9,516,778,740 B) | 4,170 | 16 categories | SATA SSD ext4 VHDX | AI tensors, uncompressed raw media, DuckDB stores, GIS rasters, rootfs |

---

## 3. Quickstart Replication Instructions

### Mode A: Standalone Research Bundle Execution (Recommended for Reviewers)

When running inside the unzipped research bundle (`uru_research_papers_and_benchmarks_v1.1.zip`):

```bash
# 1. Enter the benchmarks directory
cd benchmarks

# 2. Verify integrity of all bundled tensors (100% PASS out of the box)
sha256sum -c manifest.sha256

# 3. Compile the standalone AVX2 SIMD transposition benchmark kernel (zero external dependencies)
rustc --edition 2021 -O -C target-cpu=native -o bench_simd_transposition bench_simd_transposition.rs

# 4. Run the native AVX2 SIMD transposition throughput evaluation (pinned to vCPU 2)
taskset -c 2 ./bench_simd_transposition

# 5. Run the FAST Storage Triage empirical benchmark & failpoint evaluation
python3 benchmark_triage_rigorous.py

# 6. Run the IEEE DCC Neural Tensor Compression & Entropy evaluation
python3 benchmark_dcc_rigorous.py
```

### Mode B: Containerized Hermetic Execution (Docker)

```bash
# From the root of the unzipped bundle:
docker build -t uru-academic-bench -f benchmarks/Dockerfile.reproduce .
docker run --rm -it uru-academic-bench
```

### Mode C: Full Monorepo Execution (Source Tree)

When developing or evaluating from the root of the full source repository:

```bash
# 1. Compile URU in optimized release mode
cargo build --release -p uru-cli --manifest-path "URU Utility/Cargo.toml"

# 2. Run the DungBeetle26 empirical benchmark suite (pinned to vCPU 2)
python3 "Academic Research/Benchmarks_And_Data/benchmark_db26.py" --tier tier1_basic --iterations 5 --core 2

# 3. Run the Semantic Storage Triage empirical benchmark (FAST)
python3 "Academic Research/Benchmarks_And_Data/benchmark_triage_rigorous.py"

# 4. Run the AI Tensor Compression & Entropy evaluation (DCC)
python3 "Academic Research/Benchmarks_And_Data/benchmark_dcc_rigorous.py"
```

---

## 4. Generated Artifacts & Evaluation Outputs

The empirical benchmark suite produces verified ground-truth datasets:

1. **`db26_tier1_basic_results.csv` / `.json`**: DungBeetle26 Tier 1 benchmark results across URU, Info-ZIP 3.0, GNU tar+gzip, GNU tar+zstd (L3 & L19), GNU tar+xz, 7-Zip 23.01, and WinRAR 7.01.
2. **`triage_results.csv` / `.json`**: Semantic Storage Triage measurements across Rust, Node.js, and Python developer workspaces with zero-recompile build verification.
3. **`triage_controls.log`**: Detailed telemetry across the 3 experimental controls and 4 crash-recovery failpoints.
4. **`dcc_tensor_results.csv` / `.json`**: Deep learning neural weight compression evaluating SIMD Bitshuffle vs. Byte-Grouping and Zstandard across real Hugging Face checkpoint weights (Mistral-7B, Whisper-Large-v3, CLIP ViT-L/14).
5. **`dcc_scaling_results.csv`**: Measured physical memory streaming and SIMD scaling throughputs across 64 KiB to 32 MiB buffers.
6. **`ENVIRONMENT.json`**: Machine and operating environment telemetry metadata.

---

## 5. Peer-Review Replication Verification Checklist

Reviewers can verify their local replication by checking that:
- [x] `sha256sum -c manifest.sha256` passes with 100% OK on all bundled tensors.
- [x] `bench_simd_transposition.rs` compiles cleanly with plain `rustc` with zero external crate dependencies.
- [x] AVX2 SIMD transposition achieves 8.06 to 12.15 GB/s (5.51x to 8.00x speedup over 64-bit scalar).
- [x] Bitshuffle delivers 23.56% payload reduction over vanilla Zstandard L3 (14.57% over L19) on FP32 CLIP.
- [x] In-engine byte-grouping yields 0.7% to 2.3% smaller payloads than Bitshuffle on 16-bit BF16/FP16 models.
- [x] Triage crash recovery passes 5/5 trials across Failpoints 1, 2, 3 and the dynamic SIGKILL smoke test.
- [x] Restored Rust `target/` directories complete `cargo build` in 0.072 to 0.109 s with 0 recompilations.
