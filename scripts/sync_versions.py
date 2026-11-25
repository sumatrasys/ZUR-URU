#!/usr/bin/env python3
"""
sync_versions.py
================
Single-Source-of-Truth Version Synchronizer across the Decoupled URU & ZUR Ecosystem.

Decoupled Product Architecture:
  1. ZUR compression format:         v0.8.3-beta.1
  2. URU software Engine (CLI):      v0.4.2-beta1
  3. URU Windows GUI:                v0.3.5-beta1
  4. URU MacOS GUI:                  v0.1.3-alpha1
  5. URU Linux GUI:                  v0.1.5-alpha1
  6. DungBeetle26 (Basic & Standard):v0.7.1
"""

import os
import re
import sys

BASE_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))

# Canonical product version definitions
ZUR_VERSION = "0.8.3-beta.1"
URU_CLI_VERSION = "0.4.2-beta1"
URU_WIN_GUI_VERSION = "0.3.5-beta1"
URU_MAC_GUI_VERSION = "0.1.3-alpha1"
URU_LIN_GUI_VERSION = "0.1.5-alpha1"
DUNGBEETLE_VERSION = "0.7.1"

# Derived packaging strings
URU_CLI_DEB_VERSION = "0.4.2~beta1"
URU_CLI_ARCH_VERSION = "0.4.2beta1"
URU_CLI_PEP440_VERSION = "0.4.2b1"
URU_CLI_TAG = f"v{URU_CLI_VERSION}"

URU_WIN_NUMERIC = "0.3.5.0"
URU_MAC_NUMERIC = "0.1.3.0"
URU_LIN_NUMERIC = "0.1.5.0"

# ZUR format constants
ZUR_SPEC_DRAFT = 4
ZUR_WIRE_MAJOR = 0
ZUR_WIRE_MINOR = 8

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
    print("======================================================================")
    print("Synchronizing Decoupled Product Ecosystem Versions:")
    print(f"  1. ZUR compression format:         v{ZUR_VERSION}")
    print(f"  2. URU software Engine (CLI):      v{URU_CLI_VERSION} (Deb: {URU_CLI_DEB_VERSION}, Arch: {URU_CLI_ARCH_VERSION})")
    print(f"  3. URU Windows GUI:                v{URU_WIN_GUI_VERSION} (Numeric: {URU_WIN_NUMERIC})")
    print(f"  4. URU MacOS GUI:                  v{URU_MAC_GUI_VERSION} (Numeric: {URU_MAC_NUMERIC})")
    print(f"  5. URU Linux GUI:                  v{URU_LIN_GUI_VERSION} (Numeric: {URU_LIN_NUMERIC})")
    print(f"  6. DungBeetle26 Benchmark Corpus:  v{DUNGBEETLE_VERSION}")
    print("======================================================================\n")

    # 1. URU Workspace Cargo.toml (Engine / CLI core)
    replace_in_file(
        "URU Utility/Cargo.toml",
        r'\[workspace\.package\]\nversion = "[^"]+"',
        f'[workspace.package]\nversion = "{URU_CLI_VERSION}"'
    )

    # 2. Linux GUI Cargo.toml
    replace_in_file(
        "URU Utility/crates/uru-gui-linux/Cargo.toml",
        r'\[package\]\nname = "uru-gui-linux"\n(version = "[^"]+"|version\.workspace = true)',
        f'[package]\nname = "uru-gui-linux"\nversion = "{URU_LIN_GUI_VERSION}"'
    )

    # 3. macOS GUI Cargo.toml
    replace_in_file(
        "URU Utility/crates/uru-gui-macos/Cargo.toml",
        r'\[package\]\nname = "uru-gui-macos"\n(version = "[^"]+"|version\.workspace = true)',
        f'[package]\nname = "uru-gui-macos"\nversion = "{URU_MAC_GUI_VERSION}"'
    )

    # 4. ZUR Cargo.toml
    replace_in_file(
        "ZUR Format/Cargo.toml",
        r'\[workspace\.package\]\nversion = "[^"]+"',
        f'[workspace.package]\nversion = "{ZUR_VERSION}"'
    )

    # 5. libzur.h C99 headers
    for h_path in ["ZUR Format/libzur-minimal/include/libzur.h", "platforms/linux/debian/usr/include/uru/libzur.h"]:
        replace_in_file(h_path, r'#define LIBZUR_VERSION_STRING\s+"[^"]+"', f'#define LIBZUR_VERSION_STRING     "{ZUR_VERSION}"')
        replace_in_file(h_path, r'#define LIBZUR_VERSION_MAJOR\s+\d+', f'#define LIBZUR_VERSION_MAJOR      0')
        replace_in_file(h_path, r'#define LIBZUR_VERSION_MINOR\s+\d+', f'#define LIBZUR_VERSION_MINOR      8')
        replace_in_file(h_path, r'#define LIBZUR_VERSION_PATCH\s+\d+', f'#define LIBZUR_VERSION_PATCH      3')

    # 6. Windows GUI UruApp.csproj & AboutWindow.xaml
    replace_in_file(
        "platforms/windows/Uru.App/UruApp.csproj",
        r'<Version>[^<]+</Version>',
        f'<Version>{URU_WIN_GUI_VERSION}</Version>'
    )
    replace_in_file(
        "platforms/windows/Uru.App/UruApp.csproj",
        r'<AssemblyVersion>[^<]+</AssemblyVersion>',
        f'<AssemblyVersion>{URU_WIN_NUMERIC}</AssemblyVersion>'
    )
    replace_in_file(
        "platforms/windows/Uru.App/UruApp.csproj",
        r'<FileVersion>[^<]+</FileVersion>',
        f'<FileVersion>{URU_WIN_NUMERIC}</FileVersion>'
    )

    # 7. Windows AppxManifest
    replace_in_file(
        "platforms/windows/installer/AppxManifest.xml",
        r'Version="[0-9\.]+"',
        f'Version="{URU_WIN_NUMERIC}"'
    )

    # 8. Inno Setup scripts (Windows GUI installers)
    for iss in ["platforms/windows/installer/uru_setup.iss", "platforms/windows/installer/uru_setup_arm64.iss"]:
        replace_in_file(iss, r'#define AppVersion "[^"]+"', f'#define AppVersion "{URU_WIN_GUI_VERSION}"')
        replace_in_file(iss, r'VersionInfoVersion=[0-9\.]+', f'VersionInfoVersion={URU_WIN_NUMERIC}')
        replace_in_file(iss, r'VersionInfoTextVersion=[^\n]+', f'VersionInfoTextVersion={URU_WIN_GUI_VERSION}')

    # 9. macOS Info.plist
    replace_in_file(
        "platforms/macos/Uru.app/Contents/Info.plist",
        r'<key>CFBundleShortVersionString</key>\s*<string>[^<]+</string>',
        f'<key>CFBundleShortVersionString</key>\n    <string>{URU_MAC_GUI_VERSION}</string>'
    )
    replace_in_file(
        "platforms/macos/Uru.app/Contents/Info.plist",
        r'<key>CFBundleVersion</key>\s*<string>[^<]+</string>',
        f'<key>CFBundleVersion</key>\n    <string>{URU_MAC_NUMERIC}</string>'
    )

    # 10. Linux AppImage builder
    replace_in_file(
        "platforms/linux/build_appimage.sh",
        r'VERSION="[^"]+"',
        f'VERSION="{URU_LIN_GUI_VERSION}"'
    )

    # 11. Debian Control (CLI engine package)
    replace_in_file(
        "platforms/linux/debian/DEBIAN/control",
        r'Version: [^\n]+',
        f'Version: {URU_CLI_DEB_VERSION}'
    )

    # 12. Homebrew Formula
    replace_in_file(
        "Formula/uru.rb",
        r'version "[^"]+"',
        f'version "{URU_CLI_VERSION}"'
    )
    replace_in_file(
        "Formula/uru.rb",
        r'releases/download/[^/]+',
        f'releases/download/{URU_CLI_TAG}'
    )

    # 13. CITATION.cff
    for cff in ["CITATION.cff", "docs/CITATION.cff"]:
        replace_in_file(
            cff,
            r'version: "[^"]+"',
            f'version: "{URU_CLI_VERSION}"'
        )

    # 14. DungBeetle26 Documentation & Packaging
    for db_doc in ["DungBeetle26/README.md", "DungBeetle26/TIER1_BASIC_INFO.md", "DungBeetle26/TIER2_STANDARD_INFO.md"]:
        replace_in_file(db_doc, r'DungBeetle26 \(v[0-9\.]+\)', f'DungBeetle26 (v{DUNGBEETLE_VERSION})')
        replace_in_file(db_doc, r'\*\*Corpus Version:\*\* `?[0-9\.]+`?', f'**Corpus Version:** `{DUNGBEETLE_VERSION}`')
        replace_in_file(db_doc, r'dungbeetle26_tier1_basic_v[0-9\.]+\.zip', f'dungbeetle26_tier1_basic_v{DUNGBEETLE_VERSION}.zip')
        replace_in_file(db_doc, r'dungbeetle26_tier2_standard_v[0-9\.]+\.zip', f'dungbeetle26_tier2_standard_v{DUNGBEETLE_VERSION}.zip')

    replace_in_file(
        "DungBeetle26/package_dungbeetle.py",
        r'dungbeetle26_\{tier\}_v[0-9\.]+',
        f'dungbeetle26_{{tier}}_v{DUNGBEETLE_VERSION}'
    )

    print("\n✔ All decoupled ecosystem targets successfully synchronized!")

if __name__ == "__main__":
    sync_all()
