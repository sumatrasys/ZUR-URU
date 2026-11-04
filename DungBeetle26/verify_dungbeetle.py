#!/usr/bin/env python3
"""
DungBeetle26 (DB26) Ground-Truth Cryptographic Verifier
------------------------------------------------------
Validates local files against DungBeetle26/manifest.sha256 to ensure
100% bit-exact parity across global benchmarking environments.
"""

import sys
import hashlib
from pathlib import Path

DB26_ROOT = Path(__file__).resolve().parent
MANIFEST_FILE = DB26_ROOT / "manifest.sha256"


def verify():
    if not MANIFEST_FILE.exists():
        sys.exit(f"ERROR: {MANIFEST_FILE} not found. Run fetch_dungbeetle.py first.")

    passed = 0
    failed = 0
    total = 0

    with open(MANIFEST_FILE, "r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split("  ", 1)
            if len(parts) != 2:
                continue
            expected_hash, rel_path = parts
            file_path = DB26_ROOT / rel_path
            total += 1

            if not file_path.exists():
                print(f"  ❌ MISSING: {rel_path}")
                failed += 1
                continue

            h = hashlib.sha256()
            with open(file_path, "rb") as bf:
                while chunk := bf.read(65536):
                    h.update(chunk)
            actual_hash = h.hexdigest()

            if actual_hash == expected_hash:
                passed += 1
            else:
                print(f"  ❌ CORRUPT: {rel_path} (Expected {expected_hash}, got {actual_hash})")
                failed += 1

    print(f"\nDungBeetle26 Cryptographic Integrity Audit:")
    print(f"  Total Checked: {total}")
    print(f"  Passed:        {passed}")
    print(f"  Failed:        {failed}")

    if failed > 0:
        sys.exit(1)
    print("✔ All DungBeetle26 files are cryptographically valid and bit-exact!")


if __name__ == "__main__":
    verify()

