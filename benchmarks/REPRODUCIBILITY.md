# URU & ZUR Academic Benchmarking & Reproducibility Guide

> **Artifact Badging:** Conforms to ACM/IEEE Artifacts Available & Reusable Criteria.  
> **Target Venues:** IEEE Data Compression Conference (DCC), USENIX Conference on File and Storage Technologies (FAST), IEEE Transactions on Computers (TC).

---

## 1. System Requirements & Hardware Isolation

To ensure that empirical measurements conducted across different laboratories, universities, and cloud regions produce statistically identical results, adhere to the following setup guidelines:

### Hardware Requirements
- **CPU:** x86_64 or ARM64 processor (at least 4 physical cores recommended).
- **RAM:** Minimum 8 GB (16+ GB recommended for large Enwik8/Silesia solid pipelines).
- **Storage:** At least 5 GB free disk space.
- **RAM Disk:** Linux `tmpfs` mounted at `/dev/shm` (standard on modern Linux distributions).

### Controlled Execution Guidelines
1. **CPU Pinning:**
   Benchmarking scripts utilize `taskset -c 2` to pin execution to a dedicated physical CPU core, eliminating OS context switching and hyperthreading contention.
2. **RAM Disk Isolation:**
   All input files, temporary staging directories, and output archives reside inside `/dev/shm/uru_bench/`, decoupling algorithmic throughput from SSD/NVMe controller wear, garbage collection, and dynamic page-cache spikes.
3. **Statistical Dispersion & Warm-Up:**
   Each benchmark trial is repeated $N \ge 3$ times (default: 5 or 10 iterations). Run 0 (cold disk cache / branch predictor warm-up) is automatically discarded. Reported metrics represent the **Median $\pm$ Interquartile Range (IQR)** alongside 95% confidence intervals.
4. **Cryptographic Ground Truth:**
   Every extraction run is cryptographically verified against a pre-computed SHA-256 tree of the original corpus files. Any bit discrepancy causes an immediate benchmark abort.

---

## 2. Canonical Corpora Manifest

No ad-hoc, proprietary, or unverified files are permitted in academic evaluation. The harness uses three canonical open-access corpora:

| Corpus | Canonical Source | Uncompressed Size | File Count | Manifest SHA-256 (Archive) |
|:---|:---|:---:|:---:|:---|
| **Canterbury** | [Univ. of Canterbury](https://corpus.canterbury.ac.nz/resources/cantrbry.tar.gz) | 2,810,784 B | 11 | `f140e8a5b73d3f53198555a63bfb827889394a42f20825df33c810c3d5e3f8fb` |
| **Silesia** | [Univ. of Silesia (Deorowicz)](https://sun.aei.polsl.pl/~sdeor/corpus/silesia.zip) | 211,938,580 B | 12 | `0626e25f45c0ffb5dc801f13b7c82a3b75743ba07e3a71835a41e3d9f63c77af` |
| **Enwik8** | [Hutter Prize / Mahoney](https://mattmahoney.net/dc/enwik8.zip) | 100,000,000 B | 1 | `547994d9980ebed1288380d652999f38a14fe291a6247c157c3d33d4932534bc` |

---

## 3. Quickstart Replication Instructions

### Method A: Native Host Execution (Linux / WSL2 / macOS)

```bash
# 1. Compile URU in optimized release mode
cargo build --release -p uru-cli --manifest-path "URU Utility/Cargo.toml"

# 2. Download, verify, and extract canonical corpora
bash benchmarks/fetch_corpora.sh

# 3. Run the automated academic benchmark suite
# Options:
#   --corpora canterbury silesia
#   --iterations 5 (or 10 for complete paper submission runs)
#   --core 2 (pins execution to physical core 2)
#   --ramdisk /dev/shm/uru_bench (mounts tmpfs RAM disk)
python3 benchmarks/run_academic_benchmark.py --corpora canterbury silesia --iterations 5

# 4. Generate publication artifacts
python3 benchmarks/generate_latex_tables.py
python3 benchmarks/plot_pareto_frontiers.py
```

### Method B: Hermetic Containerized Execution (Docker / Podman)

To eliminate any host environment discrepancies (glibc versions, kernel tunables), run inside the verified OCI container:

```bash
# Build the hermetic reproduction image
docker build -t uru-academic-bench -f benchmarks/Dockerfile.reproduce .

# Run benchmark with isolated tmpfs volume and core affinity
docker run --rm \
    --cpuset-cpus="2" \
    --tmpfs /dev/shm:rw,size=4G \
    -v $(pwd)/results:/workspace/benchmarks/results \
    uru-academic-bench --corpora canterbury silesia --iterations 5
```

---

## 4. Generated Artifacts & Evaluation Outputs

Upon completion, the benchmark suite automatically outputs:

1. **`benchmarks/academic_results.json`**: Complete raw telemetry, including per-trial timing, memory RSS measurements, statistical quartiles, and machine topology.
2. **`benchmarks/academic_results.csv`**: Delimited summary suitable for R, Pandas, and spreadsheet analysis.
3. **`benchmarks/results_table.tex`**: Fully formatted, publication-ready LaTeX table utilizing `booktabs`, statistical dispersion ($\pm$ IQR), and bold Pareto-optimal highlights.
4. **`benchmarks/academic_report.md`**: Human-readable markdown summary report.
5. **`benchmarks/pareto_cr_vs_comp_speed_*.svg`**: Vector graphics depicting Compression Ratio vs. Compression Throughput Pareto envelopes.
6. **`benchmarks/pareto_cr_vs_decomp_speed_*.svg`**: Vector graphics depicting Decompression Efficiency frontiers.
7. **`benchmarks/scatter_rss_vs_ratio_*.svg`**: Memory footprint analysis vs. compression density.

---

## 5. Peer-Review Replication Verification Checklist

Reviewers can verify their local replication by checking that:
- [x] All downloaded archives match `manifest.sha256`.
- [x] Decompression produces zero SHA-256 mismatches against original source files (`PASS`).
- [x] `ZUR (Profile: Balanced)` achieves $> 3.8\times$ compression ratio on Silesia while decompressing at $> 100$ MB/s.
- [x] `ZUR (Profile: Fast)` achieves $> 3.5\times$ compression ratio on Silesia while running compression at $> 12$ MB/s.
- [x] All generated LaTeX tables and SVG charts render without errors.

