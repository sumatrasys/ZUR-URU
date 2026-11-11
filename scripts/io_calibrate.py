#!/usr/bin/env python3
"""
io_calibrate.py
===============
Validate the I/O accounting used for write-amplification (WAF) measurements and run a
fair, self-checking incremental-update test.

Background (verified on Linux): when a child process is reaped, the kernel adds the child's
I/O counters to the parent's /proc/self/io. A before/after delta of the *parent's*
wchar / write_bytes around subprocess.run() therefore includes everything the child (and any
grandchildren it reaped) wrote.  There is NO 'cwchar' field.  Two facts matter:
  * wchar       = bytes passed to write() syscalls  (works on tmpfs; app-level traffic)
  * write_bytes = bytes sent to the block layer      (always 0 on tmpfs; needs a real disk)

Sub-commands
  calibrate     known-size workloads (dd / cp / grandchild / tar); the meter must match them
  update-test   build a sample, append a small delta, re-archive with each tool, report
                bytes written vs archive size vs delta, verify archive contents afterwards

A WAF below 1.0 is not a result.  It means either the meter is blind to the child's writes
(calibrate will say so) or the test archive is smaller than the appended data (update-test
flags this as TOO_SMALL).

Examples
  python3 io_calibrate.py calibrate --scratch /tmp --size-mib 64
  python3 io_calibrate.py update-test --scratch /tmp --sample-mib 256 --delta-bytes 10240 \\
      --uru-bin ./target/release/uru --sevenzip-bin 7zz
  python3 io_calibrate.py update-test --scratch /tmp --sample-mib 16 \\
      --tool "tar-gz::tar -czf {ARCHIVE} {TARGET}::tar -xzf {ARCHIVE} -C {OUT}"
"""
import argparse
import hashlib
import json
import os
import random
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path

IO_KEYS = ("rchar", "wchar", "syscr", "syscw", "read_bytes", "write_bytes")
MIB = 1024 * 1024


def read_proc_io():
    try:
        d = {}
        with open("/proc/self/io", "r") as f:
            for line in f:
                k, v = line.split(":")
                d[k.strip()] = int(v)
        return d
    except OSError as e:
        sys.exit(f"[fatal] /proc/self/io unavailable ({e}). Kernel needs CONFIG_TASK_IO_ACCOUNTING; "
                 "without it every WAF number is meaningless.")


def measure(cmd, cwd=None, core=None):
    """Run cmd, return elapsed + I/O deltas attributed to the child process tree."""
    if core is not None and shutil.which("taskset"):
        cmd = ["taskset", "-c", str(core)] + cmd
    a = read_proc_io()
    t0 = time.perf_counter()
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    t1 = time.perf_counter()
    b = read_proc_io()
    out = {"returncode": p.returncode, "elapsed_s": round(t1 - t0, 4)}
    out.update({k: b[k] - a[k] for k in IO_KEYS})
    return out


# ----------------------------------------------------------------------------- helpers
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


def dir_bytes(root: Path):
    return sum(p.stat().st_size for p in root.rglob("*") if p.is_file())


def make_sample(root: Path, mib: int, seed: int = 7):
    """Deterministic sample: half incompressible, half text-like, 1 MiB files in sub-directories."""
    rng = random.Random(seed)
    words = [bytes(rng.choices(b"abcdefghijklmnopqrstuvwxyz", k=rng.randint(3, 9))) for _ in range(2000)]
    n = 0
    for i in range(mib):
        d = root / f"d{i % 8:02d}"
        d.mkdir(parents=True, exist_ok=True)
        if i % 2 == 0:
            data = rng.randbytes(MIB)
        else:
            buf = bytearray()
            while len(buf) < MIB:
                buf += rng.choice(words) + b" "
            data = bytes(buf[:MIB])
        (d / f"f{i:04d}.bin").write_bytes(data)
        n += 1
    return n


def check(name, got, want, tol=0.01):
    ok = want * (1 - tol) <= got <= want * (1 + tol)
    return {"test": name, "expected": want, "measured": got, "pass": ok,
            "ratio": round(got / want, 4) if want else None}


# ----------------------------------------------------------------------------- calibrate
def cmd_calibrate(args):
    scratch = Path(args.scratch) / "io_cal"
    shutil.rmtree(scratch, ignore_errors=True)
    scratch.mkdir(parents=True)
    size = args.size_mib * MIB
    results = []
    f = scratch / "a.bin"

    r = measure(["dd", "if=/dev/zero", f"of={f}", "bs=1M", f"count={args.size_mib}", "status=none"])
    results.append(check("dd write -> wchar", r["wchar"], size))
    info_wb = r["write_bytes"]

    g = scratch / "b.bin"
    r = measure(["cp", str(f), str(g)])
    results.append(check("cp -> wchar", r["wchar"], size))
    results.append(check("cp -> rchar", r["rchar"], size))

    h1, h2 = scratch / "c1.bin", scratch / "c2.bin"
    r = measure(["sh", "-c", f"dd if=/dev/zero of={h1} bs=1M count={args.size_mib} status=none; "
                              f"dd if=/dev/zero of={h2} bs=1M count={args.size_mib} status=none"])
    results.append(check("grandchildren (2x dd via sh) -> wchar", r["wchar"], 2 * size))

    if shutil.which("tar"):
        src = scratch / "src"
        make_sample(src, max(4, args.size_mib // 4))
        tar_out = scratch / "t.tar"
        r = measure(["tar", "-cf", str(tar_out), "-C", str(src), "."])
        results.append(check("tar -cf -> wchar vs resulting tar size", r["wchar"], tar_out.stat().st_size, tol=0.02))

    ok = all(x["pass"] for x in results)
    print(f"{'test':45s} {'expected':>14s} {'measured':>14s} {'ratio':>8s}  result")
    for x in results:
        print(f"{x['test']:45s} {x['expected']:>14,d} {x['measured']:>14,d} {x['ratio']:>8}  {'PASS' if x['pass'] else 'FAIL'}")
    print(f"\ninformational: dd write_bytes = {info_wb:,} "
          f"({'tmpfs/ramdisk: write_bytes is always 0, use wchar' if info_wb == 0 else 'block device in use'})")
    print("\nVERDICT:", "meter OK - child I/O is captured" if ok else
          "meter is BLIND or unreliable - do not report any WAF measured with it")
    if args.json:
        Path(args.json).write_text(json.dumps({"results": results, "pass": ok}, indent=2))
    shutil.rmtree(scratch, ignore_errors=True)
    sys.exit(0 if ok else 1)


# ----------------------------------------------------------------------------- update-test
def parse_tool(spec):
    parts = spec.split("::")
    if len(parts) != 3:
        sys.exit(f"--tool must be 'name::add_cmd::extract_cmd', got: {spec}")
    return parts[0], parts[1], parts[2]


def build_cmd(template, **kw):
    toks = shlex.split(template)
    out = []
    for t in toks:
        for k, v in kw.items():
            t = t.replace("{" + k + "}", str(v))
        out.append(t)
    return out


def cmd_update_test(args):
    tools = [parse_tool(t) for t in (args.tool or [])]
    if args.uru_bin:
        tools.append(("ZUR", f"{args.uru_bin} a {args.uru_args} {{ARCHIVE}} {{TARGET}}", f"{args.uru_bin} x {{ARCHIVE}} -o {{OUT}}"))
    if args.sevenzip_bin:
        tools.append(("7-Zip", f"{args.sevenzip_bin} a {args.sevenzip_args} {{ARCHIVE}} {{TARGET}}", f"{args.sevenzip_bin} x {{ARCHIVE}} -o{{OUT}} -y"))
    if not tools:
        sys.exit("no tools given: use --uru-bin / --sevenzip-bin / --tool")

    root = Path(args.scratch) / "io_update"
    shutil.rmtree(root, ignore_errors=True)
    base = root / "sample"
    base.mkdir(parents=True)
    make_sample(base, args.sample_mib)
    sample_bytes = dir_bytes(base)
    files = sorted(p for p in base.rglob("*") if p.is_file())
    target_rel = files[len(files) // 2].relative_to(base).as_posix()
    rng = random.Random(11)
    delta = b"".join(b"// delta %d\n" % rng.randint(0, 10**9) for _ in range(args.delta_bytes // 14 + 1))[: args.delta_bytes]
    print(f"sample: {sample_bytes / MIB:.1f} MiB, {len(files)} files; delta {len(delta)} B appended to {target_rel}\n")

    report = []
    for name, add_t, ext_t in tools:
        exe = shlex.split(add_t)[0]
        if not shutil.which(exe) and not Path(exe).exists():
            print(f"[skip] {name}: executable '{exe}' not found")
            continue
        work = root / f"w_{name}"
        shutil.rmtree(work, ignore_errors=True)
        work.mkdir()
        # fresh copy of the sample for this tool
        src = work / "src"
        shutil.copytree(base, src)
        a0 = work / ("a0.arc")
        r0 = measure(build_cmd(add_t, ARCHIVE=a0, TARGET="."), cwd=src, core=args.core)
        if r0["returncode"] != 0 or not a0.exists():
            print(f"[fail] {name}: initial archive creation failed (rc={r0['returncode']})")
            continue
        s0 = a0.stat().st_size
        with open(src / target_rel, "ab") as fh:
            fh.write(delta)
        expected_hash = tree_hash(src)
        for op, target in (("full re-add", "."), ("single-file add", target_rel)):
            arc = work / f"a_{op.replace(' ', '_')}.arc"
            shutil.copy2(a0, arc)
            r = measure(build_cmd(add_t, ARCHIVE=arc, TARGET=target), cwd=src, core=args.core)
            out = work / f"x_{op.replace(' ', '_')}"
            shutil.rmtree(out, ignore_errors=True)
            out.mkdir()
            rx = subprocess.run(build_cmd(ext_t, ARCHIVE=arc, OUT=out), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            verified = rx.returncode == 0 and tree_hash(out) == expected_hash
            basis = "write_bytes" if r["write_bytes"] > 0 else "wchar"
            written = r["write_bytes"] if r["write_bytes"] > 0 else r["wchar"]
            waf = written / len(delta)
            flags = []
            if r["returncode"] != 0:
                flags.append("TOOL_FAILED")
            if not verified:
                flags.append("ARCHIVE_NOT_EQUAL_TO_MODIFIED_SAMPLE")
            if s0 < 20 * len(delta):
                flags.append("TOO_SMALL(archive<20x delta)")
            if waf < 1.0:
                flags.append("IMPOSSIBLE(WAF<1: meter blind or sample too small)")
            report.append({
                "tool": name, "operation": op, "latency_s": r["elapsed_s"], "initial_archive_bytes": s0,
                "final_archive_bytes": arc.stat().st_size, "wchar": r["wchar"], "write_bytes": r["write_bytes"],
                "waf_basis": basis, "delta_bytes": len(delta), "waf_app": round(waf, 1),
                "rewrite_fraction": round(written / s0, 3), "verified": verified, "flags": flags,
            })
        shutil.rmtree(work, ignore_errors=True)

    hdr = f"{'tool':8s} {'operation':16s} {'lat(s)':>7s} {'archive':>11s} {'wchar':>13s} {'write_bytes':>13s} {'WAF_app':>9s} {'rewrite':>8s} verified  flags"
    print(hdr)
    for x in report:
        print(f"{x['tool']:8s} {x['operation']:16s} {x['latency_s']:>7.2f} {x['initial_archive_bytes']:>11,d} "
              f"{x['wchar']:>13,d} {x['write_bytes']:>13,d} {x['waf_app']:>9.1f} {x['rewrite_fraction']:>8.2f} {str(x['verified']):8s}  {','.join(x['flags']) or '-'}")
    print("\nWAF_app = bytes written / appended bytes; basis = write_bytes when a real disk is used, else wchar (tmpfs)."
          "\nrewrite = bytes written / initial archive size (1.0 = whole archive rewritten, ~0 = append-only)."
          "\nNote: wchar also counts pipe traffic between piped tools (e.g. tar | zstd), so it can exceed the archive size;"
          "\n      prefer write_bytes on a real disk for flash-wear arguments. Quote a WAF only when flags is '-'.")
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=2))
    shutil.rmtree(root, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("calibrate")
    c.add_argument("--scratch", default="/tmp")
    c.add_argument("--size-mib", type=int, default=64)
    c.add_argument("--json", default=None)
    c.set_defaults(fn=cmd_calibrate)
    u = sub.add_parser("update-test")
    u.add_argument("--scratch", default="/tmp")
    u.add_argument("--sample-mib", type=int, default=64)
    u.add_argument("--delta-bytes", type=int, default=10240)
    u.add_argument("--core", type=int, default=None, help="taskset vCPU id")
    u.add_argument("--uru-bin", default=None)
    u.add_argument("--uru-args", default="--profile fast")
    u.add_argument("--sevenzip-bin", default=None)
    u.add_argument("--sevenzip-args", default="-mx=9 -mmt=1")
    u.add_argument("--tool", action="append", help="name::add_cmd::extract_cmd (placeholders {ARCHIVE} {TARGET} {OUT})")
    u.add_argument("--json", default=None)
    u.set_defaults(fn=cmd_update_test)
    args = ap.parse_args()
    args.fn(args)


if __name__ == "__main__":
    main()
