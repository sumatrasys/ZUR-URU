# DungBeetle26 (DB26)
## The Next-Generation Canonical Benchmark Corpus for Information Archiving & Storage Systems

> **Corpus Name:** `DungBeetle26` (DB26)  
> **Corpus Version:** `0.7.1` (Public Academic Benchmark Release)  
> **Biological Inspiration:** The horned dung beetle (*Onthophagus taurus*) is nature's undisputed physical champion, capable of pulling **1,141 times its own body weight**. In computer systems, `DungBeetle26` represents the ultimate archival challenge: compressing, deduplicating, securing, and randomly accessing dense, multi-gigabyte modern information workloads with minimal storage footprint.  
> **Target Venues:** IEEE Data Compression Conference (DCC), USENIX Conference on File and Storage Technologies (FAST), ACM Transactions on Storage (TOS), and VLDB.

---

## 1. Rationale & Academic Motivation

For over two decades, lossless data compression literature has relied on aging benchmark collections:
* **Calgary Corpus (1987):** 14 text/code files (3.1 MB) — completely obsolete for modern memory hierarchies.
* **Canterbury Corpus (1997):** 11 files (2.8 MB) — classical 1990s files without binary trees or multi-version duplication.
* **Silesia Corpus (2003):** 12 monolithic files (211.9 MB) — still widely cited, but over 23 years old. Silesia’s binary is a 2002 Mozilla binary; its database is an obsolete flat format; it contains zero neural network weights, zero columnar Parquet telemetry, zero Git monorepo histories, zero small-record microservice streams, zero ARM64 machine code, and zero inter-file deduplication.

`DungBeetle26` is engineered to solve these structural blind spots. It is built strictly upon **authentic, non-copyrighted, open-access public data** representing the foundational pillars of 2026+ computing.

---

## 2. The 10 Stress-Vector Categories

Every dataset in `DungBeetle26` was chosen specifically for **what information-theoretic or systems property it stresses**:

```
┌────────────────────────────────────────────────────────────────────────────────────────────┐
│                         DUNGBEETLE26 WORKLOAD & STRESS TAXONOMY                            │
├───────────────────────┬───────────────────────────────┬────────────────────────────────────┤
│ Category              │ Real-World Open-Access Asset  │ Primary Algorithmic Stress Vector  │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 1. Field-Structured   │ Real FP16/BF16 SafeTensors:   │ • Exponent stream splitting        │
│    Numerics (AI)      │ Base model + LoRA Fine-tune   │ • Bitshuffle bit-plane transposing │
│                       │ (e.g. SmolLM-135M & Instruct) │ • Sub-file weight delta coding     │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 2. Long-Range Dedup   │ Real multi-version software   │ • Content-Defined Chunking (CDC)   │
│    & Multi-Version    │ releases (Curl v8.8.0, v8.9.0)│ • Sliding dictionary scalability   │
│                       │ with 75% identical code chunks│ • Cross-file structural dedup      │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 3. Columnar / DB      │ Real NYC Taxi Parquet &       │ • Column-wise entropy routing      │
│                       │ SQLite database pages         │ • FSST dictionary + ALP float pred │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 4. Small-Record API   │ Real cloud-native JSON traces │ • Dictionary training vs stream LZ │
│    Payloads           │ (OpenTelemetry format)        │ • Per-record header overhead       │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 5. Modern ISAs        │ Real x86_64 & ARM64 ELF       │ • Instruction call/jump prefilters │
│    & Binaries         │ binaries with DWARF symbols   │ • Modern 64-bit instruction streams│
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 6. Genomics & Bio     │ Real NCBI Human DNA / RNA     │ • 4-base nucleotide 2-bit packing  │
│                       │ FASTA / FASTQ sequencing      │ • High-entropy quality scores      │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 7. Geospatial &       │ Real USGS 3DEP LiDAR point    │ • Morton Z-order 3D curve sorting  │
│    Spatial 3D         │ cloud (.las/.laz)             │ • Uncompressed spatial coordinates │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 8. Web & Documents    │ Real minified JS/CSS bundles  │ • Non-ASCII UTF-8 code tables      │
│                       │ & Multilingual Wikipedia XML  │ • High-density short symbol matches│
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 9. Already-Compressed │ Real JPEG, MP4, and docx      │ • Detection speed (bypass)         │
│    Guard              │ open media (CC0 Blender frame)│ • Zero payload inflation guard     │
├───────────────────────┼───────────────────────────────┼────────────────────────────────────┤
│ 10. Adversarial /     │ Structured JSON transitioning │ • Worst-case memory governor       │
│     Boundary          │ to AES-256 encrypted stream   │ • High-entropy early-exit detection│
└───────────────────────┴───────────────────────────────┴────────────────────────────────────┘
```

---

## 3. Tiered Scale Architecture

To accommodate everything from rapid CI/CD smoke tests to multi-gigabyte enterprise evaluation, `DungBeetle26` defines three scale tiers with hard ceilings:

* **Tier 1: `DB26-Compact` (~64 MB)**  
  *Headline Tier:* Runs in under 15 seconds across all codecs. Ideal for local developer testing and automated pull request CI pipelines.
* **Tier 2: `DB26-Standard` (~256 MB)**  
  *Canonical Academic Conference Tier:* The primary evaluation suite for conference submissions (IEEE DCC, USENIX FAST). Contains balanced representations across all 10 stress categories.
* **Tier 3: `DB26-Extended` (~2048 MB / 2 GB+)**  
  *Enterprise & Journal Tier:* Stresses multi-gigabyte memory governors, sustained NVMe write saturation (> 1.5 GB/s), large-scale sliding dictionaries, and $O(1)$ random-access seek latency for ACM Transactions on Storage.

---

## 4. Two-Track Academic Evaluation

Unlike legacy benchmarks that treat every file as an undifferentiated bag of bytes, `DungBeetle26` includes embedded `sidecar_metadata.json` describing data types, tensor shapes, and column boundaries:

1. **Track 1: Structure-Blind (General Archiver Standard)**  
   Compressors receive raw byte streams without structural hints. Evaluates raw general-purpose codecs (7-Zip, WinRAR, Zstandard, Gzip).
2. **Track 2: Structure-Aware (Next-Generation Archival Standard)**  
   Systems leverage structural metadata (or automated format inference via PRONOM) to apply domain pre-filters (AVX2 Bitshuffle on SafeTensors, Morton curve sorting on LiDAR point clouds, BCJ on modern ISAs, FastCDC on multi-version code trees).

---

## 5. Provenance, Licensing & Bit-Exact Verification

`DungBeetle26` Tier 1 Basic is a **frozen mixed-provenance corpus** combining authentic upstream open-access assets (cURL, NYC Taxi Parquet, NCBI FASTA/FASTQ, Alpine Linux rootfs, Enwik8) with calibrated deterministic synthetic stress workloads (weight drift tensors, microservice JSON traces, adversarial entropy boundaries). All components originate from verified public domain, CC0, US Government Open Data, or permissive open-source licenses (Apache 2.0 / MIT).

### Canonical Distribution Archive (.zur)
To ensure optimal compression density, Merkle tree verification, and native evaluation with URU, official frozen release datasets are published in native Next-Gen Merkle Container (.zur) format:

* **Tier 1 (Basic / Compact - Canonical Frozen Benchmark):** [`dungbeetle26_tier1_basic_v0.7.1.zur`](packages/dungbeetle26_tier1_basic_v0.7.1.zur) (200.3 MiB compressed / 1,007,595,653 bytes uncompressed, 4,165 files across 12 categories)  
  `SHA-256: 5d5ae84b35a50394ee2e6139c1831320a8e416e53acde91924728efdeb525d96`
* **Tier 2 (Standard Enterprise - Comprehensive Workload):** [`dungbeetle26_tier2_standard_v0.7.1.zur`](packages/dungbeetle26_tier2_standard_v0.7.1.zur) (920.96 MiB compressed / 8.9 GB uncompressed across 12 categories).
  `SHA-256: c670401634c88c9ff53fbb833d84b13cda69d62e86e7568f22b5f017d305e191`

---

## 6. Quickstart & Execution Automation

The repository provides a single-command `Makefile` driving every stage of the benchmark pipeline:

```bash
# Stage and cryptographically audit the Compact (~60 MB) tier
make compact
make verify

# Execute the complete empirical benchmark suite (ZIP, Gzip, Zstd, XZ, 7-Zip, WinRAR, ZUR)
make benchmark

# Stage and benchmark the full Canonical Academic Conference suite (~250 MB)
make standard
make benchmark-standard

# Execute granular per-category stress analysis
make benchmark-categories

# Package frozen, content-addressed distribution archives
make package
```

Outputs are automatically generated under `results/`:
* `db26_<tier>_results.json`: Full machine-readable timing, throughput, and memory measurements.
* `db26_<tier>_results.csv`: Standardized spreadsheet format for comparative plots.
* `db26_<tier>_table.tex`: Publication-ready LaTeX booktabs table formatted for IEEE/ACM proceedings.
* `db26_<tier>_pareto.svg`: Vector Pareto efficiency frontier charting compression ratio vs throughput.

---

## 7. Citation

If you use `DungBeetle26` in academic research, benchmark evaluations, or systems development, please cite:

```bibtex
@misc{saleesh2026dungbeetle26,
  author       = {Saleesh and Contributors},
  title        = {{DungBeetle26: The Next-Generation Canonical Benchmark Corpus for Information Archiving and Storage Systems}},
  year         = {2026},
  publisher    = {GitHub},
  journal      = {GitHub repository},
  howpublished = {\url{https://github.com/sumatrasys/ZUR-URU/tree/main/DungBeetle26}}
}
```

