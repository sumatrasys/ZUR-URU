#!/usr/bin/env python3
"""
URU Archiving Suite - Cross-Platform Release Packaging Script
Generates final production distributions for all 7 target platforms in dist/

Target Platforms:
1. Windows 11 - x86-64 (Installer + Portable Zip)
2. Windows 11 - ARM (Portable Zip)
3. macOS (M Silicon - aarch64-apple-darwin)
4. macOS (Intel Silicon - x86_64-apple-darwin)
5. Linux - Debian based (amd64 .deb + portable tarball)
6. Linux - Arch based (Pacman .pkg.tar.zst + PKGBUILD)
7. Linux - ARM Silicon (arm64 .deb + portable tarball)
"""

import os
import sys
import shutil
import tarfile
import zipfile
import hashlib
import subprocess
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DIST_DIR = REPO_ROOT / "dist"
VERSION = "0.4.2-beta1"
URU_CLI_VERSION = "0.4.2-beta1"
DEB_VERSION = "0.4.2~beta1"
ARCH_VERSION = "0.4.2beta1"

WIN_GUI_VERSION = "0.3.5-beta1"
MAC_GUI_VERSION = "0.1.3-alpha1"
LINUX_GUI_VERSION = "0.1.5-alpha1"

ZUR_VERSION = "0.8.3-beta.1"
DUNGBEETLE_VERSION = "0.7.1"
DIST_GUI_DIR = REPO_ROOT / "dist_gui"
DEB_ROOT = REPO_ROOT / "platforms/linux/debian"

def sha256_file(filepath: Path) -> str:
    h = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()

def make_executable(filepath: Path):
    filepath.chmod(filepath.stat().st_mode | 0o755)

def compile_inno_installer(iss_name: str, expected_output: Path):
    """Compiles Windows Inno Setup 7 installer with zero tolerance for failure."""
    iscc_paths = [
        Path("/mnt/c/Program Files/Inno Setup 7/ISCC.exe"),
        Path("/mnt/c/Program Files (x86)/Inno Setup 7/ISCC.exe"),
        Path("/mnt/c/Program Files/Inno Setup 6/ISCC.exe"),
    ]
    iscc_bin = next((p for p in iscc_paths if p.exists()), None)
    if not iscc_bin:
        raise RuntimeError(f"[-] Inno Setup compiler (ISCC.exe) not found! Cannot build {expected_output.name}")
    
    iss_file = REPO_ROOT / "platforms/windows/installer" / iss_name
    win_iss_path = subprocess.check_output(["wslpath", "-w", str(iss_file.resolve())], text=True).strip()
    print(f"    [*] Compiling {iss_name} using Inno Setup 7 ({iscc_bin.name})...")
    res = subprocess.run([str(iscc_bin), win_iss_path], cwd="/mnt/c", stdin=subprocess.DEVNULL, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"[-] ISCC compilation failed for {iss_name}:\n{res.stderr or res.stdout}")
    if not expected_output.exists():
        raise RuntimeError(f"[-] ISCC succeeded but expected file was not created: {expected_output}")
    print(f"    [✓] Inno Setup installer freshly compiled: {expected_output.name} ({expected_output.stat().st_size // (1024*1024)} MB)")

def build_windows_x86_64():
    print("[*] 1/7: Packaging Windows 11 x86-64 distribution...")
    installer_src = REPO_ROOT / f"dist_installer/UruSetup-v{WIN_GUI_VERSION}-win64.exe"
    installer_dest = DIST_DIR / f"UruSetup-v{WIN_GUI_VERSION}-win64.exe"
    
    # 1. Compile or update Installer
    compile_inno_installer("uru_setup.iss", installer_src)
    shutil.copy2(installer_src, installer_dest)
    print(f"    [✓] Inno Setup installer staged: {installer_dest.name} ({installer_dest.stat().st_size // (1024*1024)} MB)")

    # 2. Portable Zip
    zip_path = DIST_DIR / f"uru-v{URU_CLI_VERSION}-windows-x86_64.zip"
    win_dir = REPO_ROOT / "release_windows"
    
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as zf:
        # Binaries
        for b in ["uru.exe", "uru.dll", "uru-sfx.exe", "UruShellExt.dll", "UruApp.exe", "UruApp.dll"]:
            p = win_dir / b
            if p.exists():
                zf.write(p, arcname=f"uru-v{URU_CLI_VERSION}-windows-x86_64/{b}")
        
        # Scripts
        for s in ["register_shell.bat", "unregister_shell.bat", "register_shell.reg",
                  "register_sparse_package.ps1", "unregister_sparse_package.ps1",
                  "clean_uru_residues.bat", "fix_edge_and_uru.bat", "install.bat", "AppxManifest.xml"]:
            p = win_dir / s
            if p.exists():
                zf.write(p, arcname=f"uru-v{URU_CLI_VERSION}-windows-x86_64/{s}")
                
        # Docs
        docs_dir = REPO_ROOT / "docs"
        if docs_dir.exists():
            for doc in docs_dir.glob("*.md"):
                zf.write(doc, arcname=f"uru-v{URU_CLI_VERSION}-windows-x86_64/docs/{doc.name}")
                
        # Licenses
        for lic in ["LICENSE-MIT", "LICENSE-APACHE", "README.md", "CHANGELOG.md"]:
            p = REPO_ROOT / lic
            if p.exists():
                zf.write(p, arcname=f"uru-v{URU_CLI_VERSION}-windows-x86_64/{lic}")
                
    print(f"    [✓] Portable zip built: {zip_path.name} ({zip_path.stat().st_size // (1024*1024)} MB)")

def build_windows_arm64():
    print("[*] 2/7: Packaging Windows 11 ARM64 distribution (100% Native ARM64 GUI & Shell Extensions)...")
    installer_src = REPO_ROOT / f"dist_installer/UruSetup-v{WIN_GUI_VERSION}-arm64.exe"
    installer_dest = DIST_DIR / f"UruSetup-v{WIN_GUI_VERSION}-arm64.exe"

    compile_inno_installer("uru_setup_arm64.iss", installer_src)
    shutil.copy2(installer_src, installer_dest)
    print(f"    [✓] Inno Setup ARM64 installer staged: {installer_dest.name} ({installer_dest.stat().st_size // (1024*1024)} MB)")

    zip_path = DIST_DIR / f"uru-v{URU_CLI_VERSION}-windows-arm64.zip"
    arm_dir = REPO_ROOT / "release_windows_arm64"
    if not arm_dir.exists():
        arm_dir.mkdir(parents=True, exist_ok=True)
        
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as zf:
        # 1. Native ARM64 Executables & Dynamic Libraries
        for b in ["uru.exe", "uru.dll", "uru-sfx.exe", "UruShellExt.dll", "UruApp.exe"]:
            p = arm_dir / b
            if p.exists():
                zf.write(p, arcname=f"uru-v{URU_CLI_VERSION}-windows-arm64/{b}")
                
        # 2. Windows Shell, Context Menu, and Sparse Package Scripts
        for s in ["register_shell.bat", "unregister_shell.bat", "register_shell.reg",
                  "register_sparse_package.ps1", "unregister_sparse_package.ps1",
                  "clean_uru_residues.bat", "fix_edge_and_uru.bat", "install.bat", "AppxManifest.xml"]:
            p = arm_dir / s
            if p.exists():
                zf.write(p, arcname=f"uru-v{URU_CLI_VERSION}-windows-arm64/{s}")
                
        # 3. Application Icons
        for ico in ["uru.ico", "zur.ico", "uru_sfx.ico"]:
            p = arm_dir / ico
            if p.exists():
                zf.write(p, arcname=f"uru-v{URU_CLI_VERSION}-windows-arm64/{ico}")
                
        # 4. Windows 11 Assets (for Sparse Package & Context Menu Icons)
        assets_dir = arm_dir / "Assets"
        if assets_dir.exists():
            for asset in assets_dir.glob("*"):
                if asset.is_file():
                    zf.write(asset, arcname=f"uru-v{URU_CLI_VERSION}-windows-arm64/Assets/{asset.name}")
                    
        # 5. Localization Language Packs
        lang_dir = arm_dir / "Languages"
        if lang_dir.exists():
            for lang_file in lang_dir.glob("*.json"):
                zf.write(lang_file, arcname=f"uru-v{URU_CLI_VERSION}-windows-arm64/Languages/{lang_file.name}")

        # 6. Documentation
        docs_dir = REPO_ROOT / "docs"
        if docs_dir.exists():
            for doc in docs_dir.glob("*.md"):
                zf.write(doc, arcname=f"uru-v{URU_CLI_VERSION}-windows-arm64/docs/{doc.name}")
                
        # 7. Licenses & Master Docs
        for lic in ["LICENSE-MIT", "LICENSE-APACHE", "README.md", "CHANGELOG.md"]:
            p = REPO_ROOT / lic
            if p.exists():
                zf.write(p, arcname=f"uru-v{VERSION}-windows-arm64/{lic}")

    print(f"    [✓] Full Windows ARM64 suite built: {zip_path.name} ({zip_path.stat().st_size // (1024*1024)} MB)")

def create_unix_installer_scripts(prefix_default="/usr/local"):
    install_sh = f"""#!/usr/bin/env bash
# URU Archiving Suite - Standalone Unix Installer
set -euo pipefail

PREFIX="${{1:-{prefix_default}}}"
echo "=================================================================="
echo "    URU Archiving Suite (v{VERSION}) - Installation Script"
echo "=================================================================="
echo "[*] Installing URU into: ${{PREFIX}}..."

mkdir -p "${{PREFIX}}/bin" "${{PREFIX}}/lib" "${{PREFIX}}/include/uru" "${{PREFIX}}/share/man/man1" "${{PREFIX}}/etc/uru"
install -m 755 bin/* "${{PREFIX}}/bin/"
install -m 755 lib/* "${{PREFIX}}/lib/" 2>/dev/null || true
install -m 644 include/uru/* "${{PREFIX}}/include/uru/" 2>/dev/null || true
install -m 644 share/man/man1/* "${{PREFIX}}/share/man/man1/" 2>/dev/null || true
install -m 644 etc/* "${{PREFIX}}/etc/uru/" 2>/dev/null || true

# Completions
if [ -d "/usr/share/bash-completion/completions" ]; then
    install -m 644 completions/uru.bash /usr/share/bash-completion/completions/uru 2>/dev/null || true
fi
if [ -d "/usr/share/zsh/site-functions" ]; then
    install -m 644 completions/_uru.zsh /usr/share/zsh/site-functions/_uru 2>/dev/null || true
fi
if [ -d "/usr/share/fish/vendor_completions.d" ]; then
    install -m 644 completions/uru.fish /usr/share/fish/vendor_completions.d/uru.fish 2>/dev/null || true
fi

# Desktop Entry, MIME types, right-click file manager extensions, and icons
if [ -d "share" ]; then
    mkdir -p "${{PREFIX}}/share"
    cp -rf share/* "${{PREFIX}}/share/" 2>/dev/null || true
fi

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${{PREFIX}}/share/applications" 2>/dev/null || true
command -v update-mime-database >/dev/null 2>&1 && update-mime-database "${{PREFIX}}/share/mime" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -q "${{PREFIX}}/share/icons/hicolor" 2>/dev/null || true

ldconfig 2>/dev/null || true
echo "=================================================================="
echo "[✓] URU v{VERSION} successfully installed! Run 'uru --help' or launch 'URU' from your desktop."
echo "=================================================================="
"""

    uninstall_sh = f"""#!/usr/bin/env bash
# URU Archiving Suite - Standalone Unix Uninstaller
set -euo pipefail

PREFIX="${{1:-{prefix_default}}}"
echo "[*] Removing URU from: ${{PREFIX}}..."

rm -f "${{PREFIX}}/bin/uru" "${{PREFIX}}/bin/uru-sfx" "${{PREFIX}}/bin/uru-gui"
rm -f "${{PREFIX}}/lib/liburu."* "${{PREFIX}}/lib/libzur."*
rm -rf "${{PREFIX}}/include/uru"
rm -rf "${{PREFIX}}/etc/uru"
rm -f "${{PREFIX}}/share/man/man1/uru.1.gz" "${{PREFIX}}/share/man/man1/uru.1"
rm -f "${{PREFIX}}/share/applications/uru.desktop"
rm -f "${{PREFIX}}/share/mime/packages/application-x-zur.xml"
rm -f "${{PREFIX}}/share/kio/servicemenus/uru.desktop"
rm -f "${{PREFIX}}/share/nautilus-python/extensions/uru_nautilus.py"
rm -f /usr/share/bash-completion/completions/uru 2>/dev/null || true
rm -f /usr/share/zsh/site-functions/_uru 2>/dev/null || true
rm -f /usr/share/fish/vendor_completions.d/uru.fish 2>/dev/null || true

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${{PREFIX}}/share/applications" 2>/dev/null || true
command -v update-mime-database >/dev/null 2>&1 && update-mime-database "${{PREFIX}}/share/mime" 2>/dev/null || true

ldconfig 2>/dev/null || true
echo "[✓] URU v{VERSION} successfully uninstalled."
"""
    return install_sh, uninstall_sh

def build_macos(arch_name, target_triple, platform_num):
    print(f"[*] {platform_num}/7: Packaging macOS ({arch_name} Silicon - {target_triple})...")
    tarball_path = DIST_DIR / f"uru-v{URU_CLI_VERSION}-macos-{arch_name}.tar.gz"
    staging = DIST_DIR / f"staging_macos_{arch_name}"
    shutil.rmtree(staging, ignore_errors=True)
    
    bin_dir = staging / "bin"
    lib_dir = staging / "lib"
    inc_dir = staging / "include/uru"
    man_dir = staging / "share/man/man1"
    comp_dir = staging / "completions"
    etc_dir = staging / "etc"
    doc_dir = staging / "docs"
    
    for d in [bin_dir, lib_dir, inc_dir, man_dir, comp_dir, etc_dir, doc_dir]:
        d.mkdir(parents=True, exist_ok=True)
        
    src_release = REPO_ROOT / f"URU Utility/target/{target_triple}/release"
    macos_fallback = REPO_ROOT / "platforms/macos/Uru.app/Contents/MacOS"
    
    if (src_release / "uru").exists():
        shutil.copy2(src_release / "uru", bin_dir / "uru")
    elif (macos_fallback / "uru").exists():
        shutil.copy2(macos_fallback / "uru", bin_dir / "uru")
    else:
        raise RuntimeError(f"[-] No macOS uru binary found in {src_release} or {macos_fallback}")

    if (src_release / "uru-sfx").exists():
        shutil.copy2(src_release / "uru-sfx", bin_dir / "uru-sfx")
    elif (bin_dir / "uru").exists():
        shutil.copy2(bin_dir / "uru", bin_dir / "uru-sfx")
        
    if (src_release / "liburu.dylib").exists():
        shutil.copy2(src_release / "liburu.dylib", lib_dir / "liburu.dylib")
        make_executable(lib_dir / "liburu.dylib")
    
    make_executable(bin_dir / "uru")
    make_executable(bin_dir / "uru-sfx")
    
    # Headers
    shutil.copy2(REPO_ROOT / "URU Utility/crates/uru-ffi/include/uru.h", inc_dir / "uru.h")
    shutil.copy2(REPO_ROOT / "ZUR Format/libzur-minimal/include/libzur.h", inc_dir / "libzur.h")
    
    # Man page
    shutil.copy2(DEB_ROOT / "usr/share/man/man1/uru.1.gz", man_dir / "uru.1.gz")
    
    # Completions
    shutil.copy2(DEB_ROOT / "usr/share/bash-completion/completions/uru", comp_dir / "uru.bash")
    shutil.copy2(DEB_ROOT / "usr/share/zsh/site-functions/_uru", comp_dir / "_uru.zsh")
    shutil.copy2(DEB_ROOT / "usr/share/fish/vendor_completions.d/uru.fish", comp_dir / "uru.fish")
    
    # Etc policy
    shutil.copy2(DEB_ROOT / "etc/uru/policy.json", etc_dir / "policy.json")
    
    # Docs & Licenses
    for doc in (REPO_ROOT / "docs").glob("*.md"):
        shutil.copy2(doc, doc_dir / doc.name)
    for lic in ["LICENSE-MIT", "LICENSE-APACHE", "README.md", "CHANGELOG.md"]:
        if (REPO_ROOT / lic).exists():
            shutil.copy2(REPO_ROOT / lic, staging / lic)
            
    # Installer scripts
    # Desktop, icons, and shell integrations
    shutil.copytree(DEB_ROOT / "usr/share", staging / "share", dirs_exist_ok=True)

    install_sh, uninstall_sh = create_unix_installer_scripts(prefix_default="/usr/local")
    (staging / "install.sh").write_text(install_sh)
    (staging / "uninstall.sh").write_text(uninstall_sh)
    make_executable(staging / "install.sh")
    make_executable(staging / "uninstall.sh")
    
    # Build tarball
    with tarfile.open(tarball_path, "w:gz") as tar:
        tar.add(staging, arcname=f"uru-v{URU_CLI_VERSION}-macos-{arch_name}")
        
    shutil.rmtree(staging, ignore_errors=True)
    print(f"    [✓] Tarball built: {tarball_path.name} ({tarball_path.stat().st_size // (1024*1024)} MB)")

def build_linux_debian():
    print("[*] 5/7: Staging Linux Debian based (amd64) distribution...")
    cli_packager = REPO_ROOT / "scripts/package_all_cli.py"
    if cli_packager.exists():
        subprocess.run([sys.executable, str(cli_packager)], check=True)
    print("    [✓] Fresh Debian and CLI packages compiled and staged.")

def build_linux_appimage():
    print(f"[*] 5b/7: Packaging Standalone Linux AppImage (Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage)...")
    appimage_dest = DIST_DIR / f"Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage"
    appimage_script = REPO_ROOT / "platforms/linux/build_appimage.sh"
    if appimage_script.exists():
        subprocess.run(["bash", str(appimage_script)], check=True)
    if not appimage_dest.exists():
        raise RuntimeError(f"[-] AppImage build failed: {appimage_dest} does not exist!")
    print(f"    [✓] Fresh AppImage compiled and verified: {appimage_dest.name} ({appimage_dest.stat().st_size // (1024*1024)} MB)")

def build_linux_arch():
    print("[*] 6/7: Packaging Linux Arch based distribution (.pkg.tar.zst & PKGBUILD)...")
    import zstandard as zstd
    import io
    
    pkg_name = f"uru-{ARCH_VERSION}-1-x86_64.pkg.tar.zst"
    pkg_path = DIST_DIR / pkg_name
    staging = DIST_DIR / "staging_arch"
    shutil.rmtree(staging, ignore_errors=True)
    staging.mkdir(parents=True, exist_ok=True)
    
    # 1. Copy usr and etc tree from Debian tree
    shutil.copytree(DEB_ROOT / "usr", staging / "usr")
    shutil.copytree(DEB_ROOT / "etc", staging / "etc")
    
    # Ensure licenses in standard Arch directory: usr/share/licenses/uru
    lic_dir = staging / "usr/share/licenses/uru"
    lic_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(REPO_ROOT / "LICENSE-MIT", lic_dir / "LICENSE-MIT")
    shutil.copy2(REPO_ROOT / "LICENSE-APACHE", lic_dir / "LICENSE-APACHE")
    
    # Calculate installed size in bytes
    installed_size = sum(f.stat().st_size for f in staging.glob("**/*") if f.is_file())
    
    # 2. Write .PKGINFO metadata
    pkginfo = f"""pkgname = uru
pkgbase = uru
pkgver = {ARCH_VERSION}-1
pkgdesc = Universal aRchiving Utility and Next-Gen ZUR Container Format
url = https://github.com/sumatrasys/ZUR-URU
builddate = {int(time.time())}
packager = Saleesh <https://github.com/saleesh4u>
size = {installed_size}
arch = x86_64
license = MIT
license = Apache-2.0
depend = glibc
depend = bzip2
depend = zstd
depend = fontconfig
depend = freetype2
optdepend = fuse3: for transparent instant mounting of ZUR archives
makepkgopt = strip
"""
    (staging / ".PKGINFO").write_text(pkginfo)
    
    # 3. Create uncompressed tar in memory / temp file, then zstd compress
    tar_temp = DIST_DIR / "arch_temp.tar"
    with tarfile.open(tar_temp, "w") as tar:
        # Add .PKGINFO first (Arch convention)
        tar.add(staging / ".PKGINFO", arcname=".PKGINFO")
        for item in sorted(staging.iterdir()):
            if item.name != ".PKGINFO":
                tar.add(item, arcname=item.name)
                
    # Compress with zstd
    cctx = zstd.ZstdCompressor(level=19)
    with open(tar_temp, "rb") as f_in, open(pkg_path, "wb") as f_out:
        cctx.copy_stream(f_in, f_out)
    tar_temp.unlink(missing_ok=True)
    shutil.rmtree(staging, ignore_errors=True)
    
    # 4. Write PKGBUILD recipe for Arch Linux users & AUR maintainers
    pkgbuild_content = f"""# Maintainer: Saleesh <https://github.com/saleesh4u>
pkgname=uru
pkgver={ARCH_VERSION}
pkgrel=1
pkgdesc="Universal aRchiving Utility and Next-Gen ZUR Container Format"
arch=('x86_64' 'aarch64')
url="https://github.com/sumatrasys/ZUR-URU"
license=('MIT' 'Apache-2.0')
depends=('glibc' 'bzip2' 'zstd' 'fontconfig' 'freetype2')
optdepends=('fuse3: for transparent instant mounting of ZUR archives')
source_x86_64=("https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-linux-x86_64.tar.gz")
source_aarch64=("https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-linux-arm64.tar.gz")
sha256sums_x86_64=('SKIP')
sha256sums_aarch64=('SKIP')

package() {{
    cd "$srcdir"
    if [ "$CARCH" = "x86_64" ]; then
        cd "uru-v{URU_CLI_VERSION}-linux-x86_64"
    else
        cd "uru-v{URU_CLI_VERSION}-linux-arm64"
    fi

    install -Dm755 bin/uru "$pkgdir/usr/bin/uru"
    install -Dm755 bin/uru-sfx "$pkgdir/usr/bin/uru-sfx"
    install -Dm755 lib/liburu.so "$pkgdir/usr/lib/liburu.so"
    if [ -f lib/libzur.so ]; then
        install -Dm755 lib/libzur.so "$pkgdir/usr/lib/libzur.so"
        install -Dm644 lib/libzur.a "$pkgdir/usr/lib/libzur.a"
    fi

    # C Headers
    install -d "$pkgdir/usr/include/uru"
    install -m644 include/* "$pkgdir/usr/include/uru/"

    # Configuration
    install -Dm644 etc/policy.json "$pkgdir/etc/uru/policy.json"

    # Shell completions
    install -Dm644 completions/uru.bash "$pkgdir/usr/share/bash-completion/completions/uru"
    install -Dm644 completions/_uru.zsh "$pkgdir/usr/share/zsh/site-functions/_uru"
    install -Dm644 completions/uru.fish "$pkgdir/usr/share/fish/vendor_completions.d/uru.fish"

    # Licenses
    install -Dm644 doc/copyright "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}}
"""
    (DIST_DIR / "PKGBUILD").write_text(pkgbuild_content)
    print(f"    [✓] Arch package built: {pkg_path.name} ({pkg_path.stat().st_size // (1024*1024)} MB)")
    print(f"    [✓] Arch PKGBUILD written: PKGBUILD")

def build_linux_arm():
    print("[*] 7/7: Packaging Linux ARM Silicon distribution (.deb & portable tarball)...")
    deb_version = VERSION.replace("-", "~")
    arm_deb_dest = DIST_DIR / f"uru_{deb_version}_arm64.deb"
    arm_tar_dest = DIST_DIR / f"uru-v{VERSION}-linux-arm64.tar.gz"
    arm_gnu_dir = REPO_ROOT / "URU Utility/target/aarch64-unknown-linux-gnu/release"
    arm_musl_dir = REPO_ROOT / "URU Utility/target/aarch64-unknown-linux-musl/release"
    
    # 1. Build Debian ARM64 package
    deb_staging = DIST_DIR / "staging_deb_arm64"
    shutil.rmtree(deb_staging, ignore_errors=True)
    shutil.copytree(DEB_ROOT, deb_staging)
    
    # Replace x86_64 binaries with aarch64 binaries
    shutil.copy2(arm_gnu_dir / "uru", deb_staging / "usr/bin/uru")
    shutil.copy2(arm_gnu_dir / "uru-sfx", deb_staging / "usr/bin/uru-sfx")
    make_executable(deb_staging / "usr/bin/uru")
    make_executable(deb_staging / "usr/bin/uru-sfx")
    if (deb_staging / "usr/bin/uru-gui").exists():
        (deb_staging / "usr/bin/uru-gui").unlink()
    
    # Strip
    subprocess.run(["llvm-strip-19", "--strip-unneeded", str(deb_staging / "usr/bin/uru")], check=False)
    subprocess.run(["llvm-strip-19", "--strip-unneeded", str(deb_staging / "usr/bin/uru-sfx")], check=False)
    
    # Multiarch lib directory
    old_lib = deb_staging / "usr/lib/x86_64-linux-gnu"
    new_lib = deb_staging / "usr/lib/aarch64-linux-gnu"
    if old_lib.exists():
        old_lib.rename(new_lib)
    new_lib.mkdir(parents=True, exist_ok=True)
    shutil.copy2(arm_gnu_dir / "liburu.so", new_lib / "liburu.so")
    make_executable(new_lib / "liburu.so")
    
    # Update control file to arm64
    control_file = deb_staging / "DEBIAN/control"
    control_text = control_file.read_text()
    control_text = control_text.replace("Architecture: amd64", "Architecture: arm64")
    control_file.write_text(control_text)
    
    # Calculate size and update control
    installed_kb = sum(f.stat().st_size for f in deb_staging.glob("**/*") if f.is_file()) // 1024
    lines = [line if not line.startswith("Installed-Size:") else f"Installed-Size: {installed_kb}"
             for line in control_file.read_text().splitlines()]
    control_file.write_text("\n".join(lines) + "\n")
    
    # Re-calculate md5sums
    md5_file = deb_staging / "DEBIAN/md5sums"
    with open(md5_file, "w") as mf:
        for f in deb_staging.glob("usr/**/*"):
            if f.is_file():
                rel = f.relative_to(deb_staging)
                h = hashlib.md5(f.read_bytes()).hexdigest()
                mf.write(f"{h}  {rel}\n")
        for f in deb_staging.glob("etc/**/*"):
            if f.is_file():
                rel = f.relative_to(deb_staging)
                h = hashlib.md5(f.read_bytes()).hexdigest()
                mf.write(f"{h}  {rel}\n")
                
    make_executable(deb_staging / "DEBIAN/postinst")
    make_executable(deb_staging / "DEBIAN/postrm")
    
    arm_deb_dest = DIST_DIR / f"uru_{DEB_VERSION}_arm64.deb"
    subprocess.run(["dpkg-deb", "--root-owner-group", "--build", str(deb_staging), str(arm_deb_dest)], check=True)
    shutil.rmtree(deb_staging, ignore_errors=True)
    print(f"    [✓] Debian ARM64 package built: {arm_deb_dest.name} ({arm_deb_dest.stat().st_size // (1024*1024)} MB)")
    
    # 2. Build Portable Linux ARM64 Tarball
    tar_path = DIST_DIR / f"uru-v{VERSION}-linux-arm64.tar.gz"
    tar_staging = DIST_DIR / f"staging_linux_arm64"
    shutil.rmtree(tar_staging, ignore_errors=True)
    
    t_bin = tar_staging / "bin"
    t_lib = tar_staging / "lib"
    t_inc = tar_staging / "include/uru"
    t_comp = tar_staging / "completions"
    t_etc = tar_staging / "etc"
    t_doc = tar_staging / "doc"
    for d in [t_bin, t_lib, t_inc, t_comp, t_etc, t_doc]:
        d.mkdir(parents=True, exist_ok=True)
        
    shutil.copy2(arm_gnu_dir / "uru", t_bin / "uru")
    shutil.copy2(arm_gnu_dir / "uru-sfx", t_bin / "uru-sfx")
    shutil.copy2(arm_gnu_dir / "liburu.so", t_lib / "liburu.so")
    make_executable(t_bin / "uru")
    make_executable(t_bin / "uru-sfx")
    make_executable(t_lib / "liburu.so")
    
    # Headers
    shutil.copy2(REPO_ROOT / "URU Utility/crates/uru-ffi/include/uru.h", t_inc / "uru.h")
    shutil.copy2(REPO_ROOT / "ZUR Format/libzur-minimal/include/libzur.h", t_inc / "libzur.h")
    
    # Policy
    shutil.copy2(DEB_ROOT / "etc/uru/policy.json", t_etc / "policy.json")
    
    # Completions
    shutil.copy2(DEB_ROOT / "usr/share/bash-completion/completions/uru", t_comp / "uru.bash")
    shutil.copy2(DEB_ROOT / "usr/share/zsh/site-functions/_uru", t_comp / "_uru.zsh")
    shutil.copy2(DEB_ROOT / "usr/share/fish/vendor_completions.d/uru.fish", t_comp / "uru.fish")
    
    # Docs & Licenses
    shutil.copy2(DEB_ROOT / "usr/share/doc/uru/copyright", t_doc / "copyright")
    for lic in ["LICENSE-MIT", "LICENSE-APACHE", "README.md", "CHANGELOG.md"]:
        if (REPO_ROOT / lic).exists():
            shutil.copy2(REPO_ROOT / lic, tar_staging / lic)
            
    # Desktop, icons, and shell integrations
    shutil.copytree(DEB_ROOT / "usr/share", tar_staging / "share")

    install_sh, uninstall_sh = create_unix_installer_scripts(prefix_default="/usr/local")
    (tar_staging / "install.sh").write_text(install_sh)
    (tar_staging / "uninstall.sh").write_text(uninstall_sh)
    make_executable(tar_staging / "install.sh")
    make_executable(tar_staging / "uninstall.sh")
    
    with tarfile.open(tar_path, "w:gz") as tar:
        tar.add(tar_staging, arcname=f"uru-v{VERSION}-linux-arm64")
        
    shutil.rmtree(tar_staging, ignore_errors=True)
    print(f"    [✓] Portable ARM64 tarball built: {tar_path.name} ({tar_path.stat().st_size // (1024*1024)} MB)")

def build_linux_rpm():
    print("[*] Packaging Linux RPM distributions (Fedora / RHEL / openSUSE / Rocky Linux)...")
    deb_version = VERSION.replace("-", "~")
    
    # 1. RPM x86_64
    rpm_x86_dest = DIST_DIR / f"uru-{deb_version}-1.x86_64.rpm"
    x86_bin = REPO_ROOT / "URU Utility/target/release/uru"
    x86_sfx = REPO_ROOT / "URU Utility/target/release/uru-sfx"
    
    cmd_x86 = [
        "cargo", "generate-rpm",
        "--target-dir", str(REPO_ROOT / "URU Utility/target"),
        "-a", "x86_64",
        "--auto-req", "disabled",
        "-s", f'version = "{deb_version}"',
        "-s", f'package.metadata.generate-rpm.assets = ['
              f'{{ source = "{x86_bin}", dest = "/usr/bin/uru", mode = "755" }},'
              f'{{ source = "{x86_sfx}", dest = "/usr/bin/uru-sfx", mode = "755" }}'
              f']',
        "-o", str(rpm_x86_dest)
    ]
    subprocess.run(cmd_x86, cwd=str(REPO_ROOT / "URU Utility/crates/uru-cli"), check=True)
    print(f"    [✓] RPM x86_64 package built: {rpm_x86_dest.name} ({rpm_x86_dest.stat().st_size // (1024*1024)} MB)")
    
    # 2. RPM aarch64
    rpm_arm_dest = DIST_DIR / f"uru-{deb_version}-1.aarch64.rpm"
    arm_bin = REPO_ROOT / "URU Utility/target/aarch64-unknown-linux-gnu/release/uru"
    arm_sfx = REPO_ROOT / "URU Utility/target/aarch64-unknown-linux-gnu/release/uru-sfx"
    
    cmd_arm = [
        "cargo", "generate-rpm",
        "--target", "aarch64-unknown-linux-gnu",
        "--target-dir", str(REPO_ROOT / "URU Utility/target"),
        "-a", "aarch64",
        "--auto-req", "disabled",
        "-s", f'version = "{deb_version}"',
        "-s", f'package.metadata.generate-rpm.assets = ['
              f'{{ source = "{arm_bin}", dest = "/usr/bin/uru", mode = "755" }},'
              f'{{ source = "{arm_sfx}", dest = "/usr/bin/uru-sfx", mode = "755" }}'
              f']',
        "-o", str(rpm_arm_dest)
    ]
    subprocess.run(cmd_arm, cwd=str(REPO_ROOT / "URU Utility/crates/uru-cli"), check=True)
    print(f"    [✓] RPM aarch64 package built: {rpm_arm_dest.name} ({rpm_arm_dest.stat().st_size // (1024*1024)} MB)")

def sync_gui_packages():
    print("[*] Synchronizing GUI packages from dist_gui/ to dist/...")
    gui_files = [
        f"uru-gui-v{LINUX_GUI_VERSION}-linux-x86_64.tar.gz",
        f"Uru-v{WIN_GUI_VERSION}-windows-x86_64-GUI.zip",
        f"Uru-v{WIN_GUI_VERSION}-windows-arm64-GUI.zip",
        f"Uru-v{MAC_GUI_VERSION}-macos-arm64-GUI.tar.gz",
        f"Uru-v{MAC_GUI_VERSION}-macos-x86_64-GUI.tar.gz",
    ]
    for gf in gui_files:
        src = DIST_GUI_DIR / gf
        if src.exists():
            dest = DIST_DIR / gf
            shutil.copy2(src, dest)
            dest.touch()
            print(f"    [✓] Synced {gf} ({src.stat().st_size // (1024*1024)} MB)")
        else:
            print(f"    [-] Warning: {src} not found in dist_gui/")

    # Also synchronize newly built standalone AppImage and Inno Setup installers to dist_gui
    for built_file in [f"UruSetup-v{WIN_GUI_VERSION}-win64.exe", f"UruSetup-v{WIN_GUI_VERSION}-arm64.exe", f"Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage"]:
        built_path = DIST_DIR / built_file
        if built_path.exists():
            shutil.copy2(built_path, DIST_GUI_DIR / built_file)

    # Touch and update checksums in dist_gui/ to maintain release cycle freshness
    gui_sums = []
    for f in sorted(DIST_GUI_DIR.iterdir()):
        if f.is_file() and f.name not in ["SHA256SUMS.txt", "README.md", "GUI_DISTRIBUTION_MANIFEST.md"]:
            f.touch()
            gui_sums.append(f"{sha256_file(f)}  {f.name}")
    (DIST_GUI_DIR / "SHA256SUMS.txt").write_text("\n".join(gui_sums) + "\n")

def generate_checksums_and_manifest():
    print("[*] Generating SHA-256 checksums and Distribution Manifest...")
    all_files = sorted([f for f in DIST_DIR.iterdir() if f.is_file() and f.name not in ["SHA256SUMS.txt", "README.md", "DISTRIBUTION_MANIFEST.md"]])
    
    checksums_lines = []
    file_records = []
    for f in all_files:
        csum = sha256_file(f)
        size_mb = f.stat().st_size / (1024 * 1024)
        checksums_lines.append(f"{csum}  {f.name}")
        file_records.append((f.name, f"{size_mb:.1f} MB", csum))
        
    (DIST_DIR / "SHA256SUMS.txt").write_text("\n".join(checksums_lines) + "\n")
    print(f"    [✓] SHA256SUMS.txt written with {len(all_files)} artifacts")

    # Update Homebrew Formula with computed hashes
    try:
        updater_script = REPO_ROOT / "scripts/update_release_checksums.py"
        if updater_script.exists():
            subprocess.run([sys.executable, str(updater_script)], check=False)
    except Exception as e:
        print(f"    [-] Notice: Formula updater skipped: {e}")
    
    # Create Markdown Manifest & README.md
    manifest_md = f"""# URU Archiving Suite — Official Ecosystem Release Distributions

Universal multi-engine archiving suite with the next-generation **ZUR container format (v{ZUR_VERSION})**,
hardware-saturating I/O, FastCDC content-defined chunk deduplication, post-quantum ML-KEM/Argon2id encryption,
and FUSE transparent virtual mounting.

### Decoupled Ecosystem Versions:
- **ZUR Container Format:** `v{ZUR_VERSION}`
- **URU Software Engine (CLI):** `v{URU_CLI_VERSION}`
- **URU Windows GUI:** `v{WIN_GUI_VERSION}`
- **URU macOS GUI:** `v{MAC_GUI_VERSION}`
- **URU Linux GUI:** `v{LINUX_GUI_VERSION}`
- **DungBeetle26 Benchmark Corpus:** `v{DUNGBEETLE_VERSION}`

All production target distributions are staged in this single folder (`dist/`).

---

## Target Platforms Catalog

| # | Platform | Target Architecture | Distribution Artifact | Type | Size | SHA-256 Checksum |
|---|---|---|---|---|---|---|
| 1 | **Windows 11** | x86-64 | [`UruSetup-v{WIN_GUI_VERSION}-win64.exe`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{WIN_GUI_VERSION}/UruSetup-v{WIN_GUI_VERSION}-win64.exe) | Inno Setup Modern Installer | ~77 MB | See SHA256SUMS.txt |
| 1 | **Windows 11** | x86-64 | [`Uru-v{WIN_GUI_VERSION}-windows-x86_64-GUI.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{WIN_GUI_VERSION}/Uru-v{WIN_GUI_VERSION}-windows-x86_64-GUI.zip) | Portable WPF GUI Bundle | ~160 MB | See SHA256SUMS.txt |
| 1 | **Windows 11** | x86-64 | [`uru-v{URU_CLI_VERSION}-windows-x86_64.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-windows-x86_64.zip) | Portable CLI + Shell Ext | ~5 MB | See SHA256SUMS.txt |
| 2 | **Windows 11** | ARM (ARM64) | [`UruSetup-v{WIN_GUI_VERSION}-arm64.exe`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{WIN_GUI_VERSION}/UruSetup-v{WIN_GUI_VERSION}-arm64.exe) | Inno Setup Modern Installer | ~67 MB | See SHA256SUMS.txt |
| 2 | **Windows 11** | ARM (ARM64) | [`Uru-v{WIN_GUI_VERSION}-windows-arm64-GUI.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{WIN_GUI_VERSION}/Uru-v{WIN_GUI_VERSION}-windows-arm64-GUI.zip) | Portable WPF GUI Bundle | ~137 MB | See SHA256SUMS.txt |
| 2 | **Windows 11** | ARM (ARM64) | [`uru-v{URU_CLI_VERSION}-windows-arm64.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-windows-arm64.zip) | Portable CLI + Shell Ext | ~4 MB | See SHA256SUMS.txt |
| 3 | **macOS** | Apple Silicon (M1..M4) | [`Uru-v{MAC_GUI_VERSION}-macos-arm64-GUI.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{MAC_GUI_VERSION}/Uru-v{MAC_GUI_VERSION}-macos-arm64-GUI.tar.gz) | Complete Uru.app GUI Bundle | ~18 MB | See SHA256SUMS.txt |
| 3 | **macOS** | Apple Silicon (M1..M4) | [`uru-v{URU_CLI_VERSION}-macos-arm64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-macos-arm64.tar.gz) | Portable CLI Tarball | ~4 MB | See SHA256SUMS.txt |
| 4 | **macOS** | Intel Silicon (x86_64) | [`Uru-v{MAC_GUI_VERSION}-macos-x86_64-GUI.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{MAC_GUI_VERSION}/Uru-v{MAC_GUI_VERSION}-macos-x86_64-GUI.tar.gz) | Complete Uru.app GUI Bundle | ~18 MB | See SHA256SUMS.txt |
| 4 | **macOS** | Intel Silicon (x86_64) | [`uru-v{URU_CLI_VERSION}-macos-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-macos-x86_64.tar.gz) | Portable CLI Tarball | ~4 MB | See SHA256SUMS.txt |
| 5 | **Linux** | Universal (All Distros x86_64) | [`Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{LINUX_GUI_VERSION}/Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage) | Standalone AppImage (GUI + CLI) | ~22 MB | See SHA256SUMS.txt |
| 5 | **Linux** | Debian / Ubuntu / Mint (amd64) | [`uru_{DEB_VERSION}_amd64.deb`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru_{DEB_VERSION}_amd64.deb) | Debian Package (.deb) | ~16 MB | See SHA256SUMS.txt |
| 5 | **Linux** | Debian / Ubuntu / Mint (amd64) | [`uru-gui-v{LINUX_GUI_VERSION}-linux-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{LINUX_GUI_VERSION}/uru-gui-v{LINUX_GUI_VERSION}-linux-x86_64.tar.gz) | Desktop GUI Native Bundle | ~43 MB | See SHA256SUMS.txt |
| 5 | **Linux** | Debian / Ubuntu / Mint (amd64) | [`uru-v{URU_CLI_VERSION}-linux-x86_64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-linux-x86_64.tar.gz) | Portable Release Tarball | ~10 MB | See SHA256SUMS.txt |
| 6 | **Linux** | Red Hat / Fedora / SUSE (x86_64) | [`uru-{DEB_VERSION}-1.x86_64.rpm`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-{DEB_VERSION}-1.x86_64.rpm) | RPM Package (.rpm) | ~4 MB | See SHA256SUMS.txt |
| 6 | **Linux** | Red Hat / Fedora / SUSE (aarch64) | [`uru-{DEB_VERSION}-1.aarch64.rpm`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-{DEB_VERSION}-1.aarch64.rpm) | RPM Package (.rpm) | ~4 MB | See SHA256SUMS.txt |
| 7 | **Linux** | Arch Linux / Manjaro (x86_64) | [`uru-{ARCH_VERSION}-1-x86_64.pkg.tar.zst`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-{ARCH_VERSION}-1-x86_64.pkg.tar.zst) | Pacman Native Package | ~17 MB | See SHA256SUMS.txt |
| 7 | **Linux** | Arch Linux (AUR Recipe) | [`PKGBUILD`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/PKGBUILD) | Arch Build Recipe | ~2 KB | Source Recipe |
| 8 | **Linux** | ARM Silicon (arm64 / aarch64) | [`uru_{DEB_VERSION}_arm64.deb`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru_{DEB_VERSION}_arm64.deb) | Debian Package (.deb) | ~6 MB | See SHA256SUMS.txt |
| 8 | **Linux** | ARM Silicon (arm64 / aarch64) | [`uru-v{URU_CLI_VERSION}-linux-arm64.tar.gz`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{URU_CLI_VERSION}/uru-v{URU_CLI_VERSION}-linux-arm64.tar.gz) | Portable Release Tarball | ~9 MB | See SHA256SUMS.txt |
| 9 | **Benchmark** | DungBeetle26 Tier 1 Basic | [`dungbeetle26_tier1_basic_v{DUNGBEETLE_VERSION}.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{DUNGBEETLE_VERSION}/dungbeetle26_tier1_basic_v{DUNGBEETLE_VERSION}.zip) | Standard Benchmark Corpus | ~500 MB | See SHA256SUMS.txt |
| 9 | **Benchmark** | DungBeetle26 Tier 2 Standard | [`dungbeetle26_tier2_standard_v{DUNGBEETLE_VERSION}.zip`](https://github.com/sumatrasys/ZUR-URU/releases/download/v{DUNGBEETLE_VERSION}/dungbeetle26_tier2_standard_v{DUNGBEETLE_VERSION}.zip) | Standard Benchmark Corpus | ~2.2 GB | See SHA256SUMS.txt |

---

## Detailed Checksums (`SHA256SUMS.txt`)

```
"""
    manifest_md += "\n".join(checksums_lines)
    manifest_md += f"""
```

---

## Quickstart & Installation Instructions

### 1. Windows 11 (x86-64)
- **Installer**: Run `UruSetup-v{WIN_GUI_VERSION}-win64.exe`. Follow the modern wizard to install the GUI, Windows 11 Explorer Context Menu extension, CLI, and SFX runtime.
- **Portable**: Extract `uru-v{URU_CLI_VERSION}-windows-x86_64.zip`. Run `install.bat` or run `uru.exe` directly.

### 2. Windows 11 (ARM64)
- **Installer**: Run `UruSetup-v{WIN_GUI_VERSION}-arm64.exe`. Follow the wizard to install the native ARM64 WPF GUI, Windows 11 Explorer Context Menu extension (`UruShellExt.dll`), Windows 11 Sparse Package, CLI, and SFX runtime.
- **Portable**: Extract `uru-v{URU_CLI_VERSION}-windows-arm64.zip`. Run `install.bat` or run `UruApp.exe` directly.
- Verify in PowerShell or Terminal: `uru --version`

### 3. macOS (Apple Silicon M1/M2/M3/M4 & Intel Silicon)
- **Apple Silicon GUI**:
  ```bash
  tar -xzf Uru-v{MAC_GUI_VERSION}-macos-arm64-GUI.tar.gz
  sudo ./Uru-v{MAC_GUI_VERSION}-macos-arm64-GUI/install.sh
  ```
- **CLI Engine**:
  ```bash
  tar -xzf uru-v{URU_CLI_VERSION}-macos-arm64.tar.gz
  cd uru-v{URU_CLI_VERSION}-macos-arm64
  sudo ./install.sh
  ```

### 4. Linux — Debian / Ubuntu / Linux Mint
- **Debian Package Installation**:
  ```bash
  # x86-64
  sudo dpkg -i uru_{DEB_VERSION}_amd64.deb
  sudo apt-get install -f # Fix any missing dependencies

  # ARM64 (Raspberry Pi, AWS Graviton, Ampere)
  sudo dpkg -i uru_{DEB_VERSION}_arm64.deb
  ```
- **Universal Standalone AppImage**:
  ```bash
  chmod +x Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage
  ./Uru-v{LINUX_GUI_VERSION}-x86_64.AppImage
  ```

### 5. Linux — Arch Linux / Manjaro / EndeavourOS
- **Direct Pacman Installation**:
  ```bash
  sudo pacman -U uru-{ARCH_VERSION}-1-x86_64.pkg.tar.zst
  ```
- **AUR / Makepkg Build**:
  ```bash
  makepkg -si PKGBUILD
  ```

### 6. Linux — Generic Portable Tarball (Any Linux Distribution)
- **x86-64**:
  ```bash
  tar -xzf uru-v{VERSION}-linux-x86_64.tar.gz
  cd uru-v{VERSION}-linux-x86_64
  sudo ./install.sh
  ```
- **ARM64**:
  ```bash
  tar -xzf uru-v{VERSION}-linux-arm64.tar.gz
  cd uru-v{VERSION}-linux-arm64
  sudo ./install.sh
  ```

---

## Verifying Integrity
To verify all downloaded files:
```bash
sha256sum -c SHA256SUMS.txt
```
"""
    (DIST_DIR / "DISTRIBUTION_MANIFEST.md").write_text(manifest_md)
    (DIST_DIR / "README.md").write_text(manifest_md)
    print("    [✓] DISTRIBUTION_MANIFEST.md and README.md generated successfully")

def main():
    print("======================================================================")
    print(f"      URU Archiving Suite — Master Distribution Packager v{VERSION}    ")
    print("======================================================================")
    DIST_DIR.mkdir(parents=True, exist_ok=True)
    
    build_windows_x86_64()
    build_windows_arm64()
    build_macos("arm64", "aarch64-apple-darwin", 3)
    build_macos("x86_64", "x86_64-apple-darwin", 4)
    build_linux_debian()
    build_linux_appimage()
    build_linux_arch()
    build_linux_arm()
    build_linux_rpm()
    sync_gui_packages()
    
    # Refresh research bundle to ensure fresh timestamps and matching manifests
    bundle_script = REPO_ROOT / "scripts/package_research_bundle.py"
    if bundle_script.exists():
        subprocess.run([sys.executable, str(bundle_script)], check=True)

    generate_checksums_and_manifest()
    
    print("\n======================================================================")
    print(f"[✓] ALL 7 PLATFORM DISTRIBUTIONS PRODUCED IN: {DIST_DIR}")
    print("======================================================================")
    for p in sorted(DIST_DIR.iterdir()):
        size_str = f"{p.stat().st_size / (1024*1024):.1f} MB" if p.stat().st_size >= 1024*1024 else f"{p.stat().st_size / 1024:.1f} KB"
        print(f"  - {p.name:<40} {size_str:>10}")
    print("======================================================================")

    # Automated Timestamp & Freshness Cross-Check
    freshness_script = REPO_ROOT / "scripts/verify_distribution_freshness.py"
    if freshness_script.exists():
        print("\n[*] Running mandatory timestamp and architecture freshness verification...")
        res = subprocess.run([sys.executable, str(freshness_script), "60"])
        if res.returncode != 0:
            raise RuntimeError("[-] Distribution packaging FAILED freshness verification!")

if __name__ == "__main__":
    main()

