#!/usr/bin/env python3
"""
ablate_density_gap.py  (v2)
===========================
Measure how much compression density is lost by making blocks independently decodable
(the price of random access), and which remedies recover it.

The v1 script ran the *same* command six times and varied nothing.  This version has two
modes, each of which really changes the variable under study.

MODE sim  (tool-independent, works today, needs no URU flags)
  Builds a deterministic tar stream of a corpus category, then compares
     solid          : one compression stream over the whole category (the 7-Zip/xz situation)
     independent    : the same bytes cut into B-sized blocks, each compressed on its own
     independent+dict (zstd only): independent blocks that share one trained dictionary
  for several block sizes B, codecs and file orderings.  The result is the density
  penalty of block independence and how much of it a shared dictionary recovers.
  It isolates "independent blocks + entropy coder"; CDC dedup and SimHash are URU-specific
  and are covered by mode uru.

MODE uru  (drives the real binary; you supply the knobs)
  Runs variants defined in a JSON file ([{"name": "...", "args": [...]}, ...]) over each
  category with N trials, interleaved in random order.  Every archive is round-trip verified
  (SHA-256 tree hash); seek latency is measured on K seeded-random files and counted only if
  the extracted bytes match the source; determinism (same input -> same archive bytes) is
  checked.  Use --discover to list candidate flags from `uru --help`.

Examples
  python3 ablate_density_gap.py sim --corpus /mnt/f/Corpus/tier1_basic --categories ALL \\
        --block-mib 0.0625 0.25 1 4 16 64 --codecs zstd3 zstd19 xz6 --order natural ext random
  python3 ablate_density_gap.py uru --discover --uru-bin ./target/release/uru
  python3 ablate_density_gap.py uru --uru-bin ./target/release/uru --corpus DIR \\
        --categories 01_source_code_repo --variants variants.json --trials 5 --seek-files 25 \\
        --determinism --core 2
"""
import argparse
import csv
import hashlib
import json
import lzma
import os
import platform
import random
import shutil
import statistics
import subprocess
import sys
import tarfile
import tempfile
import time
import zlib
from pathlib import Path

MIB = 1024 * 1024
ZSTD = shutil.which("zstd")


# ============================================================================ common
def category_dirs(corpus: Path, wanted):
    subs = sorted(p for p in corpus.iterdir() if p.is_dir())
    if wanted == ["ALL"]:
        return [(p.name, p) for p in subs] + [("__whole_corpus__", corpus)]
    out = []
    for w in wanted:
        p = corpus / w
        if not p.is_dir():
            sys.exit(f"[fatal] category not found: {p}")
        out.append((w, p))
    return out


def dir_files(src: Path):
    return sorted(p for p in src.rglob("*") if p.is_file())


def tree_hash(root: Path):
    h = hashlib.sha256()
    for p in sorted(root.rglob("*")):
        if p.is_file():
            fh = hashlib.sha256()
            with open(p, "rb") as f:
                while chunk := f.read(1 << 20):
                    fh.update(chunk)
            h.update(p.relative_to(root).as_posix().encode() + b"\0" + fh.digest())
    return h.hexdigest()


def file_sha(path: Path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            h.update(chunk)
    return h.hexdigest()


def quantile(vals, q):
    s = sorted(vals)
    if not s:
        return float("nan")
    pos = (len(s) - 1) * q
    lo, hi = int(pos), min(int(pos) + 1, len(s) - 1)
    return s[lo] + (s[hi] - s[lo]) * (pos - lo)


def med_iqr(vals):
    return statistics.median(vals), quantile(vals, 0.75) - quantile(vals, 0.25)


def env_snapshot(args, uru_bin=None):
    cpu = ""
    try:
        for line in open("/proc/cpuinfo"):
            if line.startswith("model name"):
                cpu = line.split(":", 1)[1].strip()
                break
    except OSError:
        pass
    snap = {
        "date": time.strftime("%Y-%m-%d %H:%M:%S"), "platform": platform.platform(), "cpu": cpu,
        "python": platform.python_version(), "loadavg": os.getloadavg() if hasattr(os, "getloadavg") else None,
        "zstd": subprocess.run([ZSTD, "--version"], capture_output=True, text=True).stdout.strip() if ZSTD else None,
        "core": getattr(args, "core", None),
    }
    if uru_bin:
        for flag in ("--version", "-V"):
            r = subprocess.run([uru_bin, flag], capture_output=True, text=True)
            if r.returncode == 0 and r.stdout.strip():
                snap["uru_version"] = r.stdout.strip()
                break
        repo = getattr(args, "uru_repo", None)
        if repo:
            g = subprocess.run(["git", "-C", repo, "rev-parse", "HEAD"], capture_output=True, text=True)
            snap["uru_git_commit"] = g.stdout.strip() if g.returncode == 0 else "unknown"
    return snap


# ============================================================================ sim mode
def build_tar(src: Path, order, seed, out_path: Path, max_bytes):
    files = dir_files(src)
    if order == "ext":
        files.sort(key=lambda p: (p.suffix.lower(), p.as_posix()))
    elif order == "random":
        random.Random(seed).shuffle(files)
    total, n = 0, 0
    with tarfile.open(out_path, "w", format=tarfile.GNU_FORMAT) as tf:
        for p in files:
            size = p.stat().st_size
            if max_bytes and total + size > max_bytes and n > 0:
                break
            ti = tf.gettarinfo(str(p), arcname=p.relative_to(src).as_posix())
            ti.mtime, ti.uid, ti.gid, ti.uname, ti.gname, ti.mode = 0, 0, 0, "", "", 0o644
            with open(p, "rb") as f:
                tf.addfile(ti, f)
            total += size
            n += 1
    return n, out_path.stat().st_size, n < len(files)


def iter_blocks(path: Path, block_bytes):
    with open(path, "rb") as f:
        while True:
            b = f.read(block_bytes)
            if not b:
                return
            yield b


def stdlib_compress(codec, data):
    if codec == "zlib6":
        return zlib.compress(data, 6)
    if codec == "xz6":
        return lzma.compress(data, format=lzma.FORMAT_XZ, preset=6)
    if codec == "xz9e":
        return lzma.compress(data, format=lzma.FORMAT_XZ, preset=9 | lzma.PRESET_EXTREME)
    raise ValueError(codec)


def zstd_level(codec):
    return {"zstd1": 1, "zstd3": 3, "zstd9": 9, "zstd19": 19}[codec]


def solid_size(codec, tar_path: Path):
    """Single-stream size of the whole tar."""
    if codec.startswith("zstd"):
        cmd = [ZSTD, "-q", "-c", "-T1", f"-{zstd_level(codec)}"]
        if codec == "zstd19":
            cmd.append("--long=27")  # fair solid reference: large window
        cmd.append(str(tar_path))
        p = subprocess.Popen(cmd, stdout=subprocess.PIPE)
        total = 0
        while chunk := p.stdout.read(1 << 20):
            total += len(chunk)
        p.wait()
        return total
    if codec == "zlib6":
        c = zlib.compressobj(6)
    else:
        c = lzma.LZMACompressor(format=lzma.FORMAT_XZ, preset=(6 if codec == "xz6" else 9 | lzma.PRESET_EXTREME))
    total = 0
    for b in iter_blocks(tar_path, 8 * MIB):
        total += len(c.compress(b))
    return total + len(c.flush())


def zstd_batch(files, level, outdir: Path, dict_path=None):
    total = 0
    for i in range(0, len(files), 1500):
        batch = files[i:i + 1500]
        cmd = [ZSTD, "-q", f"-{level}", "-T1", "-f", "--no-progress", "--output-dir-flat", str(outdir)]
        if dict_path:
            cmd += ["-D", str(dict_path)]
        subprocess.run(cmd + [str(f) for f in batch], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for f in files:
        total += (outdir / (f.name + ".zst")).stat().st_size
    return total


def independent_size(codec, tar_path: Path, block_bytes, tmp: Path, frame_overhead, use_dict, dict_kib):
    """Return (indep_bytes, n_blocks, dict_total_bytes_or_None)."""
    if not codec.startswith("zstd"):
        total, n = 0, 0
        empty = len(stdlib_compress(codec, b""))
        for b in iter_blocks(tar_path, block_bytes):
            total += len(stdlib_compress(codec, b)) - empty + frame_overhead
            n += 1
        return total, n, None
    work = tmp / "blocks"
    shutil.rmtree(work, ignore_errors=True)
    (work / "in").mkdir(parents=True)
    (work / "out").mkdir()
    files = []
    for i, b in enumerate(iter_blocks(tar_path, block_bytes)):
        f = work / "in" / f"b{i:07d}"
        f.write_bytes(b)
        files.append(f)
    level = zstd_level(codec)
    empty_f = work / "empty"
    empty_f.write_bytes(b"")
    subprocess.run([ZSTD, "-q", f"-{level}", "-f", "--output-dir-flat", str(work / "out"), str(empty_f)], check=True)
    empty = (work / "out" / "empty.zst").stat().st_size
    total = zstd_batch(files, level, work / "out") - empty * len(files) + frame_overhead * len(files)
    dict_total = None
    if use_dict and len(files) >= 20:
        halves = (files[0::2], files[1::2])
        dict_total = 0
        dict_size = 0
        for train, test in ((halves[0], halves[1]), (halves[1], halves[0])):
            d = work / "dict.bin"
            subprocess.run([ZSTD, "--train", "-q", f"--maxdict={dict_kib * 1024}", "-o", str(d)]
                           + [str(f) for f in train[:2000]], check=True,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            dict_size = max(dict_size, d.stat().st_size)
            out2 = work / "out_dict"
            shutil.rmtree(out2, ignore_errors=True)
            out2.mkdir()
            dict_total += zstd_batch(test, level, out2, dict_path=d) - empty * len(test) + frame_overhead * len(test)
        dict_total += dict_size  # one dictionary stored once in the archive
    shutil.rmtree(work, ignore_errors=True)
    return total, len(files), dict_total


def run_sim(args):
    corpus = Path(args.corpus)
    tmp = Path(args.tmp or tempfile.mkdtemp(prefix="ablate_sim_"))
    tmp.mkdir(parents=True, exist_ok=True)
    codecs = []
    for c in args.codecs:
        if c.startswith("zstd") and not ZSTD:
            print(f"[skip] codec {c}: zstd binary not found")
            continue
        codecs.append(c)
    if not codecs:
        sys.exit("[fatal] no usable codecs")
    rows = []
    for cat, src in category_dirs(corpus, args.categories):
        if not dir_files(src):
            continue
        for order in args.order:
            tar_path = tmp / "stream.tar"
            n_files, raw, truncated = build_tar(src, order, args.seed, tar_path, int(args.max_mib * MIB) if args.max_mib else None)
            print(f"\n== {cat} | order={order} | {n_files} files | {raw / MIB:.1f} MiB tar" + (" (truncated by --max-mib)" if truncated else ""))
            for codec in codecs:
                t0 = time.perf_counter()
                solid = solid_size(codec, tar_path)
                print(f"   {codec:7s} solid          : {solid / MIB:9.2f} MiB   CR {raw / solid:6.2f}x   ({time.perf_counter() - t0:.1f}s)")
                for bm in args.block_mib:
                    bb = max(4096, int(bm * MIB))
                    t1 = time.perf_counter()
                    indep, nblk, dtot = independent_size(codec, tar_path, bb, tmp, args.frame_overhead,
                                                         args.dict and codec.startswith("zstd"), args.dict_kib)
                    pen = (indep / solid - 1) * 100
                    dpen = (dtot / solid - 1) * 100 if dtot else None
                    rows.append({
                        "category": cat, "order": order, "codec": codec, "block_mib": bm, "blocks": nblk,
                        "tar_bytes": raw, "solid_bytes": solid, "independent_bytes": indep,
                        "penalty_pct": round(pen, 2), "dict_bytes": dtot,
                        "dict_penalty_pct": round(dpen, 2) if dpen is not None else None,
                        "truncated": truncated, "seconds": round(time.perf_counter() - t1, 1),
                    })
                    dtxt = f"   +dict {dpen:+6.2f}%" if dpen is not None else ""
                    print(f"   {codec:7s} blocks {bm:>7g} MiB: {indep / MIB:9.2f} MiB   penalty {pen:+6.2f}%{dtxt}   [{nblk} blocks]")
            tar_path.unlink(missing_ok=True)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "density_sim_results.json").write_text(json.dumps({"environment": env_snapshot(args), "rows": rows}, indent=2))
    if rows:
        with open(out / "density_sim_results.csv", "w", newline="") as f:
            w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
            w.writeheader()
            w.writerows(rows)
    print(f"\n[ok] wrote {out}/density_sim_results.json/.csv   (penalty = independent vs solid with the same codec; "
          "block-independence cost only - CDC dedup and SimHash are not simulated)")


# ============================================================================ uru mode
def discover(args):
    keys = ("block", "chunk", "simhash", "cluster", "order", "sort", "dict", "profile", "level", "window", "solid", "dedup", "threads")
    for cmd in ([args.uru_bin, "--help"], [args.uru_bin, "a", "--help"], [args.uru_bin, "add", "--help"]):
        r = subprocess.run(cmd, capture_output=True, text=True)
        text = (r.stdout or "") + (r.stderr or "")
        if not text.strip():
            continue
        print(f"\n$ {' '.join(cmd)}")
        for line in text.splitlines():
            if any(k in line.lower() for k in keys):
                print("   ", line.rstrip())
    print("\nWrite the flags you find into a variants JSON, e.g.\n"
          '  [{"name":"block4","args":["--profile","balanced"]},{"name":"block16","args":["--profile","balanced","<block-size-flag>","16M"]}]\n'
          "If URU exposes no block-size / chunk-size / ordering flags, add them to the CLI first: an ablation cannot vary a hidden constant.")


def fmt_cmd(core, cmd):
    return (["taskset", "-c", str(core)] if core is not None and shutil.which("taskset") else []) + cmd


def timed(cmd, cwd=None):
    t0 = time.perf_counter()
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return p.returncode, time.perf_counter() - t0


def extract_cmd(args, archive, out, member=None):
    toks = []
    for t in args.extract_template.split():
        toks.append(t.replace("{ARCHIVE}", str(archive)).replace("{OUT}", str(out)))
    if member is not None:
        toks.append(args.member_prefix + member)
    return [args.uru_bin] + toks


def pareto_flags(items):
    """items: list of dicts with cr (higher better) and seek_ms (lower better, may be None)."""
    for a in items:
        a["pareto"] = "n/m" if a["seek_ms"] is None else "yes"
        for b in items:
            if b is a or a["seek_ms"] is None or b["seek_ms"] is None:
                continue
            if b["cr"] >= a["cr"] and b["seek_ms"] <= a["seek_ms"] and (b["cr"] > a["cr"] or b["seek_ms"] < a["seek_ms"]):
                a["pareto"] = "dominated"
                break


def run_uru(args):
    args.uru_bin = str(Path(args.uru_bin).resolve())
    if args.discover:
        return discover(args)
    if not args.variants or not args.corpus:
        sys.exit("[fatal] uru mode needs --corpus and --variants (or --discover)")
    variants = json.loads(Path(args.variants).read_text())
    for v in variants:
        if "name" not in v or "args" not in v:
            sys.exit("[fatal] each variant needs 'name' and 'args'")
    corpus = Path(args.corpus)
    scratch = Path(args.tmp or tempfile.mkdtemp(prefix="ablate_uru_"))
    scratch.mkdir(parents=True, exist_ok=True)
    rng = random.Random(args.seed)
    all_rows, summary = [], []
    for cat, src in category_dirs(corpus, args.categories):
        files = dir_files(src)
        if not files:
            continue
        raw = sum(p.stat().st_size for p in files)
        src_hash = tree_hash(src)
        eligible = [p for p in files if p.stat().st_size > 0]
        seek_set = rng.sample(eligible, min(args.seek_files, len(eligible)))
        print(f"\n== {cat}: {len(files)} files, {raw / MIB:.1f} MiB; seek sample {len(seek_set)} files; trials {args.trials}")
        per = {v["name"]: {"sizes": [], "times": [], "seek_med": [], "ok": [], "seek_ok": [], "det": None} for v in variants}
        for trial in range(args.trials):
            order = variants[:]
            rng.shuffle(order)  # interleave to spread drift across variants
            for v in order:
                d = per[v["name"]]
                arc = scratch / f"{cat}_{v['name']}.zur"
                arc.unlink(missing_ok=True)
                rc, t = timed(fmt_cmd(args.core, [args.uru_bin, "a", *v["args"], str(arc), "."]), cwd=src)
                if rc != 0 or not arc.exists():
                    print(f"   [fail] {v['name']} trial {trial}: archive creation rc={rc}")
                    d["ok"].append(False)
                    continue
                size = arc.stat().st_size
                d["sizes"].append(size)
                d["times"].append(t)
                if trial == 0 and args.determinism:
                    arc2 = scratch / f"{cat}_{v['name']}_2.zur"
                    arc2.unlink(missing_ok=True)
                    timed(fmt_cmd(args.core, [args.uru_bin, "a", *v["args"], str(arc2), "."]), cwd=src)
                    d["det"] = arc2.exists() and file_sha(arc) == file_sha(arc2)
                    arc2.unlink(missing_ok=True)
                # full round trip
                out = scratch / "rt"
                shutil.rmtree(out, ignore_errors=True)
                out.mkdir()
                rcx, _ = timed(extract_cmd(args, arc, out))
                d["ok"].append(rcx == 0 and tree_hash(out) == src_hash)
                shutil.rmtree(out, ignore_errors=True)
                # seek: median over K files, each verified
                lat, valid = [], True
                for p in seek_set:
                    rel = p.relative_to(src).as_posix()
                    o2 = scratch / "seek"
                    shutil.rmtree(o2, ignore_errors=True)
                    o2.mkdir()
                    rcs, ts = timed(extract_cmd(args, arc, o2, rel))
                    got = o2 / rel
                    if rcs != 0 or not got.exists() or file_sha(got) != file_sha(p):
                        valid = False
                        break
                    lat.append(ts * 1000.0)
                shutil.rmtree(scratch / "seek", ignore_errors=True)
                d["seek_ok"].append(valid)
                if valid and lat:
                    d["seek_med"].append(statistics.median(lat))
                arc.unlink(missing_ok=True)
                print(f"   trial {trial} {v['name']:14s} size {size / MIB:8.2f} MiB  pack {t:6.2f}s  roundtrip={d['ok'][-1]}  seek_valid={valid}")
        items = []
        for v in variants:
            d = per[v["name"]]
            if not d["sizes"]:
                continue
            size_med, size_iqr = med_iqr(d["sizes"])
            t_med, t_iqr = med_iqr(d["times"])
            seek = statistics.median(d["seek_med"]) if d["seek_med"] and all(d["seek_ok"]) else None
            seek_iqr = quantile(d["seek_med"], 0.75) - quantile(d["seek_med"], 0.25) if d["seek_med"] else None
            size_spread = (max(d["sizes"]) - min(d["sizes"])) if d["sizes"] else 0
            row = {
                "category": cat, "variant": v["name"], "args": " ".join(v["args"]), "trials": len(d["sizes"]),
                "raw_bytes": raw, "size_bytes_median": int(size_med), "size_bytes_spread": size_spread,
                "cr": raw / size_med, "pack_s_median": round(t_med, 3), "pack_s_iqr": round(t_iqr, 3),
                "seek_ms": round(seek, 2) if seek is not None else None,
                "seek_ms_iqr": round(seek_iqr, 2) if seek_iqr is not None else None,
                "roundtrip_all_ok": all(d["ok"]) and len(d["ok"]) == args.trials,
                "seek_all_valid": all(d["seek_ok"]) and len(d["seek_ok"]) == args.trials,
                "deterministic": d["det"],
            }
            items.append(row)
        pareto_flags(items)
        all_rows += items
        summary.append((cat, items))
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "density_uru_results.json").write_text(json.dumps({"environment": env_snapshot(args, args.uru_bin), "rows": all_rows}, indent=2))
    if all_rows:
        with open(out / "density_uru_results.csv", "w", newline="") as f:
            w = csv.DictWriter(f, fieldnames=list(all_rows[0].keys()))
            w.writeheader()
            w.writerows(all_rows)
    for cat, items in summary:
        print(f"\n### {cat}")
        print(f"{'variant':16s} {'CR':>7s} {'size spread(B)':>15s} {'pack s':>8s} {'seek ms':>9s} {'roundtrip':>9s} {'seek ok':>8s} {'determ.':>8s} pareto")
        for r in items_sorted(items):
            print(f"{r['variant']:16s} {r['cr']:>7.3f} {r['size_bytes_spread']:>15,d} {r['pack_s_median']:>8.2f} "
                  f"{(r['seek_ms'] if r['seek_ms'] is not None else float('nan')):>9.1f} {str(r['roundtrip_all_ok']):>9s} "
                  f"{str(r['seek_all_valid']):>8s} {str(r['deterministic']):>8s} {r['pareto']}")
        bad = [r for r in items if r["seek_ms"] is None]
        if bad:
            print("  hint: seek_valid=False usually means the member name did not match what the archive stores "
                  "(try --member-prefix './' or check `uru l`), not that seeking is slow.")
        nd = [r for r in items if r["deterministic"] is False]
        if nd:
            print("  WARNING: archives are not byte-deterministic for: " + ", ".join(r["variant"] for r in nd) +
                  " - content-addressed / reproducible-release claims need deterministic output.")
        spread = [r for r in items if r["size_bytes_spread"] > 0]
        if spread:
            print("  note: size varied between trials for: " + ", ".join(r["variant"] for r in spread) +
                  " (thread scheduling or time-dependent output).")
    print(f"\n[ok] wrote {out}/density_uru_results.json/.csv")


def items_sorted(items):
    return sorted(items, key=lambda r: -r["cr"])


# ============================================================================ main
def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="mode", required=True)

    s = sub.add_parser("sim", help="tool-independent block-independence simulation")
    s.add_argument("--corpus", required=True)
    s.add_argument("--categories", nargs="+", default=["ALL"])
    s.add_argument("--block-mib", nargs="+", type=float, default=[0.0625, 0.25, 1, 4, 16, 64])
    s.add_argument("--codecs", nargs="+", default=["zstd3", "zstd19", "xz6"],
                   help="zstd1|zstd3|zstd9|zstd19 (needs zstd binary), xz6|xz9e|zlib6 (python stdlib)")
    s.add_argument("--order", nargs="+", default=["natural"], choices=["natural", "ext", "random"])
    s.add_argument("--seed", type=int, default=1)
    s.add_argument("--max-mib", type=float, default=0, help="cap tar size per category (0 = no cap)")
    s.add_argument("--frame-overhead", type=int, default=16, help="bytes of per-block framing to charge")
    s.add_argument("--dict", action="store_true", help="also test a shared zstd dictionary (2-fold: train on half, test on half)")
    s.add_argument("--dict-kib", type=int, default=110)
    s.add_argument("--tmp", default=None)
    s.add_argument("--out", default="ablation_out")
    s.set_defaults(fn=run_sim)

    u = sub.add_parser("uru", help="drive the real uru binary with variants")
    u.add_argument("--uru-bin", required=True)
    u.add_argument("--uru-repo", default=None, help="git repo path to record the commit hash")
    u.add_argument("--corpus", default=None)
    u.add_argument("--categories", nargs="+", default=["ALL"])
    u.add_argument("--variants", default=None, help="JSON list of {name, args}")
    u.add_argument("--trials", type=int, default=5)
    u.add_argument("--seek-files", type=int, default=25)
    u.add_argument("--seed", type=int, default=1)
    u.add_argument("--core", type=int, default=None)
    u.add_argument("--determinism", action="store_true")
    u.add_argument("--extract-template", default="x {ARCHIVE} -o {OUT}",
                   help="args after the binary; a member path is appended for seek tests")
    u.add_argument("--member-prefix", default="")
    u.add_argument("--discover", action="store_true")
    u.add_argument("--tmp", default=None)
    u.add_argument("--out", default="ablation_out")
    u.set_defaults(fn=run_uru)

    args = ap.parse_args()
    args.fn(args)


if __name__ == "__main__":
    main()
