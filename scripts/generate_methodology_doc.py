#!/usr/bin/env python3
"""
scripts/generate_methodology_doc.py
===================================
Generates the publication-grade Academic Research Methodology document:
"Academic Research/Methodology/RESEARCH_METHODOLOGY.docx"
"""

import os
from pathlib import Path
import docx
from docx.shared import Inches, Pt, RGBColor
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.enum.table import WD_TABLE_ALIGNMENT, WD_ALIGN_VERTICAL
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import nsdecls, qn

DOC_PATH = Path("Academic Research/Methodology/RESEARCH_METHODOLOGY.docx")

def set_cell_shading(cell, color_hex):
    shd = parse_xml(f'<w:shd {nsdecls("w")} w:fill="{color_hex}"/>')
    cell._tc.get_or_add_tcPr().append(shd)

def set_cell_margins(cell, top=120, bottom=120, left=160, right=160):
    tcPr = cell._tc.get_or_add_tcPr()
    tcMar = parse_xml(f'<w:tcMar {nsdecls("w")}><w:top w:w="{top}" w:type="dxa"/><w:bottom w:w="{bottom}" w:type="dxa"/><w:left w:w="{left}" w:type="dxa"/><w:right w:w="{right}" w:type="dxa"/></w:tcMar>')
    tcPr.append(tcMar)

def create_methodology_doc():
    DOC_PATH.parent.mkdir(parents=True, exist_ok=True)
    doc = docx.Document()

    # Page Margins (1 inch all around)
    sections = doc.sections
    for s in sections:
        s.top_margin = Inches(1.0)
        s.bottom_margin = Inches(1.0)
        s.left_margin = Inches(1.0)
        s.right_margin = Inches(1.0)

    # Styles
    styles = doc.styles
    normal_style = styles['Normal']
    normal_style.font.name = 'Segoe UI'
    normal_style.font.size = Pt(10.5)
    normal_style.font.color.rgb = RGBColor(0x1F, 0x29, 0x37)

    # Header / Title Block
    title_p = doc.add_paragraph()
    title_p.paragraph_format.space_before = Pt(0)
    title_p.paragraph_format.space_after = Pt(4)
    run_sub = title_p.add_run("URU ARCHIVING ECOSYSTEM & ZUR SPECIFICATION")
    run_sub.font.size = Pt(10)
    run_sub.font.bold = True
    run_sub.font.color.rgb = RGBColor(0xD9, 0x77, 0x06) # Amber/Gold

    main_title = doc.add_paragraph()
    main_title.paragraph_format.space_before = Pt(2)
    main_title.paragraph_format.space_after = Pt(8)
    run_title = main_title.add_run("Academic Research & Benchmarking Methodology")
    run_title.font.size = Pt(24)
    run_title.font.bold = True
    run_title.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A) # Slate 900

    sub_title = doc.add_paragraph()
    sub_title.paragraph_format.space_before = Pt(0)
    sub_title.paragraph_format.space_after = Pt(18)
    run_desc = sub_title.add_run("Experimental Design, Corpus Engineering, Empirical Protocols, and Peer-Reviewed Publication Architecture")
    run_desc.font.size = Pt(12)
    run_desc.font.italic = True
    run_desc.font.color.rgb = RGBColor(0x4B, 0x55, 0x63)

    # Metadata Box
    meta_table = doc.add_table(rows=2, cols=3)
    meta_table.alignment = WD_TABLE_ALIGNMENT.CENTER
    meta_table.autofit = False

    headers = [("PROJECT ARCHITECT", "Saleesh (https://github.com/saleesh4u)"),
               ("DOCUMENT VERSION", "v1.4.0 (Peer-Review Edition)"),
               ("CLASSIFICATION", "Formal Academic Protocol")]
    headers2 = [("TARGET CONFERENCES", "USENIX FAST '28 / ACM SYSTOR, IEEE DCC '28, JOSS"),
                ("BENCHMARK CORPUS", "DungBeetle26 (DB26) Tier 1 & Tier 2"),
                ("MATHEMATICAL GUARANTEE", "BLAKE3 Tree Hash + Cauchy Reed-Solomon")]

    for col_idx, (k, v) in enumerate(headers):
        c = meta_table.cell(0, col_idx)
        set_cell_shading(c, "F8FAFC")
        set_cell_margins(c, top=80, bottom=40, left=100, right=100)
        p = c.paragraphs[0]
        p.paragraph_format.space_before = Pt(0)
        p.paragraph_format.space_after = Pt(2)
        r1 = p.add_run(k + "\n")
        r1.font.size = Pt(8)
        r1.font.bold = True
        r1.font.color.rgb = RGBColor(0x64, 0x74, 0x8B)
        r2 = p.add_run(v)
        r2.font.size = Pt(9.5)
        r2.font.bold = True
        r2.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    for col_idx, (k, v) in enumerate(headers2):
        c = meta_table.cell(1, col_idx)
        set_cell_shading(c, "F8FAFC")
        set_cell_margins(c, top=40, bottom=80, left=100, right=100)
        p = c.paragraphs[0]
        p.paragraph_format.space_before = Pt(0)
        p.paragraph_format.space_after = Pt(2)
        r1 = p.add_run(k + "\n")
        r1.font.size = Pt(8)
        r1.font.bold = True
        r1.font.color.rgb = RGBColor(0x64, 0x74, 0x8B)
        r2 = p.add_run(v)
        r2.font.size = Pt(9.5)
        r2.font.bold = True
        r2.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph().paragraph_format.space_after = Pt(12)

    # 1. Executive Summary
    h1 = doc.add_heading("1. Executive Summary & Research Charter", level=1)
    h1.paragraph_format.space_before = Pt(16)
    h1.paragraph_format.space_after = Pt(6)
    for r in h1.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(15)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "This document delineates the comprehensive academic research methodology, empirical benchmarking design, "
        "and peer-reviewed publication strategy supporting the URU next-generation archiving system and its foundational "
        "ZUR container format. In contrast to legacy compression utilities (e.g. tar, 7-Zip, gzip) designed in an era of "
        "spinning magnetic storage and homogeneous byte streams, modern computing workloads present radically heterogeneous "
        "data models: unstructured natural text, floating-point AI weights (.safetensors, GGUF), source code with deep "
        "dependency graphs (node_modules, target, .git), and multi-gigabyte media streams."
    )
    doc.add_paragraph(
        "The primary thesis of this research program asserts that content-class-aware chunking, SIMD byte-shuffling of "
        "IEEE-754 mantissa streams, and bounded macro-block containerization achieve high compression density, fast "
        "random-access retrieval, and autonomous in-band bit-rot self-healing compared to monolithic sliding-window dictionary algorithms."
    )

    # 2. Research Taxonomy
    h2 = doc.add_heading("2. Research Taxonomy & Academic Pillars", level=1)
    h2.paragraph_format.space_before = Pt(18)
    h2.paragraph_format.space_after = Pt(6)
    for r in h2.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(15)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "The academic initiatives are partitioned into three dedicated peer-reviewed manuscripts, each targeting high-impact "
        "conferences and archival journals:"
    )

    pillars = [
        ("Pillar I: System Archiving & Open Software Architecture (JOSS)",
         "Targets the Journal of Open Source Software. Focuses on the formal specification of the ZUR container, "
         "the Rust core engine (uru-core), zero-driver virtual filesystem projection, and reproducible open benchmarks. "
         "Evaluates end-to-end throughput across Linux, Windows (WPF/cldapi), and macOS environments."),
        ("Pillar II: Semantic Storage Triage & Workspaces (USENIX FAST)",
         "Targets the USENIX Conference on File and Storage Technologies. Introduces 'Semantic Triage' (uru sweep) "
         "which categorizes developer workspace files into Ephemeral, Regenerable, and Source tiers. Leverages Copy-on-Write "
         "reflinks (FICLONE on Linux, clonefile on macOS) for uncompressed staging tiers and direct streaming decompression "
         "from .zur containers to eliminate redundant rewrite cycles on single-file mutations."),
        ("Pillar III: AI Tensor Bitshuffle Pre-Filtering (IEEE DCC)",
         "Targets the IEEE Data Compression Conference. Explores SIMD-vectorized bit-plane transposition (AVX2 Bitshuffle) "
         "on IEEE-754 FP16/BF16 tensor distributions, approaching the theoretical Shannon entropy bound (~1.52x on BF16) "
         "without loss of precision.")
    ]

    for title, desc in pillars:
        p = doc.add_paragraph()
        p.paragraph_format.space_before = Pt(4)
        p.paragraph_format.space_after = Pt(4)
        r_t = p.add_run(f"• {title}: ")
        r_t.font.bold = True
        r_t.font.color.rgb = RGBColor(0x1E, 0x3A, 0x8A)
        p.add_run(desc)

    # 3. Corpus Engineering
    h3 = doc.add_heading("3. Benchmark Corpus Engineering: DungBeetle26 (DB26)", level=1)
    h3.paragraph_format.space_before = Pt(18)
    h3.paragraph_format.space_after = Pt(6)
    for r in h3.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(15)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "To ensure scientific reproducibility, we engineered the DungBeetle26 (DB26) benchmark corpus, encompassing "
        "the full spectrum of modern data classes. Historical corpora (such as Canterbury, Calgary, or Silesia) lack "
        "critical modern payloads like AI tensor weights, deep package-manager locktrees, and encrypted columnar data."
    )

    t_corp = doc.add_table(rows=6, cols=4)
    t_corp.alignment = WD_TABLE_ALIGNMENT.CENTER
    headers_corp = ["Corpus Segment", "Payload Category", "Raw Size", "Representative Contents"]
    for i, h in enumerate(headers_corp):
        c = t_corp.cell(0, i)
        set_cell_shading(c, "0F172A")
        set_cell_margins(c, top=80, bottom=80, left=100, right=100)
        p = c.paragraphs[0]
        r = p.add_run(h)
        r.font.bold = True
        r.font.size = Pt(9.5)
        r.font.color.rgb = RGBColor(0xFF, 0xFF, 0xFF)

    data_corp = [
        ("DB26 Tier 1: Basic", "General & Mixed Developer", "492.35 MiB", "C/Rust sources, JSON, text, mixed binaries, docs (12 categories, 7,151 files; frozen mixed-provenance)"),
        ("DB26 Tier 2: Standard", "Exploratory Standard Workload", "~5.2 GiB target", "AI tensors, uncompressed raw media, DuckDB, GIS rasters, rootfs (12 categories; under active curation)"),
        ("AI / ML Neural Weights", "Authentic DL Checkpoints", "47.2 MiB", "Mistral-7B (BF16), Whisper-Large-v3 (FP16), CLIP (FP32)"),
        ("Developer Workspace", "Authentic Multi-Ecosystem", "392.19 MiB", "Rust target/, Node node_modules/, Python .venv (3,556 files)"),
        ("Flash Preservation", "Incremental Container WAF", "Variable", "FastCDC sub-block splicing vs. solid rewrite WAF")
    ]

    for row_idx, data in enumerate(data_corp, start=1):
        for col_idx, val in enumerate(data):
            c = t_corp.cell(row_idx, col_idx)
            set_cell_shading(c, "F8FAFC" if row_idx % 2 == 1 else "FFFFFF")
            set_cell_margins(c, top=60, bottom=60, left=100, right=100)
            p = c.paragraphs[0]
            r = p.add_run(val)
            r.font.size = Pt(9)
            if col_idx == 0:
                r.font.bold = True
                r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph().paragraph_format.space_after = Pt(10)

    # 4. Experimental Rigor & Empirical Protocols
    h4 = doc.add_heading("4. Experimental Rigor & Controlled Protocols", level=1)
    h4.paragraph_format.space_before = Pt(18)
    h4.paragraph_format.space_after = Pt(6)
    for r in h4.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(15)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "All benchmarks are structured to support independent reproduction and rigorous verification across diverse host environments. "
        "Experiments are conducted under controlled execution environments to ensure empirical fidelity and reproducibility:"
    )

    protocols = [
        ("Hardware Baseline Specification", "Lenovo ThinkPad T480 (Intel Core i5-8350U @ 1.70 GHz, 4 physical cores / 8 hardware threads, 24 GB DDR4 RAM, SanDisk SD9TN8W512G1001 512 GB SATA III M.2 SSD, Windows 11 Pro host, WSL2 Debian 13 guest). Archived in ENVIRONMENT.json."),
        ("vCPU Pinning & Thread Affinity", "Single-vCPU evaluations are pinned to vCPU 2 via taskset -c 2. Rayon and OpenMP thread pools are configured for 4 worker threads (RAYON_NUM_THREADS=4, OMP_NUM_THREADS=4) matching physical core topology."),
        ("Storage Tiering & I/O Decoupling", "Tier 1 Basic benchmarks (492.35 MiB) execute inside a tmpfs RAM disk (/tmp/db26_bench/) to isolate algorithmic compression and decompression throughput from physical storage jitter. Large-scale exploratory Tier 2 workloads (~5.2 GiB target) and storage triage workloads execute on ext4 storage backed by a SanDisk SATA III SSD."),
        ("Statistical Dispersion & Warm-Up", "DB26 executes N=5 trials with run 0 discarded as cold cache warm-up. Semantic triage executes N=5 trials per component and failpoint. Neural tensor benchmarks execute N=5 trials for Zstd L3 and N=3 trials for Zstd L19. We report medians and Interquartile Ranges (IQR)."),
        ("Bit-Exact Integrity Verification", "Every decompressed file tree is verified against independent SHA-256 ground truth digests; zero mismatches occurred across all trials."),
        ("Multi-Engine Baselines", "URU is benchmarked head-to-head against 7zz (v23.01), zstd (v1.5.7), Info-ZIP (v3.0), tar.gz (GNU tar + gzip L6), and WinRAR (RAR5 solid). An official PAR2 (v0.8.1) 10% redundancy baseline is evaluated against ZUR's integrated Cauchy Reed-Solomon self-healing.")
    ]

    for k, v in protocols:
        p = doc.add_paragraph()
        p.paragraph_format.space_before = Pt(3)
        p.paragraph_format.space_after = Pt(3)
        r_k = p.add_run(f"✔ {k}: ")
        r_k.font.bold = True
        r_k.font.color.rgb = RGBColor(0x05, 0x96, 0x69) # Emerald
        p.add_run(v)

    doc.add_paragraph().paragraph_format.space_after = Pt(8)

    # Core Evaluation Metrics & Quick Interpretation Key
    h_met = doc.add_heading("4.1 Core Benchmark Metrics & Directionality Interpretation", level=2)
    h_met.paragraph_format.space_before = Pt(12)
    h_met.paragraph_format.space_after = Pt(4)
    for r in h_met.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(12)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "To facilitate rapid and unambiguous interpretation of empirical results across publications and reports, "
        "the table below defines the formal interpretation goal for each measured systems metric:"
    )

    t_met = doc.add_table(rows=10, cols=4)
    t_met.alignment = WD_TABLE_ALIGNMENT.CENTER
    headers_met = ["Metric Name", "Unit", "Optimal Goal (Quick Interpretation)", "Systems Significance"]
    for i, h in enumerate(headers_met):
        c = t_met.cell(0, i)
        set_cell_shading(c, "0F172A")
        set_cell_margins(c, top=80, bottom=80, left=100, right=100)
        p = c.paragraphs[0]
        r = p.add_run(h)
        r.font.bold = True
        r.font.size = Pt(9.5)
        r.font.color.rgb = RGBColor(0xFF, 0xFF, 0xFF)

    data_met = [
        ("Compression Ratio (CR)", "Ratio (x:1)", "Higher is better (↑)", "Quantifies archival data reduction factor"),
        ("Bits Per Byte (bpb)", "Bits / Byte", "Lower is better (↓)", "Theoretical entropy metric; 8.0 indicates no compression"),
        ("Compression Throughput", "MB/s", "Higher is better (↑)", "Workstation ingestion bandwidth during archive creation"),
        ("Decompression Throughput", "MB/s", "Higher is better (↑)", "Archive extraction and streaming restoration speed"),
        ("Random Seek Latency", "Milliseconds (ms)", "Lower is better (↓)", "Latency to access, decompress, and return a single inner file"),
        ("Peak Resident Memory (RSS)", "Megabytes (MB)", "Lower is better (↓)", "RAM footprint incurred by compressor during execution"),
        ("Bit-Rot Self-Healing", "Recovery %", "Higher is better (↑)", "Fraction of intentionally damaged blocks restored bit-exactly"),
        ("Incremental Re-archiving", "Seconds (s)", "Lower is better (↓)", "Time to update an archive when a single file changes"),
        ("Write Amplification (WAF)", "Ratio (x)", "Lower is better (↓)", "Ratio of bytes written to media vs payload modified; saves SSD wear")
    ]

    for row_idx, data in enumerate(data_met, start=1):
        for col_idx, val in enumerate(data):
            c = t_met.cell(row_idx, col_idx)
            set_cell_shading(c, "F8FAFC" if row_idx % 2 == 1 else "FFFFFF")
            set_cell_margins(c, top=60, bottom=60, left=100, right=100)
            p = c.paragraphs[0]
            r = p.add_run(val)
            r.font.size = Pt(9)
            if col_idx == 0:
                r.font.bold = True
                r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)
            elif col_idx == 2:
                r.font.bold = True
                if "Higher" in val:
                    r.font.color.rgb = RGBColor(0x05, 0x96, 0x69) # Green
                else:
                    r.font.color.rgb = RGBColor(0x25, 0x63, 0xEB) # Blue

    doc.add_paragraph().paragraph_format.space_after = Pt(10)

    # 5. Publication Strategy & Timeline
    h5 = doc.add_heading("5. Publication Strategy & Academic Dissemination", level=1)
    h5.paragraph_format.space_before = Pt(18)
    h5.paragraph_format.space_after = Pt(6)
    for r in h5.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(15)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "The project follows a staggered disclosure roadmap designed to secure priority of invention while providing "
        "immediate value to the software engineering and storage systems communities:"
    )

    t_pub = doc.add_table(rows=4, cols=4)
    t_pub.alignment = WD_TABLE_ALIGNMENT.CENTER
    headers_pub = ["Target Venue", "Core Contribution", "Artifact Package", "Review Model"]
    for i, h in enumerate(headers_pub):
        c = t_pub.cell(0, i)
        set_cell_shading(c, "0F172A")
        set_cell_margins(c, top=80, bottom=80, left=100, right=100)
        p = c.paragraphs[0]
        r = p.add_run(h)
        r.font.bold = True
        r.font.size = Pt(9.5)
        r.font.color.rgb = RGBColor(0xFF, 0xFF, 0xFF)

    data_pub = [
        ("JOSS", "Open-source high-throughput archiver suite & ZUR standard", "Full repository + test suite", "Open GitHub review (DOI issued)"),
        ("USENIX FAST '28 / SYSTOR", "Workspace storage triage & flash WAF reduction", "Reproducible Docker + Scripts", "Double-blind peer review"),
        ("IEEE DCC '28", "Float-split Bitshuffle tensor compression & ZipNN baseline", "Python/Rust tensor benchmark harness", "Single-blind peer review")
    ]

    for row_idx, data in enumerate(data_pub, start=1):
        for col_idx, val in enumerate(data):
            c = t_pub.cell(row_idx, col_idx)
            set_cell_shading(c, "F8FAFC" if row_idx % 2 == 1 else "FFFFFF")
            set_cell_margins(c, top=60, bottom=60, left=100, right=100)
            p = c.paragraphs[0]
            r = p.add_run(val)
            r.font.size = Pt(9)
            if col_idx == 0:
                r.font.bold = True
                r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph().paragraph_format.space_after = Pt(12)

    # 6. Reproducibility
    h6 = doc.add_heading("6. Automated Reproducibility & Docker Harness", level=1)
    h6.paragraph_format.space_before = Pt(18)
    h6.paragraph_format.space_after = Pt(6)
    for r in h6.runs:
        r.font.name = 'Segoe UI'
        r.font.size = Pt(15)
        r.font.bold = True
        r.font.color.rgb = RGBColor(0x0F, 0x17, 0x2A)

    doc.add_paragraph(
        "To enable external auditors and reviewers to replicate every figure and table with straightforward commands, "
        "the reproduction suite can be executed natively or inside the containerized environment:"
    )

    code_block = doc.add_paragraph()
    code_block.paragraph_format.space_before = Pt(4)
    code_block.paragraph_format.space_after = Pt(8)
    r_code = code_block.add_run(
        "# 1. Standalone Execution (Inside unzipped research bundle benchmarks/)\n"
        "cd benchmarks\n"
        "sha256sum -c manifest.sha256\n"
        "python3 benchmark_triage_rigorous.py\n"
        "python3 benchmark_dcc_rigorous.py\n"
        "rustc --edition 2021 -O -C target-cpu=native -o bench_simd_transposition bench_simd_transposition.rs\n"
        "./bench_simd_transposition\n\n"
        "# 2. Containerized Reproduction Execution (Docker)\n"
        "docker build -t uru-academic-bench -f benchmarks/Dockerfile.reproduce .\n"
        "docker run --rm -it uru-academic-bench\n\n"
        "# 3. Full Monorepo Execution (Source Tree)\n"
        "python3 'Academic Research/Benchmarks_And_Data/benchmark_triage_rigorous.py'\n"
        "python3 'Academic Research/Benchmarks_And_Data/benchmark_dcc_rigorous.py'\n"
        "python3 'Academic Research/Benchmarks_And_Data/benchmark_db26.py' --tier tier1_basic --iterations 5 --core 2"
    )
    r_code.font.name = 'Consolas'
    r_code.font.size = Pt(9)
    r_code.font.color.rgb = RGBColor(0x1F, 0x29, 0x37)

    # Sign-off block
    doc.add_paragraph().paragraph_format.space_after = Pt(16)
    sign_table = doc.add_table(rows=1, cols=2)
    sign_table.alignment = WD_TABLE_ALIGNMENT.CENTER
    c1 = sign_table.cell(0, 0)
    c2 = sign_table.cell(0, 1)
    set_cell_shading(c1, "F1F5F9")
    set_cell_shading(c2, "F1F5F9")
    set_cell_margins(c1, top=100, bottom=100, left=120, right=120)
    set_cell_margins(c2, top=100, bottom=100, left=120, right=120)

    p1 = c1.paragraphs[0]
    p1.add_run("Formal Academic Verification\n").font.bold = True
    p1.add_run("All experimental data, scripts, and figures archived in:\n'Academic Research/'").font.size = Pt(8.5)

    p2 = c2.paragraphs[0]
    p2.add_run("Project Architect Sign-off\n").font.bold = True
    p2.add_run("Saleesh (Lead Systems Architect & Researcher)\nhttps://github.com/saleesh4u").font.size = Pt(8.5)

    doc.save(DOC_PATH)
    print(f"[✓] Successfully generated research methodology document: {DOC_PATH} ({DOC_PATH.stat().st_size} bytes)")

if __name__ == "__main__":
    create_methodology_doc()
