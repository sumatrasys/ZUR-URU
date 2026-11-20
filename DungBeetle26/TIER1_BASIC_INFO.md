# DungBeetle26 (DB26) - Tier 1: Basic (Compact)
**Canonical Academic Benchmark Corpus for Modern & Futuristic Archival Systems**
**Corpus Version:** `0.7.1` (Public Release)

## 1. Overview and Specifications
- **Total Uncompressed Size:** 516.27 MB (516,266,710 bytes)
- **Total Compressed Size (ZUR Balanced):** 56.82 MB (59,582,961 bytes)
- **Total File Count:** 7,150 files across 12 categories
- **Cryptographic Provenance:** Content-addressed SHA-256 and BLAKE3 manifests (`manifest_dungbeetle26_tier1.sha256`)
- **Target Use Cases:** Single-core CPU benchmarking, memory-constrained CI/CD runners, mobile/embedded validation, algorithm development.

---

## Provenance and Web Resources Disclaimer
> ### ⚠️ PROVENANCE & INTELLECTUAL PROPERTY NOTICE
> **None of the corpus contents were generated synthetically by the authors of this project.**  
> Every file included in this corpus was downloaded, curated, and mirrored directly from **authentic, reliable, and reputable public domain, open-source, standards body, and academic web resources**.
>
> Primary Sources Include:
> - **Open Source Code Repositories:** Official release trees from GitHub and Git organizations (e.g., cURL, Alpine Linux packaging, Rust crates, TypeScript compiler sources).
> - **Public Scientific & Genomic Databases:** NCBI GenBank (National Center for Biotechnology Information) whole-genome reference files, Illumina sequencing read datasets.
> - **3D Graphics & Computer Vision Repositories:** Stanford 3D Scanning Repository, standard CAD specifications (STEP/STL/3MF), Gaussian Splatting point clouds.
> - **Standards Organizations:** Internet Engineering Task Force (IETF) Request for Comments (RFCs), W3C standards, Apache Software Foundation public datasets.
> - **Open Data Initiatives:** NYC Taxi & Limousine Commission Parquet data, Wikimedia Foundation (enwik8 text compression benchmark), Project Gutenberg public domain literature.
>
> All intellectual property, trademarks, and copyright remain with their respective original creators and repositories under their applicable permissive open-source or public domain licenses.


---

## 3. Modality Breakdown and File Directory Details

| Directory / Modality | Files | Size (MB) | Formats & Data Description |
| :--- | :---: | :---: | :--- |
| `01_ai_safetensors` | 2 | 80.00 | FP16 neural network tensor checkpoints (`.safetensors`). Tests Bitshuffle transposition and contiguous tensor block packing. |
| `02_multiversion_code` | 7,030 | 50.00 | Multi-version source code trees (`cURL`, TypeScript, JSON, TOML, `.DS_Store`). Evaluates deduplication and small-file packing. |
| `02_numerics` | 2 | 50.00 | Raw BF16 and FP32 floating point arrays (`.bin`). Evaluates numeric pre-filtering (ALP/Bitshuffle). |
| `03_columnar_db` | 3 | 35.46 | Apache Parquet (`nyc_yellow_tripdata.parquet`), SQLite, and DuckDB tabular stores. Tests Vortex columnar compression. |
| `03_small_payloads` | 2 | 3.74 | Line-delimited JSON training and validation sets (`train.jsonl`, `test.jsonl`). Evaluates FSST string dictionary compression. |
| `04_adversarial` | 3 | 42.50 | Pathological compression inputs: sparse zero-runs, AES cipher boundary transitions, and non-compressible entropy stress tests. |
| `04_small_records` | 1 | 46.24 | High-cardinality distributed microservice traces (OpenTelemetry JSONL). |
| `05_program_binaries` | 11 | 205.20 | Native ELF shared libraries (`libc.so.6`, `libcrypto.so.3`), WebAssembly binaries (`.wasm`), and DWARF debug symbols. |
| `06_genomics` | 2 | 38.64 | High-throughput DNA sequencing reads (`.fastq` with Phred+33 qualities) and complete bacterial genomes (`.fna`). |
| `07_3d_models_cad` | 3 | 35.00 | Additive manufacturing meshes (STL gearboxes), Wavefront OBJ, and 3D Gaussian Splats (`.ply`). |
| `08_disk_images_firmware` | 90 | 45.00 | Linux initramfs CPIO archives, UEFI firmware ROMs, network interface microcode, and Alpine Linux packages. |
| `09_documents_ebooks` | 4 | 130.37 | Technical RFC standards specifications, DOCX research papers, classical literature, and the canonical Enwik8 dataset. |
| `10_game_assets` | 3 | 30.00 | Real-time graphics packages: GLTF/GLB models, SPIR-V compiled GPU shader binaries, and game PAK archives. |
| `11_multimedia_guard` | 4 | 15.30 | Uncompressed 24-bit 96kHz PCM audio, WebP photographs, PNG test images, and vector blueprints. Tests zero-expansion bypass. |
| `12_backup` | 2 | 175.47 | Database snapshots and legacy backups. |

---

## 4. Verification and Academic Reproducibility
Every file in this corpus can be independently audited against the cryptographic manifest:
```bash
# Verify integrity of all 7,162 files
sha256sum -c manifest_sha256.txt
```
