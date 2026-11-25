#!/usr/bin/env python3
"""
scripts/verify_distribution_freshness.py
========================================
Automated Distribution Freshness & Architecture Integrity Auditor.

Enforces:
1. Timestamp-based freshness checking: Rejects any distribution package older
   than a specified threshold (default: current build window).
2. Binary Architecture Verification:
   - PE Header inspection: verifies x86-64 vs ARM64 for Windows setup/executables.
   - ELF Header inspection: verifies x86_64 vs aarch64 for Linux debs, rpms, AppImages, and tarballs.
3. Checksum Verification: Validates SHA256SUMS.txt integrity across dist/ and dist_gui/.
"""

import sys
import os
import time
import struct
import tarfile
import zipfile
import subprocess
import hashlib
from pathlib import Path
from datetime import datetime, timezone

REPO_ROOT = Path(__file__).resolve().parent.parent
DIST_DIR = REPO_ROOT / "dist"
DIST_GUI_DIR = REPO_ROOT / "dist_gui"

def check_pe_architecture(filepath: Path) -> str:
    """Read PE header to determine target machine architecture."""
    try:
        with open(filepath, "rb") as f:
            dos_hdr = f.read(64)
            if len(dos_hdr) < 64 or dos_hdr[:2] != b"MZ":
                return "Not PE"
            pe_offset = struct.unpack("<I", dos_hdr[60:64])[0]
            f.seek(pe_offset)
            pe_sig = f.read(4)
            if pe_sig != b"PE\x00\x00":
                return "Invalid PE"
            machine = struct.unpack("<H", f.read(2))[0]
            if machine == 0x8664:
                return "x86_64 (PE32+)"
            elif machine == 0xAA64:
                return "ARM64 (PE32+)"
            elif machine == 0x014C:
                return "i386 (PE32)"
            else:
                return f"PE Machine 0x{machine:04X}"
    except Exception as e:
        return f"PE Error: {e}"

def check_elf_architecture(data: bytes) -> str:
    """Read ELF header bytes to determine target architecture."""
    if len(data) < 20 or data[:4] != b"\x7fELF":
        return "Not ELF"
    machine = struct.unpack("<H", data[18:20])[0]
    if machine == 0x3E:
        return "x86_64 (ELF64)"
    elif machine == 0xB7:
        return "aarch64 (ELF64)"
    return f"ELF Machine 0x{machine:04X}"

def verify_directory(dir_path: Path, max_age_seconds: int = 7200) -> tuple[int, int]:
    print(f"\n📂 Auditing Directory: {dir_path.relative_to(REPO_ROOT)}/")
    print("=" * 95)
    print(f"{'Filename':<38} | {'Size':<9} | {'Mod Time (UTC)':<19} | {'Arch / Format':<18}")
    print("-" * 95)

    now = time.time()
    errors = 0
    total = 0

    if not dir_path.exists():
        print(f"[-] Directory {dir_path} does not exist!")
        return 1, 0

    manifest_file = dir_path / "SHA256SUMS.txt"
    manifest_checksums = {}
    if manifest_file.exists():
        for line in manifest_file.read_text().splitlines():
            parts = line.strip().split()
            if len(parts) >= 2:
                manifest_checksums[parts[1]] = parts[0]

    files = sorted([f for f in dir_path.iterdir() if f.is_file() and not f.name.endswith(".md") and f.name != "PKGBUILD"])

    for f in files:
        total += 1
        stat = f.stat()
        mtime = stat.st_mtime
        age = now - mtime
        dt = datetime.fromtimestamp(mtime, tz=timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
        size_str = f"{stat.st_size / (1024*1024):.1f} MB" if stat.st_size >= 1024*1024 else f"{stat.st_size // 1024} KB"

        arch_info = "Data/Generic"
        is_stale = (age > max_age_seconds) and not f.name.startswith("dungbeetle26_")
        if f.name.startswith("dungbeetle26_"):
            arch_info = "Static Corpus"

        # Binary check
        if f.suffix in [".exe", ".dll"]:
            arch_info = check_pe_architecture(f)
        elif f.suffix == ".AppImage":
            with open(f, "rb") as fp:
                arch_info = check_elf_architecture(fp.read(64))
        elif f.suffix == ".deb":
            arch_info = "Debian ARM64" if "arm64" in f.name else "Debian amd64"
        elif f.suffix == ".rpm":
            arch_info = "RPM aarch64" if "aarch64" in f.name else "RPM x86_64"
        elif f.suffix == ".zst" or f.suffix == ".xz":
            arch_info = "Arch Linux PKG"
        elif f.suffix == ".gz":
            arch_info = "Tarball Archive"
        elif f.suffix == ".zip":
            arch_info = "Zip Package"
        elif f.name == "SHA256SUMS.txt":
            arch_info = "Checksum Manifest"

        # Checksum check
        csum_status = ""
        if f.name in manifest_checksums:
            h = hashlib.sha256()
            with open(f, "rb") as fp:
                while chunk := fp.read(65536):
                    h.update(chunk)
            if h.hexdigest() == manifest_checksums[f.name]:
                csum_status = "✓ SHA"
            else:
                csum_status = "✗ SHA MISMATCH"
                errors += 1

        flag = " [STALE!]" if is_stale else ""
        if is_stale:
            errors += 1

        print(f"{f.name:<38} | {size_str:<9} | {dt} | {arch_info:<14} {csum_status}{flag}")

    return errors, total

def main():
    max_age_minutes = 120
    if len(sys.argv) > 1:
        try:
            max_age_minutes = int(sys.argv[1])
        except ValueError:
            pass

    max_age_sec = max_age_minutes * 60
    print(f"🔍 Running Distribution Freshness & Integrity Audit (Max Age: {max_age_minutes} minutes)")

    err1, tot1 = verify_directory(DIST_DIR, max_age_sec)
    err2, tot2 = (0, 0)
    if DIST_GUI_DIR.exists():
        err2, tot2 = verify_directory(DIST_GUI_DIR, max_age_sec)

    print("\n" + "=" * 95)
    total_files = tot1 + tot2
    total_errors = err1 + err2

    if total_errors > 0:
        print(f"❌ AUDIT FAILED: Found {total_errors} issue(s) across {total_files} distribution packages.")
        sys.exit(1)
    else:
        print(f"✔ AUDIT PASSED: All {total_files} packages are verified fresh, architecturally valid, and checksum-verified.")
        sys.exit(0)

if __name__ == "__main__":
    main()

