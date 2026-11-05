#!/usr/bin/env python3
"""
DungBeetle26 (DB26) Release Archiving & Packaging Utility
---------------------------------------------------------
Packages canonical DungBeetle26 datasets into content-addressed,
frozen archival releases adhering to the academic provenance principle:
"Ship the bytes, not live scripts."

Creates:
  - DungBeetle26/packages/dungbeetle26_<tier>_v1.0.tar.zst
  - DungBeetle26/packages/dungbeetle26_<tier>_v1.0.zur
  - DungBeetle26/packages/dungbeetle26_<tier>_v1.0.sha256
"""

import sys
import shutil
import hashlib
import argparse
import subprocess
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DB26_ROOT = REPO_ROOT / "DungBeetle26"
TIERS_DIR = DB26_ROOT / "tiers"
PACKAGES_DIR = DB26_ROOT / "packages"
URU_BIN = REPO_ROOT / "URU Utility" / "target" / "release" / "uru"


def sha256_of_file(filepath: Path) -> str:
    h = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def package_tier(tier: str, parity: int = 0):
    tier_dir = TIERS_DIR / tier
    if not tier_dir.exists():
        sys.exit(f"Error: Tier directory {tier_dir} does not exist. Run fetch_dungbeetle.py --tier {tier} first.")

    PACKAGES_DIR.mkdir(parents=True, exist_ok=True)
    pkg_base = f"dungbeetle26_{tier}_v1.0"

    # Safeguard against disk exhaustion on virtual SSD
    target_dir = PACKAGES_DIR
    st = shutil.disk_usage(PACKAGES_DIR)
    if st.free < 6 * (1024 ** 3):
        ext_dir = Path("/home/saleeshwsl2/db26_corpus/packages")
        ext_dir.mkdir(parents=True, exist_ok=True)
        target_dir = ext_dir
        print(f"Notice: Staging release packages on high-capacity storage ({ext_dir}) and symlinking to {PACKAGES_DIR}.")

    print(f"\n==================================================================")
    print(f"Packaging DungBeetle26 Tier: [{tier.upper()}]")
    print(f"==================================================================")

    entries = [p.name for p in sorted(tier_dir.iterdir())]

    # 1. Package as standard TAR.ZST using URU
    tar_zst_path = target_dir / f"{pkg_base}.tar.zst"
    print(f"  → Creating {tar_zst_path.name}...")
    cmd_tar = [str(URU_BIN), "a", "-l", "6", str(tar_zst_path)] + entries
    subprocess.check_call(cmd_tar, cwd=str(tier_dir))

    # 2. Package as URU ZUR container
    zur_path = target_dir / f"{pkg_base}.zur"
    print(f"  → Creating resilient {zur_path.name} (ZUR container, profile: balanced)...")
    cmd_zur = [str(URU_BIN), "a", "--profile", "balanced"]
    if parity > 0:
        cmd_zur.extend(["-p", str(parity)])
    cmd_zur.extend([str(zur_path)] + entries)
    subprocess.check_call(cmd_zur, cwd=str(tier_dir))

    # 3. Create SHA-256 Checksums
    checksum_file = target_dir / f"{pkg_base}.sha256"
    lines = [
        f"{sha256_of_file(tar_zst_path)}  {tar_zst_path.name}",
        f"{sha256_of_file(zur_path)}  {zur_path.name}"
    ]
    checksum_file.write_text("\n".join(lines) + "\n", encoding="utf-8")

    # Symlink into PACKAGES_DIR if staged externally
    if target_dir != PACKAGES_DIR:
        for f in [tar_zst_path, zur_path, checksum_file]:
            link = PACKAGES_DIR / f.name
            if link.is_symlink() or link.exists():
                link.unlink()
            link.symlink_to(f)

    print(f"\n✔ Packages created successfully:")
    print(f"   • TAR.ZST: {tar_zst_path} ({tar_zst_path.stat().st_size / (1024*1024):.2f} MB)")
    print(f"   • ZUR:     {zur_path} ({zur_path.stat().st_size / (1024*1024):.2f} MB)")
    print(f"   • Hashes:  {checksum_file}")


def main():
    parser = argparse.ArgumentParser(description="DungBeetle26 Packaging Utility")
    parser.add_argument("--tier", choices=["compact", "standard", "extended", "tier1_basic", "tier2_standard"], default="tier1_basic", help="Scale tier")
    parser.add_argument("--parity", type=int, default=0, help="Reed-Solomon parity percentage (default: 0)")
    args = parser.parse_args()

    package_tier(args.tier, args.parity)


if __name__ == "__main__":
    main()
