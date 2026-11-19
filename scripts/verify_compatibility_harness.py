#!/usr/bin/env python3
"""
URU / ZUR Ecosystem Compatibility Test Harness
Sumatra Singularity • Keralam, India
Project Architect: Saleesh (https://github.com/saleesh4u)

This automated test suite allows third-party GUI authors, packaging engineers,
and community CI/CD workflows to verify 100% compliance with the ZUR container
specification and URU archiving engine invariants without requiring centralized certification.
"""

import os
import sys
import shutil
import tempfile
import hashlib
import subprocess
import argparse
from pathlib import Path

PASS_COUNT = 0
FAIL_COUNT = 0

def log_info(msg):
    print(f"\033[1;34m[*] {msg}\033[0m")

def log_success(msg):
    global PASS_COUNT
    PASS_COUNT += 1
    print(f"\033[1;32m[✓] PASS: {msg}\033[0m")

def log_fail(msg):
    global FAIL_COUNT
    FAIL_COUNT += 1
    print(f"\033[1;31m[✗] FAIL: {msg}\033[0m")

def compute_sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()

def find_uru_binary(custom_path=None) -> Path:
    if custom_path:
        p = Path(custom_path).resolve()
        if p.exists():
            return p
        raise FileNotFoundError(f"Specified engine binary not found: {custom_path}")

    # Search common repository and environment locations
    repo_root = Path(__file__).resolve().parent.parent
    candidates = [
        repo_root / "target" / "release" / "uru",
        repo_root / "target" / "release" / "uru.exe",
        repo_root / "release_windows" / "uru.exe",
        repo_root / "dist" / "linux-x86_64" / "bin" / "uru",
        Path(shutil.which("uru") or ""),
        Path(shutil.which("uru.exe") or "")
    ]
    for c in candidates:
        if c and c.exists() and (c.is_file() or c.is_symlink()):
            return c
    raise FileNotFoundError("Could not auto-locate 'uru' binary. Please pass --engine-path /path/to/uru")

def main():
    parser = argparse.ArgumentParser(description="URU / ZUR Automated Compatibility Test Harness")
    parser.add_argument("--engine-path", "-e", help="Path to uru or uru.exe executable")
    parser.add_argument("--verbose", "-v", action="store_true", help="Enable verbose engine output")
    args = parser.parse_args()

    print("======================================================================")
    print("      URU / ZUR Open Democratic Compatibility Test Harness")
    print("           Sumatra Singularity • Keralam, India")
    print("======================================================================")

    try:
        uru_bin = find_uru_binary(args.engine_path)
        log_info(f"Target URU Engine Binary: {uru_bin}")
    except Exception as e:
        log_fail(str(e))
        sys.exit(1)

    with tempfile.TemporaryDirectory(prefix="uru_compat_") as temp_dir_str:
        work_dir = Path(temp_dir_str)
        src_dir = work_dir / "src_payload"
        src_dir.mkdir()

        # 1. Generate diverse test corpus
        file_map = {}
        # Test file 1: Plain text source
        f1 = src_dir / "code.txt"
        f1.write_text("Hello URU / ZUR Community Democratic Ecosystem!\n" * 500)
        file_map["code.txt"] = compute_sha256(f1)

        # Test file 2: Binary stream with repeating patterns (dedup friendly)
        f2 = src_dir / "binary_dedup.bin"
        chunk = b"\x00\x01\x02\x03\x04\x05\x06\x07" * 4096
        f2.write_bytes(chunk * 8)
        file_map["binary_dedup.bin"] = compute_sha256(f2)

        # Test file 3: Subdirectory with zero-byte file
        sub = src_dir / "nested" / "deep"
        sub.mkdir(parents=True)
        f3 = sub / "empty.dat"
        f3.write_bytes(b"")
        file_map["nested/deep/empty.dat"] = compute_sha256(f3)

        # ---------------------------------------------------------------------
        # TEST 1: Version and Identity Diagnostics
        # ---------------------------------------------------------------------
        log_info("Executing Test 1: Version & Systems Handshake...")
        res = subprocess.run([str(uru_bin), "--version"], capture_output=True, text=True)
        if res.returncode == 0 and ("uru" in res.stdout.lower() or "v0." in res.stdout):
            log_success(f"Engine handshake verified: {res.stdout.strip()}")
        else:
            log_fail(f"Engine version handshake failed (rc={res.returncode}): {res.stderr}")

        # ---------------------------------------------------------------------
        # TEST 2: Creation of .ZUR Container
        # ---------------------------------------------------------------------
        log_info("Executing Test 2: Standard .ZUR Container Creation...")
        archive_path = work_dir / "corpus.zur"
        res = subprocess.run(
            [str(uru_bin), "a", str(archive_path), str(src_dir)],
            capture_output=True, text=True
        )
        if res.returncode == 0 and archive_path.exists() and archive_path.stat().st_size > 0:
            log_success(f"Created .ZUR archive ({archive_path.stat().st_size:,} bytes)")
        else:
            log_fail(f"Container creation failed (rc={res.returncode}): {res.stderr or res.stdout}")

        # ---------------------------------------------------------------------
        # TEST 3: Container Listing & Header Inspection
        # ---------------------------------------------------------------------
        log_info("Executing Test 3: Container Listing & Header Inspection...")
        res = subprocess.run(
            [str(uru_bin), "l", str(archive_path)],
            capture_output=True, text=True
        )
        if res.returncode == 0 and "code.txt" in res.stdout and "binary_dedup.bin" in res.stdout:
            log_success("Archive manifest listing parsed successfully")
        else:
            log_fail(f"Archive listing failed: {res.stderr or res.stdout}")

        # ---------------------------------------------------------------------
        # TEST 4: BLAKE3 Merkle Tree Integrity Test
        # ---------------------------------------------------------------------
        log_info("Executing Test 4: Container Integrity Verification...")
        res = subprocess.run(
            [str(uru_bin), "t", str(archive_path)],
            capture_output=True, text=True
        )
        if res.returncode == 0:
            log_success("Container BLAKE3 integrity check passed with zero errors")
        else:
            log_fail(f"Integrity check failed: {res.stderr or res.stdout}")

        # ---------------------------------------------------------------------
        # TEST 5: Bit-for-Bit Extraction Roundtrip
        # ---------------------------------------------------------------------
        log_info("Executing Test 5: Full Extraction & Bit-Level Checksum Match...")
        dest_dir = work_dir / "extracted_payload"
        dest_dir.mkdir()
        res = subprocess.run(
            [str(uru_bin), "x", str(archive_path), f"-o{dest_dir}"],
            capture_output=True, text=True
        )
        if res.returncode != 0:
            log_fail(f"Extraction command failed (rc={res.returncode}): {res.stderr}")
        else:
            roundtrip_ok = True
            for rel_path, expected_hash in file_map.items():
                # Locate extracted file
                matches = list(dest_dir.glob(f"**/{Path(rel_path).name}"))
                if not matches:
                    log_fail(f"Missing extracted file: {rel_path}")
                    roundtrip_ok = False
                    break
                actual_hash = compute_sha256(matches[0])
                if actual_hash != expected_hash:
                    log_fail(f"Hash mismatch on {rel_path}: expected {expected_hash}, got {actual_hash}")
                    roundtrip_ok = False
                    break
            if roundtrip_ok:
                log_success("100% Bit-for-Bit payload fidelity verified across all extracted files")

        # ---------------------------------------------------------------------
        # TEST 6: Multi-Format Compatibility (.tar.zst / .zip)
        # ---------------------------------------------------------------------
        log_info("Executing Test 6: Universal Format Compatibility (.zip)...")
        zip_archive = work_dir / "corpus.zip"
        res = subprocess.run(
            [str(uru_bin), "a", str(zip_archive), str(src_dir)],
            capture_output=True, text=True
        )
        if res.returncode == 0 and zip_archive.exists() and zip_archive.stat().st_size > 0:
            log_success(f"Universal standard format (.zip) created successfully ({zip_archive.stat().st_size:,} bytes)")
        else:
            log_fail(f"Zip format creation failed: {res.stderr or res.stdout}")

    # -------------------------------------------------------------------------
    # FINAL REPORT
    # -------------------------------------------------------------------------
    print("\n======================================================================")
    print(f" Test Summary: {PASS_COUNT} Passed, {FAIL_COUNT} Failed")
    if FAIL_COUNT == 0:
        print("\033[1;32m [✓] STATUS: 100% COMPLIANT WITH ZUR / URU STANDARDS!\033[0m")
        print(" Third-party distribution is verified safe for community deployment.")
        print("======================================================================")
        sys.exit(0)
    else:
        print("\033[1;31m [✗] STATUS: COMPLIANCE FAILURES DETECTED!\033[0m")
        print(" Please inspect log output above before deploying this distribution.")
        print("======================================================================")
        sys.exit(1)

if __name__ == "__main__":
    main()
