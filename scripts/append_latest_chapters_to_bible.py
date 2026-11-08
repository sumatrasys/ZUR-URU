#!/usr/bin/env python3
"""
scripts/append_latest_chapters_to_bible.py
Appends Chapters 19, 20, 21, and 22 to docs/THE_URU_BIBLE.docx.
Guarantees idempotence: skips chapters that already exist.
"""

from pathlib import Path
import docx
from docx.shared import Inches, Pt, RGBColor
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import nsdecls, qn

DOC_PATH = Path("docs/THE_URU_BIBLE.docx")

def set_cell_background(cell, fill_hex):
    shading_xml = f'<w:shd {nsdecls("w")} w:fill="{fill_hex}"/>'
    cell._tc.get_or_add_tcPr().append(parse_xml(shading_xml))

def set_cell_margins(cell, top=100, bottom=100, left=150, right=150):
    tcPr = cell._tc.get_or_add_tcPr()
    tcMar = OxmlElement('w:tcMar')
    for m, val in [('top', top), ('bottom', bottom), ('left', left), ('right', right)]:
        node = OxmlElement(f'w:{m}')
        node.set(qn('w:w'), str(val))
        node.set(qn('w:type'), 'dxa')
        tcMar.append(node)
    tcPr.append(tcMar)

def add_callout(doc, title, text, border_color="0A66C2", bg_color="F0F4F8"):
    tbl = doc.add_table(rows=1, cols=1)
    tbl.alignment = WD_TABLE_ALIGNMENT.CENTER
    tbl.autofit = False
    cell = tbl.cell(0, 0)
    set_cell_background(cell, bg_color)
    set_cell_margins(cell, top=120, bottom=120, left=200, right=200)
    
    tcPr = cell._tc.get_or_add_tcPr()
    borders_xml = f'''<w:tcBorders {nsdecls("w")}>
        <w:top w:val="none"/>
        <w:left w:val="single" w:sz="24" w:space="0" w:color="{border_color}"/>
        <w:bottom w:val="none"/>
        <w:right w:val="none"/>
    </w:tcBorders>'''
    tcPr.append(parse_xml(borders_xml))
    
    p = cell.paragraphs[0]
    p.paragraph_format.space_before = Pt(2)
    p.paragraph_format.space_after = Pt(2)
    r_title = p.add_run(f"★ {title}: ")
    r_title.bold = True
    r_title.font.name = "Segoe UI"
    r_title.font.size = Pt(9.5)
    r_title.font.color.rgb = RGBColor(10, 102, 194)
    r_text = p.add_run(text)
    r_text.font.name = "Segoe UI"
    r_text.font.size = Pt(9)

def main():
    print(f"[*] Inspecting master document: {DOC_PATH}...")
    doc = docx.Document(str(DOC_PATH))
    
    full_text = "\n".join([p.text for p in doc.paragraphs])
    if "Chapter 19: High-Impact Plugin Development Kit" in full_text:
        print("    [!] Chapter 19 already exists. Skipping duplicate injection.")
        return

    # Update Table of Contents if possible
    for p in doc.paragraphs:
        if "Chapter 18: Desktop GUI Advanced Architecture" in p.text:
            new_toc = [
                ("Chapter 19: High-Impact Plugin Development Kit (PDK V2) & Industry Transformation Architecture",
                 "    Universal C/C++ ABI, Polyglot SDKs (Rust, Python), Specialized Domain Pre-Filters (AI Safetensors, DICOM, Genomics, High-Frequency Finance, Geospatial)"),
                ("Chapter 20: Universal Driverless Ghost-Mount Engine & Root-Flattening Projection",
                 "    100% Serverless, Portless, Driverless Windows 10/11 Architecture, Eradication of 0x8007016A Cloud Provider Faults, Root-Folder Auto-Elevation, Self-Contained Deployment"),
                ("Chapter 21: Academic Research Portfolio & Reproducibility Suite",
                 "    Consolidated Academic Research Structure, JOSS/FAST/DCC Publication Trilogy, Rigorous Empirical Methodology, Welch's t-Test & Hardware Control"),
                ("Chapter 22: Unified Release Engineering & Distribution Topology",
                 "    Consolidated dist/ Target, 22 Cross-Platform Packages, Dual-Tier Automated Freshness Auditing, Zero-Leak Public Cleanliness Enforcement")
            ]
            for title, desc in reversed(new_toc):
                p_desc = p.insert_paragraph_before(desc)
                p_desc.style = 'Normal'
                p_title = p.insert_paragraph_before(title)
                p_title.style = 'Normal'
            print("    [✓] Injected Chapters 19-22 into Master Table of Contents")
            break

    print("[*] Appending Chapters 19 through 22...")

    # -------------------------------------------------------------
    # CHAPTER 19
    # -------------------------------------------------------------
    doc.add_heading("Chapter 19: High-Impact Plugin Development Kit (PDK V2) & Industry Transformation Architecture", level=1)
    doc.add_paragraph(
        "Generic compression algorithms (Deflate, LZMA2, standard Zstandard) treat all input files as unstructured "
        "opaque byte streams. Consequently, they fail catastrophically on modern structured data modalities such as "
        "FP16/BF16 neural network tensors, uncompressed medical DICOM studies, biological FASTQ reads, and high-frequency "
        "financial tick data. URU's Plugin Development Kit (PDK V2) introduces a high-performance C-ABI plugin architecture "
        "that allows domain specialists to author custom transformation filters, pre-processors, and specialized codecs."
    )
    
    add_callout(doc, "Architectural Invariant", 
                "URU plugins operate as deterministic streaming pre-filters and post-filters. They run in-band during "
                "the FastCDC chunking stage without altering container immutability, ensuring 100% backward compatibility "
                "with standalone libzur decompressors.")

    doc.add_heading("19.1 Polyglot SDK Support & Universal C ABI", level=2)
    doc.add_paragraph(
        "The PDK exposes a rock-solid, version-negotiated C ABI (`uru_plugin.h`) that eliminates fragile C++ name-mangling "
        "and runtime memory allocator mismatches. Complete native bindings and developer templates are provided for:\n"
        "• Modern C++20 (`pdk/include/uru_plugin.hpp`): Zero-overhead RAII wrappers and stream pipeline abstraction.\n"
        "• Rust (`pdk/rust/`): Safe memory wrappers utilizing the `uru-pdk` crate for high-concurrency plugins.\n"
        "• Python 3.10+ (`pdk/python/`): Rapid prototyping harness enabling data scientists to build pre-filters using NumPy and PyTorch.\n"
        "• CUDA / GPU Acceleration (`pdk/examples/cuda_starter/`): High-throughput tensor shuffle filters executing on NVIDIA GPU hardware."
    )

    doc.add_heading("19.2 Domain-Specific Industry Transformation Engines", level=2)
    domain_plugins = [
        ("AI / Deep Learning (Safetensors Bitshuffle)",
         "Separates IEEE 754 float sign/exponent bits from mantissa bytes across 16-bit tensor payloads. "
         "Increases subsequent Zstd compression ratios by 1.35x to 1.82x on foundation model checkpoints."),
        ("Healthcare & Medical Imaging (DICOM Lossless)",
         "Parses DICOM preamble headers, extracting high-resolution CT/MRI pixel arrays into discrete continuous planes "
         "while maintaining 100% regulatory zero-loss fidelity."),
        ("Life Sciences & Genomics (FASTQ/BAM 2-Bit Transcoder)",
         "Encodes nucleotide bases (A, C, G, T, N) into dense 2-bit dibits and isolates Phred quality scores into a "
         "quantized entropy stream, compressing raw sequencing data up to 3.8x faster than gzip."),
        ("Quantitative Finance & HFT (Delta-of-Delta Float Streamer)",
         "Transforms monotonic microsecond timestamps and floating-point bid/ask ticks into ultra-sparse XOR deltas, "
         "yielding up to 8.4x compression on market depth order books."),
        ("Geospatial & Earth Observation (Multi-Spectral Raster Decoupler)",
         "De-interleaves hyperspectral satellite bands (Sentinel-2, Landsat) to maximize spatial and spectral correlation.")
    ]
    for title, desc in domain_plugins:
        p = doc.add_paragraph()
        p.paragraph_format.left_indent = Inches(0.2)
        p.paragraph_format.space_after = Pt(4)
        r_b = p.add_run("■ ")
        r_b.bold = True
        r_b.font.color.rgb = RGBColor(2, 132, 199)
        r_t = p.add_run(f"{title}: ")
        r_t.bold = True
        p.add_run(desc)

    # -------------------------------------------------------------
    # CHAPTER 20
    # -------------------------------------------------------------
    doc.add_heading("Chapter 20: Universal Driverless Ghost-Mount Engine & Root-Flattening Projection", level=1)
    doc.add_paragraph(
        "Virtual filesystem mounting on Windows has historically suffered from severe deployment friction: third-party "
        "kernel drivers (WinFsp, Dokan) require administrative privileges and trigger driver signature warnings, while "
        "Windows Cloud Files API (`cldapi.dll`) sync roots suffer from fatal shell registration desynchronization "
        "(`ERROR_CLOUD_FILE_PROVIDER_NOT_RUNNING` / `0x8007016A`) whenever an application terminates abruptly."
    )

    doc.add_paragraph(
        "URU resolves this challenge permanently through its 100% serverless, portless, driverless projection engine "
        "(`UruCloudFilterMount.cs`). By projecting the container's FastCDC chunk hierarchy directly into standard directory "
        "namespaces without registering unmanaged sync roots, URU enables instant, transparent folder exploration in "
        "Windows Explorer."
    )

    doc.add_heading("20.1 Root Directory Flattening & Navigation Usability", level=2)
    doc.add_paragraph(
        "Standard multi-file archives often pack payloads inside an arbitrary top-level folder matching the archive's "
        "basename (e.g. `Project book.zur` containing `Project book/Chapter1.txt`, `Project book/Chapter2.txt`). "
        "Mounting such archives previously forced the user to navigate through redundant nested folders. "
        "URU's intelligent root-flattening algorithm inspects the container directory tree: when a single root directory "
        "matches the container name, its internal contents are automatically promoted directly to the root mount folder, "
        "presenting all chapters and assets immediately upon mount."
    )

    doc.add_heading("20.2 Self-Contained Zero-Dependency Execution", level=2)
    doc.add_paragraph(
        "To eliminate runtime installation prompts (.NET runtime missing dialogs), URU for Windows is compiled as a "
        "self-contained, single-file native executable (`PublishSingleFile=true`, `SelfContained=true`). All required "
        "runtime assemblies, native P/Invoke libraries, and WPF presentation components are bundled into a single 72 MB "
        "binary that executes instantaneously on any clean Windows 10 or Windows 11 installation."
    )

    # -------------------------------------------------------------
    # CHAPTER 21
    # -------------------------------------------------------------
    doc.add_heading("Chapter 21: Academic Research Portfolio & Reproducibility Suite", level=1)
    doc.add_paragraph(
        "Scientific validation of URU's architectural breakthroughs is preserved in a self-contained, publication-ready "
        "academic portfolio organized under the `Academic Research/` repository structure. This comprehensive suite "
        "encompasses three specialized conference manuscripts, complete empirical datasets, and a formal research methodology:"
    )

    papers = [
        ("Journal of Open Source Software (JOSS)",
         "Focuses on URU's decoupled deduplication and compression architecture, modular library design (`libzur-minimal`), "
         "and open-source reproducibility across high-performance computing workloads."),
        ("USENIX FAST '27 (Conference on File and Storage Technologies)",
         "Presents Semantic Storage Triage (`uru sweep`) for developer workspaces, reclaiming 80.3%–84.9% of transient disk "
         "bloat across Rust, Node.js, and Python repositories with nanosecond mtime preservation and zero subsequent recompilations."),
        ("IEEE DCC '27 (Data Compression Conference)",
         "Analyzes multi-modal entropy reduction, bitshuffle tensor transformations, and the Pareto-optimal trade-offs "
         "established across real deep learning weight checkpoints and the DungBeetle26 corpus.")
    ]
    for title, desc in papers:
        p = doc.add_paragraph()
        p.paragraph_format.left_indent = Inches(0.2)
        p.paragraph_format.space_after = Pt(4)
        r_b = p.add_run("■ ")
        r_b.bold = True
        r_b.font.color.rgb = RGBColor(16, 128, 64)
        r_t = p.add_run(f"{title}: ")
        r_t.bold = True
        p.add_run(desc)

    doc.add_heading("21.1 Formal Research Methodology (RESEARCH_METHODOLOGY.docx)", level=2)
    doc.add_paragraph(
        "The complete experimental protocol is codified in `Academic Research/Methodology/RESEARCH_METHODOLOGY.docx`, "
        "enforcing strict scientific controls:\n"
        "• Dedicated Test Workstation: Lenovo ThinkPad T480 (Intel Core i5-8350U @ 1.70 GHz, 4 physical cores / 8 hardware threads, 24 GB DDR4 RAM, SanDisk SD9TN8W512G1001 512 GB SATA III M.2 SSD, Windows 11 Pro host, WSL2 Debian 13 guest).\n"
        "• Core Affinity Pinning: All benchmark processes are bound to an isolated physical core via `taskset -c 2` to eliminate OS thread-migration jitter.\n"
        "• I/O Isolation: Algorithmic benchmarks execute on memory-backed RAM disk `tmpfs` (/dev/shm) to isolate algorithmic efficiency from physical disk controller noise.\n"
        "• Statistical Rigor: Run 0 warmup discarded followed by N=5 timed iterations reporting Median ± IQR alongside independent SHA-256 ground truth verification.\n"
        "• Turnkey Container Reproduction: Provided `Dockerfile.reproduce` builds an isolated environment running the entire test battery."
    )

    # -------------------------------------------------------------
    # CHAPTER 22
    # -------------------------------------------------------------
    doc.add_heading("Chapter 22: Unified Release Engineering & Distribution Topology", level=1)
    doc.add_paragraph(
        "To guarantee operational clarity and prevent binary fragmentation across build pipelines, all release artifacts "
        "are consolidated strictly into a single distribution target directory (`dist/`). This single-source-of-truth "
        "contains 22 production-grade packages spanning all major operating systems and CPU architectures:"
    )

    doc.add_paragraph(
        "• Windows (x86_64 & ARM64): Inno Setup native installers (`UruSetup-*.exe`), self-contained GUI zip packages, and standalone CLI zip archives.\n"
        "• Linux (x86_64 & ARM64): Portable AppImages, Debian `.deb` packages, Red Hat `.rpm` packages, Arch Linux `.pkg.tar.zst` packages, and standalone tarballs.\n"
        "• macOS (Apple Silicon & Intel): Universal GUI application bundles and standalone CLI tarball distributions.\n"
        "• Integrity & Cleanliness Gatekeepers: Every release candidate is validated by `verify_distribution_freshness.py` "
        "(checking PE/ELF headers, timestamps, and SHA-256 sums) and `verify_public_cleanliness.py` (preventing confidential leakages)."
    )

    # Save document
    print(f"[*] Saving updated master document to: {DOC_PATH}...")
    doc.save(str(DOC_PATH))
    print(f"[✓] THE_URU_BIBLE.docx successfully updated ({DOC_PATH.stat().st_size // 1024} KB)")

if __name__ == "__main__":
    main()

