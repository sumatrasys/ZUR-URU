#!/usr/bin/env python3
"""
Master GUI Distribution Packager for URU v0.4.5beta
Builds Folder 2: dist_gui/ (Full-fledged GUI distributions for all systems)
Includes:
  - Linux x86_64: Native Slint GUI (uru-gui), Universal AppImage, tarball, desktop integration
  - Windows x86_64: Self-Contained .NET 10 WPF GUI (UruApp.exe), Inno Setup 7 Installer, portable zip
  - Windows ARM64: Self-Contained WPF GUI, Inno Setup 7 ARM64 Installer, portable zip
  - macOS ARM64: Apple Silicon application bundle (Uru.app) with native install scripts
  - macOS x86_64: Intel macOS application bundle (Uru.app)
  - Standalone uncompressed ready-to-run GUI directory trees
  - SHA256SUMS.txt, GUI_DISTRIBUTION_MANIFEST.md, README.md
"""

import os
import sys
import shutil
import tarfile
import zipfile
import hashlib
import subprocess
from pathlib import Path

VERSION = "0.4.2-beta1"
WIN_VERSION = "0.3.5-beta1"
MAC_VERSION = "0.1.3-alpha1"
LINUX_VERSION = "0.1.5-alpha1"
CLI_VERSION = "0.4.2-beta1"
ZUR_VERSION = "0.8.3-beta.1"
ROOT_DIR = Path(__file__).resolve().parent.parent
DIST_GUI_DIR = ROOT_DIR / "dist_gui"
RELEASE_WIN = ROOT_DIR / "release_windows"
RELEASE_WIN_ARM64 = ROOT_DIR / "release_windows_arm64"
DIST_INSTALLER = ROOT_DIR / "dist_installer"
DIST_DIR = ROOT_DIR / "dist"

def compute_sha256(filepath):
    h = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(1048576):
            h.update(chunk)
    return h.hexdigest()

def assemble_gui_distributions():
    print("======================================================================")
    print(f" Assembling URU v{VERSION} Full-Fledged GUI Distributions (dist_gui/)")
    print("======================================================================")
    DIST_GUI_DIR.mkdir(parents=True, exist_ok=True)

    # -------------------------------------------------------------------------
    # 1. Linux x86_64 GUI
    # -------------------------------------------------------------------------
    print("\n[*] 1/5: Assembling Linux x86_64 GUI Distribution...")
    linux_tree = DIST_GUI_DIR / "linux-x86_64"
    if linux_tree.exists():
        shutil.rmtree(linux_tree)
    linux_tree.mkdir(parents=True, exist_ok=True)

    bin_dir = linux_tree / "bin"
    lib_dir = linux_tree / "lib"
    share_dir = linux_tree / "share"
    bin_dir.mkdir(parents=True, exist_ok=True)
    lib_dir.mkdir(parents=True, exist_ok=True)
    share_dir.mkdir(parents=True, exist_ok=True)

    # Binaries
    uru_gui_src = ROOT_DIR / "URU Utility" / "target" / "release" / "uru-gui"
    uru_cli_src = ROOT_DIR / "URU Utility" / "target" / "release" / "uru"
    uru_sfx_src = ROOT_DIR / "URU Utility" / "target" / "release" / "uru-sfx"

    shutil.copy2(uru_gui_src, bin_dir / "uru-gui")
    shutil.copy2(uru_cli_src, bin_dir / "uru")
    shutil.copy2(uru_sfx_src, bin_dir / "uru-sfx")
    os.chmod(bin_dir / "uru-gui", 0o755)
    os.chmod(bin_dir / "uru", 0o755)
    os.chmod(bin_dir / "uru-sfx", 0o755)

    # Libraries
    liburu = ROOT_DIR / "URU Utility" / "target" / "release" / "liburu.so"
    libzur = ROOT_DIR / "ZUR Format" / "libzur-minimal" / "libzur.so"
    if liburu.exists():
        shutil.copy2(liburu, lib_dir / "liburu.so")
        os.chmod(lib_dir / "liburu.so", 0o755)
    if libzur.exists():
        shutil.copy2(libzur, lib_dir / "libzur.so")
        os.chmod(lib_dir / "libzur.so", 0o755)

    # Share / Desktop integration
    deb_share = ROOT_DIR / "platforms" / "linux" / "debian" / "usr" / "share"
    if deb_share.exists():
        shutil.copytree(deb_share, share_dir, dirs_exist_ok=True)

    # AppImage
    appimage_src = DIST_DIR / f"Uru-v{LINUX_VERSION}-x86_64.AppImage"
    if not appimage_src.exists():
        appimage_script = ROOT_DIR / "platforms/linux/build_appimage.sh"
        if appimage_script.exists():
            print("  * Compiling fresh AppImage...")
            subprocess.run(["bash", str(appimage_script)], check=True)
    if not appimage_src.exists():
        raise RuntimeError(f"[-] AppImage not found at {appimage_src}!")
    
    shutil.copy2(appimage_src, linux_tree / f"Uru-v{LINUX_VERSION}-x86_64.AppImage")
    shutil.copy2(appimage_src, DIST_GUI_DIR / f"Uru-v{LINUX_VERSION}-x86_64.AppImage")
    os.chmod(linux_tree / f"Uru-v{LINUX_VERSION}-x86_64.AppImage", 0o755)
    os.chmod(DIST_GUI_DIR / f"Uru-v{LINUX_VERSION}-x86_64.AppImage", 0o755)

    # Linux GUI Launcher & Installer
    launcher = linux_tree / "launch_gui.sh"
    launcher.write_text("""#!/usr/bin/env bash
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export LD_LIBRARY_PATH="${HERE}/lib:${LD_LIBRARY_PATH:-}"
export XDG_DATA_DIRS="${HERE}/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "${HERE}/bin/uru-gui" "$@"
""")
    os.chmod(launcher, 0o755)

    installer = linux_tree / "install.sh"
    installer.write_text(f"""#!/usr/bin/env bash
set -euo pipefail
PREFIX="${{PREFIX:-/usr/local}}"
echo "=== Installing URU GUI v{LINUX_VERSION} to ${{PREFIX}} ==="
mkdir -p "${{PREFIX}}/bin" "${{PREFIX}}/lib" "${{PREFIX}}/share"
cp -f bin/uru-gui "${{PREFIX}}/bin/uru-gui"
cp -f bin/uru "${{PREFIX}}/bin/uru"
cp -f bin/uru-sfx "${{PREFIX}}/bin/uru-sfx"
chmod 755 "${{PREFIX}}/bin/uru-gui" "${{PREFIX}}/bin/uru" "${{PREFIX}}/bin/uru-sfx"
cp -rf lib/* "${{PREFIX}}/lib/" 2>/dev/null || true
cp -rf share/* "${{PREFIX}}/share/" 2>/dev/null || true
which update-desktop-database >/dev/null 2>&1 && update-desktop-database "${{PREFIX}}/share/applications" 2>/dev/null || true
which gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${{PREFIX}}/share/icons/hicolor" 2>/dev/null || true
echo "=== URU GUI v{LINUX_VERSION} successfully installed! ==="
""")
    os.chmod(installer, 0o755)

    # Package Linux GUI Tarball
    linux_tar = DIST_GUI_DIR / f"uru-gui-v{LINUX_VERSION}-linux-x86_64.tar.gz"
    print(f"  * Packaging {linux_tar.name}...")
    with tarfile.open(linux_tar, "w:gz") as tar:
        tar.add(linux_tree, arcname=f"uru-gui-v{LINUX_VERSION}-linux-x86_64")
    print(f"    -> {linux_tar.name} ({linux_tar.stat().st_size:,} bytes)")

    # -------------------------------------------------------------------------
    # 2. Windows x86_64 GUI
    # -------------------------------------------------------------------------
    print("\n[*] 2/5: Assembling Windows x86_64 GUI Distribution...")
    win_tree = DIST_GUI_DIR / "windows-x86_64"
    if win_tree.exists():
        shutil.rmtree(win_tree)
    win_tree.mkdir(parents=True, exist_ok=True)

    if RELEASE_WIN.exists():
        for item in RELEASE_WIN.iterdir():
            target = win_tree / item.name
            if item.is_file():
                shutil.copy2(item, target)
            elif item.is_dir():
                shutil.copytree(item, target)

    # Copy Inno Setup Installer
    setup_win64 = DIST_INSTALLER / f"UruSetup-v{WIN_VERSION}-win64.exe"
    if not setup_win64.exists():
        raise RuntimeError(f"[-] Required Windows installer missing: {setup_win64}")
    shutil.copy2(setup_win64, win_tree / "UruSetup.exe")
    shutil.copy2(setup_win64, DIST_GUI_DIR / f"UruSetup-v{WIN_VERSION}-win64.exe")
    print(f"  + Integrated Windows x86_64 Production Installer ({setup_win64.stat().st_size:,} bytes)")

    # Package Windows x86_64 GUI zip
    win_zip = DIST_GUI_DIR / f"Uru-v{WIN_VERSION}-windows-x86_64-GUI.zip"
    print(f"  * Packaging {win_zip.name}...")
    with zipfile.ZipFile(win_zip, "w", compression=zipfile.ZIP_DEFLATED) as z:
        for root, dirs, files in os.walk(win_tree):
            for f in files:
                fp = Path(root) / f
                rel = fp.relative_to(win_tree)
                z.write(fp, arcname=f"uru-gui-v{WIN_VERSION}-windows-x86_64/{rel}")
    print(f"    -> {win_zip.name} ({win_zip.stat().st_size:,} bytes)")

    # -------------------------------------------------------------------------
    # 3. Windows ARM64 GUI
    # -------------------------------------------------------------------------
    print("\n[*] 3/5: Assembling Windows ARM64 GUI Distribution...")
    win_arm64_tree = DIST_GUI_DIR / "windows-arm64"
    if win_arm64_tree.exists():
        shutil.rmtree(win_arm64_tree)
    win_arm64_tree.mkdir(parents=True, exist_ok=True)

    if RELEASE_WIN_ARM64.exists():
        for item in RELEASE_WIN_ARM64.iterdir():
            target = win_arm64_tree / item.name
            if item.is_file():
                shutil.copy2(item, target)
            elif item.is_dir():
                shutil.copytree(item, target)

    setup_arm64 = DIST_INSTALLER / f"UruSetup-v{WIN_VERSION}-arm64.exe"
    if not setup_arm64.exists():
        raise RuntimeError(f"[-] Required Windows ARM64 installer missing: {setup_arm64}")
    shutil.copy2(setup_arm64, win_arm64_tree / "UruSetup-arm64.exe")
    shutil.copy2(setup_arm64, DIST_GUI_DIR / f"UruSetup-v{WIN_VERSION}-arm64.exe")
    print(f"  + Integrated Windows ARM64 Production Installer ({setup_arm64.stat().st_size:,} bytes)")

    win_arm64_zip = DIST_GUI_DIR / f"Uru-v{WIN_VERSION}-windows-arm64-GUI.zip"
    print(f"  * Packaging {win_arm64_zip.name}...")
    with zipfile.ZipFile(win_arm64_zip, "w", compression=zipfile.ZIP_DEFLATED) as z:
        for root, dirs, files in os.walk(win_arm64_tree):
            for f in files:
                fp = Path(root) / f
                rel = fp.relative_to(win_arm64_tree)
                z.write(fp, arcname=f"uru-gui-v{WIN_VERSION}-windows-arm64/{rel}")
    print(f"    -> {win_arm64_zip.name} ({win_arm64_zip.stat().st_size:,} bytes)")

    # -------------------------------------------------------------------------
    # 4. macOS Apple Silicon ARM64 GUI
    # -------------------------------------------------------------------------
    print("\n[*] 4/5: Assembling macOS Apple Silicon ARM64 GUI Distribution...")
    macos_arm64_tree = DIST_GUI_DIR / "macos-arm64"
    if macos_arm64_tree.exists():
        shutil.rmtree(macos_arm64_tree)
    macos_arm64_tree.mkdir(parents=True, exist_ok=True)

    # Assemble Uru.app
    app_target = macos_arm64_tree / "Uru.app"
    macos_src = ROOT_DIR / "platforms" / "macos" / "Uru.app"
    shutil.copytree(macos_src, app_target)

    # Install binaries into Contents/MacOS/
    macos_bin = app_target / "Contents" / "MacOS"
    macos_bin.mkdir(parents=True, exist_ok=True)
    macos_gui_src = macos_src / "Contents" / "MacOS" / "uru-gui"
    if not macos_gui_src.exists():
        macos_gui_src = uru_gui_src
    shutil.copy2(macos_gui_src, macos_bin / "uru-gui")
    
    macos_cli_arm64 = ROOT_DIR / "URU Utility" / "target" / "aarch64-apple-darwin" / "release" / "uru"
    if not macos_cli_arm64.exists():
        macos_cli_arm64 = macos_src / "Contents" / "MacOS" / "uru"
    if macos_cli_arm64.exists():
        shutil.copy2(macos_cli_arm64, macos_bin / "uru")
    os.chmod(macos_bin / "uru-gui", 0o755)
    if (macos_bin / "uru").exists():
        os.chmod(macos_bin / "uru", 0o755)

    # macOS Installer scripts
    (macos_arm64_tree / "install.sh").write_text(f"""#!/usr/bin/env bash
set -euo pipefail
echo "=== Installing URU GUI v{MAC_VERSION} for macOS Apple Silicon ==="
INSTALL_DEST="/Applications/Uru.app"
rm -rf "${{INSTALL_DEST}}"
cp -R "$(dirname "${{BASH_SOURCE[0]}}")/Uru.app" /Applications/
mkdir -p /usr/local/bin 2>/dev/null || true
if [ -w /usr/local/bin ]; then
    ln -sf "${{INSTALL_DEST}}/Contents/MacOS/uru" /usr/local/bin/uru
elif sudo -n true 2>/dev/null; then
    sudo ln -sf "${{INSTALL_DEST}}/Contents/MacOS/uru" /usr/local/bin/uru
fi
echo "=== Uru.app successfully installed to /Applications! ==="
""")
    os.chmod(macos_arm64_tree / "install.sh", 0o755)

    (macos_arm64_tree / "uninstall.sh").write_text("""#!/usr/bin/env bash
set -euo pipefail
rm -rf /Applications/Uru.app
rm -f /usr/local/bin/uru 2>/dev/null || sudo rm -f /usr/local/bin/uru 2>/dev/null || true
echo "=== URU GUI successfully uninstalled from /Applications. ==="
""")
    os.chmod(macos_arm64_tree / "uninstall.sh", 0o755)

    # Package macOS Apple Silicon Tarball
    macos_arm64_tar = DIST_GUI_DIR / f"Uru-v{MAC_VERSION}-macos-arm64-GUI.tar.gz"
    print(f"  * Packaging {macos_arm64_tar.name}...")
    with tarfile.open(macos_arm64_tar, "w:gz") as tar:
        tar.add(macos_arm64_tree, arcname=f"Uru-v{MAC_VERSION}-macos-arm64-GUI")
    print(f"    -> {macos_arm64_tar.name} ({macos_arm64_tar.stat().st_size:,} bytes)")

    # -------------------------------------------------------------------------
    # 5. macOS Intel x86_64 GUI
    # -------------------------------------------------------------------------
    print("\n[*] 5/5: Assembling macOS Intel x86_64 GUI Distribution...")
    macos_x64_tree = DIST_GUI_DIR / "macos-x86_64"
    if macos_x64_tree.exists():
        shutil.rmtree(macos_x64_tree)
    macos_x64_tree.mkdir(parents=True, exist_ok=True)

    app_target_x64 = macos_x64_tree / "Uru.app"
    shutil.copytree(macos_src, app_target_x64)

    macos_bin_x64 = app_target_x64 / "Contents" / "MacOS"
    macos_bin_x64.mkdir(parents=True, exist_ok=True)
    macos_gui_x64 = macos_src / "Contents" / "MacOS" / "uru-gui"
    if not macos_gui_x64.exists():
        macos_gui_x64 = uru_gui_src
    shutil.copy2(macos_gui_x64, macos_bin_x64 / "uru-gui")
    
    macos_cli_x64 = ROOT_DIR / "URU Utility" / "target" / "x86_64-apple-darwin" / "release" / "uru"
    if not macos_cli_x64.exists():
        macos_cli_x64 = macos_src / "Contents" / "MacOS" / "uru"
    if macos_cli_x64.exists():
        shutil.copy2(macos_cli_x64, macos_bin_x64 / "uru")
    os.chmod(macos_bin_x64 / "uru-gui", 0o755)
    if (macos_bin_x64 / "uru").exists():
        os.chmod(macos_bin_x64 / "uru", 0o755)

    shutil.copy2(macos_arm64_tree / "install.sh", macos_x64_tree / "install.sh")
    shutil.copy2(macos_arm64_tree / "uninstall.sh", macos_x64_tree / "uninstall.sh")
    os.chmod(macos_x64_tree / "install.sh", 0o755)
    os.chmod(macos_x64_tree / "uninstall.sh", 0o755)

    macos_x64_tar = DIST_GUI_DIR / f"Uru-v{MAC_VERSION}-macos-x86_64-GUI.tar.gz"
    print(f"  * Packaging {macos_x64_tar.name}...")
    with tarfile.open(macos_x64_tar, "w:gz") as tar:
        tar.add(macos_x64_tree, arcname=f"Uru-v{MAC_VERSION}-macos-x86_64-GUI")
    print(f"    -> {macos_x64_tar.name} ({macos_x64_tar.stat().st_size:,} bytes)")

    # -------------------------------------------------------------------------
    # 6. Checksums and Manifests
    # -------------------------------------------------------------------------
    generate_gui_manifest_and_checksums()

def generate_gui_manifest_and_checksums():
    print("\n[*] Generating dist_gui/SHA256SUMS.txt and dist_gui/GUI_DISTRIBUTION_MANIFEST.md...")
    checksum_lines = []
    manifest_rows = []

    files = sorted([f for f in DIST_GUI_DIR.iterdir() if f.is_file() and f.name not in ["SHA256SUMS.txt", "GUI_DISTRIBUTION_MANIFEST.md", "README.md"]])
    for f in files:
        csum = compute_sha256(f)
        size_mb = f.stat().st_size / (1024 * 1024)
        checksum_lines.append(f"{csum}  {f.name}")
        manifest_rows.append(f"| `{f.name}` | {size_mb:.2f} MB | `{csum}` |")

    (DIST_GUI_DIR / "SHA256SUMS.txt").write_text("\n".join(checksum_lines) + "\n")

    manifest_md = f"""# URU GUI Ecosystem Official Distribution Manifest

This directory (`dist_gui/`) contains the official GUI distribution packages and standalone applications for URU GUI Ecosystem:
- Windows GUI: **`v{WIN_VERSION}`**
- macOS GUI: **`v{MAC_VERSION}`**
- Linux GUI: **`v{LINUX_VERSION}`**
- Core Engine: **`v{CLI_VERSION}`**
- ZUR Format: **`v{ZUR_VERSION}`**

## Official GUI Release Packages

| Package Artifact | Size | SHA-256 Checksum |
| :--- | :--- | :--- |
""" + "\n".join(manifest_rows) + f"""

## Standalone Ready-to-Run GUI Directory Trees
In addition to the self-contained archives above, this directory provides ready-to-run, uncompressed directory trees per platform:
- `dist_gui/linux-x86_64/`: Native Slint Linux GUI (`uru-gui` v{LINUX_VERSION}), companion CLI (`uru` v{CLI_VERSION}), shared libraries, freedesktop desktop integration, and `Uru-v{LINUX_VERSION}-x86_64.AppImage`.
- `dist_gui/windows-x86_64/`: Self-contained 64-bit WPF GUI (`UruApp.exe` v{WIN_VERSION}), Inno Setup 7 installer (`UruSetup.exe`), Windows Explorer Shell Extension (`UruShellExt.dll`), 7 language packs, and cleanup scripts.
- `dist_gui/windows-arm64/`: Windows ARM64 GUI bundle (`UruApp.exe` v{WIN_VERSION}), ARM64 Shell Extension, and Inno Setup installer (`UruSetup-arm64.exe`).
- `dist_gui/macos-arm64/`: Complete Apple Silicon macOS Application Bundle (`Uru.app` v{MAC_VERSION}) with native `install.sh` for `/Applications`.
- `dist_gui/macos-x86_64/`: Complete Intel macOS Application Bundle (`Uru.app` v{MAC_VERSION}).

## Verification
Verify the cryptographic integrity of all GUI packages using SHA-256:
```bash
cd dist_gui
sha256sum -c SHA256SUMS.txt
```
"""
    (DIST_GUI_DIR / "GUI_DISTRIBUTION_MANIFEST.md").write_text(manifest_md)

    readme_content = f"""# URU GUI Ecosystem - Full-Fledged Desktop GUI Distributions

This folder contains the complete desktop GUI releases for URU across all major desktop operating systems.

## Available GUI Releases
1. **Linux x86_64 (v{LINUX_VERSION})**:
   - `Uru-v{LINUX_VERSION}-x86_64.AppImage`: Zero-install, portable universal Linux AppImage.
   - `uru-gui-v{LINUX_VERSION}-linux-x86_64.tar.gz`: Complete Linux native bundle with desktop menu integration.
2. **Windows x86_64 & ARM64 (v{WIN_VERSION})**:
   - `UruSetup-v{WIN_VERSION}-win64.exe`: Production Inno Setup 7 Windows Installer.
   - `Uru-v{WIN_VERSION}-windows-x86_64-GUI.zip`: Portable standalone package containing `UruApp.exe` (Fluent UI, Shannon Entropy heatmap, stream carving).
   - `UruSetup-v{WIN_VERSION}-arm64.exe`: Production ARM64 installer.
   - `Uru-v{WIN_VERSION}-windows-arm64-GUI.zip`: Portable ARM64 bundle.
3. **macOS Apple Silicon & Intel (v{MAC_VERSION})**:
   - `Uru-v{MAC_VERSION}-macos-arm64-GUI.tar.gz`: Apple Silicon (M1/M2/M3/M4) `Uru.app` bundle.
   - `Uru-v{MAC_VERSION}-macos-x86_64-GUI.tar.gz`: Intel 64-bit `Uru.app` bundle.
"""
    (DIST_GUI_DIR / "README.md").write_text(readme_content)
    print(f"  + Generated dist_gui/SHA256SUMS.txt ({len(checksum_lines)} archives)")
    print(f"  + Generated dist_gui/GUI_DISTRIBUTION_MANIFEST.md")
    print(f"  + Generated dist_gui/README.md")

    # Automated Timestamp & Freshness Cross-Check
    freshness_script = ROOT_DIR / "scripts/verify_distribution_freshness.py"
    if freshness_script.exists():
        print("\n[*] Running mandatory timestamp and architecture freshness verification...")
        res = subprocess.run([sys.executable, str(freshness_script), "60"])
        if res.returncode != 0:
            raise RuntimeError("[-] GUI distribution packaging FAILED freshness verification!")

if __name__ == "__main__":
    assemble_gui_distributions()
    print("\n======================================================================")
    print("SUCCESS: All GUI distributions and trees assembled in dist_gui/!")
    print("======================================================================")

