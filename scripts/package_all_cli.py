#!/usr/bin/env python3
"""
Master Distribution Packager for URU v0.4.5beta
Builds:
  Folder 1: dist/ (Packaged archives: .tar.gz, .deb, .pkg.tar.zst, .zip, SHA256SUMS.txt, DISTRIBUTION_MANIFEST.md)
  Folder 2: dist_cli_binaries/ (Uncompressed, ready-to-run directory trees per target system, SHA256SUMS.txt, README.md)
"""

import os
import sys
import shutil
import tarfile
import zipfile
import hashlib
import subprocess
from pathlib import Path

VERSION = "0.4.0-beta.1"
DEB_VERSION = "0.4.0~beta.1"
ARCH_VERSION = "0.4.0beta1"
ROOT_DIR = Path(__file__).resolve().parent.parent
DIST_DIR = ROOT_DIR / "dist"
BINARIES_DIR = ROOT_DIR / "dist_cli_binaries"

# Source binary mapping
TARGET_BINARIES = {
    "linux-x86_64": {
        "uru": ROOT_DIR / "URU Utility" / "target" / "release" / "uru",
        "uru-sfx": ROOT_DIR / "URU Utility" / "target" / "release" / "uru-sfx",
        "liburu.so": ROOT_DIR / "URU Utility" / "target" / "release" / "liburu.so",
        "libzur.so": ROOT_DIR / "ZUR Format" / "libzur-minimal" / "libzur.so",
        "libzur.a": ROOT_DIR / "ZUR Format" / "libzur-minimal" / "libzur.a",
    },
    "linux-arm64": {
        "uru": ROOT_DIR / "URU Utility" / "target" / "aarch64-unknown-linux-gnu" / "release" / "uru",
        "uru-sfx": ROOT_DIR / "URU Utility" / "target" / "aarch64-unknown-linux-gnu" / "release" / "uru-sfx",
        "liburu.so": ROOT_DIR / "URU Utility" / "target" / "aarch64-unknown-linux-gnu" / "release" / "liburu.so",
    },
    "windows-x86_64": {
        "uru.exe": ROOT_DIR / "release_windows" / "uru.exe",
        "UruShellExt.dll": ROOT_DIR / "release_windows" / "UruShellExt.dll",
    },
    "windows-arm64": {
        "uru.exe": ROOT_DIR / "release_windows_arm64" / "uru.exe",
        "UruShellExt_arm64.dll": ROOT_DIR / "release_windows_arm64" / "UruShellExt.dll",
    },
    "macos-arm64": {
        "uru": ROOT_DIR / "platforms" / "macos" / "Uru.app" / "Contents" / "MacOS" / "uru",
    },
    "macos-x86_64": {
        "uru": ROOT_DIR / "platforms" / "macos" / "Uru.app" / "Contents" / "MacOS" / "uru",
    },
}

COMMON_DOCS = [
    ROOT_DIR / "README.md",
    ROOT_DIR / "CHANGELOG.md",
    ROOT_DIR / "LICENSE",
    ROOT_DIR / "LICENSE-GPL",
]

ARCH_DOCS = [
    ROOT_DIR / "docs" / "SYSTEMS_ARCHITECTURE.md",
    ROOT_DIR / "docs" / "CRYPTOGRAPHIC_SPECIFICATION.md",
    ROOT_DIR / "docs" / "LICENSING_AND_IP_STRATEGY.md",
    ROOT_DIR / "docs" / "WINDOWS_INTEGRATION_AND_INSTALLER.md",
    ROOT_DIR / "docs" / "PLUGIN_DEVELOPMENT_GUIDE.md",
    ROOT_DIR / "docs" / "PROJECT_STATUS_AND_ROADMAP.md",
    ROOT_DIR / "docs" / "DISTRIBUTED_COMPUTING_SPEC.md",
    ROOT_DIR / "docs" / "ZUR_CONTAINER_SPECIFICATION.md",
    ROOT_DIR / "docs" / "DEVELOPER_HANDBOOK.md",
]

HEADERS = [
    ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "include" / "uru" / "uru.h",
    ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "include" / "uru" / "libzur.h",
]

COMPLETIONS = {
    "bash": ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "share" / "bash-completion" / "completions" / "uru",
    "zsh": ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "share" / "zsh" / "site-functions" / "_uru",
    "fish": ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "share" / "fish" / "vendor_completions.d" / "uru.fish",
}

MAN_PAGE = ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "share" / "man" / "man1" / "uru.1"

INSTALL_SH_UNIX = """#!/usr/bin/env bash
# URU CLI v{version} Installer for Unix-like Systems
set -euo pipefail

PREFIX="${{PREFIX:-/usr/local}}"
BIN_DIR="${{PREFIX}}/bin"
LIB_DIR="${{PREFIX}}/lib"
INCLUDE_DIR="${{PREFIX}}/include/uru"
MAN_DIR="${{PREFIX}}/share/man/man1"
BASH_COMP_DIR="${{PREFIX}}/share/bash-completion/completions"
ZSH_COMP_DIR="${{PREFIX}}/share/zsh/site-functions"
FISH_COMP_DIR="${{PREFIX}}/share/fish/vendor_completions.d"

echo "=== Installing URU CLI v{version} to ${{PREFIX}} ==="

# Check permissions
if [ "$(id -u)" -ne 0 ] && [ "${{PREFIX}}" = "/usr/local" ]; then
    echo "Notice: Installing to ${{PREFIX}} may require root privileges. Try running with sudo if it fails."
fi

mkdir -p "${{BIN_DIR}}"
if [ -f bin/uru ]; then
    install -m 0755 bin/uru "${{BIN_DIR}}/uru"
    echo "  Installed ${{BIN_DIR}}/uru"
elif [ -f uru ]; then
    install -m 0755 uru "${{BIN_DIR}}/uru"
    echo "  Installed ${{BIN_DIR}}/uru"
fi

if [ -f bin/uru-sfx ]; then
    install -m 0755 bin/uru-sfx "${{BIN_DIR}}/uru-sfx"
    echo "  Installed ${{BIN_DIR}}/uru-sfx"
fi

# Libraries
if [ -d lib ]; then
    mkdir -p "${{LIB_DIR}}"
    for f in lib/*; do
        if [ -f "$f" ]; then
            install -m 0755 "$f" "${{LIB_DIR}}/"
            echo "  Installed ${{LIB_DIR}}/$(basename "$f")"
        fi
    done
fi

# Headers
if [ -d include ]; then
    mkdir -p "${{INCLUDE_DIR}}"
    for f in include/*; do
        if [ -f "$f" ]; then
            install -m 0644 "$f" "${{INCLUDE_DIR}}/"
            echo "  Installed ${{INCLUDE_DIR}}/$(basename "$f")"
        fi
    done
fi

# Man pages
if [ -f share/man/man1/uru.1 ]; then
    mkdir -p "${{MAN_DIR}}"
    install -m 0644 share/man/man1/uru.1 "${{MAN_DIR}}/uru.1"
    echo "  Installed ${{MAN_DIR}}/uru.1"
fi

# Completions
if [ -f share/bash-completion/completions/uru ]; then
    mkdir -p "${{BASH_COMP_DIR}}"
    install -m 0644 share/bash-completion/completions/uru "${{BASH_COMP_DIR}}/uru"
fi
if [ -f share/zsh/site-functions/_uru ]; then
    mkdir -p "${{ZSH_COMP_DIR}}"
    install -m 0644 share/zsh/site-functions/_uru "${{ZSH_COMP_DIR}}/_uru"
fi
if [ -f share/fish/vendor_completions.d/uru.fish ]; then
    mkdir -p "${{FISH_COMP_DIR}}"
    install -m 0644 share/fish/vendor_completions.d/uru.fish "${{FISH_COMP_DIR}}/uru.fish"
fi

echo "=== URU CLI v{version} successfully installed! ==="
"${{BIN_DIR}}/uru" --version || true
"""

INSTALL_BAT_WINDOWS = """@echo off
REM URU CLI v{version} Windows Quick Installer
echo ========================================================
echo Installing URU CLI v{version} for Windows
echo ========================================================

set TARGET_DIR=%LOCALAPPDATA%\\Programs\\Uru
echo Target Directory: %TARGET_DIR%

if not exist "%TARGET_DIR%" mkdir "%TARGET_DIR%"
if not exist "%TARGET_DIR%\\include" mkdir "%TARGET_DIR%\\include"
if not exist "%TARGET_DIR%\\docs" mkdir "%TARGET_DIR%\\docs"

echo Copying binaries and dependencies...
copy /Y uru.exe "%TARGET_DIR%\\uru.exe" >nul
if exist uru-sfx.exe copy /Y uru-sfx.exe "%TARGET_DIR%\\uru-sfx.exe" >nul
if exist UruShellExt.dll copy /Y UruShellExt.dll "%TARGET_DIR%\\UruShellExt.dll" >nul
if exist UruShellExt_arm64.dll copy /Y UruShellExt_arm64.dll "%TARGET_DIR%\\UruShellExt_arm64.dll" >nul

if exist include\\* copy /Y include\\* "%TARGET_DIR%\\include\\" >nul
if exist docs\\* copy /Y docs\\* "%TARGET_DIR%\\docs\\" >nul
copy /Y README.md "%TARGET_DIR%\\" >nul
copy /Y LICENSE-MIT "%TARGET_DIR%\\" >nul

echo Registering User Environment PATH...
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ';%TARGET_DIR%', 'User')"

echo ========================================================
echo URU CLI v{version} successfully installed!
echo Open a new Command Prompt or PowerShell and type: uru --help
echo ========================================================
pause
"""

def compute_sha256(filepath):
    h = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(1048576):
            h.update(chunk)
    return h.hexdigest()

def create_dist_cli_binaries():
    print("\n========================================================")
    print("Populating Folder 2: dist_cli_binaries/ (Standalone Trees)")
    print("========================================================")
    if BINARIES_DIR.exists():
        shutil.rmtree(BINARIES_DIR)
    BINARIES_DIR.mkdir(parents=True, exist_ok=True)

    for platform_id, files in TARGET_BINARIES.items():
        plat_dir = BINARIES_DIR / platform_id
        plat_dir.mkdir(parents=True, exist_ok=True)
        is_windows = "windows" in platform_id
        is_unix = not is_windows

        if is_unix:
            bin_dir = plat_dir / "bin"
            lib_dir = plat_dir / "lib"
            inc_dir = plat_dir / "include"
            share_dir = plat_dir / "share"
            bin_dir.mkdir(parents=True, exist_ok=True)
            lib_dir.mkdir(parents=True, exist_ok=True)
            inc_dir.mkdir(parents=True, exist_ok=True)
            
            # Binary files
            for name, src in files.items():
                if name in ["uru", "uru-sfx"]:
                    shutil.copy2(src, bin_dir / name)
                    os.chmod(bin_dir / name, 0o755)
                elif name.startswith("lib"):
                    shutil.copy2(src, lib_dir / name)
                    os.chmod(lib_dir / name, 0o755)

            # Headers
            for h in HEADERS:
                if h.exists():
                    shutil.copy2(h, inc_dir / h.name)

            # Man page
            man_target = share_dir / "man" / "man1"
            man_target.mkdir(parents=True, exist_ok=True)
            if MAN_PAGE.exists():
                shutil.copy2(MAN_PAGE, man_target / "uru.1")

            # Completions
            for comp_shell, comp_src in COMPLETIONS.items():
                if comp_src.exists():
                    if comp_shell == "bash":
                        td = share_dir / "bash-completion" / "completions"
                        td.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(comp_src, td / "uru")
                    elif comp_shell == "zsh":
                        td = share_dir / "zsh" / "site-functions"
                        td.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(comp_src, td / "_uru")
                    elif comp_shell == "fish":
                        td = share_dir / "fish" / "vendor_completions.d"
                        td.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(comp_src, td / "uru.fish")

            # Installer script
            installer = plat_dir / "install.sh"
            installer.write_text(INSTALL_SH_UNIX.format(version=VERSION))
            os.chmod(installer, 0o755)

        else: # Windows
            inc_dir = plat_dir / "include"
            inc_dir.mkdir(parents=True, exist_ok=True)
            for name, src in files.items():
                shutil.copy2(src, plat_dir / name)

            # Headers
            for h in HEADERS:
                if h.exists():
                    shutil.copy2(h, inc_dir / h.name)

            # Install and utility scripts
            installer = plat_dir / "install.bat"
            installer.write_text(INSTALL_BAT_WINDOWS.format(version=VERSION))
            
            # Copy cleanup and shell scripts from platforms/windows/installer if available
            win_installer_src = ROOT_DIR / "platforms" / "windows" / "installer"
            for sname in ["clean_uru_residues.bat", "register_shell.bat", "unregister_shell.bat"]:
                sf = win_installer_src / sname
                if sf.exists():
                    shutil.copy2(sf, plat_dir / sname)

        # Common docs
        docs_dir = plat_dir / "docs"
        docs_dir.mkdir(parents=True, exist_ok=True)
        for doc in ARCH_DOCS:
            if doc.exists():
                shutil.copy2(doc, docs_dir / doc.name)
        for cdoc in COMMON_DOCS:
            if cdoc.exists():
                shutil.copy2(cdoc, plat_dir / cdoc.name)

        print(f"  + Prepared standalone directory: dist_cli_binaries/{platform_id}")

    # Generate README for dist_cli_binaries
    readme_content = f"""# URU CLI v{VERSION} - Native Uncompressed Binaries Directory

This directory contains standalone, uncompressed, ready-to-deploy binary distribution trees for all supported host architectures.

## Architecture Directory Structure
- `linux-x86_64/`: 64-bit Linux ELF executables (`uru`, `uru-sfx`, `liburu.so`, `libzur.so`, headers, man pages, shell completions, `install.sh`)
- `linux-arm64/`: 64-bit ARM Linux ELF executables (`uru`, headers, man pages, completions, `install.sh`)
- `windows-x86_64/`: 64-bit Windows PE32+ executables (`uru.exe`, `UruShellExt.dll`, headers, `install.bat`, `clean_uru_residues.bat`)
- `windows-arm64/`: 64-bit ARM Windows PE32+ executables (`uru.exe`, `UruShellExt_arm64.dll`, headers, `install.bat`)
- `macos-arm64/`: Apple Silicon (M1/M2/M3/M4) Mach-O 64-bit ARM executable (`uru`, headers, man pages, completions, `install.sh`)
- `macos-x86_64/`: macOS Intel Mach-O 64-bit x86_64 executable (`uru`, headers, man pages, completions, `install.sh`)

## Quick Installation

### Linux & macOS
```bash
cd <architecture-folder>
sudo ./install.sh
```

### Windows
```cmd
cd <architecture-folder>
install.bat
```

## Checksum Verification
To verify the integrity of all binary distributions:
```bash
sha256sum -c SHA256SUMS.txt
```
"""
    (BINARIES_DIR / "README.md").write_text(readme_content)

    # Generate SHA256SUMS.txt for dist_cli_binaries
    checksum_lines = []
    for root, dirs, files in os.walk(BINARIES_DIR):
        dirs.sort()
        for f in sorted(files):
            if f == "SHA256SUMS.txt":
                continue
            fp = Path(root) / f
            rel = fp.relative_to(BINARIES_DIR)
            csum = compute_sha256(fp)
            checksum_lines.append(f"{csum}  {rel}")
    (BINARIES_DIR / "SHA256SUMS.txt").write_text("\n".join(checksum_lines) + "\n")
    print(f"  + Generated dist_cli_binaries/SHA256SUMS.txt with {len(checksum_lines)} entries.")

def create_dist_archives():
    print("\n========================================================")
    print("Populating Folder 1: dist/ (Packaged Release Archives)")
    print("========================================================")
    DIST_DIR.mkdir(parents=True, exist_ok=True)

    # Clean previous non-archives or staging directories in dist/
    for p in DIST_DIR.iterdir():
        if p.is_dir():
            shutil.rmtree(p)

    # 1. Package .tar.gz for Linux & macOS
    tar_platforms = [
        ("linux-x86_64", f"uru-v{VERSION}-linux-x86_64.tar.gz"),
        ("linux-arm64", f"uru-v{VERSION}-linux-arm64.tar.gz"),
        ("macos-arm64", f"uru-v{VERSION}-macos-arm64.tar.gz"),
        ("macos-x86_64", f"uru-v{VERSION}-macos-x86_64.tar.gz"),
    ]
    for plat_id, tar_name in tar_platforms:
        src_dir = BINARIES_DIR / plat_id
        tar_path = DIST_DIR / tar_name
        arc_root = f"uru-v{VERSION}-{plat_id}"
        print(f"  * Packaging {tar_name}...")
        with tarfile.open(tar_path, "w:gz") as tar:
            tar.add(src_dir, arcname=arc_root)
        print(f"    -> {tar_path.name} ({tar_path.stat().st_size:,} bytes)")

    # 2. Package .zip for Windows
    zip_platforms = [
        ("windows-x86_64", f"uru-v{VERSION}-windows-x86_64.zip"),
        ("windows-arm64", f"uru-v{VERSION}-windows-arm64.zip"),
    ]
    for plat_id, zip_name in zip_platforms:
        src_dir = BINARIES_DIR / plat_id
        zip_path = DIST_DIR / zip_name
        arc_root = f"uru-v{VERSION}-{plat_id}"
        print(f"  * Packaging {zip_name}...")
        with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as z:
            for root, dirs, files in os.walk(src_dir):
                for f in files:
                    fp = Path(root) / f
                    rel = fp.relative_to(src_dir)
                    z.write(fp, arcname=f"{arc_root}/{rel}")
        print(f"    -> {zip_path.name} ({zip_path.stat().st_size:,} bytes)")

    # 3. Build Debian package for amd64
    build_deb_amd64()

    # 4. Build Debian package for arm64
    build_deb_arm64()

    # 5. Build RPM package for x86_64
    build_rpm_x86_64()

    # 6. Build RPM package for aarch64
    build_rpm_arm64()

    # 7. Build Arch Linux pkg.tar.zst package
    build_arch_package()

    # Generate Manifest & SHA256SUMS in dist/
    generate_dist_manifest_and_checksums()

def build_deb_amd64():
    print("  * Packaging Debian package for amd64...")
    staging = DIST_DIR / "staging_deb_amd64"
    if staging.exists():
        shutil.rmtree(staging)
    staging.mkdir(parents=True, exist_ok=True)

    # Copy debian control structure
    deb_src = ROOT_DIR / "platforms" / "linux" / "debian"
    shutil.copytree(deb_src / "DEBIAN", staging / "DEBIAN")
    shutil.copytree(deb_src / "usr", staging / "usr")
    if (deb_src / "etc").exists():
        shutil.copytree(deb_src / "etc", staging / "etc")

    # Overwrite binaries with latest compiled release
    bin_target = staging / "usr" / "bin"
    bin_target.mkdir(parents=True, exist_ok=True)
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["uru"], bin_target / "uru")
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["uru-sfx"], bin_target / "uru-sfx")
    os.chmod(bin_target / "uru", 0o755)
    os.chmod(bin_target / "uru-sfx", 0o755)

    lib_target = staging / "usr" / "lib" / "x86_64-linux-gnu"
    lib_target.mkdir(parents=True, exist_ok=True)
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["liburu.so"], lib_target / "liburu.so")
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["libzur.so"], lib_target / "libzur.so")
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["libzur.a"], lib_target / "libzur.a")

    # Update control file version
    ctrl_file = staging / "DEBIAN" / "control"
    lines = []
    for l in ctrl_file.read_text().splitlines():
        if l.startswith("Version:"):
            lines.append(f"Version: {VERSION}")
        elif l.startswith("Architecture:"):
            lines.append("Architecture: amd64")
        else:
            lines.append(l)
    ctrl_file.write_text("\n".join(lines) + "\n")

    # Set proper permissions for Debian package
    subprocess.run(["chmod", "-R", "0755", str(staging / "DEBIAN")], check=True)
    subprocess.run(["chmod", "0644", str(staging / "DEBIAN" / "control")], check=True)

    deb_output = DIST_DIR / f"uru_{DEB_VERSION}_amd64.deb"
    subprocess.run(["dpkg-deb", "--build", "--root-owner-group", str(staging), str(deb_output)], check=True)
    shutil.rmtree(staging)
    print(f"    -> {deb_output.name} ({deb_output.stat().st_size:,} bytes)")

def build_deb_arm64():
    print("  * Packaging Debian package for arm64...")
    staging = DIST_DIR / "staging_deb_arm64"
    if staging.exists():
        shutil.rmtree(staging)
    staging.mkdir(parents=True, exist_ok=True)

    deb_src = ROOT_DIR / "platforms" / "linux" / "debian"
    shutil.copytree(deb_src / "DEBIAN", staging / "DEBIAN")
    shutil.copytree(deb_src / "usr", staging / "usr")
    if (deb_src / "etc").exists():
        shutil.copytree(deb_src / "etc", staging / "etc")

    # Clean x86_64 specific libs
    x86_lib = staging / "usr" / "lib" / "x86_64-linux-gnu"
    if x86_lib.exists():
        shutil.rmtree(x86_lib)

    # Overwrite binaries with arm64
    bin_target = staging / "usr" / "bin"
    bin_target.mkdir(parents=True, exist_ok=True)
    shutil.copy2(TARGET_BINARIES["linux-arm64"]["uru"], bin_target / "uru")
    os.chmod(bin_target / "uru", 0o755)

    if "uru-sfx" in TARGET_BINARIES["linux-arm64"] and TARGET_BINARIES["linux-arm64"]["uru-sfx"].exists():
        shutil.copy2(TARGET_BINARIES["linux-arm64"]["uru-sfx"], bin_target / "uru-sfx")
        os.chmod(bin_target / "uru-sfx", 0o755)

    if (bin_target / "uru-gui").exists():
        (bin_target / "uru-gui").unlink()

    # Multiarch lib directory
    arm_lib = staging / "usr" / "lib" / "aarch64-linux-gnu"
    arm_lib.mkdir(parents=True, exist_ok=True)
    if "liburu.so" in TARGET_BINARIES["linux-arm64"] and TARGET_BINARIES["linux-arm64"]["liburu.so"].exists():
        shutil.copy2(TARGET_BINARIES["linux-arm64"]["liburu.so"], arm_lib / "liburu.so")
        os.chmod(arm_lib / "liburu.so", 0o755)

    # Update control file version and architecture
    ctrl_file = staging / "DEBIAN" / "control"
    lines = []
    for l in ctrl_file.read_text().splitlines():
        if l.startswith("Version:"):
            lines.append(f"Version: {VERSION}")
        elif l.startswith("Architecture:"):
            lines.append("Architecture: arm64")
        elif l.startswith("Installed-Size:"):
            continue
        else:
            lines.append(l)

    installed_kb = sum(f.stat().st_size for f in staging.glob("**/*") if f.is_file()) // 1024
    lines.append(f"Installed-Size: {installed_kb}")
    ctrl_file.write_text("\n".join(lines) + "\n")

    # Re-calculate md5sums
    md5_file = staging / "DEBIAN" / "md5sums"
    with open(md5_file, "w") as mf:
        for f in sorted(staging.glob("usr/**/*")):
            if f.is_file():
                rel = f.relative_to(staging)
                h = hashlib.md5(f.read_bytes()).hexdigest()
                mf.write(f"{h}  {rel}\n")
        for f in sorted(staging.glob("etc/**/*")):
            if f.is_file():
                rel = f.relative_to(staging)
                h = hashlib.md5(f.read_bytes()).hexdigest()
                mf.write(f"{h}  {rel}\n")

    subprocess.run(["chmod", "-R", "0755", str(staging / "DEBIAN")], check=True)
    subprocess.run(["chmod", "0644", str(staging / "DEBIAN" / "control")], check=True)

    deb_output = DIST_DIR / f"uru_{DEB_VERSION}_arm64.deb"
    subprocess.run(["dpkg-deb", "--build", "--root-owner-group", str(staging), str(deb_output)], check=True)
    shutil.rmtree(staging)
    print(f"    -> {deb_output.name} ({deb_output.stat().st_size:,} bytes)")

def build_rpm_x86_64():
    print("  * Packaging RPM package for x86_64 (Fedora/RHEL/openSUSE)...")
    rpm_output = DIST_DIR / f"uru-{DEB_VERSION}-1.x86_64.rpm"
    cmd = [
        "cargo", "generate-rpm",
        "--target-dir", str(ROOT_DIR / "URU Utility" / "target"),
        "-a", "x86_64",
        "--auto-req", "disabled",
        "-s", f'version = "{DEB_VERSION}"',
        "-s", f'package.metadata.generate-rpm.assets = ['
              f'{{ source = "{TARGET_BINARIES["linux-x86_64"]["uru"]}", dest = "/usr/bin/uru", mode = "755" }},'
              f'{{ source = "{TARGET_BINARIES["linux-x86_64"]["uru-sfx"]}", dest = "/usr/bin/uru-sfx", mode = "755" }}'
              f']',
        "-o", str(rpm_output)
    ]
    subprocess.run(cmd, cwd=str(ROOT_DIR / "URU Utility" / "crates" / "uru-cli"), check=True)
    print(f"    -> {rpm_output.name} ({rpm_output.stat().st_size:,} bytes)")

def build_rpm_arm64():
    print("  * Packaging RPM package for aarch64 (Fedora/RHEL/openSUSE)...")
    rpm_output = DIST_DIR / f"uru-{DEB_VERSION}-1.aarch64.rpm"
    cmd = [
        "cargo", "generate-rpm",
        "--target", "aarch64-unknown-linux-gnu",
        "--target-dir", str(ROOT_DIR / "URU Utility" / "target"),
        "-a", "aarch64",
        "--auto-req", "disabled",
        "-s", f'version = "{DEB_VERSION}"',
        "-s", f'package.metadata.generate-rpm.assets = ['
              f'{{ source = "{TARGET_BINARIES["linux-arm64"]["uru"]}", dest = "/usr/bin/uru", mode = "755" }},'
              f'{{ source = "{TARGET_BINARIES["linux-arm64"]["uru-sfx"]}", dest = "/usr/bin/uru-sfx", mode = "755" }}'
              f']',
        "-o", str(rpm_output)
    ]
    subprocess.run(cmd, cwd=str(ROOT_DIR / "URU Utility" / "crates" / "uru-cli"), check=True)
    print(f"    -> {rpm_output.name} ({rpm_output.stat().st_size:,} bytes)")

def build_arch_package():
    print("  * Packaging Arch Linux (.pkg.tar.xz) package...")
    staging = DIST_DIR / "staging_arch"
    if staging.exists():
        shutil.rmtree(staging)
    staging.mkdir(parents=True, exist_ok=True)

    # Copy files into usr structure
    usr_dir = staging / "usr"
    bin_dir = usr_dir / "bin"
    lib_dir = usr_dir / "lib"
    bin_dir.mkdir(parents=True, exist_ok=True)
    lib_dir.mkdir(parents=True, exist_ok=True)

    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["uru"], bin_dir / "uru")
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["uru-sfx"], bin_dir / "uru-sfx")
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["liburu.so"], lib_dir / "liburu.so")
    shutil.copy2(TARGET_BINARIES["linux-x86_64"]["libzur.so"], lib_dir / "libzur.so")

    # .PKGINFO
    pkginfo = f"""pkgname = uru
pkgver = {ARCH_VERSION}-1
pkgdesc = URU/ZUR Next-Gen Ultra-High Performance Deduplicating Compression Suite
url = https://github.com/saleesh4u/uru
builddate = 1730872800
packager = URU Release Engineering <engineering@uru-archive.org>
size = 28540000
arch = x86_64
license = GPL-3.0-or-later
depend = glibc
depend = gcc-libs
"""
    (staging / ".PKGINFO").write_text(pkginfo)

    arch_output = DIST_DIR / f"uru-{ARCH_VERSION}-1-x86_64.pkg.tar.xz"
    with tarfile.open(arch_output, "w:xz") as tar:
        for item in staging.iterdir():
            tar.add(item, arcname=item.name)
    shutil.rmtree(staging)
    print(f"    -> {arch_output.name} ({arch_output.stat().st_size:,} bytes)")

def generate_dist_manifest_and_checksums():
    print("\n  * Generating dist/DISTRIBUTION_MANIFEST.md and dist/SHA256SUMS.txt...")
    checksum_lines = []
    manifest_rows = []

    files = sorted([f for f in DIST_DIR.iterdir() if f.is_file() and f.name not in ["SHA256SUMS.txt", "DISTRIBUTION_MANIFEST.md"]])
    for f in files:
        csum = compute_sha256(f)
        size_mb = f.stat().st_size / (1024 * 1024)
        checksum_lines.append(f"{csum}  {f.name}")
        manifest_rows.append(f"| `{f.name}` | {size_mb:.2f} MB | `{csum}` |")

    (DIST_DIR / "SHA256SUMS.txt").write_text("\n".join(checksum_lines) + "\n")

    manifest_md = f"""# URU CLI v{VERSION} Official Distribution Manifest

This directory (`dist/`) contains the official packaged distribution archives and packages for URU CLI version **`v{VERSION}`**.

## Release Artifacts Summary

| Package Artifact | Size | SHA-256 Checksum |
| :--- | :--- | :--- |
""" + "\n".join(manifest_rows) + f"""

## Verification
Verify the cryptographic integrity of all downloaded distribution packages using SHA-256:
```bash
sha256sum -c SHA256SUMS.txt
```

## System Compatibility
- **Linux x86_64**: glibc 2.31+, kernels 5.4+ (Ubuntu 20.04+, Debian 11+, Fedora 34+, Arch Linux)
- **Linux ARM64 / AArch64**: Raspberry Pi 4/5, AWS Graviton 2/3/4, Ampere Altra, Apple Silicon Linux VMs
- **Windows x86_64**: Windows 10 (1809+) and Windows 11 (64-bit Intel/AMD)
- **Windows ARM64**: Windows 11 on Snapdragon X Elite / Dev Kit 2024 / Surface Pro
- **macOS Apple Silicon**: macOS 12 (Monterey) through macOS 15 (Sequoia) on M1/M2/M3/M4
- **macOS Intel**: macOS 11 (Big Sur) through macOS 15 on 64-bit Intel Macs

## Included Components in Each Distribution
1. `uru`: High-performance CLI de/compressor with SIMD-accelerated VectorCDC, AES-256-GCM encryption, Reed-Solomon scrub, and multi-core deduplication.
2. `libzur-minimal`: Standalone, zero-allocation C99 decompressor library (`libzur.h`, `libzur.so`, `libzur.a`).
3. Developer Header: `uru.h` providing full C FFI integration.
4. Shell Completions: Tab-completion engines for Bash, Zsh, and Fish.
5. Man Pages & Docs: Comprehensive manual page (`man 1 uru`) and full architectural and cryptographic specifications.
"""
    (DIST_DIR / "DISTRIBUTION_MANIFEST.md").write_text(manifest_md)
    print(f"    -> dist/SHA256SUMS.txt ({len(checksum_lines)} archives)")
    print(f"    -> dist/DISTRIBUTION_MANIFEST.md")

if __name__ == "__main__":
    create_dist_cli_binaries()
    create_dist_archives()
    print("\n========================================================")
    print("SUCCESS: All CLI distributions and standalone trees built!")
    print("========================================================")
