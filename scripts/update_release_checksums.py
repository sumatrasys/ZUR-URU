#!/usr/bin/env python3
"""
URU Archiving Suite — Automated Checksum & Formula Updater
Project Architect: Saleesh (https://github.com/saleesh4u)

Scans dist/ directory or SHA256SUMS.txt and updates Formula/uru.rb
with bit-exact SHA-256 digests.
"""

import hashlib
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DIST_DIR = REPO_ROOT / "dist"
FORMULA_PATH = REPO_ROOT / "Formula/uru.rb"

def sha256_of_file(p: Path) -> str:
    h = hashlib.sha256()
    with open(p, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()

def update_formula(checksums: dict):
    if not FORMULA_PATH.exists():
        print(f"[-] Formula not found at: {FORMULA_PATH}")
        return False

    content = FORMULA_PATH.read_text()
    updated = content

    # Target artifact patterns to look for
    patterns = {
        "aarch64-apple-darwin": [
            r"aarch64-apple-darwin\.tar\.gz",
            r"macos-arm64\.tar\.gz",
        ],
        "x86_64-apple-darwin": [
            r"x86_64-apple-darwin\.tar\.gz",
            r"macos-x86_64\.tar\.gz",
        ],
        "aarch64-unknown-linux-musl": [
            r"aarch64-unknown-linux-musl\.tar\.gz",
            r"linux-arm64\.tar\.gz",
        ],
        "x86_64-unknown-linux-musl": [
            r"x86_64-unknown-linux-musl\.tar\.gz",
            r"linux-x86_64\.tar\.gz",
        ],
    }

    replaced_count = 0
    for target_key, pat_list in patterns.items():
        found_sha = None
        for artifact_name, sha in checksums.items():
            for pat in pat_list:
                if re.search(pat, artifact_name):
                    found_sha = sha
                    break
            if found_sha:
                break

        if found_sha:
            # Replace placeholder sha256 following the matching url line
            rx = re.compile(
                r'(url\s+"[^"]*' + re.escape(target_key) + r'[^"]*"\s*\n\s*sha256\s+)"[a-f0-9]+"',
                re.MULTILINE,
            )
            if rx.search(updated):
                updated = rx.sub(r'\1"' + found_sha + '"', updated)
                print(f"    [✓] Updated {target_key} -> {found_sha[:16]}...")
                replaced_count += 1
            else:
                # Also try generic platform patterns
                rx_gen = re.compile(
                    r'(url\s+"[^"]*' + re.escape(pat_list[0].replace(r"\.tar\.gz", "")) + r'[^"]*"\s*\n\s*sha256\s+)"[a-f0-9]+"',
                    re.MULTILINE,
                )
                if rx_gen.search(updated):
                    updated = rx_gen.sub(r'\1"' + found_sha + '"', updated)
                    print(f"    [✓] Updated {target_key} -> {found_sha[:16]}...")
                    replaced_count += 1

    FORMULA_PATH.write_text(updated)
    print(f"[*] Formula/uru.rb updated with {replaced_count} checksums")
    return True

def main():
    checksums = {}
    
    # 1. Check SHA256SUMS.txt
    sums_file = DIST_DIR / "SHA256SUMS.txt"
    if sums_file.exists():
        for line in sums_file.read_text().splitlines():
            parts = line.strip().split()
            if len(parts) >= 2:
                sha, name = parts[0], parts[1].lstrip("*")
                checksums[name] = sha

    # 2. Check individual files in dist/
    if DIST_DIR.exists():
        for f in DIST_DIR.iterdir():
            if f.is_file() and f.suffix in [".gz", ".zip", ".deb", ".AppImage", ".zst"]:
                if f.name not in checksums:
                    checksums[f.name] = sha256_of_file(f)

    if not checksums:
        print("[!] No distribution artifacts or SHA256SUMS.txt found in dist/")
        print("    Run scripts/package_distributions.py first.")
        return 0

    print(f"[*] Found {len(checksums)} artifact checksums")
    update_formula(checksums)
    return 0

if __name__ == "__main__":
    sys.exit(main())

