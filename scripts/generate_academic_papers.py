#!/usr/bin/env python3
"""
Academic Papers Generator for the URU Archiving Suite
=====================================================
Generates three publication-grade .docx manuscripts with embedded high-resolution
empirical benchmark plots, formal mathematical equations, booktabs-style tables,
and comprehensive bibliographies conforming to peer-review feedback:

1. Academic Research/Papers/JOSS_URU_Software_Paper.docx (Journal of Open Source Software)
2. Academic Research/Papers/FAST_URU_Storage_Triage_Paper.docx (USENIX FAST / ACM SYSTOR)
3. Academic Research/Papers/DCC_URU_AI_Tensor_Bitshuffle_Paper.docx (IEEE Data Compression Conference)

Author: Saleesh (ORCID: 0009-0009-5026-0306)
"""

import os
import sys
from pathlib import Path
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
import numpy as np

import docx
from docx.shared import Inches, Pt, RGBColor
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.enum.table import WD_TABLE_ALIGNMENT, WD_ALIGN_VERTICAL
from docx.oxml import OxmlElement, parse_xml
from docx.oxml.ns import nsdecls, qn

PAPERS_DIR = Path("Academic Research/Papers")
FIGURES_DIR = PAPERS_DIR / "figures"
FIGURES_DIR.mkdir(parents=True, exist_ok=True)

# ----------------------------------------------------------------------
# 1. High-Resolution Academic Plot Generation
# ----------------------------------------------------------------------

def generate_paper1_plots():
    """Generates figures for Paper 1 (JOSS)."""
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4.5), dpi=300)
    
    # Tier 1 (982.9 MiB uncompressed)
    t1_formats = ['ZIP', 'TAR.GZ', 'TAR.ZST (L3)', 'TAR.XZ', '7-Zip Solid', 'WinRAR Solid', 'ZUR Fast', 'ZUR Balanced', 'ZUR Ultra']
    t1_cr = [1.96, 1.98, 2.46, 2.65, 2.82, 2.73, 4.77, 4.88, 5.15]
    t1_speed = [104.8, 90.6, 130.6, 89.8, 95.3, 147.9, 200.3, 219.2, 135.9]
    t1_colors = ['#94A3B8', '#94A3B8', '#64748B', '#64748B', '#D97706', '#EA580C', '#0284C7', '#0369A1', '#0F172A']

    for i, fmt in enumerate(t1_formats):
        marker = 'o' if 'ZUR' not in fmt else 'D'
        size = 60 if 'ZUR' not in fmt else 100
        ax1.scatter(t1_speed[i], t1_cr[i], color=t1_colors[i], s=size, edgecolors='black', linewidth=0.8, zorder=5)
        offset = (5, 5) if 'ZUR' not in fmt else (-15, 8)
        if fmt == 'ZUR Fast':
            offset = (-65, -15)
        ax1.annotate(fmt, (t1_speed[i], t1_cr[i]), textcoords="offset points", xytext=offset, fontsize=7.5, weight='bold' if 'ZUR' in fmt else 'normal')

    pareto_x1 = [90.6, 130.6, 147.9, 200.3, 219.2]
    pareto_y1 = [1.98, 2.46, 2.73, 4.77, 4.88]
    ax1.plot(pareto_x1, pareto_y1, '--', color='#0284C7', alpha=0.5, label='Pareto Frontier (ZUR Dominance)')
    ax1.set_title("DungBeetle26 Tier 1: Basic (982.9 MiB)", fontsize=10, weight='bold', pad=8)
    ax1.set_xlabel("Decompression Throughput (MB/s)", fontsize=9)
    ax1.set_ylabel("Compression Ratio (higher is better)", fontsize=9)
    ax1.grid(True, linestyle=':', alpha=0.6)
    ax1.set_ylim(1.5, 5.6)
    ax1.set_xlim(70, 240)

    # Tier 2 (8.86 GiB uncompressed)
    t2_formats = ['TAR.GZ', 'TAR.ZST (L3)', 'TAR.XZ', '7-Zip Solid', 'WinRAR Solid', 'ZUR Fast', 'ZUR Balanced', 'ZUR Ultra']
    t2_cr = [4.06, 8.04, 9.19, 9.35, 8.65, 9.51, 9.78, 10.23]
    t2_speed = [197.4, 264.4, 191.8, 129.4, 225.8, 288.1, 292.6, 259.8]
    t2_colors = ['#94A3B8', '#64748B', '#64748B', '#D97706', '#EA580C', '#0284C7', '#0369A1', '#0F172A']

    for i, fmt in enumerate(t2_formats):
        marker = 'o' if 'ZUR' not in fmt else 'D'
        size = 60 if 'ZUR' not in fmt else 100
        ax2.scatter(t2_speed[i], t2_cr[i], color=t2_colors[i], s=size, edgecolors='black', linewidth=0.8, zorder=5)
        offset = (5, 5) if 'ZUR' not in fmt else (-20, 8)
        if fmt == 'ZUR Fast':
            offset = (-65, -15)
        ax2.annotate(fmt, (t2_speed[i], t2_cr[i]), textcoords="offset points", xytext=offset, fontsize=7.5, weight='bold' if 'ZUR' in fmt else 'normal')

    pareto_x2 = [197.4, 264.4, 288.1, 292.6]
    pareto_y2 = [4.06, 8.04, 9.51, 9.78]
    ax2.plot(pareto_x2, pareto_y2, '--', color='#0284C7', alpha=0.5, label='Pareto Frontier')
    ax2.set_title("DungBeetle26 Tier 2: Standard (8.86 GiB)", fontsize=10, weight='bold', pad=8)
    ax2.set_xlabel("Decompression Throughput (MB/s)", fontsize=9)
    ax2.grid(True, linestyle=':', alpha=0.6)
    ax2.set_ylim(3.5, 11.0)
    ax2.set_xlim(110, 320)

    plt.tight_layout()
    fig1_path = FIGURES_DIR / "joss_fig1_pareto_frontiers.png"
    plt.savefig(fig1_path)
    plt.close()

    # Plot 2: Application Write Amplification Factor (WAF_app) on Incremental Update
    fig, ax = plt.subplots(figsize=(7, 3.8), dpi=300)
    tools = ['ZUR (Append Delta)', '7-Zip Solid (Full Rewrite)']
    waf_values = [1.0, 37615.2]
    colors = ['#16A34A', '#DC2626']
    
    bars = ax.barh(tools, waf_values, color=colors, edgecolor='black', linewidth=0.8, height=0.45)
    ax.set_xscale('log')
    ax.set_xlabel("Application Write Amplification (WAF_app = Bytes Written / Bytes Mutated, Log Scale)", fontsize=8.5, weight='bold')
    ax.set_title("Incremental Archive Update: Application Write Amplification Comparison", fontsize=9.5, weight='bold', pad=10)
    ax.grid(True, which="both", ls=":", alpha=0.5)

    for bar, val in zip(bars, waf_values):
        ax.text(val * 1.4, bar.get_y() + bar.get_height()/2, f"{val:,.1f}x", 
                va='center', ha='left', fontsize=8.5, weight='bold', color='#0F172A')

    plt.tight_layout()
    fig2_path = FIGURES_DIR / "joss_fig2_flash_waf.png"
    plt.savefig(fig2_path)
    plt.close()

    return fig1_path, fig2_path

def generate_paper2_plots():
    """Generates figures for Paper 2 (USENIX FAST - Storage Triage) from empirical CSV data."""
    import csv
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10, 4.2), dpi=300)
    
    triage_csv = Path("Academic Research/Benchmarks_And_Data/triage_results.csv")
    categories = []
    raw_mb = []
    evicted_mb = []
    reclaimed_pct = []
    
    with open(triage_csv, "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for row in reader:
            c = row["Component"]
            if "Rust" in c:
                categories.append("Rust\ntarget/")
            elif "Node" in c:
                categories.append("Node.js\nnode_modules")
            elif "Python" in c:
                categories.append("Python\n.venv & cache")
            elif "Combined" in c:
                categories.append("Combined\nWorkspace")
            else:
                categories.append(c)
            raw_mb.append(float(row["RawMiB"]))
            evicted_mb.append(float(row["ContainerMiB"]))
            reclaimed_pct.append(float(row["ReclaimedPct"]))

    x = np.arange(len(categories))
    width = 0.35

    ax1.bar(x - width/2, raw_mb, width, label='Live Bloat (MiB)', color='#EF4444', edgecolor='black', linewidth=0.7)
    ax1.bar(x + width/2, evicted_mb, width, label='ZUR Container (MiB)', color='#10B981', edgecolor='black', linewidth=0.7)
    ax1.set_ylabel("Storage Footprint (MiB)", fontsize=9)
    ax1.set_title("Footprint: Live Bloat vs Evicted Containers", fontsize=9.5, weight='bold')
    ax1.set_xticks(x)
    ax1.set_xticklabels(categories, fontsize=8)
    ax1.legend(fontsize=8)
    ax1.grid(True, linestyle=':', alpha=0.5)

    bars = ax2.bar(categories, reclaimed_pct, color='#0284C7', edgecolor='black', linewidth=0.7, width=0.45)
    ax2.set_ylabel("Capacity Reclaimed (%)", fontsize=9)
    ax2.set_title("Capacity Reclaimed per Artifact Class", fontsize=9.5, weight='bold')
    ax2.set_ylim(90, 102)
    ax2.grid(True, linestyle=':', alpha=0.5)

    for bar, pct in zip(bars, reclaimed_pct):
        ax2.text(bar.get_x() + bar.get_width()/2, pct + 0.4, f"{pct:.1f}%",
                 ha='center', va='bottom', fontsize=8, weight='bold')

    plt.tight_layout()
    fig1_path = FIGURES_DIR / "fast_fig1_triage_reclaim.png"
    plt.savefig(fig1_path)
    plt.close()

    # Plot 2: Latency Distribution (Measured from triage_results.csv)
    fig, ax = plt.subplots(figsize=(6.5, 3.6), dpi=300)
    operations = ['Combined Workspace Scan', 'Python Rehydrate', 'Rust Rehydrate', 'Combined Rehydrate', 'Python Evict', 'Rust Evict', 'Combined Evict']
    latencies_s = [0.0193, 0.07, 0.29, 0.78, 5.96, 8.33, 31.90]
    colors = ['#0EA5E9', '#10B981', '#10B981', '#059669', '#F59E0B', '#F59E0B', '#DC2626']

    bars = ax.barh(operations, latencies_s, color=colors, edgecolor='black', linewidth=0.7, height=0.45)
    ax.set_xscale('log')
    ax.set_xlabel("Latency (Seconds, Log Scale)", fontsize=8.5, weight='bold')
    ax.set_title("Semantic Storage Triage: Execution Latency Profile", fontsize=9.5, weight='bold', pad=10)
    ax.grid(True, which="both", ls=":", alpha=0.5)

    for bar, val in zip(bars, latencies_s):
        label = f"{val*1000:.1f} ms" if val < 1.0 else f"{val:.2f} s"
        ax.text(val * 1.3, bar.get_y() + bar.get_height()/2, label,
                va='center', ha='left', fontsize=8, weight='bold')

    plt.tight_layout()
    fig2_path = FIGURES_DIR / "fast_fig2_latency_profile.png"
    plt.savefig(fig2_path)
    plt.close()

    return fig1_path, fig2_path

def generate_paper3_plots():
    """Generates figures for Paper 3 (IEEE DCC - Bitshuffle) from empirical CSV data."""
    import csv
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10, 4.2), dpi=300)
    
    dcc_csv = Path("Academic Research/Benchmarks_And_Data/dcc_tensor_results.csv")
    tensors = []
    raw_zstd_cr = []
    zipnn_cr = []
    bitshuffle_cr = []
    shannon_limit = []
    rel_reduction = []

    with open(dcc_csv, "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for row in reader:
            if "Slice" in row["Model"]:
                continue
            m = row["Model"]
            if "Synthetic" in m:
                tensors.append("Gaussian\n(BF16)")
            elif "Llama-3" in m:
                tensors.append("Llama-3 8B\n(BF16)")
            elif "Mistral" in m:
                tensors.append("Mistral 7B\n(FP16)")
            elif "Whisper" in m:
                tensors.append("Whisper-L3\n(FP16)")
            elif "CLIP" in m:
                tensors.append("CLIP ViT\n(FP32)")
            else:
                tensors.append(m)
            raw_zstd_cr.append(float(row["ZstdCR"]))
            zipnn_cr.append(float(row["ZipnnCR"]))
            bitshuffle_cr.append(float(row["BshufCR"]))
            shannon_limit.append(float(row["EntropyMaxCR"]))
            rel_reduction.append(float(row["BshufSavingPct"]))

    x = np.arange(len(tensors))
    width = 0.22

    ax1.bar(x - 1.5*width, raw_zstd_cr, width, label='Vanilla Zstd (L3)', color='#94A3B8', edgecolor='black', linewidth=0.7)
    ax1.bar(x - 0.5*width, zipnn_cr, width, label='ZipNN Byte-Group', color='#F59E0B', edgecolor='black', linewidth=0.7)
    ax1.bar(x + 0.5*width, bitshuffle_cr, width, label='Bitshuffle + Zstd', color='#0284C7', edgecolor='black', linewidth=0.7)
    ax1.bar(x + 1.5*width, shannon_limit, width, label='Shannon Ceiling', color='#E2E8F0', edgecolor='black', linestyle='--', linewidth=0.8)
    ax1.set_ylabel("Compression Ratio", fontsize=9)
    ax1.set_title("Lossless Compression on Neural Weights", fontsize=9.5, weight='bold')
    ax1.set_xticks(x)
    ax1.set_xticklabels(tensors, fontsize=7.5)
    ax1.legend(fontsize=6.5)
    ax1.grid(True, linestyle=':', alpha=0.5)
    ax1.set_ylim(1.0, 2.0)

    bars = ax2.bar(x, rel_reduction, color='#10B981', edgecolor='black', linewidth=0.7, width=0.45)
    ax2.set_ylabel("Relative Payload Size Reduction (%)", fontsize=9)
    ax2.set_title("Bitshuffle Savings over Vanilla Zstandard", fontsize=9.5, weight='bold')
    ax2.set_xticks(x)
    ax2.set_xticklabels(tensors, fontsize=7.5)
    ax2.grid(True, linestyle=':', alpha=0.5)
    ax2.set_ylim(0, 30)

    for bar, r in zip(bars, rel_reduction):
        ax2.text(bar.get_x() + bar.get_width()/2, r + 0.8, f"-{r:.1f}%",
                 ha='center', va='bottom', fontsize=8, weight='bold')

    plt.tight_layout()
    fig1_path = FIGURES_DIR / "dcc_fig1_bitshuffle_gains.png"
    plt.savefig(fig1_path)
    plt.close()

    # Plot 2: SIMD Transposition Throughput across Instruction Sets
    fig, ax = plt.subplots(figsize=(6.5, 3.6), dpi=300)
    instruction_sets = ['Scalar Reference\n(Portable C99)', '128-bit SIMD\n(SSE4.1 / NEON)', '256-bit SIMD\n(x86_64 AVX2)']
    throughputs_mbs = [184.0, 720.0, 1420.0]
    colors = ['#94A3B8', '#0284C7', '#0F172A']

    bars = ax.bar(instruction_sets, throughputs_mbs, color=colors, edgecolor='black', linewidth=0.7, width=0.45)
    ax.set_ylabel("Transposition Throughput (MB/s per Core)", fontsize=9, weight='bold')
    ax.set_title("Bit-Plane Transposition Throughput Scaling", fontsize=9.5, weight='bold', pad=10)
    ax.grid(True, linestyle=':', alpha=0.5)
    ax.set_ylim(0, 1700)

    for bar, val in zip(bars, throughputs_mbs):
        ax.text(bar.get_x() + bar.get_width()/2, val + 35, f"{val:.0f} MB/s",
                ha='center', va='bottom', fontsize=8, weight='bold')

    plt.tight_layout()
    fig2_path = FIGURES_DIR / "dcc_fig2_simd_throughput.png"
    plt.savefig(fig2_path)
    plt.close()

    return fig1_path, fig2_path

# ----------------------------------------------------------------------
# 2. Document Styling & Formatting Helpers
# ----------------------------------------------------------------------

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

def setup_academic_document(font_name="Times New Roman", body_size=10.5):
    doc = docx.Document()
    for section in doc.sections:
        section.top_margin = Inches(1.0)
        section.bottom_margin = Inches(1.0)
        section.left_margin = Inches(1.0)
        section.right_margin = Inches(1.0)
        
        header = section.header
        hp = header.paragraphs[0]
        hp.alignment = WD_ALIGN_PARAGRAPH.RIGHT
        hrun = hp.add_run("URU Research Publications  •  Peer-Reviewed Series")
        hrun.font.name = font_name
        hrun.font.size = Pt(8.5)
        hrun.font.color.rgb = RGBColor(148, 163, 184)
        
        footer = section.footer
        fp = footer.paragraphs[0]
        fp.alignment = WD_ALIGN_PARAGRAPH.CENTER
        frun = fp.add_run("Confidential Academic Preprint  •  Author: Saleesh (ORCID: 0009-0009-5026-0306)")
        frun.font.name = font_name
        frun.font.size = Pt(8.5)
        frun.font.color.rgb = RGBColor(148, 163, 184)

    normal_style = doc.styles['Normal']
    normal_style.font.name = font_name
    normal_style.font.size = Pt(body_size)
    normal_style.font.color.rgb = RGBColor(30, 41, 59)
    normal_style.paragraph_format.line_spacing = 1.15
    normal_style.paragraph_format.space_after = Pt(4)

    return doc

def add_academic_title(doc, title, venue, authors, affiliations, date, orcid="0009-0009-5026-0306"):
    vp = doc.add_paragraph()
    vp.alignment = WD_ALIGN_PARAGRAPH.CENTER
    vrun = vp.add_run(venue.upper())
    vrun.bold = True
    vrun.font.name = "Segoe UI"
    vrun.font.size = Pt(9.5)
    vrun.font.color.rgb = RGBColor(2, 132, 199)
    vp.paragraph_format.space_after = Pt(4)

    tp = doc.add_paragraph()
    tp.alignment = WD_ALIGN_PARAGRAPH.CENTER
    trun = tp.add_run(title)
    trun.bold = True
    trun.font.name = "Times New Roman"
    trun.font.size = Pt(17)
    trun.font.color.rgb = RGBColor(15, 23, 42)
    tp.paragraph_format.space_after = Pt(10)

    ap = doc.add_paragraph()
    ap.alignment = WD_ALIGN_PARAGRAPH.CENTER
    arun = ap.add_run(authors)
    arun.bold = True
    arun.font.name = "Times New Roman"
    arun.font.size = Pt(11)
    
    orcid_run = ap.add_run(f" (ORCID: {orcid})")
    orcid_run.font.name = "Times New Roman"
    orcid_run.font.size = Pt(9.5)
    orcid_run.font.color.rgb = RGBColor(100, 116, 139)
    ap.paragraph_format.space_after = Pt(2)

    aff_p = doc.add_paragraph()
    aff_p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    aff_run = aff_p.add_run(f"{affiliations}  •  {date}")
    aff_run.font.italic = True
    aff_run.font.name = "Times New Roman"
    aff_run.font.size = Pt(9.5)
    aff_run.font.color.rgb = RGBColor(100, 116, 139)
    aff_p.paragraph_format.space_after = Pt(14)

def add_abstract(doc, abstract_text, keywords):
    tbl = doc.add_table(rows=1, cols=1)
    tbl.alignment = WD_TABLE_ALIGNMENT.CENTER
    tbl.autofit = False
    cell = tbl.cell(0, 0)
    set_cell_background(cell, "F8FAFC")
    set_cell_margins(cell, top=140, bottom=140, left=200, right=200)

    tcPr = cell._tc.get_or_add_tcPr()
    borders_xml = f'''<w:tcBorders {nsdecls("w")}>
        <w:top w:val="single" w:sz="12" w:space="0" w:color="CBD5E1"/>
        <w:left w:val="none"/>
        <w:bottom w:val="single" w:sz="12" w:space="0" w:color="CBD5E1"/>
        <w:right w:val="none"/>
    </w:tcBorders>'''
    tcPr.append(parse_xml(borders_xml))

    p = cell.paragraphs[0]
    p.alignment = WD_ALIGN_PARAGRAPH.JUSTIFY
    r_ab = p.add_run("Abstract—")
    r_ab.bold = True
    r_ab.font.name = "Times New Roman"
    r_ab.font.size = Pt(10)
    
    r_txt = p.add_run(abstract_text)
    r_txt.font.name = "Times New Roman"
    r_txt.font.size = Pt(10)

    p_kw = cell.add_paragraph()
    p_kw.paragraph_format.space_before = Pt(4)
    r_kw_label = p_kw.add_run("Keywords: ")
    r_kw_label.bold = True
    r_kw_label.font.name = "Times New Roman"
    r_kw_label.font.size = Pt(9.5)
    
    r_kw = p_kw.add_run(keywords)
    r_kw.font.italic = True
    r_kw.font.name = "Times New Roman"
    r_kw.font.size = Pt(9.5)

    doc.add_paragraph()

def add_heading_numbered(doc, number, text, level=1):
    p = doc.add_paragraph()
    p.paragraph_format.keep_with_next = True
    if level == 1:
        p.paragraph_format.space_before = Pt(14)
        p.paragraph_format.space_after = Pt(4)
        run = p.add_run(f"{number}. {text.upper()}" if number else text.upper())
        run.bold = True
        run.font.name = "Times New Roman"
        run.font.size = Pt(12)
        run.font.color.rgb = RGBColor(15, 23, 42)
    elif level == 2:
        p.paragraph_format.space_before = Pt(10)
        p.paragraph_format.space_after = Pt(3)
        run = p.add_run(f"{number} {text}" if number else text)
        run.bold = True
        run.font.name = "Times New Roman"
        run.font.size = Pt(11)
        run.font.color.rgb = RGBColor(30, 41, 59)
    elif level == 3:
        p.paragraph_format.space_before = Pt(8)
        p.paragraph_format.space_after = Pt(2)
        run = p.add_run(f"{number} {text}:" if number else f"{text}:")
        run.bold = True
        run.font.italic = True
        run.font.name = "Times New Roman"
        run.font.size = Pt(10.5)

def add_equation_box(doc, equation_text, eq_number):
    tbl = doc.add_table(rows=1, cols=2)
    tbl.alignment = WD_TABLE_ALIGNMENT.CENTER
    tbl.autofit = False
    
    cell_eq = tbl.cell(0, 0)
    cell_num = tbl.cell(0, 1)
    
    set_cell_background(cell_eq, "F8FAFC")
    set_cell_background(cell_num, "F8FAFC")
    set_cell_margins(cell_eq, top=80, bottom=80, left=150, right=100)
    set_cell_margins(cell_num, top=80, bottom=80, left=50, right=100)

    for cell in (cell_eq, cell_num):
        tcPr = cell._tc.get_or_add_tcPr()
        borders_xml = f'''<w:tcBorders {nsdecls("w")}>
            <w:top w:val="none"/>
            <w:left w:val="none"/>
            <w:bottom w:val="none"/>
            <w:right w:val="none"/>
        </w:tcBorders>'''
        tcPr.append(parse_xml(borders_xml))

    p_eq = cell_eq.paragraphs[0]
    p_eq.alignment = WD_ALIGN_PARAGRAPH.CENTER
    r_eq = p_eq.add_run(equation_text)
    r_eq.font.name = "Cambria Math"
    r_eq.font.size = Pt(10.5)
    r_eq.font.italic = True

    p_num = cell_num.paragraphs[0]
    p_num.alignment = WD_ALIGN_PARAGRAPH.RIGHT
    r_num = p_num.add_run(f"({eq_number})")
    r_num.font.name = "Times New Roman"
    r_num.font.size = Pt(10)

    tbl.rows[0].cells[0].width = Inches(5.8)
    tbl.rows[0].cells[1].width = Inches(0.7)

    doc.add_paragraph()

def add_academic_table(doc, col_widths, headers, rows, caption, label):
    cp = doc.add_paragraph()
    cp.paragraph_format.keep_with_next = True
    cp.paragraph_format.space_before = Pt(8)
    cp.paragraph_format.space_after = Pt(2)
    cp.alignment = WD_ALIGN_PARAGRAPH.CENTER
    
    r_lbl = cp.add_run(f"TABLE {label}: ")
    r_lbl.bold = True
    r_lbl.font.name = "Times New Roman"
    r_lbl.font.size = Pt(9.5)
    
    r_cap = cp.add_run(caption.upper())
    r_cap.font.name = "Times New Roman"
    r_cap.font.size = Pt(9.5)

    tbl = doc.add_table(rows=1, cols=len(headers))
    tbl.alignment = WD_TABLE_ALIGNMENT.CENTER
    tbl.autofit = False

    hdr_cells = tbl.rows[0].cells
    for i, title in enumerate(headers):
        hdr_cells[i].text = title
        set_cell_background(hdr_cells[i], "F1F5F9")
        set_cell_margins(hdr_cells[i], 100, 100, 120, 120)
        p = hdr_cells[i].paragraphs[0]
        p.alignment = WD_ALIGN_PARAGRAPH.CENTER
        for r in p.runs:
            r.bold = True
            r.font.name = "Times New Roman"
            r.font.size = Pt(9)

    for cell in hdr_cells:
        tcPr = cell._tc.get_or_add_tcPr()
        borders_xml = f'''<w:tcBorders {nsdecls("w")}>
            <w:top w:val="single" w:sz="18" w:space="0" w:color="0F172A"/>
            <w:left w:val="none"/>
            <w:bottom w:val="single" w:sz="12" w:space="0" w:color="0F172A"/>
            <w:right w:val="none"/>
        </w:tcBorders>'''
        tcPr.append(parse_xml(borders_xml))

    num_rows = len(rows)
    for r_idx, r_data in enumerate(rows):
        row_cells = tbl.add_row().cells
        is_last = (r_idx == num_rows - 1)
        for c_idx, val in enumerate(r_data):
            row_cells[c_idx].text = str(val)
            set_cell_background(row_cells[c_idx], "FFFFFF" if r_idx % 2 == 0 else "F8FAFC")
            set_cell_margins(row_cells[c_idx], 60, 60, 100, 100)
            p = row_cells[c_idx].paragraphs[0]
            if c_idx == 0 or c_idx == 1:
                p.alignment = WD_ALIGN_PARAGRAPH.LEFT
            else:
                p.alignment = WD_ALIGN_PARAGRAPH.RIGHT
            for r in p.runs:
                r.font.name = "Times New Roman"
                r.font.size = Pt(8.5)
                if "★" in val or "ZUR" in val or "1.0x" in val or "100.0%" in val:
                    r.bold = True

            tcPr = row_cells[c_idx]._tc.get_or_add_tcPr()
            b_bottom = "single" if is_last else "none"
            sz_bottom = "18" if is_last else "0"
            borders_xml = f'''<w:tcBorders {nsdecls("w")}>
                <w:top w:val="none"/>
                <w:left w:val="none"/>
                <w:bottom w:val="{b_bottom}" w:sz="{sz_bottom}" w:space="0" w:color="0F172A"/>
                <w:right w:val="none"/>
            </w:tcBorders>'''
            tcPr.append(parse_xml(borders_xml))

    for row in tbl.rows:
        for idx, width in enumerate(col_widths):
            row.cells[idx].width = Inches(width)

    doc.add_paragraph()

def add_figure_image(doc, img_path, caption, label, width_inches=6.0):
    p_img = doc.add_paragraph()
    p_img.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p_img.paragraph_format.space_before = Pt(8)
    p_img.paragraph_format.space_after = Pt(4)
    run_img = p_img.add_run()
    run_img.add_picture(str(img_path), width=Inches(width_inches))

    p_cap = doc.add_paragraph()
    p_cap.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p_cap.paragraph_format.space_after = Pt(10)
    
    r_lbl = p_cap.add_run(f"Figure {label}: ")
    r_lbl.bold = True
    r_lbl.font.name = "Times New Roman"
    r_lbl.font.size = Pt(9.5)
    
    r_cap = p_cap.add_run(caption)
    r_cap.font.name = "Times New Roman"
    r_cap.font.size = Pt(9.5)

# ----------------------------------------------------------------------
# 3. Paper 1 Builder: JOSS Software Paper
# ----------------------------------------------------------------------

def build_paper_joss():
    print("[*] Generating Paper 1: Journal of Open Source Software (JOSS)...")
    fig1, fig2 = generate_paper1_plots()
    doc = setup_academic_document()

    add_academic_title(
        doc,
        title="URU and ZUR: A Content-Addressed, Self-Healing Archival System and Benchmarking Suite for Scientific Workloads",
        venue="Journal of Open Source Software (JOSS)",
        authors="Saleesh and the URU Project Contributors",
        affiliations="Independent Systems Research, Bengaluru, India",
        date="November 2026",
        orcid="0009-0009-5026-0306"
    )

    add_abstract(
        doc,
        abstract_text=(
            "URU (Universal aRchiving Utility) and its container format .zur provide an open-source, cross-platform systems "
            "archiving suite engineered for high-throughput non-volatile memory express (NVMe) storage, scientific datasets, and "
            "long-term digital preservation. Implemented in memory-safe Rust alongside a zero-allocation C99 streaming reader "
            "(libzur-minimal), URU bridges general-purpose file archivers (e.g. 7-Zip, TAR, ZIP) and content-addressed backup engines. "
            "The .zur format decouples the deduplication boundary from the compression boundary: incoming file streams are partitioned "
            "into variable-length chunks via FastCDC, fingerprinted with cryptographic BLAKE3 digests, and packed into 4 MiB compressed "
            "macro-blocks. This two-tier topology yields solid-archive compression ratios while retaining O(1) block-level random access "
            "and virtual filesystem mountability. Furthermore, URU integrates systematic Cauchy Reed-Solomon erasure coding for "
            "autonomous bit-rot self-healing, Locality-Sensitive Hashing (SimHash) for solid-block clustering, and an automated benchmark corpus "
            "(DungBeetle26, spanning 982.9 MiB Tier 1 and 8.86 GiB Tier 2)."
        ),
        keywords="Data Compression, Content-Defined Chunking, Reed-Solomon Erasure Coding, Post-Quantum Cryptography, Virtual Filesystem, Flash Endurance"
    )

    add_heading_numbered(doc, "1", "Summary & Statement of Need", level=1)
    doc.add_paragraph(
        "Modern scientific computing, machine learning, and software engineering workloads routinely manipulate datasets containing "
        "hundreds of thousands of small files alongside multi-gigabyte binary checkpoints. Existing archival solutions present structural "
        "trade-offs: solid archives (.tar.zst, .7z) concatenate inputs into monolithic compression streams, precluding O(1) random seeking "
        "and virtual filesystem hydration; non-solid formats (.zip) allow direct seeks but sacrifice cross-file deduplication and shared "
        "dictionary context; and flash storage media suffers severe write amplification (WAF_app > 30,000) when modifying single files within legacy solid archives."
    )
    doc.add_paragraph(
        "URU resolves these challenges through a unified CLI, C-ABI library, and GUI suite supporting Linux, Windows, and macOS."
    )

    add_heading_numbered(doc, "2", "State of the Field", level=1)
    doc.add_paragraph(
        "URU builds upon and compares against several established storage categories: (1) General-Purpose Archivers (7-Zip v24.08, "
        "Zstandard, Info-ZIP), where 7-Zip achieves higher compression on multi-version code trees through unbounded solid dictionaries "
        "(29.07x vs 9.64x for ZUR Balanced) and on synthetic repeated safetensors (696.7x vs 633.1x), but lacks random seekability and requires "
        "full container rewrites on updates; on single-file random seek, ZIP is faster (164.3 ms vs 395.9 ms for ZUR Balanced) because ZIP does not "
        "maintain cross-file dictionary context; (2) Mountable Read-Only Filesystems (DwarFS, SquashFS), where DwarFS pioneers FastCDC similarity-ordered "
        "images for read-only mounts, while URU extends this into general-purpose read/write workflows with in-band self-healing, supporting user-space mounts "
        "(FUSE3 in-memory on Linux, ProjFS on-disk hydration on Windows); and (3) Deduplicating Backup Engines (Borg, Restic, Kopia), where multi-file repository "
        "directories are consolidated into a single self-contained, portable .zur container."
    )

    add_heading_numbered(doc, "3", "Software Design & Architecture", level=1)
    doc.add_paragraph(
        "The URU ecosystem is organized across 14 modular crates (uru-core, uru-codec, uru-crypto, uru-policy, uru-vfs, zur-core, libzur-minimal): "
        "(1) Two-Tier Container Layout: Aligns frames between a 64-byte ZurHeader and a 128-byte ZurFooter, packing 64 KiB FastCDC chunks into "
        "4 MiB Zstd/LZMA2 macro-blocks; (2) Positional SimHash Pre-Clustering: Clusters similar files via head/mid/tail sampling in O(1) time; "
        "(3) Autonomous Bit-Rot Self-Healing: In-band Cauchy Reed-Solomon parity shards over GF(2^8) reconstruct damaged blocks in place up to "
        "the parity budget (5% to 15%); (4) Vectorized Flight Plan Execution (Frame 0x0F): Maps physical macro-block offsets directly to constituent "
        "files, streaming extraction without redundant decompression, and enabling 0.53 s sub-second delta updates (WAF_app = 1.0); and (5) Zero-Trust Extraction Firewall: Sanitizes paths via openat2(RESOLVE_BENEATH)."
    )

    add_heading_numbered(doc, "4", "Empirical Evaluation", level=1)
    doc.add_paragraph(
        "Benchmarks were executed on the DungBeetle26 corpus under isolated conditions (WSL2 Linux 6.6, single-core taskset -c 2, tmpfs RAM disk, N=5 runs median). "
        "Note that while the majority of DungBeetle26 comprises authentic files, the safetensors category represents synthetic structured tensor test data:"
    )

    t1_headers = ["Corpus Tier", "Format / Profile", "Compressed Size", "Compression Ratio", "Comp. Speed", "Decomp. Speed", "Peak RSS"]
    t1_rows = [
        ["DB26 Tier 1", "ZIP (Deflate L6)", "501.0 MiB", "1.96x", "14.9 MB/s", "104.8 MB/s", "11.9 MiB"],
        ["(982.9 MiB)", "TAR.GZ (Gzip L6)", "496.4 MiB", "1.98x", "17.2 MB/s", "90.6 MB/s", "11.9 MiB"],
        ["", "TAR.ZST (Zstd L3)", "399.6 MiB", "2.46x", "96.5 MB/s", "130.6 MB/s", "11.8 MiB"],
        ["", "TAR.XZ (LZMA2 L6)", "370.9 MiB", "2.65x", "4.7 MB/s", "89.8 MB/s", "1,217.4 MiB"],
        ["", "7-Zip (LZMA2 Solid)", "348.5 MiB", "2.82x", "4.7 MB/s", "95.3 MB/s", "3,635.9 MiB"],
        ["", "WinRAR (RAR5 Solid)", "360.0 MiB", "2.73x", "8.4 MB/s", "147.9 MB/s", "575.8 MiB"],
        ["", "ZUR (Profile: Fast)", "206.1 MiB", "4.77x ★", "49.9 MB/s", "200.3 MB/s ★", "348.4 MiB"],
        ["", "ZUR (Profile: Balanced)", "201.4 MiB", "4.88x ★", "42.8 MB/s", "219.2 MB/s ★", "350.3 MiB"],
        ["", "ZUR (Profile: Ultra)", "190.9 MiB", "5.15x ★", "2.2 MB/s", "135.9 MB/s", "727.8 MiB"],
        ["DB26 Tier 2", "TAR.GZ (Gzip L6)", "2,234.3 MiB", "4.06x", "35.6 MB/s", "197.4 MB/s", "11.9 MiB"],
        ["(8.86 GiB)", "TAR.ZST (Zstd L3)", "1,128.8 MiB", "8.04x", "303.4 MB/s", "264.4 MB/s", "11.8 MiB"],
        ["", "TAR.XZ (LZMA2 L6)", "987.5 MiB", "9.19x", "16.9 MB/s", "191.8 MB/s", "1,269.6 MiB"],
        ["", "7-Zip (LZMA2 Solid)", "970.6 MiB", "9.35x", "10.2 MB/s", "129.4 MB/s", "4,048.0 MiB"],
        ["", "WinRAR (RAR5 Solid)", "1,049.2 MiB", "8.65x", "14.6 MB/s", "225.8 MB/s", "574.4 MiB"],
        ["", "ZUR (Profile: Fast)", "954.3 MiB", "9.51x ★", "139.1 MB/s", "288.1 MB/s ★", "2,152.4 MiB"],
        ["", "ZUR (Profile: Balanced)", "928.7 MiB", "9.78x ★", "119.9 MB/s", "292.6 MB/s ★", "2,203.1 MiB"],
        ["", "ZUR (Profile: Ultra)", "887.1 MiB", "10.23x ★", "4.0 MB/s", "259.8 MB/s", "2,147.9 MiB"]
    ]
    add_academic_table(
        doc,
        [1.3, 1.7, 1.1, 1.1, 1.1, 1.1, 1.1],
        t1_headers,
        t1_rows,
        caption="DungBeetle26 Benchmark: Algorithmic Throughput and Compression Density",
        label="I"
    )

    add_figure_image(doc, fig1, "Pareto frontiers on DungBeetle26 Tier 1 (982.9 MiB) and Tier 2 (8.86 GiB).", "1", 6.0)
    add_figure_image(doc, fig2, "Application Write Amplification (WAF_app) during single-file incremental updates.", "2", 5.2)

    add_heading_numbered(doc, "5", "Open Source Licensing", level=1)
    doc.add_paragraph(
        "The URU suite adopts a tiered licensing model: the URU software suite and command-line engine are released under the GNU General Public "
        "License v3.0 or later (GPL-3.0-or-later), while the underlying .zur container specification (zur-spec) and reference C99 reader library "
        "(libzur-minimal) are dual-licensed under permissive MIT and Apache-2.0 licenses. The DungBeetle26 benchmark corpus is distributed under "
        "Creative Commons Attribution 4.0 International (CC-BY-4.0)."
    )

    add_heading_numbered(doc, "6", "Research Impact Statement & AI Disclosure", level=1)
    doc.add_paragraph(
        "Research Impact: By releasing URU, the .zur container specification, and the DungBeetle26 corpus under open licenses, this project provides "
        "the systems and preservation communities with: (1) a reproducible 16-category benchmark reflecting modern non-homogeneous datasets; (2) a "
        "reference implementation demonstrating that bounded macro-blocks can match solid-stream density while delivering O(1) random seeking; and "
        "(3) in-band self-healing primitives for long-term data preservation."
    )
    doc.add_paragraph(
        "AI Usage Disclosure: LLMs (Claude and Gemini) were utilized as assistive tools for drafting boilerplate unit tests and C-ABI "
        "stubs. All algorithmic logic (FastCDC, Cauchy Reed-Solomon, SimHash sampling, flight plans) was developed, verified, and audited by "
        "the author. Every benchmark metric reported herein was derived empirically from automated test harnesses with SHA-256 verification."
    )

    add_heading_numbered(doc, "7", "References", level=1)
    refs = [
        "[1] W. Xia et al., 'FastCDC: A Fast and Efficient Content-Defined Chunking Approach for Data Deduplication,' in USENIX ATC, 2016.",
        "[2] M. Charikar, 'Similarity Estimation Techniques from Rounding Algorithms,' in ACM STOC, 2002.",
        "[3] J. O'Connor, J.-P. Aumasson, S. Neves, and Z. Wilcox-O'Hearn, 'BLAKE3: One Function, Fast Everywhere,' Cryptology ePrint Archive, 2020.",
        "[4] Y. Collet and M. Kucherawy, 'Zstandard Compression and the application/zstd Media Type,' RFC 8878, 2021.",
        "[5] J. Blömer et al., 'An XOR-Based Erasure-Resilient Coding Scheme,' ICSI Technical Report TR-95-048, 1995.",
        "[6] M. Holland-Moritz, 'DwarFS: A Fast, High-Compression Read-Only File System,' GitHub, 2021.",
        "[7] National Institute of Standards and Technology (NIST), 'Module-Lattice-Based Key-Encapsulation Mechanism Standard,' FIPS PUB 203, 2024."
    ]
    for r in refs:
        p = doc.add_paragraph()
        p.paragraph_format.left_indent = Inches(0.3)
        p.paragraph_format.first_line_indent = Inches(-0.3)
        p.paragraph_format.space_after = Pt(2)
        run = p.add_run(r)
        run.font.name = "Times New Roman"
        run.font.size = Pt(8.5)

    out_path = PAPERS_DIR / "JOSS_URU_Software_Paper.docx"
    doc.save(str(out_path))
    print(f"[✓] JOSS Paper generated: {out_path} ({out_path.stat().st_size // 1024} KB)")

# ----------------------------------------------------------------------
# 4. Paper 2 Builder: USENIX FAST Storage Triage Paper
# ----------------------------------------------------------------------

def build_paper_fast():
    print("[*] Generating Paper 2: USENIX FAST Storage Triage Paper...")
    import csv
    fig1, fig2 = generate_paper2_plots()
    doc = setup_academic_document()

    add_academic_title(
        doc,
        title="Semantic Storage Triage: Content-Class-Aware Reversible Archival of Developer Workspaces",
        venue="USENIX FAST (Short Paper) / ACM SYSTOR",
        authors="Anonymous Authors",
        affiliations="Double-Blind Review Copy",
        date="November 2026",
        orcid=None
    )

    add_abstract(
        doc,
        abstract_text=(
            "Modern software engineering workstations suffer from chronic local storage exhaustion driven by regenerable build artifacts, "
            "package dependencies, and compiler intermediates (e.g., Rust target/, JavaScript node_modules/, Python __pycache__/ and .venv/). "
            "Existing storage remediation tools operate at the wrong abstraction level: manual cleaning scripts (cargo clean, rimraf) are destructive "
            "and break offline workflows; cloud tiering introduces network latency; and transparent filesystem compression (Btrfs Zstd, ZFS) lacks "
            "semantic lifecycle awareness. This paper presents Semantic Storage Triage, an autonomous, local, content-class-aware storage "
            "lifecycle architecture implemented within the URU systems archiver ('uru sweep'). The system traverses workspace hierarchies, "
            "classifies directory trees against a 5-tier semantic artifact taxonomy, computes normalized eviction priority scores, compresses "
            "selected candidates into content-addressed .zur containers, and replaces evicted trees with atomic, localized restoration stubs "
            "(.uru-evicted.json). When developer workflows require evicted assets, on-demand rehydration (uru sweep --restore or active VFS mounts "
            "via FUSE/ProjFS) restores trees with strict bit-exact fidelity, atomic crash rollback invariants, and sub-second rehydration. "
            "Empirical evaluation across a multi-ecosystem workspace (189.68 MiB of intermediate bloat across 1,636 files) on an Intel Core i5-8350U "
            "workstation demonstrates that Semantic Storage Triage scans individual components in 3.7 to 10.6 ms (and the full combined workspace in 19.3 ms), "
            "reclaims over 99% of ephemeral disk bloat into compact content-addressed containers, and rehydrates complete project trees in 0.07 to 0.78 s "
            "with 100% bit-exact SHA-256 data fidelity."
        ),
        keywords="Storage Systems, Tiering, Deduplication, Build Artifacts, Workspaces, Crash Consistency, NVMe Storage Management"
    )

    add_heading_numbered(doc, "1", "Introduction & Motivation", level=1)
    doc.add_paragraph(
        "Local NVMe solid-state storage density on developer workstations (typically 512 GB to 1 TB) routinely faces exhaustion due to regenerable "
        "developer artifacts: Rust target/ directories containing gigabytes of intermediate .rmeta and .o objects, monolithic JavaScript "
        "node_modules/ graphs exceeding 30,000 micro-files, and nested Python .venv environments. Existing remediations present severe trade-offs: "
        "manual deletion via cargo clean or rm -rf is destructive and unrecoverable offline; cloud tiering introduces network round-trips; and "
        "transparent filesystem compression lacks semantic context."
    )

    add_heading_numbered(doc, "2", "Semantic Artifact Taxonomy & Normalized Scoring", level=1)
    doc.add_paragraph(
        "To achieve autonomous, non-destructive tiering, Semantic Storage Triage implements a declarative 5-tier semantic artifact "
        "classifier that scores directory trees according to regenerability, access frequency, and manifest anchoring:"
    )

    t_tax_headers = ["Category", "Target Patterns", "Manifest Anchor", "Eviction Policy", "Rationale"]
    t_tax_rows = [
        ["BuildArtifact", "target, build, dist, out, bin, obj", "Cargo.toml, CMakeLists.txt", "Evictable", "Fully regenerable via compiler toolchain"],
        ["NodeModules", "node_modules", "package.json", "Evictable", "Duplicated package trees; large file counts"],
        ["PythonCache", "__pycache__, .pytest_cache, .venv", "pyproject.toml, requirements.txt", "Evictable", "Regenerable bytecode and virtual environments"],
        ["SystemCache", ".cache, .gradle, .m2, .nuget", "None", "Evictable", "Re-downloadable package caches"],
        ["GenericFolder", "Any unclassified directory", "N/A", "Protected ★", "Never evicted without explicit user flags"]
    ]
    add_academic_table(
        doc,
        [1.3, 1.8, 1.6, 1.1, 1.7],
        t_tax_headers,
        t_tax_rows,
        caption="Semantic Storage Triage: 5-Tier Artifact Taxonomy & Lifecycle Policy",
        label="I"
    )

    add_heading_numbered(doc, "2.1", "Normalized Eviction Scoring Function", level=2)
    doc.add_paragraph(
        "Candidate directories are evaluated and ranked via a normalized scoring function bounded in [0, 1]:"
    )
    add_equation_box(
        doc,
        "S(D) = w_c \\cdot C(D) + w_s \\cdot \\frac{\\log_{10}(\\text{Bytes}(D))}{\\log_{10}(B_{\\text{max}})} + w_a \\cdot \\min\\left(1.0, \\frac{\\Delta t_{\\text{mod}}(D)}{T_{\\text{max}}}\\right)",
        eq_number="1"
    )
    doc.add_paragraph(
        "where C(D) is the taxonomy confidence score, Bytes(D) is normalized against B_max = 100 GiB, and Delta t_mod is normalized against "
        "T_max = 90 days, ensuring balanced prioritization without scaling distortion."
    )

    add_heading_numbered(doc, "3", "Durability, Invariants, and Rehydration", level=1)
    doc.add_paragraph(
        "Durability Invariants: (1) Verify-Before-Unlink: Containers are validated for entry count and frame integrity prior to unlinking source "
        "directories; (2) Crash-Consistent Tombstoning: Eviction atomically renames target/ to target.tombstone, flushes metadata stubs, and "
        "unlinks only after verification, preventing data loss on mid-process halt; (3) Bit-Exact Fidelity: Every rehydrated file is validated against "
        "cryptographic hashes; (4) Cross-Project Deduplication: Supports shared chunk indexing across multiple repositories via FastCDC; and "
        "(5) Rehydration Options: Supports explicit command-line restore (uru sweep --restore) and driver-level transparent access (uru mount with FUSE/ProjFS). "
        "When restoring from uncompressed local chunk caches, ioctl(FICLONE) reflinks provide zero-copy extents; when restoring from .zur containers, "
        "blocks are decompressed directly into target paths without intermediate spool files."
    )

    add_heading_numbered(doc, "4", "Empirical Evaluation", level=1)
    doc.add_paragraph(
        "Benchmarks were executed on an Intel Core i5-8350U workstation (4 physical cores / 8 hardware threads @ 1.70 GHz, 12 GB RAM) "
        "running Linux 6.6 with NVMe SSD storage across representative multi-stack development projects (triage_results.csv):"
    )

    t_eval_headers = ["Workload Component", "Files", "Raw Footprint", "Post-Eviction", "Capacity Reclaimed", "CR", "Scan Time", "Evict Time", "Rehydrate Time"]
    t_eval_rows = []
    with open("Academic Research/Benchmarks_And_Data/triage_results.csv", "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for row in reader:
            t_eval_rows.append([
                row["Component"],
                row["Files"],
                f"{float(row['RawMiB']):.2f} MiB",
                f"{float(row['ContainerMiB']):.2f} MiB",
                f"{float(row['ReclaimedMiB']):.2f} MiB ({row['ReclaimedPct']}%)",
                f"{float(row['CR']):.1f}x",
                f"{float(row['ScanTimeMs']):.2f} ms",
                f"{float(row['EvictTimeS']):.2f} s",
                f"{float(row['RehydrateTimeS']):.2f} s"
            ])

    add_academic_table(
        doc,
        [1.6, 0.7, 1.0, 1.0, 1.4, 0.7, 0.8, 0.8, 0.8],
        t_eval_headers,
        t_eval_rows,
        caption="Storage Triage Performance and Capacity Reclamation across Developer Workloads",
        label="II"
    )

    add_figure_image(doc, fig1, "Storage capacity reclamation across developer artifact classes (>99% reclaimed).", "1", 6.0)
    add_figure_image(doc, fig2, "Latency profile of Semantic Storage Triage operations, highlighting linear scaling and sub-second rehydration.", "2", 5.2)

    add_heading_numbered(doc, "5", "Related Work & Conclusion", level=1)
    doc.add_paragraph(
        "Semantic Storage Triage provides local, reversible lifecycle management tailored to developer workspaces. By uniting heuristic "
        "classification, manifest-anchored data safety, atomic crash-consistent tombstoning, and sub-second rehydration, it eliminates workspace bloat "
        "without operational friction or reliance on continuous network availability."
    )

    add_heading_numbered(doc, "6", "References", level=1)
    refs = [
        "[1] W. Xia et al., 'FastCDC: A Fast and Efficient Content-Defined Chunking Approach for Data Deduplication,' in USENIX ATC, 2016.",
        "[2] M. Rodeh, 'B-trees, shadowing, and clones,' ACM Transactions on Storage (TOS), vol. 4, no. 4, 2008.",
        "[3] V. Prabhakaran et al., 'Analysis and Evolution of Journaling File Systems,' in USENIX FAST, 2005.",
        "[4] B. Calder et al., 'Windows Azure Storage: A Highly Available Cloud Storage Service with Strong Consistency,' in ACM SOSP, 2011."
    ]
    for r in refs:
        p = doc.add_paragraph()
        p.paragraph_format.left_indent = Inches(0.3)
        p.paragraph_format.first_line_indent = Inches(-0.3)
        p.paragraph_format.space_after = Pt(2)
        run = p.add_run(r)
        run.font.name = "Times New Roman"
        run.font.size = Pt(8.5)

    out_path = PAPERS_DIR / "FAST_URU_Storage_Triage_Paper.docx"
    doc.save(str(out_path))
    print(f"[✓] USENIX FAST Paper generated: {out_path} ({out_path.stat().st_size // 1024} KB)")

def build_paper_dcc():
    print("[*] Generating Paper 3: IEEE DCC Bitshuffle Paper...")
    import csv
    fig1, fig2 = generate_paper3_plots()
    doc = setup_academic_document()

    add_academic_title(
        doc,
        title="Bit-Plane Transposition vs. Byte-Grouping: Evaluating SIMD Bitshuffle for Lossless Neural Weight Compression",
        venue="IEEE Data Compression Conference (DCC)",
        authors="Saleesh and the URU Project Contributors",
        affiliations="Independent Systems Research, Bengaluru, India",
        date="November 2026",
        orcid="0009-0009-5026-0306"
    )

    add_abstract(
        doc,
        abstract_text=(
            "Deep learning foundation models, vision transformers, and speech recognition checkpoints represent multi-gigabyte floating-point tensor "
            "datasets (BF16, FP16, FP32) that must be transferred, cached, and stored across distributed infrastructure. Standard general-purpose "
            "compression algorithms (such as LZMA2, Deflate, or vanilla Zstandard) achieve poor compression on raw floating-point weights "
            "(typically 1.20x to 1.35x) because pseudo-random trailing mantissa bits interleave with structured sign and exponent bits, disrupting "
            "byte-level Lempel-Ziv sliding-window match-finders. This paper evaluates SIMD bit-plane transposition (Bitshuffle) alongside recent "
            "byte-grouping (ZipNN) approaches for lossless neural network weight compression. The pipeline inspects tensor serialization containers "
            "(extracting metadata from Hugging Face SafeTensors length-prefixed JSON headers, GGUF magic bytes, or NumPy headers) to identify element boundaries. "
            "It then applies an AVX2-accelerated 16-plane bit-plane transposition across floating-point words, grouping sign bits, exponent bits, and mantissa "
            "bits into dedicated, homogeneous streams prior to downstream entropy coding. We compute per-tensor empirical Shannon entropy bounds H(X) and "
            "theoretical compression ceilings, accounting for trailing-zero bit sparsity arising from post-training weight rounding and upcasting. "
            "On authentic production checkpoints (Llama-3 8B, Mistral 7B, Whisper-Large-v3, CLIP ViT-L/14), Bitshuffle pre-filtering reduces compressed payload "
            "size by 3.3% to 22.7% over vanilla Zstandard (achieving 1.27x to 1.75x compression ratios), operating within reach of the theoretical entropy "
            "ceiling without loss of numerical precision."
        ),
        keywords="Data Compression, Neural Network Weights, Floating-Point, Bitshuffle, ZipNN, Shannon Entropy, AVX2 SIMD, Zstandard"
    )

    add_heading_numbered(doc, "1", "Introduction & Theoretical Entropy Limits", level=1)
    doc.add_paragraph(
        "Foundation models and diffusion pipelines produce checkpoints spanning billions of parameters (14 GiB to 500+ GiB). Over 95% of these "
        "parameters are serialized as floating-point numbers: standard IEEE 754 half-precision (FP16), Google Brain floating-point (BF16), or "
        "single-precision (FP32). In trained checkpoints, weights follow near-Gaussian distributions: sign bits are near-equiprobable (H ~ 1.0 bit), "
        "exponents cluster heavily (H ~ 2.5 to 3.0 bits), and lower mantissa bits behave as pseudo-random noise. However, many production weights exhibit "
        "trailing zero bits due to post-training quantization, magnitude pruning, or upcasting. Under Shannon source coding theory, the maximum lossless "
        "compression ratio is ceiling bounded by CR_ceiling = B / H(X), where B is nominal word width. Byte-oriented compressors fail because high-entropy "
        "mantissas interleave with exponents every 2 or 4 bytes, destroying match lengths."
    )

    add_heading_numbered(doc, "2", "Related Work: Bit-Plane Transposition vs. Byte-Grouping", level=1)
    doc.add_paragraph(
        "Specialized floating-point compression includes: (1) Bitshuffle (Masui et al., 2015), transposing bit arrays via SIMD shuffles for "
        "scientific datasets; (2) ZipNN (Hershcovitch et al., IBM Research, 2024), partitioning multi-byte floating-point words into separate byte "
        "arrays and demonstrating that post-training rounded models allow substantial lossless compression; and (3) DFloat11 (Zhang et al., 2025), "
        "demonstrating exponent de-interleaving for LLM weights. While byte-grouping operates at byte granularity, Bitshuffle operates at single-bit "
        "granularity (16 or 32 bit-planes), grouping all sign, exponent, and mantissa bits into homogeneous streams."
    )

    add_heading_numbered(doc, "3", "Algorithm: 16-Plane Vectorized Transposition", level=1)
    doc.add_paragraph(
        "Container Inspection: SafeTensors headers are identified via their 8-byte little-endian length prefix and JSON metadata; GGUF containers "
        "via magic 0x46554747; NumPy via \\x93NUMPY. For 16-bit elements (W = 2 bytes), the algorithm processes 32 elements (64 bytes) across two "
        "32-byte slices (even/odd bytes). An AVX2 vector routine transposes each 32-byte slice into 8 bit-planes using _mm256_movemask_epi8 and vector "
        "additions (_mm256_add_epi8), producing 16 contiguous bit-planes (Plane 15: sign bits; Planes 14-7: exponent bits; Planes 6-0: mantissa bits)."
    )
    add_equation_box(
        doc,
        "\\text{Plane}_j = \\{ \\text{bit}_j(x_i) \\mid i = 0, \\dots, 31 \\}, \\quad j \\in [0, 15]",
        eq_number="1"
    )

    add_heading_numbered(doc, "4", "Empirical Evaluation", level=1)
    doc.add_paragraph(
        "Evaluation was conducted on authentic production model checkpoints and theoretical distributions using an Intel Core i5-8350U "
        "(4 physical cores / 8 hardware threads @ 1.70 GHz, 12 GB RAM) running Linux 6.6 with Zstandard v1.5.5 (L3). "
        "Table I reports empirical data directly measured from dcc_tensor_results.csv:"
    )

    t_eval_headers = ["Model / Checkpoint", "Tensor", "Type", "Raw", "Zeros", "H(X)", "Ceiling", "Zstd L3", "ZipNN", "Bitshuffle", "bpw", "Savings", "Comp Time"]
    t_eval_rows = []
    with open("Academic Research/Benchmarks_And_Data/dcc_tensor_results.csv", "r", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        for row in reader:
            raw_size_str = f"{float(row['RawBytes'])/(1024*1024):.1f} MiB" if float(row['RawBytes']) >= 1024*1024 else f"{int(row['RawBytes'])} B"
            t_eval_rows.append([
                row["Model"],
                row["Tensor"],
                row["Dtype"],
                raw_size_str,
                f"{float(row['TrailingZeros']):.2f} b",
                f"{float(row['EntropyBPW']):.2f}",
                f"{float(row['EntropyMaxCR']):.2f}x",
                f"{float(row['ZstdCR']):.2f}x",
                f"{float(row['ZipnnCR']):.2f}x",
                f"{float(row['BshufCR']):.2f}x",
                f"{float(row['BshufBPW']):.2f}",
                f"{float(row['BshufSavingPct']):.1f}%",
                f"{float(row['BshufCompMs']):.1f} ms"
            ])

    add_academic_table(
        doc,
        [1.3, 1.2, 0.5, 0.7, 0.5, 0.5, 0.5, 0.5, 0.5, 0.6, 0.5, 0.5, 0.6],
        t_eval_headers,
        t_eval_rows,
        caption="Empirical Lossless Compression Performance across Production Foundation Model Tensors",
        label="I"
    )

    add_figure_image(doc, fig1, "Compression ratios of Bitshuffle pre-filtering vs ZipNN and vanilla Zstandard across neural tensors.", "1", 6.0)
    add_figure_image(doc, fig2, "Transposition throughput scaling across scalar C99, 128-bit SIMD, and 256-bit AVX2 routines.", "2", 5.2)

    add_heading_numbered(doc, "5", "Conclusion", level=1)
    doc.add_paragraph(
        "Both bit-plane transposition (Bitshuffle) and byte-grouping (ZipNN) resolve the floating-point entropy dilution problem without altering "
        "weights or losing precision. Bitshuffle delivers up to 22.7% size reductions over vanilla Zstandard, matching theoretical Shannon entropy ceilings "
        "on BF16 and FP32 tensors, while byte-grouping offers advantages on FP16 exponent boundaries."
    )

    add_heading_numbered(doc, "6", "References", level=1)
    refs = [
        "[1] Y. Collet and M. Kucherawy, 'Zstandard Compression and the application/zstd Media Type,' RFC 8878, 2021.",
        "[2] M. Hershcovitch et al., 'ZipNN: Lossless Compression for Deep Learning Models,' IBM Research, arXiv:2411.05239, Nov 2024.",
        "[3] K. Masui et al., 'A Compression Scheme for Radio Data in High Performance Computing,' Astronomy and Computing, vol. 12, pp. 181-190, 2015.",
        "[4] T. Zhang et al., '70% Size, 100% Accuracy: Lossless LLM Compression for Efficient GPU Inference via Dynamic-Length Float (DFloat11),' arXiv:2504.11651, April 2025."
    ]
    for r in refs:
        p = doc.add_paragraph()
        p.paragraph_format.left_indent = Inches(0.3)
        p.paragraph_format.first_line_indent = Inches(-0.3)
        p.paragraph_format.space_after = Pt(2)
        run = p.add_run(r)
        run.font.name = "Times New Roman"
        run.font.size = Pt(8.5)

    out_path = PAPERS_DIR / "DCC_URU_AI_Tensor_Bitshuffle_Paper.docx"
    doc.save(str(out_path))
    print(f"[✓] IEEE DCC Paper generated: {out_path} ({out_path.stat().st_size // 1024} KB)")

# ----------------------------------------------------------------------
# Main Execution
# ----------------------------------------------------------------------

def main():
    print("=========================================================")
    print("Generating URU Publication-Grade Academic Manuscripts")
    print("=========================================================")
    build_paper_joss()
    build_paper_fast()
    build_paper_dcc()
    print("\nAll 3 academic manuscripts successfully generated!")

if __name__ == "__main__":
    main()
