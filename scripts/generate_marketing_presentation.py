#!/usr/bin/env python3
"""
URU Executive Marketing Presentation Generator
==============================================
Creates docs/URU_Executive_Showcase.pptx:
A comprehensive, 16:9 widescreen, executive-grade presentation detailing
all dimensions of the URU storage ecosystem (URU, ZUR, DungBeetle26).
"""

import sys
from pathlib import Path
from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.dml.color import RGBColor
from pptx.enum.text import PP_ALIGN, MSO_ANCHOR
from pptx.enum.shapes import MSO_SHAPE

OUTPUT_PATH = Path("docs/URU_Executive_Showcase.pptx")

# Executive Palette
COLOR_BG_DARK = RGBColor(15, 23, 42)       # Slate 900
COLOR_CARD_DARK = RGBColor(30, 41, 59)     # Slate 800
COLOR_CARD_BORDER = RGBColor(51, 65, 85)   # Slate 700
COLOR_ACCENT_BLUE = RGBColor(14, 165, 233) # Sky 500
COLOR_ACCENT_GREEN = RGBColor(16, 185, 129)# Emerald 500
COLOR_ACCENT_AMBER = RGBColor(245, 158, 11)# Amber 500
COLOR_ACCENT_RED = RGBColor(239, 68, 68)   # Red 500
COLOR_TEXT_WHITE = RGBColor(255, 255, 255)
COLOR_TEXT_MUTED = RGBColor(148, 163, 184) # Slate 400
COLOR_TEXT_BODY = RGBColor(226, 232, 240)  # Slate 200

def create_slide_with_dark_bg(prs):
    slide = prs.slides.add_slide(prs.slide_layouts[6]) # blank layout
    bg = slide.shapes.add_shape(MSO_SHAPE.RECTANGLE, 0, 0, prs.slide_width, prs.slide_height)
    bg.fill.solid()
    bg.fill.fore_color.rgb = COLOR_BG_DARK
    bg.line.fill.background()
    return slide

def add_header(slide, title_text, category_tag="URU ARCHITECTURE"):
    # Category tag
    tag_box = slide.shapes.add_textbox(Inches(0.8), Inches(0.5), Inches(11.5), Inches(0.4))
    tf_tag = tag_box.text_frame
    tf_tag.word_wrap = True
    p_tag = tf_tag.paragraphs[0]
    p_tag.text = category_tag.upper()
    p_tag.font.name = "Segoe UI"
    p_tag.font.size = Pt(10)
    p_tag.font.bold = True
    p_tag.font.color.rgb = COLOR_ACCENT_BLUE

    # Title
    title_box = slide.shapes.add_textbox(Inches(0.8), Inches(0.8), Inches(11.5), Inches(0.8))
    tf_title = title_box.text_frame
    tf_title.word_wrap = True
    p_title = tf_title.paragraphs[0]
    p_title.text = title_text
    p_title.font.name = "Segoe UI"
    p_title.font.size = Pt(22)
    p_title.font.bold = True
    p_title.font.color.rgb = COLOR_TEXT_WHITE

def add_card(slide, left, top, width, height, title="", body="", border_color=COLOR_CARD_BORDER, bg_color=COLOR_CARD_DARK):
    shape = slide.shapes.add_shape(MSO_SHAPE.ROUNDED_RECTANGLE, left, top, width, height)
    shape.fill.solid()
    shape.fill.fore_color.rgb = bg_color
    shape.line.color.rgb = border_color
    shape.line.width = Pt(1.2)
    
    tf = shape.text_frame
    tf.word_wrap = True
    tf.vertical_anchor = MSO_ANCHOR.TOP
    tf.margin_top = Inches(0.2)
    tf.margin_bottom = Inches(0.2)
    tf.margin_left = Inches(0.25)
    tf.margin_right = Inches(0.25)

    if title:
        p_title = tf.paragraphs[0]
        p_title.text = title
        p_title.font.name = "Segoe UI"
        p_title.font.size = Pt(14)
        p_title.font.bold = True
        p_title.font.color.rgb = COLOR_TEXT_WHITE
        p_title.space_after = Pt(8)

    if body:
        p_body = tf.add_paragraph() if title else tf.paragraphs[0]
        p_body.text = body
        p_body.font.name = "Segoe UI"
        p_body.font.size = Pt(10.5)
        p_body.font.color.rgb = COLOR_TEXT_BODY
        p_body.line_spacing = 1.2

    return shape

def add_stat_box(slide, left, top, width, height, number_str, label_str, subtext=""):
    shape = slide.shapes.add_shape(MSO_SHAPE.ROUNDED_RECTANGLE, left, top, width, height)
    shape.fill.solid()
    shape.fill.fore_color.rgb = COLOR_CARD_DARK
    shape.line.color.rgb = COLOR_ACCENT_BLUE
    shape.line.width = Pt(1.5)

    tf = shape.text_frame
    tf.word_wrap = True
    tf.vertical_anchor = MSO_ANCHOR.MIDDLE
    
    p_num = tf.paragraphs[0]
    p_num.alignment = PP_ALIGN.CENTER
    p_num.text = number_str
    p_num.font.name = "Segoe UI"
    p_num.font.size = Pt(28)
    p_num.font.bold = True
    p_num.font.color.rgb = COLOR_ACCENT_GREEN

    p_lbl = tf.add_paragraph()
    p_lbl.alignment = PP_ALIGN.CENTER
    p_lbl.text = label_str
    p_lbl.font.name = "Segoe UI"
    p_lbl.font.size = Pt(10.5)
    p_lbl.font.bold = True
    p_lbl.font.color.rgb = COLOR_TEXT_WHITE

    if subtext:
        p_sub = tf.add_paragraph()
        p_sub.alignment = PP_ALIGN.CENTER
        p_sub.text = subtext
        p_sub.font.name = "Segoe UI"
        p_sub.font.size = Pt(8.5)
        p_sub.font.color.rgb = COLOR_TEXT_MUTED

def build_presentation():
    print(f"[*] Initializing Presentation at {OUTPUT_PATH}...")
    prs = Presentation()
    prs.slide_width = Inches(13.333)
    prs.slide_height = Inches(7.5)

    # -------------------------------------------------------------
    # SLIDE 1: Title & Executive Vision
    # -------------------------------------------------------------
    s1 = create_slide_with_dark_bg(prs)
    
    # Tag
    tag_b = s1.shapes.add_textbox(Inches(1.2), Inches(1.8), Inches(10.5), Inches(0.4))
    p_tag = tag_b.text_frame.paragraphs[0]
    p_tag.text = "THE NEXT-GENERATION ENTERPRISE ARCHIVING PARADIGM  •  ZUR-URU.COM"
    p_tag.font.name = "Segoe UI"
    p_tag.font.size = Pt(13)
    p_tag.font.bold = True
    p_tag.font.color.rgb = COLOR_ACCENT_BLUE

    # Main Title
    title_b = s1.shapes.add_textbox(Inches(1.2), Inches(2.3), Inches(11.0), Inches(1.5))
    p_main = title_b.text_frame.paragraphs[0]
    p_main.text = "URU"
    p_main.font.name = "Segoe UI"
    p_main.font.size = Pt(56)
    p_main.font.bold = True
    p_main.font.color.rgb = COLOR_TEXT_WHITE

    sub_b = s1.shapes.add_textbox(Inches(1.2), Inches(3.6), Inches(11.0), Inches(1.2))
    p_sub = sub_b.text_frame.paragraphs[0]
    p_sub.text = "Universal Systems Archiver  •  Content-Addressed Container  •  Empirical Corpus"
    p_sub.font.name = "Segoe UI"
    p_sub.font.size = Pt(18)
    p_sub.font.color.rgb = COLOR_TEXT_BODY

    p_body = sub_b.text_frame.add_paragraph()
    p_body.text = "High-Throughput Solid-State Archiving | Driverless Virtual Filesystem | Post-Quantum ML-KEM | In-Band RS Self-Healing"
    p_body.font.name = "Segoe UI"
    p_body.font.size = Pt(12)
    p_body.font.color.rgb = COLOR_TEXT_MUTED
    p_body.space_before = Pt(8)

    # Metadata Card at bottom
    add_card(
        s1,
        Inches(1.2), Inches(5.4), Inches(10.9), Inches(1.2),
        title="",
        body="Executive Presentation Standard: v0.4.5beta  •  Date: November 2026\n"
             "Lead Architect: Saleesh (ORCID: 0009-0009-5026-0306)  •  Official Web Domain: zur-uru.com\n"
             "Governing Architecture: Open Container Standard (Apache-2.0), Safe Rust Engine (GPL-3.0), Enterprise Desktop Suite",
        border_color=COLOR_ACCENT_BLUE
    )

    # -------------------------------------------------------------
    # SLIDE 2: The Monolithic Legacy Problem
    # -------------------------------------------------------------
    s2 = create_slide_with_dark_bg(prs)
    add_header(s2, "The Industry Problem: Why 1990s Archivers Fail Modern Workloads", "INDUSTRY CHALLENGES")

    add_card(
        s2,
        Inches(0.8), Inches(1.8), Inches(3.6), Inches(4.8),
        title="1. Solid Stream Coupling",
        body="Traditional solid archives (.7z, .tar.zst) concatenate all inputs into a single compression stream.\n\n"
             "• Seeking a single 4 KiB file inside a 50 GB archive requires decompressing all preceding gigabytes.\n"
             "• Random-access seek amplification exceeds 10,000x.\n"
             "• Transparent virtual filesystem mounting is mathematically impossible without multi-GB RAM bloat.",
        border_color=COLOR_ACCENT_RED
    )

    add_card(
        s2,
        Inches(4.8), Inches(1.8), Inches(3.6), Inches(4.8),
        title="2. Catastrophic Flash Wear",
        body="Legacy archivers rely on multi-gigabyte temporary spooling directories during extraction tasks.\n\n"
             "• 7-Zip selective extraction hits Write Amplification Factor (WAF) of 37,615.2x.\n"
             "• Modern QLC NAND flash has low write endurance (< 1,000 P/E cycles).\n"
             "• Severe flash write amplification destroys SSD health and burns through enterprise drive warranties.",
        border_color=COLOR_ACCENT_RED
    )

    add_card(
        s2,
        Inches(8.8), Inches(1.8), Inches(3.7), Inches(4.8),
        title="3. Silent Bit-Rot Decay",
        body="Cold backups and unpowered media suffer physical charge leakage and quantum decay.\n\n"
             "• Standard formats (ZIP, 7-Zip, RAR) rely on passive CRC32/SHA checksums.\n"
             "• Detection occurs only at extraction time, leaving users with fatal CRC errors.\n"
             "• Zero native self-healing capability without cumbersome external sidecar parity files.",
        border_color=COLOR_ACCENT_RED
    )

    # -------------------------------------------------------------
    # SLIDE 3: The URU Triad
    # -------------------------------------------------------------
    s3 = create_slide_with_dark_bg(prs)
    add_header(s3, "The URU Architecture: Three Unified Pillars", "ECOSYSTEM FOUNDATION")

    add_card(
        s3,
        Inches(0.8), Inches(1.8), Inches(3.6), Inches(5.0),
        title="Pillar 1: URU Utility",
        body="The High-Performance Archiving Engine & Desktop Cockpit.\n\n"
             "• 14 modular Safe-Rust crates with zero memory safety CVE exposure.\n"
             "• Multi-threaded chunking (FastCDC/VectorCDC) and parallel Zstd/LZMA2.\n"
             "• Driverless Virtual Filesystem (Cloud Files API & FUSE3).\n"
             "• Native Desktop GUIs: Windows 11 Fluent WPF, Linux Slint, macOS Cocoa.\n"
             "• Integrated CruftScanner & Semantic Storage Triage.",
        border_color=COLOR_ACCENT_BLUE
    )

    add_card(
        s3,
        Inches(4.8), Inches(1.8), Inches(3.6), Inches(5.0),
        title="Pillar 2: ZUR Container",
        body="The Content-Addressed Container Standard (.zur).\n\n"
             "• 64-byte aligned header + self-describing ZRF1 frames + 128-byte footer.\n"
             "• Decoupled two-tier layout: 64 KiB chunks inside 4 MiB Macro-Blocks.\n"
             "• Post-Quantum lattice security: NIST FIPS 203 ML-KEM-1024.\n"
             "• Autonomous in-band Cauchy Reed-Solomon RS16 self-healing.\n"
             "• Standalone zero-allocation C99 reader (libzur-minimal).",
        border_color=COLOR_ACCENT_GREEN
    )

    add_card(
        s3,
        Inches(8.8), Inches(1.8), Inches(3.7), Inches(5.0),
        title="Pillar 3: DungBeetle26",
        body="The Real-World Empirical Benchmark Corpus.\n\n"
             "• 20.1 GB non-synthetic multi-modal dataset replacing 1990s legacy corpuses.\n"
             "• Tier 1 Basic (982.9 MB) & Tier 2 Standard (8.86 GB) topologies.\n"
             "• Covers 4K gaming textures, GIS rasters, SQLite DBs, genomics, and LLVM binaries.\n"
             "• Published exclusively as standard ZIP (.zip) archives.\n"
             "• Standardized academic reproducibility harness.",
        border_color=COLOR_ACCENT_AMBER
    )

    # -------------------------------------------------------------
    # SLIDE 4: Decoupled Two-Tier Merkle Topology
    # -------------------------------------------------------------
    s4 = create_slide_with_dark_bg(prs)
    add_header(s4, "Innovation: Decoupling Deduplication from Compression", "CONTAINER ENGINEERING")

    add_card(
        s4,
        Inches(0.8), Inches(1.8), Inches(6.0), Inches(5.0),
        title="Two-Tier Architectural Layout",
        body="ZUR breaks the historical trade-off between solid compression density and instantaneous random access:\n\n"
             "1. FastCDC Chunking (16 KiB - 1 MiB, Target 64 KiB):\n"
             "   Normalized Gear-hash SIMD vectorization partitions incoming streams into fine-grained chunks.\n\n"
             "2. BLAKE3 Cryptographic Deduplication:\n"
             "   Identical chunks across different files, folders, or archives are stored exactly once globally.\n\n"
             "3. 4 MiB Macro-Block Aggregation:\n"
             "   Unique deduplicated chunks are packed into 4 MiB blocks and compressed with multi-threaded Zstd/LZMA2.\n\n"
             "★ Result: Achieves solid-archive compression ratios while bounding single-file random seek latency to at most one 4 MiB block!",
        border_color=COLOR_ACCENT_BLUE
    )

    add_stat_box(s4, Inches(7.2), Inches(1.8), Inches(5.3), Inches(1.4), "O(1)", "Random File Access Complexity", "Instantaneous sub-15ms hydration")
    add_stat_box(s4, Inches(7.2), Inches(3.5), Inches(5.3), Inches(1.4), "115x", "Faster Random Seek vs 7-Zip", "Decompresses only targeted 4 MiB macro-blocks")
    add_stat_box(s4, Inches(7.2), Inches(5.2), Inches(5.3), Inches(1.6), "261x", "Faster Incremental Archive Update", "In-place payload append without solid re-compression")

    # -------------------------------------------------------------
    # SLIDE 5: Flash Media Life & WAF = 1.0
    # -------------------------------------------------------------
    s5 = create_slide_with_dark_bg(prs)
    add_header(s5, "Flash Media Endurance: Eliminating Write Amplification", "HARDWARE PRESERVATION")

    add_card(
        s5,
        Inches(0.8), Inches(1.8), Inches(5.6), Inches(5.0),
        title="Write Amplification Factor (WAF) Breakthrough",
        body="Storage media degradation occurs primarily during extraction and partial archive mutations.\n\n"
             "• 7-Zip Legacy Spooling:\n"
             "  To extract a 1 MB file from a 37.6 GB solid archive, 7-Zip decompresses and writes 37.6 GB to temp disk. "
             "This results in a catastrophic WAF = 37,615.2x, degrading flash NAND cells.\n\n"
             "• URU Single-Pass Non-Spooling I/O:\n"
             "  URU extracts bytes directly from the container stream into the target destination buffer with ZERO intermediate spooling.\n\n"
             "• ZurFlightPlan (Frame 0x0E):\n"
             "  A pre-execution Directed Acyclic Graph (DAG) pre-computes exact chunk alignments, memory ceilings, and parity offsets before writing.",
        border_color=COLOR_ACCENT_GREEN
    )

    add_stat_box(s5, Inches(6.8), Inches(1.8), Inches(5.7), Inches(2.3), "WAF = 1.00", "Zero-Spooling Direct Extraction", "Eliminates temp disk I/O; preserves SSD lifespan")
    add_stat_box(s5, Inches(6.8), Inches(4.5), Inches(5.7), Inches(2.3), "37,615x", "Reduction in Flash Wear vs 7-Zip", "Extends enterprise SSD & SD card operational life by years")

    # -------------------------------------------------------------
    # SLIDE 6: Autonomous Reed-Solomon Self-Healing
    # -------------------------------------------------------------
    s6 = create_slide_with_dark_bg(prs)
    add_header(s6, "Silent Bit-Rot Resilience: In-Band Self-Healing", "RELIABILITY & DATA INTEGRITY")

    add_card(
        s6,
        Inches(0.8), Inches(1.8), Inches(5.6), Inches(5.0),
        title="Proactive Storage Scrubbing ('uru scrub')",
        body="ZUR containers embed Cauchy Reed-Solomon RS16 erasure coding slices directly into the container stream (Frame 0x06).\n\n"
             "• In-Band Parity Slices:\n"
             "  No separate .par2 files or external sidecars required. The archive is 100% self-contained and self-repairing.\n\n"
             "• Automated Background Scrubbing:\n"
             "  The 'uru scrub' command periodically validates chunk hashes against the Merkle tree.\n\n"
             "• Autonomous Reconstruction:\n"
             "  Upon detecting flipped bits or corrupted sectors, Cauchy GF(2^8) matrix math mathematically solves for the missing bytes and patches the block in-band.\n\n"
             "• Desktop Telemetry HUD:\n"
             "  Real-time visual monitoring of container parity health, scrub progress, and repaired bitflips.",
        border_color=COLOR_ACCENT_BLUE
    )

    add_stat_box(s6, Inches(6.8), Inches(1.8), Inches(5.7), Inches(2.3), "100.0%", "Bit-Rot Recovery Success Rate", "Autonomous repair of corrupted Macro-Blocks")
    add_stat_box(s6, Inches(6.8), Inches(4.5), Inches(5.7), Inches(2.3), "0 Bytes", "External Parity Overhead Required", "All parity interleaved directly in container wire format")

    # -------------------------------------------------------------
    # SLIDE 7: Driverless Virtual Filesystem (Ghost Mount)
    # -------------------------------------------------------------
    s7 = create_slide_with_dark_bg(prs)
    add_header(s7, "Instant Ghost Mount: Driverless Filesystem Virtualization", "VIRTUAL FILESYSTEM")

    add_card(
        s7,
        Inches(0.8), Inches(1.8), Inches(3.6), Inches(5.0),
        title="Windows: Cloud Files API",
        body="Completely Serverless & Portless.\n\n"
             "• Built on native Windows cfapi.dll and cldflt.sys.\n"
             "• Requires zero driver installation and zero network daemons.\n"
             "• Projects archives into Windows Explorer in < 12 ms.\n"
             "• Shows native cloud dehydration and hydration status badges.\n"
             "• Reads trigger CF_CALLBACK_TYPE_FETCH_DATA for seamless streaming.",
        border_color=COLOR_ACCENT_GREEN
    )

    add_card(
        s7,
        Inches(4.8), Inches(1.8), Inches(3.6), Inches(5.0),
        title="Linux: Native FUSE3",
        body="Kernel-Level Virtual Projection.\n\n"
             "• Direct integration with Linux libfuse3 via uru-vfs.\n"
             "• Mounts gigabyte archives in < 6 ms.\n"
             "• Selective on-demand chunk hydration.\n"
             "• LRU block cache ensures bounded memory consumption.\n"
             "• Ideal for container build runners, CI/CD, and remote compute.",
        border_color=COLOR_ACCENT_BLUE
    )

    add_card(
        s7,
        Inches(8.8), Inches(1.8), Inches(3.7), Inches(5.0),
        title="macOS: macFUSE",
        body="Apple Silicon & Intel Optimized.\n\n"
             "• High-speed VFS bridge supporting macOS 12+.\n"
             "• Seamless Finder integration with quick preview.\n"
             "• Native posix_spawn and memory-mapped random reads.\n"
             "• Read throughput exceeding 280 MB/s on Apple M-series chips.\n"
             "• Instant unmount with zero cache leakage.",
        border_color=COLOR_ACCENT_AMBER
    )

    # -------------------------------------------------------------
    # SLIDE 8: Advanced Desktop Diagnostic Suite
    # -------------------------------------------------------------
    s8 = create_slide_with_dark_bg(prs)
    add_header(s8, "Visual Telemetry & Diagnostics: The Desktop Suite", "DESKTOP USER EXPERIENCE")

    add_card(
        s8,
        Inches(0.8), Inches(1.8), Inches(3.6), Inches(2.4),
        title="Forensic Stream Carver",
        body="Scans raw disks, memory dumps, or truncated streams. Reconstructs intact ZUR files from raw magic bytes even when index footers are missing.",
        border_color=COLOR_ACCENT_BLUE
    )

    add_card(
        s8,
        Inches(4.8), Inches(1.8), Inches(3.6), Inches(2.4),
        title="Shannon Entropy Heatmap",
        body="Renders interactive color-coded byte entropy maps across files and Macro-Blocks. Instantly visualizes plaintext vs compressed vs encrypted data.",
        border_color=COLOR_ACCENT_GREEN
    )

    add_card(
        s8,
        Inches(8.8), Inches(1.8), Inches(3.7), Inches(2.4),
        title="Semantic Archive Diff",
        body="Compares archive snapshots at chunk, metadata, and AST levels. Highlights byte additions, deletions, renames, and deduplication shifts.",
        border_color=COLOR_ACCENT_AMBER
    )

    add_card(
        s8,
        Inches(0.8), Inches(4.5), Inches(3.6), Inches(2.4),
        title="SpaceLens Visualizer",
        body="Proportional container footprint allocation visualizer. Identifies bloat sectors and executes non-destructive surgical trim & repack.",
        border_color=COLOR_ACCENT_BLUE
    )

    add_card(
        s8,
        Inches(4.8), Inches(4.5), Inches(3.6), Inches(2.4),
        title="PDK C-ABI Plugin Manager",
        body="Visual interface for loading dynamic shared library codecs (.so/.dll/.dylib) and transform filters with strict memory isolation.",
        border_color=COLOR_ACCENT_GREEN
    )

    add_card(
        s8,
        Inches(8.8), Inches(4.5), Inches(3.7), Inches(2.4),
        title="Flash Wear & Scrub HUD",
        body="Displays live Write Amplification Factor (WAF), SSD write endurance counters, and Cauchy Reed-Solomon parity coverage telemetry.",
        border_color=COLOR_ACCENT_AMBER
    )

    # -------------------------------------------------------------
    # SLIDE 9: Empirical Benchmark Dominance
    # -------------------------------------------------------------
    s9 = create_slide_with_dark_bg(prs)
    add_header(s9, "DungBeetle26 Benchmark Results: Proven Empirical Superiority", "EMPIRICAL PERFORMANCE")

    add_card(
        s9,
        Inches(0.8), Inches(1.8), Inches(11.7), Inches(5.0),
        title="DungBeetle26 Tier 1: Basic (982.9 MB) & Tier 2: Standard (8.86 GB)",
        body="Empirical benchmarks conducted on Lenovo ThinkPad T480 (Intel Core i5-8350U, 24 GB RAM, SATA M.2 SSD):\n\n"
             "• Compression Ratio:\n"
             "  - URU (Balanced): 4.88x (Tier 1) | 9.78x (Tier 2)  [★ Over 70% better than 7-Zip & WinRAR on Tier 1]\n"
             "  - URU (Ultra): 5.15x (Tier 1) | 10.23x (Tier 2)\n"
             "  - 7-Zip Solid LZMA2: 2.82x (Tier 1) | 7.94x (Tier 2)\n"
             "  - WinRAR Solid RAR5: 2.73x (Tier 1) | 7.53x (Tier 2)\n"
             "  - Standard ZIP: 1.96x (Tier 1) | 1.97x (Tier 2)\n\n"
             "• Random Seek Latency:\n"
             "  - URU locates files in 395.9 ms (Tier 1) and 421.5 ms (Tier 2), up to 93x faster than 7-Zip (39.5s on Tier 2).\n\n"
             "• Peak Memory Consumption:\n"
             "  - URU operates within 350 MB (Tier 1), whereas 7-Zip solid demands over 3,635 MB RAM.",
        border_color=COLOR_ACCENT_BLUE
    )

    # -------------------------------------------------------------
    # SLIDE 10: Enterprise Packaging & Licensing Matrix
    # -------------------------------------------------------------
    s10 = create_slide_with_dark_bg(prs)
    add_header(s10, "Enterprise Distribution & Decoupled Licensing Strategy", "COMMERCIAL STRATEGY")

    add_card(
        s10,
        Inches(0.8), Inches(1.8), Inches(5.6), Inches(5.0),
        title="Enterprise Packaging Matrix",
        body="Production-ready installers and packages across all platforms:\n\n"
             "• Windows 11 / 10:\n"
             "  - uru-setup-v0.4.0-beta.1.exe (InnoSetup with Shell Extensions)\n"
             "  - uru-v0.4.0-beta.1-x64.msi (Enterprise Active Directory / GPO)\n"
             "  - uru-sfx.exe (Authenticode-ready PE SFX stub with embedded icon)\n\n"
             "• Linux (x86_64 & ARM64):\n"
             "  - Debian/Ubuntu: uru_0.4.0~beta.1_amd64.deb / _arm64.deb\n"
             "  - Red Hat / Fedora: uru-0.4.0~beta.1-1.x86_64.rpm / .aarch64.rpm\n"
             "  - Universal: uru-gui-v0.4.0-beta.1-x86_64.AppImage\n\n"
             "• macOS:\n"
             "  - Homebrew: brew install saleesh4u/tap/uru\n"
             "  - Apple PKG & DMG universal packages.",
        border_color=COLOR_ACCENT_GREEN
    )

    add_card(
        s10,
        Inches(6.8), Inches(1.8), Inches(5.7), Inches(5.0),
        title="Decoupled 3-Tier Licensing",
        body="Balancing open standardization with commercial enterprise IP:\n\n"
             "1. Tier 1: Container Specification & C99 Reader (Apache-2.0)\n"
             "   - The .zur binary layout and libzur-minimal reader are unencumbered open standards.\n"
             "   - Any company or tool can read and write ZUR archives royalty-free.\n\n"
             "2. Tier 2: Archiving Engine & CLI (GPL-3.0)\n"
             "   - uru-core, uru-codec, uru-crypto, uru-vfs, and uru-cli.\n"
             "   - Open-source copyleft protection ensuring community enhancements remain open.\n\n"
             "3. Tier 3: Enterprise Desktop Suite (Proprietary / Commercial)\n"
             "   - Windows Fluent WPF application, Dual COM Shell Extensions, SpaceLens visualizer.\n"
             "   - Commercial OEM licensing, enterprise support, and patent cross-licensing.",
        border_color=COLOR_ACCENT_BLUE
    )

    # -------------------------------------------------------------
    # SLIDE 11: Summary & Roadmap
    # -------------------------------------------------------------
    s11 = create_slide_with_dark_bg(prs)
    add_header(s11, "The Future of Storage: URU Forward Vision", "ROADMAP")

    add_card(
        s11,
        Inches(0.8), Inches(1.8), Inches(3.6), Inches(4.8),
        title="Phase 1: Production (Now)",
        body="• v0.4.0-beta.1 Release Verified\n"
             "• ZUR Container Specification Draft 4\n"
             "• DungBeetle26 20.1 GB Corpus (.zip)\n"
             "• Cloud Files API Ghost Mount\n"
             "• ML-KEM-1024 Post-Quantum Security\n"
             "• In-Band RS Scrubbing Engine\n"
             "• Linux DEB & RPM Dual-Arch Packaging\n"
             "• Academic Publications Ready",
        border_color=COLOR_ACCENT_GREEN
    )

    add_card(
        s11,
        Inches(4.8), Inches(1.8), Inches(3.6), Inches(4.8),
        title="Phase 2: Acceleration (Q1 2027)",
        body="• GDeflate DirectStorage GPU Transcoding\n"
             "• AVX-512 VectorCDC Chunking Acceleration\n"
             "• Cross-Platform Avalonia UI v1.0\n"
             "• macOS Finder Sync Extension\n"
             "• Distributed Peer-to-Peer Swarm Framing\n"
             "• Native Cloud S3/Azure Blob Streaming VFS\n"
             "• Enterprise Active Directory Key Broker",
        border_color=COLOR_ACCENT_BLUE
    )

    add_card(
        s11,
        Inches(8.8), Inches(1.8), Inches(3.7), Inches(4.8),
        title="Phase 3: Standard (2027+)",
        body="• ISO / IETF International Archive Standard\n"
             "• Zero-Knowledge STARK Proof Packaging\n"
             "• Native Linux Kernel composefs/EROFS Driver\n"
             "• Hardware Acceleration ASIC / FPGA IP Core\n"
             "• Century-Scale Cold Preservation Enclaves\n"
             "• Global Cloud Archival Tier Replacement",
        border_color=COLOR_ACCENT_AMBER
    )

    print(f"[*] Saving presentation to {OUTPUT_PATH}...")
    prs.save(str(OUTPUT_PATH))
    print(f"[✓] Presentation successfully written ({OUTPUT_PATH.stat().st_size // 1024} KB)")

if __name__ == "__main__":
    build_presentation()
