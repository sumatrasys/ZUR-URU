#!/usr/bin/env python3
"""
sync_versions.py
================
Single-Source-of-Truth Version Synchronizer across the URU, ZUR, and DungBeetle26 ecosystems.

Decoupled Product Architecture:
  1. URU Utility: 0.4.0-beta.1 (CLI, core engine, hardware governor, GUIs)
  2. ZUR Format: 0.3.0-beta.1 (Specification Draft 4, wire format v0.3, C99 reader)
  3. DungBeetle26: 0.2.0 (Standardized benchmark corpus)

Derives all ecosystem-specific strings:
  - Cargo / SemVer: 0.4.0-beta.1
  - Debian (dpkg): 0.4.0~beta.1
  - Arch Linux: 0.4.0beta1
  - Python / PyPI (PEP 440): 0.4.0b1
  - Windows MSIX / Inno Setup: 0.4.0.0
"""

import os
import re
import sys

BASE_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))

# Canonical product version definitions
URU_VERSION = "0.4.0-beta.1"
ZUR_VERSION = "0.3.0-beta.1"
DUNGBEETLE_VERSION = "0.2.0"

# Derived packaging strings for URU
URU_DEB_VERSION = "0.4.0~beta.1"      # dpkg tilde sorts before release (0.4.0~beta.1 < 0.4.0)
URU_ARCH_VERSION = "0.4.0beta1"       # pacman vercmp forbids hyphens
URU_PEP440_VERSION = "0.4.0b1"        # PEP 440 pre-release format
URU_WIN_NUMERIC = "0.4.0.0"          # Windows 4-part numeric tuple
URU_TAG = f"v{URU_VERSION}"

# ZUR format constants
ZUR_SPEC_DRAFT = 4
ZUR_WIRE_MAJOR = 0
ZUR_WIRE_MINOR = 3

def replace_in_file(path, pattern, replacement):
    full_path = os.path.join(BASE_DIR, path)
    if not os.path.exists(full_path):
        print(f"⚠️ Warning: File not found: {path}")
        return False
    with open(full_path, "r", encoding="utf-8") as f:
        content = f.read()
    new_content = re.sub(pattern, replacement, content)
    if content != new_content:
        with open(full_path, "w", encoding="utf-8") as f:
            f.write(new_content)
        print(f"✔ Synchronized: {path}")
        return True
    else:
        print(f"• Already up-to-date: {path}")
        return False

def sync_all():
    print(f"======================================================================")
    print(f"Synchronizing Decoupled Product Ecosystem Versions:")
    print(f"  • URU Utility:      {URU_VERSION} (Deb: {URU_DEB_VERSION}, Arch: {URU_ARCH_VERSION}, Win: {URU_WIN_NUMERIC})")
    print(f"  • ZUR Container:    {ZUR_VERSION} (Wire: v{ZUR_WIRE_MAJOR}.{ZUR_WIRE_MINOR}, Draft: {ZUR_SPEC_DRAFT})")
    print(f"  • DungBeetle26:     {DUNGBEETLE_VERSION}")
    print(f"======================================================================\n")

    # 1. URU Cargo.toml
    replace_in_file(
        "URU Utility/Cargo.toml",
        r'\[workspace\.package\]\nversion = "[^"]+"',
        f'[workspace.package]\nversion = "{URU_VERSION}"'
    )

    # 2. ZUR Cargo.toml
    replace_in_file(
        "ZUR Format/Cargo.toml",
        r'\[workspace\.package\]\nversion = "[^"]+"',
        f'[workspace.package]\nversion = "{ZUR_VERSION}"'
    )

    # 3. CITATION.cff
    replace_in_file(
        "CITATION.cff",
        r'version: "[^"]+"',
        f'version: "{URU_VERSION}"'
    )

    # 4. Debian Control
    replace_in_file(
        "platforms/linux/debian/DEBIAN/control",
        r'Version: [^\n]+',
        f'Version: {URU_DEB_VERSION}'
    )

    # 5. Homebrew Formula
    replace_in_file(
        "Formula/uru.rb",
        r'version "[^"]+"',
        f'version "{URU_VERSION}"'
    )
    replace_in_file(
        "Formula/uru.rb",
        r'releases/download/[^/]+',
        f'releases/download/{URU_TAG}'
    )
    replace_in_file(
        "Formula/uru.rb",
        r'uru-v[0-9a-zA-Z\.\-]+-(aarch64|x86_64)',
        lambda m: f'uru-{URU_TAG}-{m.group(1)}'
    )

    # 6. Windows AppxManifest
    replace_in_file(
        "platforms/windows/installer/AppxManifest.xml",
        r'Version="[0-9\.]+"',
        f'Version="{URU_WIN_NUMERIC}"'
    )

    # 7. Inno Setup scripts
    for iss in ["platforms/windows/installer/uru_setup.iss", "platforms/windows/installer/uru_setup_arm64.iss"]:
        replace_in_file(iss, r'#define AppVersion "[^"]+"', f'#define AppVersion "{URU_VERSION}"')
        replace_in_file(iss, r'VersionInfoVersion=[0-9\.]+', f'VersionInfoVersion={URU_WIN_NUMERIC}')
        replace_in_file(iss, r'VersionInfoTextVersion=[^\n]+', f'VersionInfoTextVersion={URU_VERSION}')

    # 8. macOS Info.plist
    replace_in_file(
        "platforms/macos/Uru.app/Contents/Info.plist",
        r'<key>CFBundleShortVersionString</key>\s*<string>[^<]+</string>',
        f'<key>CFBundleShortVersionString</key>\n    <string>{URU_VERSION}</string>'
    )
    replace_in_file(
        "platforms/macos/Uru.app/Contents/Info.plist",
        r'<key>CFBundleVersion</key>\s*<string>[^<]+</string>',
        f'<key>CFBundleVersion</key>\n    <string>{URU_WIN_NUMERIC}</string>'
    )

    # 9. Packaging scripts
    for py_script in ["scripts/package_all_cli.py", "scripts/package_all_gui.py", "scripts/package_distributions.py"]:
        replace_in_file(py_script, r'VERSION = "[^"]+"', f'VERSION = "{URU_VERSION}"')
    replace_in_file("scripts/package_all_cli.py", r'DEB_VERSION = "[^"]+"', f'DEB_VERSION = "{URU_DEB_VERSION}"')
    replace_in_file("scripts/package_all_cli.py", r'ARCH_VERSION = "[^"]+"', f'ARCH_VERSION = "{URU_ARCH_VERSION}"')

    # 10. DungBeetle26 Documentation
    for db_doc in ["DungBeetle26/README.md", "DungBeetle26/TIER1_BASIC_INFO.md", "DungBeetle26/TIER2_STANDARD_INFO.md"]:
        replace_in_file(db_doc, r'DungBeetle26 \(v[0-9\.]+\)', f'DungBeetle26 (v{DUNGBEETLE_VERSION})')
        replace_in_file(db_doc, r'\*\*Corpus Version:\*\* [0-9\.]+', f'**Corpus Version:** {DUNGBEETLE_VERSION}')

    print("\n✔ All ecosystem targets successfully synchronized!")

if __name__ == "__main__":
    sync_all()

