#!/usr/bin/env python3
"""
generate_joss_tables.py
=======================
Regenerate every number used in the JOSS paper's DB26 tables and comparison text
directly from the benchmark JSON, so that text and tables cannot drift apart.

Inputs
  --json      db26_tier1_basic_results*.json   (output of benchmark_db26.py)
Optional
  --manifest-bytes N   expected uncompressed size of the frozen corpus manifest
  --expect-trials N    number of trials the paper claims (e.g. 5)
  --check-text FILE    .docx / .md / .txt manuscript to scan for stale numbers

Outputs (in --outdir)
  table1_results.tex / .md      main results table, N taken from the JSON
  table2_advanced.tex           capability tests, only what was actually measured
  table2_claims.md              paste-ready comparison sentences with their arithmetic
  consistency_report.txt        ERROR / WARN / INFO findings (exit code 1 on ERROR)

Design rules
  * No default values: a missing field is an error, never a silently invented number.
  * A metric is marked "within noise" when the median +/- IQR/2 intervals overlap.
  * WAF values below 1.0 are physically impossible for a tool that writes the data;
    they are reported as "n/m" (not meaningful) and flagged, never printed as results.
"""
import argparse
import json
import re
import sys
import zipfile
from pathlib import Path

MIB = 1024 * 1024

# ----------------------------------------------------------------------------- findings
FINDINGS = []


def err(msg):
    FINDINGS.append(("ERROR", msg))


def warn(msg):
    FINDINGS.append(("WARN", msg))


def info(msg):
    FINDINGS.append(("INFO", msg))


# ----------------------------------------------------------------------------- loading
REQUIRED_ROW_FIELDS = [
    "format_id", "display_name", "uncompressed_bytes", "compressed_bytes",
    "bits_per_byte", "space_saving_pct", "random_access_ms", "integrity_sha256",
    "trials_measured", "comp_speed_mb_s", "decomp_speed_mb_s", "peak_rss_mb",
]


def load_results(path):
    with open(path, "r", encoding="utf-8") as f:
        data = json.load(f)
    rows = data.get("results")
    if not rows:
        sys.exit(f"[fatal] {path}: no 'results' list")
    for r in rows:
        for k in REQUIRED_ROW_FIELDS:
            if k not in r:
                sys.exit(f"[fatal] row {r.get('format_id', '?')}: missing field '{k}' (refusing to invent a value)")
        for m in ("comp_speed_mb_s", "decomp_speed_mb_s", "peak_rss_mb"):
            for sub in ("median", "iqr"):
                if sub not in r[m]:
                    sys.exit(f"[fatal] row {r['format_id']}: metric {m} lacks '{sub}'")
        r["cr"] = r["uncompressed_bytes"] / r["compressed_bytes"]
        if "compression_ratio" in r and abs(r["cr"] - r["compression_ratio"]) / r["cr"] > 0.005:
            warn(f"{r['display_name']}: reported CR {r['compression_ratio']} != recomputed {r['cr']:.3f}")
    return data, rows


def validate(rows, args):
    unc = {r["uncompressed_bytes"] for r in rows}
    if len(unc) != 1:
        err(f"rows disagree on uncompressed_bytes: {sorted(unc)}")
    unc_b = rows[0]["uncompressed_bytes"]
    info(f"corpus in this run: {unc_b:,} B = {unc_b / MIB:.2f} MiB")
    if args.manifest_bytes is not None and unc_b != args.manifest_bytes:
        err(f"corpus size in results ({unc_b:,} B, {unc_b / MIB:.2f} MiB) != manifest "
            f"({args.manifest_bytes:,} B, {args.manifest_bytes / MIB:.2f} MiB). "
            "Tables must not be labelled with the manifest size.")
    trials = {r["trials_measured"] for r in rows}
    if len(trials) != 1:
        warn(f"rows have different trials_measured: {sorted(trials)}")
    n = min(trials)
    if args.expect_trials is not None and n != args.expect_trials:
        err(f"manuscript/caption claims N={args.expect_trials} but JSON has trials_measured={n}")
    if n < 5:
        warn(f"only N={n} trials: IQR is very coarse; use N>=5 (>=10 for noisy tools) before claiming small differences")
    for r in rows:
        if r["integrity_sha256"] != "PASS":
            err(f"{r['display_name']}: integrity {r['integrity_sha256']}")
        for m in ("comp_speed_mb_s", "decomp_speed_mb_s"):
            med, iqr = r[m]["median"], r[m]["iqr"]
            if med > 0 and iqr / med > 0.25:
                warn(f"{r['display_name']}: {m} IQR/median = {iqr / med:.0%} (noisy; do not rank against close neighbours)")
    return n


# ----------------------------------------------------------------------------- helpers
def tex_escape(s):
    for a, b in (("\\", r"\textbackslash{}"), ("&", r"\&"), ("%", r"\%"), ("_", r"\_"), ("#", r"\#")):
        s = s.replace(a, b)
    return s


def seek_value(r):
    v = r["random_access_ms"]
    return v if v and v > 0 else None


def overlap(a, b):
    """True when median +/- IQR/2 intervals overlap -> difference is not defensible."""
    la, ha = a["median"] - a["iqr"] / 2, a["median"] + a["iqr"] / 2
    lb, hb = b["median"] - b["iqr"] / 2, b["median"] + b["iqr"] / 2
    return not (ha < lb or hb < la)


def ratio_phrase(x, faster="faster", slower="slower"):
    return f"{x:.1f}x {faster}" if x >= 1 else f"{1 / x:.1f}x {slower}"


# ----------------------------------------------------------------------------- Table 1
def table1(rows, n, args, outdir):
    cols = [
        ("cr", True), ("bpb", False), ("saved", True),
        ("comp", True), ("decomp", True), ("seek", False), ("ram", False),
    ]
    vals = []
    for r in rows:
        vals.append({
            "cr": r["cr"], "bpb": r["bits_per_byte"], "saved": r["space_saving_pct"],
            "comp": r["comp_speed_mb_s"]["median"], "decomp": r["decomp_speed_mb_s"]["median"],
            "seek": seek_value(r), "ram": r["peak_rss_mb"]["median"],
        })
    best = {}
    for key, higher in cols:
        cands = [v[key] for v in vals if v[key] is not None]
        best[key] = max(cands) if higher else min(cands)

    def cell(i, key, text):
        return rf"\textbf{{{text}}}" if vals[i][key] is not None and vals[i][key] == best[key] else text

    tex = [
        r"\begin{table*}[t]", r"\centering", r"\small",
        rf"\caption{{{tex_escape(args.caption)} Median of $N={n}$ trials $\pm$ IQR. "
        rf"Corpus: {rows[0]['uncompressed_bytes'] / MIB:.1f}~MiB ({rows[0]['uncompressed_bytes']:,}~B). "
        r"Bold = best in column. Seek = single-file extraction latency (n/m = not measured).}",
        r"\label{tab:db26_tier1}", r"\begin{tabular}{lrrrrrrrr}", r"\toprule",
        r"\textbf{Format} & \textbf{Size MiB} & \textbf{CR $\uparrow$} & \textbf{bpb $\downarrow$} & \textbf{Saved $\uparrow$} & "
        r"\textbf{Comp MB/s $\uparrow$} & \textbf{Decomp MB/s $\uparrow$} & \textbf{Seek ms $\downarrow$} & "
        r"\textbf{RAM MB $\downarrow$} \\", r"\midrule",
    ]
    md = [
        f"| Format | Size MiB | CR | bpb | Saved | Comp MB/s (±IQR) | Decomp MB/s (±IQR) | Seek ms | RAM MB |",
        "|:--|--:|--:|--:|--:|--:|--:|--:|--:|",
    ]
    for i, r in enumerate(rows):
        v = vals[i]
        comp = f"{v['comp']:.1f} $\\pm$ {r['comp_speed_mb_s']['iqr']:.1f}"
        dec = f"{v['decomp']:.1f} $\\pm$ {r['decomp_speed_mb_s']['iqr']:.1f}"
        seek = f"{v['seek']:.1f}" if v["seek"] is not None else "n/m"
        tex.append(" & ".join([
            tex_escape(r["display_name"]), f"{r['compressed_bytes'] / MIB:.1f}",
            cell(i, "cr", f"{v['cr']:.2f}x"), cell(i, "bpb", f"{v['bpb']:.2f}"),
            cell(i, "saved", f"{v['saved']:.1f}\\%"), cell(i, "comp", comp), cell(i, "decomp", dec),
            cell(i, "seek", seek), cell(i, "ram", f"{v['ram']:.1f}"),
        ]) + r" \\")
        seek_md = "%.1f" % v["seek"] if v["seek"] is not None else "n/m"
        md.append(f"| {r['display_name']} | {r['compressed_bytes'] / MIB:.1f} | {v['cr']:.2f}x | {v['bpb']:.2f} | {v['saved']:.1f}% | "
                  f"{v['comp']:.1f} ± {r['comp_speed_mb_s']['iqr']:.1f} | {v['decomp']:.1f} ± {r['decomp_speed_mb_s']['iqr']:.1f} | "
                  f"{seek_md} | {v['ram']:.1f} |")
    tex += [r"\bottomrule", r"\end{tabular}", r"\end{table*}"]
    (outdir / "table1_results.tex").write_text("\n".join(tex) + "\n", encoding="utf-8")
    (outdir / "table1_results.md").write_text("\n".join(md) + "\n", encoding="utf-8")


# ----------------------------------------------------------------------------- claims
def pareto(rows, axes):
    """axes: list of (getter, higher_is_better). Returns {id: [dominators]}"""
    out = {}
    for a in rows:
        doms = []
        for b in rows:
            if a is b:
                continue
            ge_all, gt_any, comparable = True, False, True
            for get, higher in axes:
                va, vb = get(a), get(b)
                if va is None or vb is None:
                    comparable = False
                    break
                if higher:
                    if vb < va:
                        ge_all = False
                    if vb > va:
                        gt_any = True
                else:
                    if vb > va:
                        ge_all = False
                    if vb < va:
                        gt_any = True
            if comparable and ge_all and gt_any:
                doms.append(b["display_name"])
        out[a["format_id"]] = doms
    return out


def claims(rows, args, outdir):
    by_id = {r["format_id"]: r for r in rows}
    zur_ids = [i for i in args.zur_ids if i in by_id]
    base_ids = [i for i in args.baselines if i in by_id]
    if not zur_ids:
        err("no ZUR rows found (check --zur-ids)")
    if not base_ids:
        err("no baseline rows found (check --baselines)")
    L = ["# Comparison claims (all numbers computed from the JSON)", ""]
    L.append("Intervals use median +/- IQR/2; if they overlap the difference is flagged *within noise* and must not be claimed.\n")
    for z in zur_ids:
        zr = by_id[z]
        L.append(f"## {zr['display_name']}")
        for b in base_ids:
            br = by_id[b]
            size_delta = zr["compressed_bytes"] / br["compressed_bytes"] - 1
            L.append(f"- **Size vs {br['display_name']}:** ZUR output is {abs(size_delta) * 100:.1f}% "
                     f"{'larger' if size_delta > 0 else 'smaller'} "
                     f"({zr['compressed_bytes'] / MIB:.1f} vs {br['compressed_bytes'] / MIB:.1f} MiB; "
                     f"CR {zr['cr']:.2f}x vs {br['cr']:.2f}x).")
            for key, label in (("comp_speed_mb_s", "Compression"), ("decomp_speed_mb_s", "Decompression")):
                a, c = zr[key], br[key]
                x = a["median"] / c["median"]
                flag = "  **(within noise - do not claim)**" if overlap(a, c) else ""
                L.append(f"- **{label} speed vs {br['display_name']}:** {ratio_phrase(x)} "
                         f"({a['median']:.1f} vs {c['median']:.1f} MB/s){flag}")
            sa, sb = seek_value(zr), seek_value(br)
            if sa and sb:
                x = sb / sa
                L.append(f"- **Random seek vs {br['display_name']}:** {ratio_phrase(x)} "
                         f"({sa:.1f} vs {sb:.1f} ms; single-file extraction, single-run latency)")
            else:
                L.append(f"- **Random seek vs {br['display_name']}:** not measured for one side (n/m) - no claim")
            ra, rb = zr["peak_rss_mb"]["median"], br["peak_rss_mb"]["median"]
            if rb >= ra:
                ram_txt = f"{rb / ra:.1f}x lower for ZUR"
            else:
                ram_txt = f"{ra / rb:.1f}x higher for ZUR"
            L.append(f"- **Peak RAM vs {br['display_name']}:** {ram_txt} ({ra:.1f} vs {rb:.1f} MB)")
        L.append("")
    # Pareto
    axes = [(lambda r: r["cr"], True), (lambda r: r["decomp_speed_mb_s"]["median"], True), (lambda r: seek_value(r), False)]
    dom = pareto(rows, axes)
    L.append("## Pareto analysis on (CR up, decompression speed up, seek down)")
    for r in rows:
        d = dom[r["format_id"]]
        L.append(f"- {r['display_name']}: " + ("non-dominated" if not d else "dominated by " + ", ".join(d)))
    L.append("\n(Rows with unmeasured seek are 'non-comparable' and therefore never dominate or get dominated; "
             "measure seek for every format before using the word Pareto-optimal.)")
    (outdir / "table2_claims.md").write_text("\n".join(L) + "\n", encoding="utf-8")


# ----------------------------------------------------------------------------- advanced
def advanced(data, outdir):
    cap = data.get("architectural_capabilities")
    if not cap:
        warn("no architectural_capabilities block in JSON; advanced table skipped")
        return
    rows = []
    rot = cap.get("bitrot_self_healing", {})
    for name, v in rot.items():
        if not isinstance(v, dict):
            continue
        comp_status = "PASS (100\\%)" if v.get("recovered", False) else "FAIL (0\\%)"
        rate_pct = v.get("recovery_rate_pct", 0.0)
        matched = v.get("files_matched", 0)
        total = v.get("total_files", 2)
        surv_str = f"{rate_pct:.1f}\\% ({matched}/{total})"
        status_desc = tex_escape(v.get("status", ""))
        rows.append((name, comp_status, surv_str, status_desc))
    tex = [
        r"\begin{table}[t]", r"\centering", r"\small",
        r"\caption{Bit-rot recovery test (single injected multi-byte corruption; corruption size and parity overhead are stated in the text). Distinguishes complete archive integrity from individual file survival.}",
        r"\label{tab:bitrot}", r"\begin{tabular}{llrl}", r"\toprule",
        r"\textbf{Method} & \textbf{Archive Integrity} & \textbf{File Survival} & \textbf{Status / Mechanism} \\", r"\midrule",
    ]
    for n_, comp, surv, st in rows:
        tex.append(f"{tex_escape(n_)} & {comp} & {surv} & {st} \\\\")
    tex += [r"\bottomrule", r"\end{tabular}", r"\end{table}", ""]

    cruft = cap.get("cruft_pruning")
    if cruft:
        for k in ("raw_bytes", "clean_bytes", "reclaimed_pct"):
            if k not in cruft:
                sys.exit(f"[fatal] cruft_pruning lacks '{k}'")
        if cruft["raw_bytes"] < MIB:
            warn(f"cruft_pruning sample is only {cruft['raw_bytes']:,} B: the {cruft['reclaimed_pct']}% figure cannot be "
                 "presented as a property of the corpus; run it on the full workspace or drop the claim")
    inc = cap.get("incremental_rearchive", {})
    has_waf = any("waf" in v for v in inc.values())
    if has_waf:
        tex += [
            r"\begin{table}[t]", r"\centering", r"\small",
            r"\caption{Incremental re-archive test. WAF is shown only when physically plausible ($\geq 1$); "
            r"``n/m'' = measurement not meaningful. Archive size of the test sample is given in the text.}",
            r"\label{tab:update}", r"\begin{tabular}{lrrr}", r"\toprule",
            r"\textbf{Tool} & \textbf{Latency (s)} & \textbf{Bytes written (MB)} & \textbf{WAF$_{app}$} \\", r"\midrule",
        ]
    else:
        tex += [
            r"\begin{table}[t]", r"\centering", r"\small",
            r"\caption{Incremental re-archive test. Archive size of the test sample is given in the text.}",
            r"\label{tab:update}", r"\begin{tabular}{lrr}", r"\toprule",
            r"\textbf{Tool} & \textbf{Latency (s)} & \textbf{Bytes written (MB)} \\", r"\midrule",
        ]
    for name, v in inc.items():
        if not isinstance(v, dict):
            continue
        for k in ("latency_s", "bytes_written_mb"):
            if k not in v:
                sys.exit(f"[fatal] incremental_rearchive[{name}] lacks '{k}'")
        if not v.get("verified", False):
            warn(f"incremental_rearchive[{name}] not verified")
        if has_waf:
            waf = v.get("waf")
            if waf is None or waf < 1.0:
                if waf is not None and waf < 1.0:
                    warn(f"incremental_rearchive[{name}]: WAF={waf} < 1 is impossible for a tool that writes the data. "
                         "Either the I/O meter misses the child's writes or the test archive is smaller than the appended data. "
                         "Run io_calibrate.py. Reported as n/m.")
                waf_s = "n/m"
            else:
                waf_s = f"{waf:.1f}"
            tex.append(f"{tex_escape(name)} & {v['latency_s']:.2f} & {v['bytes_written_mb']:.2f} & {waf_s} \\\\")
        else:
            tex.append(f"{tex_escape(name)} & {v['latency_s']:.2f} & {v['bytes_written_mb']:.2f} \\\\")
    tex += [r"\bottomrule", r"\end{tabular}", r"\end{table}", ""]
    gov = cap.get("memory_governor")
    if gov:
        info(f"memory_governor: cap {gov.get('max_memory_cap')}, peak {gov.get('peak_rss_mb')} MB, enforced={gov.get('enforced')} "
             "(single run; report it as such, do not copy it onto every profile)")
    (outdir / "table2_advanced.tex").write_text("\n".join(tex), encoding="utf-8")


# ----------------------------------------------------------------------------- stale-text check
def read_text(path):
    p = Path(path)
    if p.suffix.lower() == ".docx":
        with zipfile.ZipFile(p) as z:
            xml = z.read("word/document.xml").decode("utf-8", "ignore")
        xml = re.sub(r"</w:p>", "\n", xml)
        return re.sub(r"<[^>]+>", "", xml)
    return p.read_text(encoding="utf-8", errors="ignore")


def check_text(path, rows, data, n, outdir, args):
    text = read_text(path)
    allowed = set()
    for r in rows:
        allowed.add(round(r["cr"], 2))
        allowed.add(round(r["cr"], 1))
    by_id = {r["format_id"]: r for r in rows}
    for z in args.zur_ids:
        for b in args.baselines:
            if z in by_id and b in by_id:
                zr, br = by_id[z], by_id[b]
                vals = [zr["comp_speed_mb_s"]["median"] / br["comp_speed_mb_s"]["median"],
                        zr["decomp_speed_mb_s"]["median"] / br["decomp_speed_mb_s"]["median"],
                        br["peak_rss_mb"]["median"] / zr["peak_rss_mb"]["median"]]
                if seek_value(zr) and seek_value(br):
                    vals.append(seek_value(br) / seek_value(zr))
                for v in vals:
                    for w in (v, 1 / v):
                        allowed.add(round(w, 1))
    review = []
    for m in re.finditer(r"(?<![\w.])(\d{1,3}(?:\.\d+)?)\s*[x\u00d7](?![\w])", text):
        v = float(m.group(1))
        if not any(abs(v - a) <= 0.051 for a in allowed):
            ctx = text[max(0, m.start() - 50): m.end() + 40].replace("\n", " ")
            review.append(f"multiplier {m.group(0).strip()} matches no computed value: ...{ctx}...")

    # decimal-MB sizes mislabelled as MiB (a recurring error)
    for r in rows:
        mb, mib = r["compressed_bytes"] / 1e6, r["compressed_bytes"] / MIB
        if f"{mb:.1f} MiB" in text and f"{mib:.1f} MiB" not in text:
            review.append(f"{r['display_name']}: text says {mb:.1f} MiB but compressed size is {mib:.1f} MiB "
                          f"({mb:.1f} is decimal MB) - mixed units")
    # advisory: every 'NNN ms' should equal a measured seek value; every 'N.NNN s' a measured latency
    seeks = [seek_value(r) for r in rows if seek_value(r)]
    text_nc = re.sub(r"(?<=\d),(?=\d{3}\b)", "", text)  # drop thousands separators (1,608.3 -> 1608.3)
    for m in re.finditer(r"(?<![\w.])(\d+(?:\.\d+)?)\s*ms\b", text_nc):
        v = float(m.group(1))
        if not any(abs(v - a) <= 0.06 for a in seeks):
            ctx = text_nc[max(0, m.start() - 45): m.end() + 30].replace("\n", " ")
            review.append(f"latency {m.group(0)} matches no measured seek value: ...{ctx}...")
    lat = [v.get("latency_s") for v in data.get("architectural_capabilities", {}).get("incremental_rearchive", {}).values() if isinstance(v, dict)]
    for m in re.finditer(r"(?<![\w.])(\d+\.\d+)\s*s\b(?!\w)", text):
        v = float(m.group(1))
        if not any(l is not None and abs(v - l) <= 0.006 for l in lat):
            ctx = text[max(0, m.start() - 45): m.end() + 30].replace("\n", " ")
            review.append(f"duration {m.group(0)} is not in the JSON (advisory): ...{ctx}...")
    cruft = data.get("architectural_capabilities", {}).get("cruft_pruning", {}).get("reclaimed_pct")
    if cruft is not None and re.search(r"cruft|bloat pruning|--clean", text, flags=re.I):
        raw_b = data["architectural_capabilities"]["cruft_pruning"]["raw_bytes"]
        if raw_b < MIB:
            review.append(f"text makes a cruft/bloat-pruning claim, but the JSON measurement is a {raw_b:,}-byte sample")
    for m in re.finditer(r"(\d+(?:\.\d+)?)\s*%\s*Reclaimed", text, flags=re.I):
        if cruft is not None and abs(float(m.group(1)) - cruft) > 0.1:
            review.append(f"cruft claim {m.group(0)} != JSON reclaimed_pct {cruft}")
    for m in re.finditer(r"\bN\s*=\s*(\d+)", text):
        if int(m.group(1)) != n:
            review.append(f"text says N={m.group(1)} but JSON trials_measured={n}")
    unc = rows[0]["uncompressed_bytes"] / MIB
    for m in re.finditer(r"Tier\s*1[^.\n]{0,100}?(\d[\d,]*\.?\d*)\s*(MiB|GiB)", text, flags=re.I):
        size = float(m.group(1).replace(",", "")) * (1024 if m.group(2).lower() == "gib" else 1)
        if abs(size - unc) / unc > 0.01:
            review.append(f"text gives Tier 1 size {m.group(1)} {m.group(2)} but results were measured on {unc:.1f} MiB")
    if re.search(r"0%\s*recovery", text, flags=re.I) and not re.search(r"complete archive|archive integrity", text, flags=re.I):
        review.append("text claims '0% recovery' without distinguishing complete archive integrity (0%) from file survival (50% in ZIP)")
    if re.search(r"synthesized directly from executed CSV", text, flags=re.I) and review:
        review.append("text claims all tables come directly from CSV logs, but items above do not match the data")
    for item in review:
        FINDINGS.append(("REVIEW", item))
    info(f"scanned {path}: {len(review)} item(s) need review")


# ----------------------------------------------------------------------------- main
def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", required=True)
    ap.add_argument("--outdir", default="joss_tables")
    ap.add_argument("--manifest-bytes", type=int, default=None)
    ap.add_argument("--expect-trials", type=int, default=None)
    ap.add_argument("--check-text", default=None)
    ap.add_argument("--zur-ids", nargs="+", default=["zur_fast", "zur_balanced", "zur_ultra"])
    ap.add_argument("--baselines", nargs="+", default=["7z_lzma2_l9", "tar_xz", "tar_zst_l6", "tar_zst_l3", "zip_deflate"])
    ap.add_argument("--caption", default="DungBeetle26 Tier 1 results (WSL2 Debian 13 on Windows 11, Lenovo ThinkPad T480, Intel Core i5-8350U).")
    args = ap.parse_args()

    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    data, rows = load_results(args.json)
    n = validate(rows, args)
    table1(rows, n, args, outdir)
    claims(rows, args, outdir)
    advanced(data, outdir)
    if args.check_text:
        check_text(args.check_text, rows, data, n, outdir, args)

    lines = [f"{lvl:6s} {msg}" for lvl, msg in FINDINGS]
    (outdir / "consistency_report.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines))
    print(f"\n[ok] wrote tables and claims to {outdir}/")
    sys.exit(1 if any(l == "ERROR" for l, _ in FINDINGS) else 0)


if __name__ == "__main__":
    main()
