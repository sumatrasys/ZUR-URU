#!/usr/bin/env python3
"""
scripts/package_research_bundle.py
==================================
Packages all preprints and research specifications, PDF manuscripts,
formal Word (.docx) manuscripts, conference LaTeX sources, empirical benchmark CSVs,
Pareto frontier plots, environment telemetry, and reproduction harnesses into a
clean, self-contained distribution ZIP bundle.

Author: Saleesh (https://github.com/saleesh4u, ORCID: 0009-0009-5026-0306)
Project: URU Archiving Suite & ZUR Container Specification
"""

import os
import sys
import zipfile
import hashlib
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
ACADEMIC_DIR = REPO_ROOT / "Academic Research"
PAPERS_DIR = ACADEMIC_DIR / "Papers"
DATA_DIR = ACADEMIC_DIR / "Benchmarks_And_Data"
METHODOLOGY_DIR = ACADEMIC_DIR / "Methodology"
DIST_DIR = REPO_ROOT / "dist"
DIST_DIR.mkdir(parents=True, exist_ok=True)

BUNDLE_NAME = "uru_research_papers_and_benchmarks_v1.2.zip"
BUNDLE_PATH_ACADEMIC = ACADEMIC_DIR / BUNDLE_NAME
BUNDLE_PATH_DIST = DIST_DIR / BUNDLE_NAME

BUNDLE_README_CONTENT = """# URU Systems Archiving Suite & ZUR Container Specification
## Academic Research Papers, Empirical Benchmarks & Reproduction Suite (v1.2 - Peer Review Edition)

**Project Architect & Author:** Saleesh ([GitHub: saleesh4u](https://github.com/saleesh4u) | ORCID: [0009-0009-5026-0306](https://orcid.org/0009-0009-5026-0306))  
**Repository:** [https://github.com/sumatrasys/ZUR-URU](https://github.com/sumatrasys/ZUR-URU)  
**Release Date:** November 2026  

---

## 📦 Bundle Contents Overview

This standalone archive provides the complete research artifacts, empirical measurement logs, and reproduction harnesses supporting the URU systems archiver and ZUR container format:

### 1. Preprints & Research Specifications (`papers/`)
- **PDF Manuscripts (`papers/pdf/`)**:
  - `DCC_URU_AI_Tensor_Bitshuffle_Paper.pdf`: IEEE Data Compression Conference (DCC) two-column preprint.
  - `FAST_URU_Storage_Triage_Paper.pdf`: USENIX FAST / ACM SYSTOR conference preprint.
  - `JOSS_URU_Software_Paper.pdf`: Journal of Open Source Software (JOSS) software paper manuscript.
- **Word Manuscripts (`papers/docx/`)**:
  - `DCC_URU_AI_Tensor_Bitshuffle_Paper.docx`
  - `FAST_URU_Storage_Triage_Paper.docx`
  - `JOSS_URU_Software_Paper.docx`
- **Conference LaTeX Sources (`papers/latex/`)**:
  - `DCC_URU_AI_Tensor_Bitshuffle_Paper.tex` (IEEEtran two-column layout)
  - `FAST_URU_Storage_Triage_Paper.tex` (USENIX standard letterpaper layout)
  - `JOSS_URU_Software_Paper.tex` (JOSS format)
  - `compile_all.sh` (Batch compilation shell script)
- **Markdown Sources (`papers/markdown/`)**:
  - `DCC_AI_Tensor_Bitshuffle_Paper.md`
  - `FAST_Storage_Triage_Paper.md`
  - `JOSS_URU_Software_Paper.md`
  - `References.bib` (Complete BibTeX citation database)

### 2. Research Methodology & Specifications (`methodology/`)
- `RESEARCH_METHODOLOGY.docx`: Formal research design and statistical validation methodology.
- `PATENT_AND_RESEARCH_SPECIFICATION.md`: Mathematical specifications for FastCDC chunking, LtHash homomorphic seals, and Bitshuffle AVX2 vectorization.

### 3. Empirical Benchmarks & Datasets (`benchmarks/`)
- `db26_tier1_basic_results.csv` / `.json`: DungBeetle26 Tier 1 Basic benchmarks (12 data categories, 492.35 MiB / 516,266,718 bytes frozen mixed-provenance corpus combining authentic upstream assets with deterministic synthetic stress workloads).
- `triage_results.csv` / `.json`: Semantic Storage Triage empirical measurements across multi-ecosystem workspaces with decomposed controls and failpoint crash tests.
- `triage_controls.log`: Full execution trace of experimental controls and crash consistency trials.
- `dcc_tensor_results.csv` / `.json`: Deep learning neural tensor compression results across FP32, FP16, and BF16 checkpoints.
- `dcc_scaling_results.csv`: Empirical 64-bit scalar vs 256-bit AVX2 SIMD bitshuffle throughput scaling across buffer scales (64 KiB to 32 MiB).
- `bench_simd_transposition.rs`: Standalone native AVX2 SIMD bit-plane transposition kernel with zero external dependencies (compiles standalone via `rustc`).
- `tensors/`: Authentic evaluated layer-0 neural weight tensors (Mistral-7B, Whisper-Large-v3, CLIP ViT-L/14, Synthetic Gaussian).
- `fetch_dcc_tensors.py`: Acquisition and cryptographic SHA-256 verification harness for deep learning tensors with shard-index resolution and streaming downloads.
- `fetch_dungbeetle.py`: Acquisition and assembly harness for the canonical DungBeetle26 benchmark corpus.
- `fetch_corpora.sh`: Shell helper for downloading standard external compression corpora.
- `verify_dungbeetle.py`: Cryptographic hash and integrity validator for DB26 corpora.
- `CORPUS_CHANGELOG.md`: Provenance and category changelog for DB26 dataset tiers.
- `ENVIRONMENT.json`: Complete hardware and OS telemetry capture (Lenovo ThinkPad T480, Intel Core i5-8350U, WSL2 Debian 13 pinned to vCPU 2).
- `db26_tier1_basic_pareto.svg`: Vector graphic Pareto frontier comparison.
- `figures/`: High-resolution figures for all papers.

### 4. Reproduction Suite (`reproduction/` / `benchmarks/`)
- `bin/uru`: Pre-compiled standalone release executable (v0.4.0-beta.1, x86_64 Linux).
- `bin/io_meter`: Precision child-process I/O measurement microbenchmark (C binary + source `bin/io_meter.c`).
- `Dockerfile.reproduce`: Containerized reproduction environment (Ubuntu 24.04 LTS).
- `REPRODUCIBILITY.md`: Step-by-step reproduction instructions and hardware guidelines.
- `benchmark_db26.py`, `benchmark_triage_rigorous.py`, `benchmark_dcc_rigorous.py`: Automated benchmarking scripts.
- `manifest.sha256`: Cryptographic integrity manifest for bundled tensor files, uru executable, and io_meter.
- `manifest_external_corpora.sha256`: Manifest and download commands for external benchmark corpora.
- `manifest_dungbeetle26_tier1.sha256`: Manifest for staged DungBeetle26 Tier 1 corpus when staged locally.

---

## 🔬 Citation

To cite URU, ZUR, or the associated research papers, please use the following BibTeX entries:

```bibtex
@misc{saleesh2026uru_joss,
  author    = {Saleesh and {Sumatra Singularity}},
  title     = {{URU and ZUR: A Content-Addressed, Self-Healing Archival System and Benchmarking Suite for Scientific Workloads}},
  year      = {2026},
  note      = {Manuscript in preparation. Target: Journal of Open Source Software (JOSS)},
  url       = {https://github.com/sumatrasys/ZUR-URU}
}

@misc{saleesh2026fast_triage,
  author    = {Saleesh and {Sumatra Singularity}},
  title     = {{Semantic Storage Triage: Content-Class-Aware Reversible Archival of Developer Workspaces}},
  year      = {2026},
  note      = {Manuscript in preparation. Target: USENIX Conference on File and Storage Technologies (FAST)},
  url       = {https://github.com/sumatrasys/ZUR-URU}
}

@misc{saleesh2026dcc_bitshuffle,
  author    = {Saleesh and {Sumatra Singularity}},
  title     = {{Bit-Plane Transposition vs. Byte-Grouping: Evaluating SIMD Bitshuffle for Lossless Neural Weight Compression}},
  year      = {2026},
  note      = {Manuscript in preparation. Target: IEEE Data Compression Conference (DCC)},
  url       = {https://github.com/sumatrasys/ZUR-URU}
}
```
"""


def compute_sha256(file_path: Path) -> str:
    h = hashlib.sha256()
    with open(file_path, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def build_research_bundle():
    print("=" * 74)
    print("      URU Research Papers & Benchmarks Bundle Packaging Suite     ")
    print("=" * 74)

    # 1. Compile file manifest
    files_to_pack = []

    # Markdown & Bib
    files_to_pack.append((PAPERS_DIR / "DCC_AI_Tensor_Bitshuffle_Paper.md", "papers/markdown/DCC_AI_Tensor_Bitshuffle_Paper.md"))
    files_to_pack.append((PAPERS_DIR / "FAST_Storage_Triage_Paper.md", "papers/markdown/FAST_Storage_Triage_Paper.md"))
    files_to_pack.append((PAPERS_DIR / "JOSS_URU_Software_Paper.md", "papers/markdown/JOSS_URU_Software_Paper.md"))
    files_to_pack.append((PAPERS_DIR / "References.bib", "papers/markdown/References.bib"))

    # Word DOCX
    files_to_pack.append((PAPERS_DIR / "DCC_URU_AI_Tensor_Bitshuffle_Paper.docx", "papers/docx/DCC_URU_AI_Tensor_Bitshuffle_Paper.docx"))
    files_to_pack.append((PAPERS_DIR / "FAST_URU_Storage_Triage_Paper.docx", "papers/docx/FAST_URU_Storage_Triage_Paper.docx"))
    files_to_pack.append((PAPERS_DIR / "JOSS_URU_Software_Paper.docx", "papers/docx/JOSS_URU_Software_Paper.docx"))

    # LaTeX sources
    latex_dir = PAPERS_DIR / "latex"
    if latex_dir.exists():
        for p in latex_dir.iterdir():
            if p.is_file():
                files_to_pack.append((p, f"papers/latex/{p.name}"))

    # PDF proofs
    pdf_dir = PAPERS_DIR / "pdf"
    if pdf_dir.exists():
        for p in pdf_dir.iterdir():
            if p.is_file() and p.suffix == ".pdf":
                files_to_pack.append((p, f"papers/pdf/{p.name}"))

    # Figures
    fig_dir = PAPERS_DIR / "figures"
    if fig_dir.exists():
        for p in fig_dir.iterdir():
            if p.is_file():
                files_to_pack.append((p, f"papers/figures/{p.name}"))

    # Methodology & Roadmap
    files_to_pack.append((METHODOLOGY_DIR / "RESEARCH_METHODOLOGY.docx", "methodology/RESEARCH_METHODOLOGY.docx"))
    files_to_pack.append((METHODOLOGY_DIR / "PATENT_AND_RESEARCH_SPECIFICATION.md", "methodology/PATENT_AND_RESEARCH_SPECIFICATION.md"))
    files_to_pack.append((ACADEMIC_DIR / "URU_REVISED_RESEARCH_AND_DEVELOPMENT_ROADMAP.md", "URU_REVISED_RESEARCH_AND_DEVELOPMENT_ROADMAP.md"))

    # Benchmarks & Data
    data_files = [
        "db26_tier1_basic_results.csv",
        "db26_tier1_basic_results.json",
        "triage_results.csv",
        "triage_results.json",
        "triage_controls.log",
        "dcc_tensor_results.csv",
        "dcc_tensor_results.json",
        "dcc_scaling_results.csv",
        "bench_simd_transposition.rs",
        "fetch_dcc_tensors.py",
        "fetch_dungbeetle.py",
        "fetch_corpora.sh",
        "verify_dungbeetle.py",
        "CORPUS_CHANGELOG.md",
        "ENVIRONMENT.json",
        "db26_tier1_basic_pareto.svg",
        "db26_tier1_basic_table.tex",
        "db26_tier1_basic_advanced_table.tex",
        "Dockerfile.reproduce",
        "REPRODUCIBILITY.md",
        "benchmark_db26.py",
        "benchmark_triage_rigorous.py",
        "benchmark_dcc_rigorous.py",
        "manifest.sha256",
        "manifest_external_corpora.sha256",
        "manifest_dungbeetle26_tier1.sha256"
    ]
    for df_name in data_files:
        df_path = DATA_DIR / df_name
        if df_path.exists():
            files_to_pack.append((df_path, f"benchmarks/{df_name}"))

    # JOSS generated tables and reports
    joss_dir = DATA_DIR / "joss_generated"
    if joss_dir.exists():
        for p in joss_dir.iterdir():
            if p.is_file():
                files_to_pack.append((p, f"benchmarks/joss_generated/{p.name}"))

    # Compiled binaries and measurement tools for standalone reproduction
    bin_uru = DATA_DIR / "bin" / "uru"
    if bin_uru.exists():
        files_to_pack.append((bin_uru, "benchmarks/bin/uru"))
    bin_io_meter = DATA_DIR / "bin" / "io_meter"
    if bin_io_meter.exists():
        files_to_pack.append((bin_io_meter, "benchmarks/bin/io_meter"))
    bin_io_meter_c = DATA_DIR / "bin" / "io_meter.c"
    if bin_io_meter_c.exists():
        files_to_pack.append((bin_io_meter_c, "benchmarks/bin/io_meter.c"))
    simd_bin = DATA_DIR / "bench_simd_transposition"
    if simd_bin.exists():
        files_to_pack.append((simd_bin, "benchmarks/bench_simd_transposition"))

    # Neural Tensors
    tensors_dir = DATA_DIR / "tensors"
    if tensors_dir.exists():
        for p in tensors_dir.iterdir():
            if p.is_file():
                files_to_pack.append((p, f"benchmarks/tensors/{p.name}"))

    # Purge legacy bundles from Academic Research and dist to retain ONLY latest v1.2
    legacy_patterns = [
        "uru_research_papers_and_benchmarks_v1.0.zip*",
        "uru_research_papers_and_benchmarks_v1.1.zip*",
    ]
    for target_dir in [ACADEMIC_DIR, DIST_DIR]:
        for pattern in legacy_patterns:
            for stale_file in target_dir.glob(pattern):
                try:
                    stale_file.unlink()
                    print(f" [x] Removed stale bundle artifact: {stale_file.name}")
                except Exception as e:
                    print(f" [!] Could not remove {stale_file}: {e}")

    # Write Canonical Bundle ZIP (v1.2 only)
    all_out_zips = [
        BUNDLE_PATH_ACADEMIC,
        BUNDLE_PATH_DIST,
    ]
    for out_zip in all_out_zips:
        with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
            zf.writestr("README.md", BUNDLE_README_CONTENT.strip() + "\n")
            for src_path, arcname in files_to_pack:
                if src_path.exists():
                    zf.write(src_path, arcname=arcname)
                    print(f" [+] Added: {arcname} ({src_path.stat().st_size:,} bytes)")
                else:
                    print(f" [!] Missing (skipped): {src_path}")

        sha = compute_sha256(out_zip)
        size_mb = out_zip.stat().st_size / (1024 * 1024)
        print(f"[✓] Package generated: {out_zip.name}")
        print(f"    Path:    {out_zip}")
        print(f"    Size:    {size_mb:.2f} MiB")
        print(f"    SHA-256: {sha}")

        # Write checksum file
        chk_path = out_zip.with_suffix(".zip.sha256")
        chk_path.write_text(f"{sha}  {out_zip.name}\n", encoding="utf-8")

    print("\n[✔] Research Bundle successfully generated in Academic Research and dist/ directories!")


if __name__ == "__main__":
    build_research_bundle()
