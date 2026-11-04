#!/usr/bin/env python3
"""
Academic Benchmarking & Global Reproducibility Framework for URU & ZUR
-----------------------------------------------------------------------
Executes controlled, statistically rigorous empirical benchmarks across
canonical corpora (Canterbury, Silesia, Enwik8, Workspace) comparing baseline
formats (ZIP/Deflate, TAR.GZ, TAR.ZST, TAR.XZ/LZMA2, 7-Zip LZMA2, WinRAR RAR5)
against URU / ZUR profiles.

Methodological Controls:
  - Hardware isolation: taskset CPU pinning to isolated physical core
  - I/O isolation: execution within Linux tmpfs RAM disk (/dev/shm)
  - Statistical rigor: N repeated trials with cold cache run discarded
  - Bit-for-bit integrity: SHA-256 verification after every decompression
  - Reporting: Median, IQR, Mean, Standard Deviation, 95% Confidence Interval

Author: Saleesh (https://github.com/saleesh4u)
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
URU_BIN = REPO_ROOT / "URU Utility" / "target" / "release" / "uru"
CORPORA_DIR = REPO_ROOT / "benchmarks" / "corpora"
DEFAULT_RAMDISK = Path("/dev/shm/uru_bench")
RESULTS_JSON = REPO_ROOT / "benchmarks" / "academic_results.json"
RESULTS_CSV = REPO_ROOT / "benchmarks" / "academic_results.csv"

BIN_7Z = REPO_ROOT / "benchmarks" / "bin" / "7zz"
BIN_RAR = REPO_ROOT / "benchmarks" / "bin" / "rar"


def check_prerequisites():
    if not URU_BIN.exists():
        sys.exit(f"ERROR: URU release binary not found at {URU_BIN}. Build with 'cargo build --release -p uru-cli'.")
    if not CORPORA_DIR.exists():
        print(f"Warning: Corpora directory {CORPORA_DIR} does not exist. Fetching corpora...")
        subprocess.check_call(["bash", str(REPO_ROOT / "benchmarks" / "fetch_corpora.sh")])
    if not BIN_7Z.exists() or not BIN_RAR.exists():
        print("Notice: 7-Zip or RAR binaries not found in benchmarks/bin. Fetching...")
        subprocess.check_call(["bash", str(REPO_ROOT / "benchmarks" / "fetch_tools.sh")])


def get_system_metadata() -> Dict[str, Any]:
    meta = {
        "os": platform.system(),
        "kernel": platform.release(),
        "arch": platform.machine(),
        "cpu_count": os.cpu_count(),
        "python_version": platform.python_version(),
        "uru_version": "0.4.2-beta",
        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    }
    cpuinfo = Path("/proc/cpuinfo")
    if cpuinfo.exists():
        for line in cpuinfo.read_text().splitlines():
            if line.startswith("model name"):
                meta["cpu_model"] = line.split(":", 1)[1].strip()
                break
    meminfo = Path("/proc/meminfo")
    if meminfo.exists():
        for line in meminfo.read_text().splitlines():
            if line.startswith("MemTotal:"):
                meta["mem_total_kb"] = int(line.split()[1])
                meta["mem_total_gb"] = round(meta["mem_total_kb"] / (1024 * 1024), 2)
                break
    return meta


def compute_directory_sha256(directory: Path) -> Dict[str, str]:
    """Returns mapping of relative path -> SHA256 hex digest for all regular files."""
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
    """Returns total uncompressed bytes of all files in directory."""
    return sum(p.stat().st_size for p in directory.rglob("*") if p.is_file())


def calculate_stats(data: List[float]) -> Dict[str, float]:
    """Computes median, IQR, mean, stddev, and 95% CI."""
    if not data:
        return {"median": 0.0, "iqr": 0.0, "mean": 0.0, "std": 0.0, "ci95": 0.0}
    s = sorted(data)
    n = len(s)
    
    # Median
    if n % 2 == 1:
        med = s[n // 2]
    else:
        med = (s[n // 2 - 1] + s[n // 2]) / 2.0
    
    # Quartiles (Q1, Q3)
    q1 = s[n // 4]
    q3 = s[(3 * n) // 4]
    iqr = q3 - q1
    
    # Mean & Stddev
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
    """
    Executes command with taskset core pinning, cwd support, and resource tracking.
    Returns (returncode, elapsed_seconds, peak_rss_mb).
    """
    if core_id is not None and shutil.which("taskset"):
        cmd = ["taskset", "-c", str(core_id)] + cmd

    start = time.perf_counter()
    p = subprocess.Popen(
        cmd,
        cwd=str(cwd) if cwd else None,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL
    )
    p.communicate()
    elapsed = time.perf_counter() - start
    
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    peak_rss_mb = round(usage.ru_maxrss / 1024.0, 2)
    return p.returncode, elapsed, peak_rss_mb


class BenchmarkSuite:
    def __init__(self, ramdisk: Path, core_id: int, iterations: int):
        self.ramdisk = ramdisk
        self.core_id = core_id
        self.iterations = iterations
        self.results = []
        self.ramdisk.mkdir(parents=True, exist_ok=True)

    def benchmark_pipeline(
        self,
        corpus_name: str,
        corpus_dir: Path,
        format_id: str,
        display_name: str,
        comp_cmd_template: List[str],
        decomp_cmd_template: List[str],
        archive_suffix: str,
        comp_cwd: Optional[Path] = None,
        decomp_cwd: Optional[Path] = None,
    ):
        print(f"\n[BENCH] Corpus: {corpus_name:<16} | Method: {display_name}")
        
        # 1. Compute ground truth hashes and uncompressed size
        ground_truth = compute_directory_sha256(corpus_dir)
        uncompressed_bytes = compute_directory_size(corpus_dir)
        uncompressed_mb = uncompressed_bytes / (1024 * 1024)

        archive_path = self.ramdisk / f"bench_{corpus_name}_{format_id}{archive_suffix}"
        extract_dir = self.ramdisk / f"extract_{corpus_name}_{format_id}"

        comp_times = []
        decomp_times = []
        comp_rss = []
        decomp_rss = []
        compressed_size = 0
        integrity_ok = True

        total_trials = self.iterations + 1  # 1 warm-up run + N measured runs

        # Get entries inside corpus_dir
        entries = [p.name for p in sorted(corpus_dir.iterdir())]

        for trial in range(total_trials):
            # Clean staging
            if archive_path.exists():
                archive_path.unlink()
            if extract_dir.exists():
                shutil.rmtree(extract_dir)
            extract_dir.mkdir(parents=True, exist_ok=True)

            # Build compression command
            cmd_comp = [
                arg.replace("{ARCHIVE}", str(archive_path))
                   .replace("{INPUT_DIR}", str(corpus_dir))
                   .replace("{URU_BIN}", str(URU_BIN))
                   .replace("{BIN_7Z}", str(BIN_7Z))
                   .replace("{BIN_RAR}", str(BIN_RAR))
                for arg in comp_cmd_template
            ]

            # Replace {INPUT_ENTRIES} if present
            expanded_comp = []
            for arg in cmd_comp:
                if arg == "{INPUT_ENTRIES}":
                    expanded_comp.extend(entries)
                else:
                    expanded_comp.append(arg)

            ret_c, time_c, rss_c = run_command_controlled(expanded_comp, self.core_id, cwd=comp_cwd)
            if ret_c != 0 or not archive_path.exists():
                print(f"  ❌ Compression failed on trial {trial} (rc={ret_c})")
                return

            compressed_size = archive_path.stat().st_size

            # Build decompression command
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
                return

            # Verify integrity
            extracted_hashes = compute_directory_sha256(extract_dir)
            if extracted_hashes != ground_truth:
                print(f"  ❌ Hash verification FAILED on trial {trial}!")
                print(f"     Expected {len(ground_truth)} files, got {len(extracted_hashes)}")
                integrity_ok = False
                break

            if trial == 0:
                print(f"  ├─ Warmup run 0 discarded (comp: {time_c:.3f}s, decomp: {time_d:.3f}s)")
            else:
                comp_times.append(time_c)
                decomp_times.append(time_d)
                comp_rss.append(rss_c)
                decomp_rss.append(rss_d)
                print(f"  ├─ Trial {trial}/{self.iterations}: Comp {time_c:.3f}s ({(uncompressed_mb / time_c):.1f} MB/s) | Decomp {time_d:.3f}s ({(uncompressed_mb / time_d):.1f} MB/s)")

            # Clean output
            if archive_path.exists():
                archive_path.unlink()
            if extract_dir.exists():
                shutil.rmtree(extract_dir)

        if not integrity_ok:
            return

        # Compute derived metrics
        cr = round(uncompressed_bytes / compressed_size, 3)
        bpb = round((compressed_size * 8.0) / uncompressed_bytes, 3)
        space_saving_pct = round((1.0 - (compressed_size / uncompressed_bytes)) * 100.0, 2)
        
        comp_mb_s = [uncompressed_mb / t for t in comp_times]
        decomp_mb_s = [uncompressed_mb / t for t in decomp_times]

        stats_comp_time = calculate_stats(comp_times)
        stats_decomp_time = calculate_stats(decomp_times)
        stats_comp_speed = calculate_stats(comp_mb_s)
        stats_decomp_speed = calculate_stats(decomp_mb_s)
        stats_rss = calculate_stats(comp_rss)

        temporal_asymmetry = round(stats_comp_time["median"] / max(0.0001, stats_decomp_time["median"]), 2)

        record = {
            "corpus": corpus_name,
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
        self.results.append(record)


def main():
    parser = argparse.ArgumentParser(description="URU Academic Benchmarking Suite")
    parser.add_argument("--corpora", nargs="+", default=["canterbury", "workspace_versions"], help="Corpora to evaluate")
    parser.add_argument("--iterations", type=int, default=3, help="Number of measured trials (excluding warm-up)")
    parser.add_argument("--core", type=int, default=2, help="CPU core ID for taskset pinning")
    parser.add_argument("--ramdisk", type=Path, default=DEFAULT_RAMDISK, help="Path to RAM disk tmpfs")
    parser.add_argument("--quick", action="store_true", help="Quick mode (fewer formats/trials)")
    args = parser.parse_args()

    check_prerequisites()

    print("==================================================================")
    print("URU & ZUR Academic Empirical Benchmarking Framework")
    print("Host Environment:")
    meta = get_system_metadata()
    for k, v in meta.items():
        print(f"  {k:<18}: {v}")
    print(f"Iterations per method: {args.iterations} (+1 cold warm-up discarded)")
    print(f"Pinned Core:          {args.core}")
    print(f"Staging RAM Disk:     {args.ramdisk}")
    print("==================================================================")

    suite = BenchmarkSuite(ramdisk=args.ramdisk, core_id=args.core, iterations=args.iterations)

    for corpus in args.corpora:
        corpus_path = CORPORA_DIR / corpus
        if not corpus_path.exists():
            print(f"Skipping missing corpus: {corpus_path}")
            continue

        # Matrix of evaluated formats:
        # 1. ZIP (Deflate level 6)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="zip_deflate",
            display_name="ZIP (Deflate L6)",
            comp_cmd_template=["{URU_BIN}", "a", "-l", "6", "{ARCHIVE}", "{INPUT_ENTRIES}"],
            decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
            archive_suffix=".zip",
            comp_cwd=corpus_path,
        )

        # 2. TAR.GZ (Gzip level 6)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="tar_gz",
            display_name="TAR.GZ (Gzip L6)",
            comp_cmd_template=["{URU_BIN}", "a", "-l", "6", "{ARCHIVE}", "{INPUT_ENTRIES}"],
            decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
            archive_suffix=".tar.gz",
            comp_cwd=corpus_path,
        )

        # 3. TAR.ZST (Zstd level 3 - Fast)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="tar_zst_l3",
            display_name="TAR.ZST (Zstd L3)",
            comp_cmd_template=["{URU_BIN}", "a", "-l", "3", "{ARCHIVE}", "{INPUT_ENTRIES}"],
            decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
            archive_suffix=".tar.zst",
            comp_cwd=corpus_path,
        )

        # 4. TAR.ZST (Zstd level 6 - Balanced)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="tar_zst_l6",
            display_name="TAR.ZST (Zstd L6)",
            comp_cmd_template=["{URU_BIN}", "a", "-l", "6", "{ARCHIVE}", "{INPUT_ENTRIES}"],
            decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
            archive_suffix=".tar.zst",
            comp_cwd=corpus_path,
        )

        # 5. TAR.XZ (LZMA2 level 6)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="tar_xz",
            display_name="TAR.XZ (LZMA2 L6)",
            comp_cmd_template=["tar", "-cJf", "{ARCHIVE}", "-C", "{INPUT_DIR}", "."],
            decomp_cmd_template=["tar", "-xf", "{ARCHIVE}", "-C", "{EXTRACT_DIR}"],
            archive_suffix=".tar.xz",
        )

        # 6. Official 7-Zip (7zz LZMA2 Level 9 Solid)
        if BIN_7Z.exists():
            suite.benchmark_pipeline(
                corpus_name=corpus,
                corpus_dir=corpus_path,
                format_id="7z_lzma2_l9",
                display_name="7-Zip (LZMA2 L9 Solid)",
                comp_cmd_template=["{BIN_7Z}", "a", "-mx=9", "-ms=on", "-r", "{ARCHIVE}", "{INPUT_ENTRIES}"],
                decomp_cmd_template=["{BIN_7Z}", "x", "-y", "-o{EXTRACT_DIR}", "{ARCHIVE}"],
                archive_suffix=".7z",
                comp_cwd=corpus_path,
            )

        # 7. Official WinRAR / RAR (RAR 7.01 M5 Solid)
        if BIN_RAR.exists():
            suite.benchmark_pipeline(
                corpus_name=corpus,
                corpus_dir=corpus_path,
                format_id="rar5_m5",
                display_name="WinRAR (RAR5 M5 Solid)",
                comp_cmd_template=["{BIN_RAR}", "a", "-m5", "-s", "-r", "-y", "{ARCHIVE}", "{INPUT_ENTRIES}"],
                decomp_cmd_template=["{BIN_RAR}", "x", "-y", "{ARCHIVE}", "{EXTRACT_DIR}/"],
                archive_suffix=".rar",
                comp_cwd=corpus_path,
            )

        # 8. URU ZUR (Fast Profile - Zstd L3)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="zur_fast",
            display_name="ZUR (Profile: Fast)",
            comp_cmd_template=["{URU_BIN}", "a", "--profile", "fast", "{ARCHIVE}", "{INPUT_ENTRIES}"],
            decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
            archive_suffix=".zur",
            comp_cwd=corpus_path,
        )

        # 9. URU ZUR (Balanced Profile - Zstd L6)
        suite.benchmark_pipeline(
            corpus_name=corpus,
            corpus_dir=corpus_path,
            format_id="zur_balanced",
            display_name="ZUR (Profile: Balanced)",
            comp_cmd_template=["{URU_BIN}", "a", "--profile", "balanced", "{ARCHIVE}", "{INPUT_ENTRIES}"],
            decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
            archive_suffix=".zur",
            comp_cwd=corpus_path,
        )

        if not args.quick:
            # 10. URU ZUR (Ultra-Dense Profile - Zstd L19)
            suite.benchmark_pipeline(
                corpus_name=corpus,
                corpus_dir=corpus_path,
                format_id="zur_ultra",
                display_name="ZUR (Profile: Ultra-Dense)",
                comp_cmd_template=["{URU_BIN}", "a", "--profile", "ultra-dense", "{ARCHIVE}", "{INPUT_ENTRIES}"],
                decomp_cmd_template=["{URU_BIN}", "x", "{ARCHIVE}", "-o", "{EXTRACT_DIR}"],
                archive_suffix=".zur",
                comp_cwd=corpus_path,
            )

    # Save output artifacts
    output_data = {
        "metadata": meta,
        "results": suite.results,
    }

    with open(RESULTS_JSON, "w", encoding="utf-8") as f:
        json.dump(output_data, f, indent=2)
    print(f"\n✔ Structured JSON results saved to: {RESULTS_JSON}")

    # Generate CSV
    with open(RESULTS_CSV, "w", encoding="utf-8") as f:
        headers = [
            "Corpus", "Format", "CompressedBytes", "CR", "bpb", "SpaceSavingPct",
            "CompSpeed_Median_MBs", "CompSpeed_IQR_MBs", "CompSpeed_CI95_MBs",
            "DecompSpeed_Median_MBs", "DecompSpeed_IQR_MBs", "DecompSpeed_CI95_MBs",
            "PeakRSS_MB", "TemporalAsymmetry", "IntegritySHA256"
        ]
        f.write(",".join(headers) + "\n")
        for r in suite.results:
            row = [
                r["corpus"],
                r["display_name"],
                str(r["compressed_bytes"]),
                str(r["compression_ratio"]),
                str(r["bits_per_byte"]),
                str(r["space_saving_pct"]),
                str(r["comp_speed_mb_s"]["median"]),
                str(r["comp_speed_mb_s"]["iqr"]),
                str(r["comp_speed_mb_s"]["ci95"]),
                str(r["decomp_speed_mb_s"]["median"]),
                str(r["decomp_speed_mb_s"]["iqr"]),
                str(r["decomp_speed_mb_s"]["ci95"]),
                str(r["peak_rss_mb"]["median"]),
                str(r["temporal_asymmetry"]),
                r["integrity_sha256"],
            ]
            f.write(",".join(row) + "\n")
    print(f"✔ CSV summary saved to: {RESULTS_CSV}")

    # Invoke LaTeX table generator and Plotter
    gen_tables_script = REPO_ROOT / "benchmarks" / "generate_latex_tables.py"
    plot_script = REPO_ROOT / "benchmarks" / "plot_pareto_frontiers.py"

    if gen_tables_script.exists():
        subprocess.run([sys.executable, str(gen_tables_script)], check=False)
    if plot_script.exists():
        subprocess.run([sys.executable, str(plot_script)], check=False)


if __name__ == "__main__":
    main()
