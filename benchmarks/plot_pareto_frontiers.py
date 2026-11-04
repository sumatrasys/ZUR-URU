#!/usr/bin/env python3
"""
Pareto Frontier Visualizer for Academic Benchmark Results
---------------------------------------------------------
Generates vector graphic (SVG) Pareto frontier curves directly from
benchmarks/academic_results.json with zero external Python dependencies.

Outputs:
  - pareto_cr_vs_comp_speed.svg
  - pareto_cr_vs_decomp_speed.svg
  - pareto_memory_vs_ratio.svg
"""

import json
import math
from pathlib import Path
from typing import List, Dict, Tuple, Any

REPO_ROOT = Path(__file__).resolve().parent.parent
RESULTS_JSON = REPO_ROOT / "benchmarks" / "academic_results.json"
BENCH_DIR = REPO_ROOT / "benchmarks"


def render_svg_scatter_pareto(
    title: str,
    x_label: str,
    y_label: str,
    points: List[Dict[str, Any]],
    output_path: Path,
    x_key: str,
    y_key: str,
    width: int = 800,
    height: int = 550,
):
    """
    Renders an academic-grade SVG scatter plot with Pareto frontier envelope.
    points: list of dicts with 'name', 'corpus', 'is_zur', and coordinates.
    """
    if not points:
        return

    margin_left = 80
    margin_right = 160
    margin_top = 60
    margin_bottom = 70

    plot_w = width - margin_left - margin_right
    plot_h = height - margin_top - margin_bottom

    xs = [p[x_key] for p in points]
    ys = [p[y_key] for p in points]

    min_x = min(xs) * 0.8
    max_x = max(xs) * 1.15
    min_y = min(ys) * 0.85
    max_y = max(ys) * 1.15

    if min_x <= 0:
        min_x = 0.1

    def to_screen_x(val):
        return margin_left + ((val - min_x) / (max_x - min_x)) * plot_w

    def to_screen_y(val):
        return margin_top + plot_h - ((val - min_y) / (max_y - min_y)) * plot_h

    # Colors
    color_zur = "#2563eb"       # Blue
    color_baseline = "#64748b"  # Slate grey
    color_grid = "#e2e8f0"      # Light grey
    color_axis = "#334155"      # Dark slate
    color_pareto = "#dc2626"    # Crimson frontier

    svg = []
    svg.append(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" style="background-color: #ffffff; font-family: -apple-system, BlinkMacSystemFont, \'Segoe UI\', Roboto, Helvetica, Arial, sans-serif;">')

    # Title
    svg.append(f'<text x="{width / 2}" y="{margin_top - 25}" text-anchor="middle" font-size="18" font-weight="bold" fill="#0f172a">{title}</text>')

    # Grid & Axis lines
    svg.append(f'<rect x="{margin_left}" y="{margin_top}" width="{plot_w}" height="{plot_h}" fill="#f8fafc" stroke="{color_grid}" stroke-width="1" />')

    # Y ticks (5 ticks)
    y_ticks = 5
    for i in range(y_ticks + 1):
        val = min_y + (i / y_ticks) * (max_y - min_y)
        sy = to_screen_y(val)
        svg.append(f'<line x1="{margin_left}" y1="{sy}" x2="{margin_left + plot_w}" y2="{sy}" stroke="{color_grid}" stroke-width="1" stroke-dasharray="3,3" />')
        svg.append(f'<text x="{margin_left - 10}" y="{sy + 4}" text-anchor="end" font-size="11" fill="#64748b">{val:.2f}</text>')

    # X ticks (5 ticks)
    x_ticks = 5
    for i in range(x_ticks + 1):
        val = min_x + (i / x_ticks) * (max_x - min_x)
        sx = to_screen_x(val)
        svg.append(f'<line x1="{sx}" y1="{margin_top}" x2="{sx}" y2="{margin_top + plot_h}" stroke="{color_grid}" stroke-width="1" stroke-dasharray="3,3" />')
        svg.append(f'<text x="{sx}" y="{margin_top + plot_h + 20}" text-anchor="middle" font-size="11" fill="#64748b">{val:.1f}</text>')

    # Axes
    svg.append(f'<line x1="{margin_left}" y1="{margin_top}" x2="{margin_left}" y2="{margin_top + plot_h}" stroke="{color_axis}" stroke-width="1.5" />')
    svg.append(f'<line x1="{margin_left}" y1="{margin_top + plot_h}" x2="{margin_left + plot_w}" y2="{margin_top + plot_h}" stroke="{color_axis}" stroke-width="1.5" />')

    # Axis Labels
    svg.append(f'<text x="{margin_left + plot_w / 2}" y="{height - 20}" text-anchor="middle" font-size="13" font-weight="600" fill="#1e293b">{x_label}</text>')
    svg.append(f'<text transform="rotate(-90)" x="-{margin_top + plot_h / 2}" y="25" text-anchor="middle" font-size="13" font-weight="600" fill="#1e293b">{y_label}</text>')

    # Compute Pareto frontier (Maximize X, Maximize Y)
    sorted_points = sorted(points, key=lambda p: p[x_key], reverse=True)
    pareto_front = []
    max_y_seen = -float('inf')
    for p in sorted_points:
        if p[y_key] >= max_y_seen:
            pareto_front.append(p)
            max_y_seen = p[y_key]

    pareto_front = sorted(pareto_front, key=lambda p: p[x_key])

    # Draw Pareto line
    if len(pareto_front) > 1:
        path_data = " ".join([f'{"M" if i == 0 else "L"} {to_screen_x(p[x_key]):.1f} {to_screen_y(p[y_key]):.1f}' for i, p in enumerate(pareto_front)])
        svg.append(f'<path d="{path_data}" fill="none" stroke="{color_pareto}" stroke-width="2" stroke-dasharray="4,4" />')

    # Draw Points & Labels
    for p in points:
        sx = to_screen_x(p[x_key])
        sy = to_screen_y(p[y_key])
        is_zur = p.get("is_zur", False)
        col = color_zur if is_zur else color_baseline
        r = 6 if is_zur else 4.5

        # Marker circle
        svg.append(f'<circle cx="{sx}" cy="{sy}" r="{r}" fill="{col}" stroke="#ffffff" stroke-width="1.5" />')

        # Annotation text
        label_text = p["name"]
        font_weight = "bold" if is_zur else "normal"
        text_fill = "#1d4ed8" if is_zur else "#334155"
        svg.append(f'<text x="{sx + 8}" y="{sy + 3}" font-size="10" font-weight="{font_weight}" fill="{text_fill}">{label_text}</text>')

    # Legend
    legend_x = width - margin_right + 15
    legend_y = margin_top + 20
    svg.append(f'<rect x="{legend_x}" y="{legend_y}" width="135" height="95" fill="#f8fafc" stroke="{color_grid}" rx="4" />')
    
    # Legend: URU / ZUR
    svg.append(f'<circle cx="{legend_x + 15}" cy="{legend_y + 22}" r="5" fill="{color_zur}" />')
    svg.append(f'<text x="{legend_x + 28}" y="{legend_y + 26}" font-size="11" font-weight="600" fill="#0f172a">URU / ZUR</text>')

    # Legend: Baselines
    svg.append(f'<circle cx="{legend_x + 15}" cy="{legend_y + 45}" r="4.5" fill="{color_baseline}" />')
    svg.append(f'<text x="{legend_x + 28}" y="{legend_y + 49}" font-size="11" fill="#475569">Baselines</text>')

    # Legend: Pareto Frontier
    svg.append(f'<line x1="{legend_x + 10}" y1="{legend_y + 68}" x2="{legend_x + 22}" y2="{legend_y + 68}" stroke="{color_pareto}" stroke-width="2" stroke-dasharray="3,3" />')
    svg.append(f'<text x="{legend_x + 28}" y="{legend_y + 72}" font-size="11" fill="{color_pareto}">Pareto Frontier</text>')

    svg.append('</svg>')
    output_path.write_text("\n".join(svg), encoding="utf-8")
    print(f"✔ Pareto visualization saved to: {output_path}")


def main():
    if not RESULTS_JSON.exists():
        print(f"Warning: {RESULTS_JSON} not found. Run run_academic_benchmark.py first.")
        return

    with open(RESULTS_JSON, "r", encoding="utf-8") as f:
        data = json.load(f)

    results = data.get("results", [])

    # Filter points for primary corpus (e.g. Silesia or Canterbury)
    for target_corpus in ["silesia", "canterbury"]:
        pts = []
        for r in results:
            if r["corpus"].lower() == target_corpus:
                pts.append({
                    "name": r["display_name"].replace("TAR.", "").replace("Profile: ", ""),
                    "corpus": r["corpus"],
                    "is_zur": "ZUR" in r["display_name"],
                    "comp_speed": r["comp_speed_mb_s"]["median"],
                    "decomp_speed": r["decomp_speed_mb_s"]["median"],
                    "cr": r["compression_ratio"],
                    "peak_rss": r["peak_rss_mb"]["median"],
                })

        if not pts:
            continue

        # Plot 1: Compression Ratio vs Compression Speed
        render_svg_scatter_pareto(
            title=f"Compression Pareto Frontier: Ratio vs Speed ({target_corpus.capitalize()} Corpus)",
            x_label="Compression Throughput (MB/s) [Higher is Better]",
            y_label="Compression Ratio (Factor X:1) [Higher is Better]",
            points=pts,
            output_path=BENCH_DIR / f"pareto_cr_vs_comp_speed_{target_corpus}.svg",
            x_key="comp_speed",
            y_key="cr",
        )

        # Plot 2: Compression Ratio vs Decompression Speed
        render_svg_scatter_pareto(
            title=f"Decompression Efficiency Frontier ({target_corpus.capitalize()} Corpus)",
            x_label="Decompression Throughput (MB/s) [Higher is Better]",
            y_label="Compression Ratio (Factor X:1) [Higher is Better]",
            points=pts,
            output_path=BENCH_DIR / f"pareto_cr_vs_decomp_speed_{target_corpus}.svg",
            x_key="decomp_speed",
            y_key="cr",
        )

        # Plot 3: Memory RSS vs Compression Ratio
        render_svg_scatter_pareto(
            title=f"Memory Footprint vs Density ({target_corpus.capitalize()} Corpus)",
            x_label="Peak Resident Memory RSS (MB) [Lower is Better]",
            y_label="Compression Ratio (Factor X:1) [Higher is Better]",
            points=pts,
            output_path=BENCH_DIR / f"scatter_rss_vs_ratio_{target_corpus}.svg",
            x_key="peak_rss",
            y_key="cr",
        )


if __name__ == "__main__":
    main()

