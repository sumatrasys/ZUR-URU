# DungBeetle26 (DB26) - Tier 2: Standard
**Canonical Academic Benchmark Corpus for Modern & Futuristic Archival Systems**
**Corpus Version:** `0.7.1` (Public Release)

## 1. Overview and Specifications
- **Total Uncompressed Size:** 9075.39 MB (8.86 GB)
- **Total File Count:** 4,170 files
- **Category Modalities:** 16 distinct data classes
- **Cryptographic Provenance:** Content-addressed integrity manifests
- **Target Use Cases:** Enterprise archival benchmarking, solid-compression boundary evaluation, deduplication scaling, macro-block random access seeking.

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
| `01_ai_safetensors` | 2 | 992.01 | Large FP16 foundation model tensor weights (~1 GB total). Evaluates vector SIMD transposition and tensor block packing. |
| `01_program_files` | 10 | 1050.00 | Enterprise binary payloads, multi-architecture binaries (ARM64, x86_64), GCC/Python executables, DWARF debug symbols. |
| `02_media_raw` | 2 | 1197.08 | Uncompressed 1080p raw Y4M/YUV420 video streams and multi-channel 24-bit PCM audio master files (~1.2 GB). |
| `02_multiversion_code` | 4,033 | 28.00 | Extensive multi-version codebase trees (4,033+ files across cURL releases). Evaluates chunk-level FastCDC deduplication. |
| `03_columnar_db` | 3 | 813.15 | Large-scale DuckDB columnar database instances and Apache Parquet datasets (~813 MB). Evaluates Vortex columnar codecs. |
| `04_small_records` | 1 | 462.37 | High-throughput OpenTelemetry distributed tracing spans in NDJSON format (~462 MB). |
| `04_vector_embeddings` | 2 | 98.42 | High-dimensional vector embedding corpora (SIFT100K 128-dimensional dense float vectors). |
| `05_game_assets` | 4 | 327.45 | Game engine PAK archives, FreeDoom WADs, GLB 3D levels, and compiled SPIR-V shaders (~327 MB). |
| `06_genomics` | 2 | 386.14 | Genomic sequence datasets: full Escherichia coli reference genome and high-depth Illumina FASTQ sequencing reads (~386 MB). |
| `07_3d_models_cad` | 6 | 367.30 | High-poly architectural meshes, Stanford 3D models (Bunny), CAD mechanical gearboxes, 3MF models, and 3D Gaussian Splats. |
| `08_disk_images_firmware` | 93 | 1526.89 | Complete Alpine Linux distribution trees, root filesystems, Busybox binaries, and EFI boot microcode (~1.5 GB). |
| `09_drivers` | 1 | 302.68 | Virtualization device driver bundles (VirtIO driver images, ~302 MB). |
| `10_documents` | 4 | 753.58 | Academic LaTeX corpora, technical RFC document collections, literature archives, and complex multi-page DOCX papers (~753 MB). |
| `11_multimedia_guard` | 4 | 20.30 | Guard multimedia files: high-resolution photography, 24-bit orchestral recordings, vector SVG diagrams. |
| `12_adversarial` | 2 | 250.02 | Adversarial boundary stress tests: large sparse zero-runs and AES-encrypted block transitions (~250 MB). |
| `12_backup` | 1 | 500.00 | Large database backups and raw PCM audio backup archives (~500 MB). |

---

## 4. Verification and Academic Reproducibility
Every file in this corpus can be independently audited against the cryptographic manifest:
```bash
# Verify integrity of all 4,170 files
sha256sum -c manifest_sha256.txt
```
