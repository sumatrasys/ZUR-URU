#!/usr/bin/env python3
"""
DungBeetle26 (DB26) Unified Academic Benchmark Driver
-----------------------------------------------------
Executes empirical benchmarking across DungBeetle26 tiers comparing:
  - Baseline ZIP (Deflate L6)
  - Baseline TAR.GZ (Gzip L6)
  - Baseline TAR.ZST (Zstd L3 and L6)
  - Baseline TAR.XZ (LZMA2 L6)
  - Official 7-Zip (7zz LZMA2 L9 Solid)
  - Official WinRAR (rar RAR5 M5 Solid)
  - URU ZUR (Profiles: Fast, Balanced, Ultra-Dense)

Evaluation Tracks:
  --track structure-blind  (Standard General Archiver Evaluation)
  --track structure-aware  (Next-Generation Domain & Sidecar Evaluation)

Options:
  --tier {compact,standard,extended}
  --by-category            (Breakdown per individual stress category)
  --iterations N           (Measurement trials, default: 3)
  --core ID                (Pinned CPU core ID for cache stabilization)

Outputs:
  - DungBeetle26/results/db26_<tier>_results.json
  - DungBeetle26/results/db26_<tier>_results.csv
  - DungBeetle26/results/db26_<tier>_table.tex
  - DungBeetle26/results/db26_<tier>_pareto.svg
"""

import os
import sys
import time
import json
import shutil
import hashlib
import resource
import platform
import argparse
import subprocess
from pathlib import Path
from typing import Dict, List, Any, Optional

REPO_ROOT = Path(__file__).resolve().parent.parent
DB26_ROOT = REPO_ROOT / "DungBeetle26"
TIERS_DIR = DB26_ROOT / "tiers"
RESULTS_DIR = DB26_ROOT / "results"
RAMDISK_DIR = Path("/dev/shm/db26_bench")

URU_BIN = REPO_ROOT / "URU Utility" / "target" / "release" / "uru"
BIN_7Z = REPO_ROOT / "benchmarks" / "bin" / "7zz"
BIN_RAR = REPO_ROOT / "benchmarks" / "bin" / "rar"


def check_prerequisites():
    if not URU_BIN.exists():
        sys.exit(f"ERROR: URU release binary not found at {URU_BIN}. Build with 'cargo build --release -p uru-cli'.")
    if not BIN_7Z.exists() or not BIN_RAR.exists():
        print("Fetching 7-Zip and RAR standalone binaries...")
        fetch_script = REPO_ROOT / "benchmarks" / "fetch_tools.sh"
        if fetch_script.exists():
            subprocess.check_call(["bash", str(fetch_script)])


def compute_directory_sha256(directory: Path) -> Dict[str, str]:
    hashes = {}
    for p in sorted(directory.rglob("*")):
        if p.is_file():
            rel_path = p.relative_to(directory).as_posix()
            h = hashlib.sha256()
            with open(p, "rb") as f:
                while chunk := f.read(65536):
                    h.update(chunk)
            hashes[rel_path] = h.hexdigest()
    return hashes


def compute_directory_size(directory: Path) -> int:
    return sum(p.stat().st_size for p in directory.rglob("*") if p.is_file())


def calculate_stats(data: List[float]) -> Dict[str, float]:
    if not data:
        return {"median": 0.0, "iqr": 0.0, "mean": 0.0, "std": 0.0, "ci95": 0.0}
    s = sorted(data)
    n = len(s)
    med = s[n // 2] if n % 2 == 1 else (s[n // 2 - 1] + s[n // 2]) / 2.0
    q1 = s[n // 4]
    q3 = s[(3 * n) // 4]
    iqr = q3 - q1
    mean = sum(s) / n
    variance = sum((x - mean) ** 2 for x in s) / max(1, n - 1)
    std = variance ** 0.5
    ci95 = 1.96 * (std / (n ** 0.5)) if n > 1 else 0.0
    return {
        "median": round(med, 4),
        "iqr": round(iqr, 4),
        "mean": round(mean, 4),
        "std": round(std, 4),
        "ci95": round(ci95, 4),
    }


def run_command_controlled(cmd: List[str], core_id: Optional[int] = None, cwd: Optional[Path] = None) -> tuple[int, float, float]:
    if core_id is not None and shutil.which("taskset"):
        cmd = ["taskset", "-c", str(core_id)] + cmd

    start = time.perf_counter()
    p = subprocess.Popen(cmd, cwd=str(cwd) if cwd else None, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    p.communicate()
    elapsed = time.perf_counter() - start

    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    peak_rss_mb = round(usage.ru_maxrss / 1024.0, 2)
    return p.returncode, elapsed, peak_rss_mb


class DB26BenchmarkRunner:
    def __init__(self, ramdisk: Path, core_id: int, iterations: int):
        self.ramdisk = ramdisk
        self.core_id = core_id
        self.iterations = iterations
        self.results = []
        self.category_results = {}
        self.ramdisk.mkdir(parents=True, exist_ok=True)

    def benchmark_method(
        self,
        tier_name: str,
        corpus_dir: Path,
        format_id: str,
        display_name: str,
        comp_cmd_template: List[str],
        decomp_cmd_template: List[str],
        archive_suffix: str,
        category_label: Optional[str] = None,
        comp_cwd: Optional[Path] = None,
        decomp_cwd: Optional[Path] = None,
    ) -> Optional[Dict[str, Any]]:
        target_name = f"{tier_name}/{category_label}" if category_label else tier_name
        print(f"\n[BENCH] Target: {target_name:<25} | Method: {display_name}")

        ground_truth = compute_directory_sha256(corpus_dir)
        uncompressed_bytes = compute_directory_size(corpus_dir)
        uncompressed_mb = uncompressed_bytes / (1024 * 1024)

        tag = f"{tier_name}_{category_label}_{format_id}" if category_label else f"{tier_name}_{format_id}"
        archive_path = self.ramdisk / f"db26_{tag}{archive_suffix}"
        extract_dir = self.ramdisk / f"ext_{tag}"

        comp_times = []
        decomp_times = []
        comp_rss = []
        decomp_rss = []
        compressed_size = 0
        integrity_ok = True

        entries = [p.name for p in sorted(corpus_dir.iterdir())]
        total_trials = self.iterations + 1

        for trial in range(total_trials):
            if archive_path.exists():
                archive_path.unlink()
            if extract_dir.exists():
                shutil.rmtree(extract_dir)
            extract_dir.mkdir(parents=True, exist_ok=True)

            cmd_comp = [
                arg.replace("{ARCHIVE}", str(archive_path))
                   .replace("{INPUT_DIR}", str(corpus_dir))
                   .replace("{URU_BIN}", str(URU_BIN))
                   .replace("{BIN_7Z}", str(BIN_7Z))
                   .replace("{BIN_RAR}", str(BIN_RAR))
                for arg in comp_cmd_template
            ]

            expanded_comp = []
            for arg in cmd_comp:
                if arg == "{INPUT_ENTRIES}":
                    expanded_comp.extend(entries)
                else:
                    expanded_comp.append(arg)

            ret_c, time_c, rss_c = run_command_controlled(expanded_comp, self.core_id, cwd=comp_cwd)
            if ret_c != 0 or not archive_path.exists():
                print(f"  ❌ Compression failed on trial {trial} (rc={ret_c})")
                return None

            compressed_size = archive_path.stat().st_size

            cmd_decomp = [
                arg.replace("{ARCHIVE}", str(archive_path))
                   .replace("{EXTRACT_DIR}", str(extract_dir))
                   .replace("{URU_BIN}", str(URU_BIN))
                   .replace("{BIN_7Z}", str(BIN_7Z))
                   .replace("{BIN_RAR}", str(BIN_RAR))
                for arg in decomp_cmd_template
            ]

            ret_d, time_d, rss_d = run_command_controlled(cmd_decomp, self.core_id, cwd=decomp_cwd)
            if ret_d != 0:
                print(f"  ❌ Decompression failed on trial {trial} (rc={ret_d})")
                return None

            extracted_hashes = compute_directory_sha256(extract_dir)
            if extracted_hashes != ground_truth:
                print(f"  ❌ Hash verification FAILED on trial {trial}! ({len(extracted_hashes)} vs {len(ground_truth)})")
                integrity_ok = False
                break

            if trial == 0:
                print(f"  ├─ Warmup run 0 discarded (comp: {time_c:.3f}s, decomp: {time_d:.3f}s)")
            else:
                comp_times.append(time_c)
                decomp_times.append(time_d)
                comp_rss.append(rss_c)
                decomp_rss.append(rss_d)
                print(f"  ├─ Trial {trial}/{self.iterations}: Comp {time_c:.3f}s ({(uncompressed_mb / max(0.001, time_c)):.1f} MB/s) | Decomp {time_d:.3f}s ({(uncompressed_mb / max(0.001, time_d)):.1f} MB/s)")

            if archive_path.exists():
                archive_path.unlink()
            if extract_dir.exists():
                shutil.rmtree(extract_dir)

        if not integrity_ok:
            return None

        cr = round(uncompressed_bytes / max(1, compressed_size), 3)
        bpb = round((compressed_size * 8.0) / max(1, uncompressed_bytes), 3)
        space_saving_pct = round((1.0 - (compressed_size / max(1, uncompressed_bytes))) * 100.0, 2)

        comp_mb_s = [uncompressed_mb / max(0.0001, t) for t in comp_times]
        decomp_mb_s = [uncompressed_mb / max(0.0001, t) for t in decomp_times]

        stats_comp_time = calculate_stats(comp_times)
        stats_decomp_time = calculate_stats(decomp_times)
        stats_comp_speed = calculate_stats(comp_mb_s)
        stats_decomp_speed = calculate_stats(decomp_mb_s)
        stats_rss = calculate_stats(comp_rss)
        temporal_asymmetry = round(stats_comp_time["median"] / max(0.0001, stats_decomp_time["median"]), 2)

        record = {
            "tier": tier_name,
            "category": category_label or "all_categories",
            "format_id": format_id,
            "display_name": display_name,
            "uncompressed_bytes": uncompressed_bytes,
            "compressed_bytes": compressed_size,
            "compression_ratio": cr,
            "bits_per_byte": bpb,
            "space_saving_pct": space_saving_pct,
            "integrity_sha256": "PASS",
            "trials_measured": self.iterations,
            "temporal_asymmetry": temporal_asymmetry,
            "comp_time_s": stats_comp_time,
            "decomp_time_s": stats_decomp_time,
            "comp_speed_mb_s": stats_comp_speed,
            "decomp_speed_mb_s": stats_decomp_speed,
            "peak_rss_mb": stats_rss,
        }

        print(f"  └─ SUMMARY: CR: {cr:.2f}x | bpb: {bpb:.2f} | Comp: {stats_comp_speed['median']:.1f} MB/s | Decomp: {stats_decomp_speed['median']:.1f} MB/s | RSS: {stats_rss['median']:.1f} MB")
        if category_label:
            if category_label not in self.category_results:
                self.category_results[category_label] = []
            self.category_results[category_label].append(record)
        else:
            self.results.append(record)
        return record


def generate_latex_table(results: List[Dict[str, Any]], output_path: Path):
    lines = [
        r"\begin{table*}[t]",
        r"\centering",
        r"\small",
        r"\caption{DungBeetle26 (DB26) Empirical Benchmark Results across Diverse Modern IT Workloads (Median of measured trials $\pm$ IQR). Bold indicates best in column.}",
        r"\label{tab:dungbeetle26_results}",
        r"\begin{tabular}{llrrrrrr}",
        r"\toprule",
        r"\textbf{Tier} & \textbf{Format / Engine} & \textbf{Size (Bytes)} & \textbf{CR} & \textbf{bpb} & \textbf{Comp (MB/s)} & \textbf{Decomp (MB/s)} & \textbf{Peak RSS} \\",
        r"\midrule",
    ]

    best_cr = max(r["compression_ratio"] for r in results) if results else 0
    best_comp = max(r["comp_speed_mb_s"]["median"] for r in results) if results else 0
    best_decomp = max(r["decomp_speed_mb_s"]["median"] for r in results) if results else 0

    for i, r in enumerate(results):
        tier_col = r["tier"].capitalize() if i == 0 else ""
        disp_name = r["display_name"].replace("_", r"\_")
        if "ZUR" in disp_name:
            disp_name = r"\textbf{" + disp_name + "}"

        cr_val = r["compression_ratio"]
        cr_str = f"{cr_val:.2f}$\\times$"
        if cr_val == best_cr:
            cr_str = r"\textbf{" + cr_str + "}"

        comp_med = r["comp_speed_mb_s"]["median"]
        comp_iqr = r["comp_speed_mb_s"]["iqr"]
        comp_str = f"{comp_med:.1f} $\\pm$ {comp_iqr:.1f}"
        if comp_med == best_comp:
            comp_str = r"\textbf{" + comp_str + "}"

        decomp_med = r["decomp_speed_mb_s"]["median"]
        decomp_iqr = r["decomp_speed_mb_s"]["iqr"]
        decomp_str = f"{decomp_med:.1f} $\\pm$ {decomp_iqr:.1f}"
        if decomp_med == best_decomp:
            decomp_str = r"\textbf{" + decomp_str + "}"

        lines.append(
            f"{tier_col} & {disp_name} & {r['compressed_bytes']:,} & {cr_str} & {r['bits_per_byte']:.2f} & {comp_str} & {decomp_str} & {r['peak_rss_mb']['median']:.1f} MB \\\\"
        )

    lines.extend([
        r"\bottomrule",
        r"\end{tabular}",
        r"\end{table*}",
    ])
    output_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"✔ LaTeX results table generated: {output_path}")


def generate_pareto_svg(results: List[Dict[str, Any]], output_path: Path):
    if not results:
        return
    width = 850
    height = 560
    margin_left = 80
    margin_right = 160
    margin_top = 60
    margin_bottom = 70

    plot_w = width - margin_left - margin_right
    plot_h = height - margin_top - margin_bottom

    xs = [r["comp_speed_mb_s"]["median"] for r in results]
    ys = [r["compression_ratio"] for r in results]

    min_x = max(0.1, min(xs) * 0.8)
    max_x = max(xs) * 1.15
    min_y = min(ys) * 0.85
    max_y = max(ys) * 1.15

    def to_screen_x(v): return margin_left + ((v - min_x) / (max_x - min_x)) * plot_w
    def to_screen_y(v): return margin_top + plot_h - ((v - min_y) / (max_y - min_y)) * plot_h

    svg = []
    svg.append(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" style="background-color: #ffffff; font-family: -apple-system, BlinkMacSystemFont, \'Segoe UI\', Roboto, sans-serif;">')
    svg.append(f'<text x="{width / 2}" y="{margin_top - 25}" text-anchor="middle" font-size="18" font-weight="bold" fill="#0f172a">DungBeetle26: Pareto Efficiency Frontier (Ratio vs Compression Speed)</text>')
    svg.append(f'<rect x="{margin_left}" y="{margin_top}" width="{plot_w}" height="{plot_h}" fill="#f8fafc" stroke="#e2e8f0" stroke-width="1" />')

    # Y ticks
    for i in range(6):
        val = min_y + (i / 5) * (max_y - min_y)
        sy = to_screen_y(val)
        svg.append(f'<line x1="{margin_left}" y1="{sy}" x2="{margin_left + plot_w}" y2="{sy}" stroke="#e2e8f0" stroke-width="1" stroke-dasharray="3,3" />')
        svg.append(f'<text x="{margin_left - 10}" y="{sy + 4}" text-anchor="end" font-size="11" fill="#64748b">{val:.2f}x</text>')

    # X ticks
    for i in range(6):
        val = min_x + (i / 5) * (max_x - min_x)
        sx = to_screen_x(val)
        svg.append(f'<line x1="{sx}" y1="{margin_top}" x2="{sx}" y2="{margin_top + plot_h}" stroke="#e2e8f0" stroke-width="1" stroke-dasharray="3,3" />')
        svg.append(f'<text x="{sx}" y="{margin_top + plot_h + 20}" text-anchor="middle" font-size="11" fill="#64748b">{val:.1f}</text>')

    # Axes
    svg.append(f'<line x1="{margin_left}" y1="{margin_top}" x2="{margin_left}" y2="{margin_top + plot_h}" stroke="#334155" stroke-width="1.5" />')
    svg.append(f'<line x1="{margin_left}" y1="{margin_top + plot_h}" x2="{margin_left + plot_w}" y2="{margin_top + plot_h}" stroke="#334155" stroke-width="1.5" />')
    svg.append(f'<text x="{margin_left + plot_w / 2}" y="{height - 20}" text-anchor="middle" font-size="13" font-weight="600" fill="#1e293b">Compression Throughput (MB/s) [Higher is Better]</text>')
    svg.append(f'<text transform="rotate(-90)" x="-{margin_top + plot_h / 2}" y="25" text-anchor="middle" font-size="13" font-weight="600" fill="#1e293b">Compression Ratio (CR) [Higher is Better]</text>')

    # Pareto envelope
    sorted_pts = sorted(results, key=lambda r: r["comp_speed_mb_s"]["median"], reverse=True)
    pareto_pts = []
    max_y_seen = -float('inf')
    for r in sorted_pts:
        cr = r["compression_ratio"]
        if cr >= max_y_seen:
            pareto_pts.append(r)
            max_y_seen = cr
    pareto_pts.sort(key=lambda r: r["comp_speed_mb_s"]["median"])

    if len(pareto_pts) > 1:
        path_data = " ".join([f'{"M" if i == 0 else "L"} {to_screen_x(p["comp_speed_mb_s"]["median"]):.1f} {to_screen_y(p["compression_ratio"]):.1f}' for i, p in enumerate(pareto_pts)])
        svg.append(f'<path d="{path_data}" fill="none" stroke="#dc2626" stroke-width="2" stroke-dasharray="4,4" />')

    # Points
    for r in results:
        sx = to_screen_x(r["comp_speed_mb_s"]["median"])
        sy = to_screen_y(r["compression_ratio"])
        is_zur = "ZUR" in r["display_name"]
        col = "#2563eb" if is_zur else "#64748b"
        radius = 6 if is_zur else 4.5
        svg.append(f'<circle cx="{sx}" cy="{sy}" r="{radius}" fill="{col}" stroke="#ffffff" stroke-width="1.5" />')
        label = r["display_name"].replace("TAR.", "").replace("Profile: ", "")
        svg.append(f'<text x="{sx + 8}" y="{sy + 3}" font-size="10" font-weight="{"bold" if is_zur else "normal"}" fill="{"#1d4ed8" if is_zur else "#334155"}">{label}</text>')

    # Legend
    lx = width - margin_right + 15
    ly = margin_top + 20
    svg.append(f'<rect x="{lx}" y="{ly}" width="135" height="95" fill="#f8fafc" stroke="#e2e8f0" rx="4" />')
    svg.append(f'<circle cx="{lx + 15}" cy="{ly + 22}" r="5" fill="#2563eb" />')
    svg.append(f'<text x="{lx + 28}" y="{ly + 26}" font-size="11" font-weight="600" fill="#0f172a">URU / ZUR</text>')
    svg.append(f'<circle cx="{lx + 15}" cy="{ly + 45}" r="4.5" fill="#64748b" />')
    svg.append(f'<text x="{lx + 28}" y="{ly + 49}" font-size="11" fill="#475569">Baselines</text>')
    svg.append(f'<line x1="{lx + 10}" y1="{ly + 68}" x2="{lx + 22}" y2="{ly + 68}" stroke="#dc2626" stroke-width="2" stroke-dasharray="3,3" />')
    svg.append(f'<text x="{lx + 28}" y="{ly + 72}" font-size="11" fill="#dc2626">Pareto Frontier</text>')

    svg.append('</svg>')
    output_path.write_text("\n".join(svg), encoding="utf-8")
    print(f"✔ Pareto visualization saved: {output_path}")


def get_methods_suite(track: str = "structure-blind"):
    methods = [
        # 1. ZIP (Deflate L6)
        ("zip_deflate", "ZIP (Deflate L6)", ["{URU_BIN}", "a", "-l", "6", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".zip"),
        # 2. TAR.GZ (Gzip L6)
        ("tar_gz", "TAR.GZ (Gzip L6)", ["{URU_BIN}", "a", "-l", "6", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".tar.gz"),
        # 3. TAR.ZST (Zstd L3)
        ("tar_zst_l3", "TAR.ZST (Zstd L3)", ["{URU_BIN}", "a", "-l", "3", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".tar.zst"),
        # 4. TAR.ZST (Zstd L6)
        ("tar_zst_l6", "TAR.ZST (Zstd L6)", ["{URU_BIN}", "a", "-l", "6", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".tar.zst"),
        # 5. TAR.XZ (LZMA2 L6 Multithreaded)
        ("tar_xz", "TAR.XZ (LZMA2 L6)", ["tar", "-I", "xz -T0 -6", "-cf", "{ARCHIVE}", "-C", "{INPUT_DIR}", "."], ["tar", "-xf", "{ARCHIVE}", "-C", "{EXTRACT_DIR}"], ".tar.xz"),
    ]

    # 6. Official 7-Zip
    if BIN_7Z.exists():
        methods.append(("7z_lzma2_l9", "7-Zip (LZMA2 L9 Solid)", ["{BIN_7Z}", "a", "-mx=9", "-ms=on", "-mmt=on", "-r", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{BIN_7Z}", "x", "-y", "-o{EXTRACT_DIR}", "{ARCHIVE}"], ".7z"))

    # 7. Official WinRAR
    if BIN_RAR.exists():
        methods.append(("rar5_m5", "WinRAR (RAR5 M5 Solid)", ["{BIN_RAR}", "a", "-m5", "-s", "-r", "-y", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{BIN_RAR}", "x", "-y", "{ARCHIVE}", "{EXTRACT_DIR}/"], ".rar"))

    # 8-10. URU ZUR (Profiles: Fast, Balanced, Ultra-Dense)
    methods.append(("zur_fast", "ZUR (Profile: Fast)", ["{URU_BIN}", "a", "--profile", "fast", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".zur"))
    methods.append(("zur_balanced", "ZUR (Profile: Balanced)", ["{URU_BIN}", "a", "--profile", "balanced", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".zur"))
    methods.append(("zur_ultra", "ZUR (Profile: Ultra-Dense)", ["{URU_BIN}", "a", "--profile", "ultra-dense", "{ARCHIVE}", "{INPUT_ENTRIES}"], ["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"], ".zur"))

    return methods


def main():
    parser = argparse.ArgumentParser(description="DungBeetle26 Academic Benchmark Driver")
    parser.add_argument("--tier", choices=["compact", "standard", "extended"], default="compact", help="Target tier to benchmark")
    parser.add_argument("--track", choices=["structure-blind", "structure-aware", "all"], default="structure-blind", help="Scoring track")
    parser.add_argument("--by-category", action="store_true", help="Run fine-grained evaluation per individual category directory")
    parser.add_argument("--iterations", type=int, default=2, help="Measured iterations (excluding warm-up)")
    parser.add_argument("--core", type=int, default=None, help="Pinned core ID (default: all cores)")
    parser.add_argument("--ramdisk", type=Path, default=RAMDISK_DIR, help="Path to RAM disk tmpfs")
    args = parser.parse_args()

    check_prerequisites()
    RESULTS_DIR.mkdir(parents=True, exist_ok=True)
    tier_path = TIERS_DIR / args.tier

    if not tier_path.exists():
        print(f"Notice: Tier {args.tier} not staged. Running fetch_dungbeetle.py...")
        subprocess.check_call([sys.executable, str(DB26_ROOT / "fetch_dungbeetle.py"), "--tier", args.tier])

    runner = DB26BenchmarkRunner(ramdisk=args.ramdisk, core_id=args.core, iterations=args.iterations)
    methods = get_methods_suite(args.track)

    if args.by_category:
        categories = sorted([d for d in tier_path.iterdir() if d.is_dir()])
        print(f"\n==================================================================")
        print(f"Running Per-Category Breakdown for Tier [{args.tier.upper()}]: {len(categories)} categories")
        print(f"==================================================================")
        for cat_dir in categories:
            cat_name = cat_dir.name
            for fmt_id, disp_name, comp_tmpl, decomp_tmpl, sfx in methods:
                runner.benchmark_method(
                    tier_name=args.tier,
                    corpus_dir=cat_dir,
                    format_id=fmt_id,
                    display_name=disp_name,
                    comp_cmd_template=comp_tmpl,
                    decomp_cmd_template=decomp_tmpl,
                    archive_suffix=sfx,
                    category_label=cat_name,
                    comp_cwd=cat_dir,
                )

        # Save per-category breakdown
        cat_json = RESULTS_DIR / f"db26_{args.tier}_category_breakdown.json"
        cat_csv = RESULTS_DIR / f"db26_{args.tier}_category_breakdown.csv"
        with open(cat_json, "w", encoding="utf-8") as f:
            json.dump({"tier": args.tier, "category_results": runner.category_results}, f, indent=2)

        with open(cat_csv, "w", encoding="utf-8") as f:
            f.write("Category,Format,CompressedBytes,CR,bpb,CompSpeed_MBs,DecompSpeed_MBs\n")
            for cat, recs in runner.category_results.items():
                for r in recs:
                    f.write(f"{cat},{r['display_name']},{r['compressed_bytes']},{r['compression_ratio']},{r['bits_per_byte']},{r['comp_speed_mb_s']['median']},{r['decomp_speed_mb_s']['median']}\n")
        print(f"\n✔ Category breakdown saved: {cat_json} and {cat_csv}")

    else:
        # Unified tier benchmark
        print(f"\n==================================================================")
        print(f"Running Unified Tier Benchmark for [{args.tier.upper()}]: {len(methods)} methods")
        print(f"==================================================================")
        for fmt_id, disp_name, comp_tmpl, decomp_tmpl, sfx in methods:
            runner.benchmark_method(
                tier_name=args.tier,
                corpus_dir=tier_path,
                format_id=fmt_id,
                display_name=disp_name,
                comp_cmd_template=comp_tmpl,
                decomp_cmd_template=decomp_tmpl,
                archive_suffix=sfx,
                comp_cwd=tier_path,
            )

        out_json = RESULTS_DIR / f"db26_{args.tier}_results.json"
        out_csv = RESULTS_DIR / f"db26_{args.tier}_results.csv"
        out_tex = RESULTS_DIR / f"db26_{args.tier}_table.tex"
        out_svg = RESULTS_DIR / f"db26_{args.tier}_pareto.svg"

        with open(out_json, "w", encoding="utf-8") as f:
            json.dump({"tier": args.tier, "track": args.track, "results": runner.results}, f, indent=2)
        print(f"\n✔ Structured JSON saved: {out_json}")

        with open(out_csv, "w", encoding="utf-8") as f:
            headers = [
                "Tier", "Format", "CompressedBytes", "CR", "bpb", "SpaceSavingPct",
                "CompSpeed_Median_MBs", "DecompSpeed_Median_MBs", "PeakRSS_MB", "Integrity"
            ]
            f.write(",".join(headers) + "\n")
            for r in runner.results:
                f.write(f"{r['tier']},{r['display_name']},{r['compressed_bytes']},{r['compression_ratio']},{r['bits_per_byte']},{r['space_saving_pct']},{r['comp_speed_mb_s']['median']},{r['decomp_speed_mb_s']['median']},{r['peak_rss_mb']['median']},{r['integrity_sha256']}\n")
        print(f"✔ CSV summary saved: {out_csv}")

        generate_latex_table(runner.results, out_tex)
        generate_pareto_svg(runner.results, out_svg)


if __name__ == "__main__":
    main()
