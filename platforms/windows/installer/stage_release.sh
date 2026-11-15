#!/usr/bin/env bash
# ==============================================================================
# URU Archiving Suite - Windows Release Staging Script (Strict Zero-Tolerance)
# Project Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
STAGE_DIR="${REPO_ROOT}/release_windows"

echo "======================================================================"
echo "[*] Strict Release Staging: Validating and Assembling Artifacts"
echo "======================================================================"
mkdir -p "${STAGE_DIR}"

# -----------------------------------------------------------------------------
# 1. Native Rust MSVC / GNU Binaries Validation
# -----------------------------------------------------------------------------
CARGO_TARGET="${REPO_ROOT}/URU Utility/target/x86_64-pc-windows-gnu/release"
if [ ! -d "${CARGO_TARGET}" ]; then
    CARGO_TARGET="${REPO_ROOT}/URU Utility/target/x86_64-pc-windows-msvc/release"
fi

if [ ! -f "${CARGO_TARGET}/uru.exe" ]; then
    echo "[-] FATAL ERROR: uru.exe not found in ${CARGO_TARGET}!" >&2
    exit 1
fi

URU_DLL_SRC=""
if [ -f "${CARGO_TARGET}/uru.dll" ]; then
    URU_DLL_SRC="${CARGO_TARGET}/uru.dll"
elif [ -f "${REPO_ROOT}/platforms/windows/Uru.App/uru.dll" ]; then
    URU_DLL_SRC="${REPO_ROOT}/platforms/windows/Uru.App/uru.dll"
fi
if [ -z "${URU_DLL_SRC}" ] || [ ! -f "${URU_DLL_SRC}" ]; then
    echo "[-] FATAL ERROR: uru.dll not found in ${CARGO_TARGET} or Uru.App!" >&2
    exit 1
fi

if [ ! -f "${CARGO_TARGET}/uru-sfx.exe" ]; then
    echo "[-] FATAL ERROR: ${CARGO_TARGET}/uru-sfx.exe not found!" >&2
    exit 1
fi

# Size assertions for Rust binaries (minimum expected release size)
URU_EXE_SZ=$(stat -c%s "${CARGO_TARGET}/uru.exe" 2>/dev/null || stat -f%z "${CARGO_TARGET}/uru.exe")
URU_DLL_SZ=$(stat -c%s "${URU_DLL_SRC}" 2>/dev/null || stat -f%z "${URU_DLL_SRC}")
URU_SFX_SZ=$(stat -c%s "${CARGO_TARGET}/uru-sfx.exe" 2>/dev/null || stat -f%z "${CARGO_TARGET}/uru-sfx.exe")

if [ "${URU_EXE_SZ}" -lt 4000000 ]; then
    echo "[-] FATAL ERROR: uru.exe is undersized (${URU_EXE_SZ} bytes < 4MB). Stub binary detected!" >&2
    exit 1
fi
if [ "${URU_DLL_SZ}" -lt 2500000 ]; then
    echo "[-] FATAL ERROR: uru.dll is undersized (${URU_DLL_SZ} bytes < 2.5MB). Stub binary detected!" >&2
    exit 1
fi
if [ "${URU_SFX_SZ}" -lt 500000 ]; then
    echo "[-] FATAL ERROR: uru-sfx.exe is undersized (${URU_SFX_SZ} bytes < 500KB). Stub binary detected!" >&2
    exit 1
fi

cp -f "${CARGO_TARGET}/uru.exe" "${STAGE_DIR}/uru.exe"
cp -f "${URU_DLL_SRC}" "${STAGE_DIR}/uru.dll"
cp -f "${CARGO_TARGET}/uru-sfx.exe" "${STAGE_DIR}/uru-sfx.exe"
echo "[+] Verified & Staged Rust native binaries (uru.exe: ${URU_EXE_SZ} B, uru.dll: ${URU_DLL_SZ} B, uru-sfx.exe: ${URU_SFX_SZ} B)"

# -----------------------------------------------------------------------------
# 2. Windows Explorer Shell Extension DLL
# -----------------------------------------------------------------------------
SHELLEXT_SRC="${REPO_ROOT}/platforms/windows/Uru.ShellExt/UruShellExt.dll"
if [ ! -f "${SHELLEXT_SRC}" ]; then
    echo "[-] FATAL ERROR: Shell extension ${SHELLEXT_SRC} not found! Compile UruShellExt first." >&2
    exit 1
fi
SHELLEXT_SZ=$(stat -c%s "${SHELLEXT_SRC}" 2>/dev/null || stat -f%z "${SHELLEXT_SRC}")
if [ "${SHELLEXT_SZ}" -lt 50000 ]; then
    echo "[-] FATAL ERROR: UruShellExt.dll is undersized (${SHELLEXT_SZ} bytes < 50KB)." >&2
    exit 1
fi
cp -f "${SHELLEXT_SRC}" "${STAGE_DIR}/UruShellExt.dll"
echo "[+] Verified & Staged Windows Explorer Shell Extension (UruShellExt.dll: ${SHELLEXT_SZ} B)"

# -----------------------------------------------------------------------------
# 3. .NET 10 WPF GUI Executable (Strict Self-Contained Single-File Assertion)
# -----------------------------------------------------------------------------
# Check publish locations in priority order: true self-contained single-file first
GUI_EXE=""
if [ -f "/mnt/c/Temp/UruSelfContained/UruApp.exe" ]; then
    GUI_EXE="/mnt/c/Temp/UruSelfContained/UruApp.exe"
elif [ -f "/mnt/c/Temp/UruPublish/UruApp.exe" ]; then
    GUI_EXE="/mnt/c/Temp/UruPublish/UruApp.exe"
elif [ -f "/mnt/c/Temp/uru_wpf_build/out_win64/UruApp.exe" ]; then
    GUI_EXE="/mnt/c/Temp/uru_wpf_build/out_win64/UruApp.exe"
fi

if [ -z "${GUI_EXE}" ]; then
    echo "[-] FATAL ERROR: UruApp.exe not found in /mnt/c/Temp/UruSelfContained or /mnt/c/Temp/UruPublish!" >&2
    echo "    Run: dotnet publish UruApp.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true" >&2
    exit 1
fi

GUI_SZ=$(stat -c%s "${GUI_EXE}" 2>/dev/null || stat -f%z "${GUI_EXE}")
echo "[*] Found GUI binary at ${GUI_EXE} (${GUI_SZ} bytes)"

# STRICT ZERO-TOLERANCE CHECK:
# A framework-dependent stub is ~320 KB. A true self-contained single file with all WPF views is >= 50 MB.
if [ "${GUI_SZ}" -lt 50000000 ]; then
    echo "==========================================================================" >&2
    echo "[-] FATAL BUILD FAILURE: UruApp.exe is an incomplete stub launcher (${GUI_SZ} bytes < 50 MB)!" >&2
    echo "[-] You MUST publish as self-contained single-file:" >&2
    echo "    dotnet publish platforms/windows/Uru.App/UruApp.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -o C:\\Temp\\UruSelfContained" >&2
    echo "==========================================================================" >&2
    exit 1
fi

cp -f "${GUI_EXE}" "${STAGE_DIR}/UruApp.exe"
echo "[+] Verified & Staged 100% self-contained .NET 10 WPF GUI (${GUI_SZ} bytes / $(du -h "${GUI_EXE}" | cut -f1))"

# Also stage companion symbols or manifests if present
if [ -f "$(dirname "${GUI_EXE}")/UruApp.dll" ]; then
    cp -f "$(dirname "${GUI_EXE}")/UruApp.dll" "${STAGE_DIR}/UruApp.dll"
fi
if [ -f "$(dirname "${GUI_EXE}")/UruApp.runtimeconfig.json" ]; then
    cp -f "$(dirname "${GUI_EXE}")/UruApp.runtimeconfig.json" "${STAGE_DIR}/UruApp.runtimeconfig.json"
fi
if [ -f "$(dirname "${GUI_EXE}")/UruApp.deps.json" ]; then
    cp -f "$(dirname "${GUI_EXE}")/UruApp.deps.json" "${STAGE_DIR}/UruApp.deps.json"
fi

# Mirror to C:\Temp\UruPublish for portable testing
mkdir -p "/mnt/c/Temp/UruPublish"
cp -f "${STAGE_DIR}/UruApp.exe" "/mnt/c/Temp/UruPublish/UruApp.exe"
cp -f "${STAGE_DIR}/uru.dll" "/mnt/c/Temp/UruPublish/uru.dll"
cp -f "${STAGE_DIR}/uru.exe" "/mnt/c/Temp/UruPublish/uru.exe"
cp -f "${STAGE_DIR}/uru-sfx.exe" "/mnt/c/Temp/UruPublish/uru-sfx.exe"
cp -f "${STAGE_DIR}/UruShellExt.dll" "/mnt/c/Temp/UruPublish/UruShellExt.dll"

# -----------------------------------------------------------------------------
# 4. Windows App and File Icons
# -----------------------------------------------------------------------------
for icon in "uru.ico" "zur.ico" "uru_sfx.ico"; do
    SRC_ICON=""
    if [ -f "${REPO_ROOT}/platforms/windows/installer/${icon}" ]; then
        SRC_ICON="${REPO_ROOT}/platforms/windows/installer/${icon}"
    elif [ -f "${REPO_ROOT}/platforms/windows/Uru.ShellExt/${icon}" ]; then
        SRC_ICON="${REPO_ROOT}/platforms/windows/Uru.ShellExt/${icon}"
    elif [ -f "${REPO_ROOT}/URU Utility/crates/uru-sfx/${icon}" ]; then
        SRC_ICON="${REPO_ROOT}/URU Utility/crates/uru-sfx/${icon}"
    fi

    if [ -z "${SRC_ICON}" ] || [ ! -f "${SRC_ICON}" ]; then
        if [ ! -f "${STAGE_DIR}/${icon}" ]; then
            echo "[-] FATAL ERROR: Required icon ${icon} not found!" >&2
            exit 1
        fi
    else
        cp -f "${SRC_ICON}" "${STAGE_DIR}/${icon}"
    fi
done
echo "[+] Verified & Staged icons (uru.ico, zur.ico, uru_sfx.ico)"

# -----------------------------------------------------------------------------
# 5. Language Localization Packs
# -----------------------------------------------------------------------------
mkdir -p "${STAGE_DIR}/Languages"
cp -rf "${REPO_ROOT}/platforms/windows/Uru.App/Languages/"* "${STAGE_DIR}/Languages/"
LANG_COUNT=$(find "${STAGE_DIR}/Languages" -name "*.json" | wc -l)
if [ "${LANG_COUNT}" -lt 7 ]; then
    echo "[-] FATAL ERROR: Incomplete language packs (found ${LANG_COUNT}, expected >= 7)!" >&2
    exit 1
fi
echo "[+] Verified & Staged ${LANG_COUNT} Language Localization Packs"

# Also sync languages to UruPublish
mkdir -p "/mnt/c/Temp/UruPublish/Languages"
cp -rf "${STAGE_DIR}/Languages/"* "/mnt/c/Temp/UruPublish/Languages/"

# -----------------------------------------------------------------------------
# 6. Documentation
# -----------------------------------------------------------------------------
mkdir -p "${STAGE_DIR}/docs"
cp -rf "${REPO_ROOT}/docs/"* "${STAGE_DIR}/docs/"
rm -rf "${STAGE_DIR}/docs/archive" 2>/dev/null || true
echo "[+] Staged Offline Documentation (Archive excluded from installer payload)"

# -----------------------------------------------------------------------------
# 7. Plugin Development Kit (PDK)
# -----------------------------------------------------------------------------
mkdir -p "${STAGE_DIR}/pdk"
cp -rf "${REPO_ROOT}/pdk/"* "${STAGE_DIR}/pdk/"
find "${STAGE_DIR}/pdk" -type d -name "target" -exec rm -rf {} + 2>/dev/null || true
echo "[+] Staged PDK (Compiler intermediate artifacts pruned)"

# -----------------------------------------------------------------------------
# 8. Installer Registration Scripts & Windows 11 Sparse Package
# -----------------------------------------------------------------------------
cp -f "${SCRIPT_DIR}/install.bat" "${STAGE_DIR}/install.bat"
cp -f "${SCRIPT_DIR}/register_shell.bat" "${STAGE_DIR}/register_shell.bat"
cp -f "${SCRIPT_DIR}/register_shell.reg" "${STAGE_DIR}/register_shell.reg"
cp -f "${SCRIPT_DIR}/unregister_shell.bat" "${STAGE_DIR}/unregister_shell.bat"
cp -f "${SCRIPT_DIR}/clean_uru_residues.bat" "${STAGE_DIR}/clean_uru_residues.bat"
cp -f "${SCRIPT_DIR}/AppxManifest.xml" "${STAGE_DIR}/AppxManifest.xml"
cp -f "${SCRIPT_DIR}/register_sparse_package.ps1" "${STAGE_DIR}/register_sparse_package.ps1"
cp -f "${SCRIPT_DIR}/unregister_sparse_package.ps1" "${STAGE_DIR}/unregister_sparse_package.ps1"

if [ -d "${SCRIPT_DIR}/Assets" ]; then
    mkdir -p "${STAGE_DIR}/Assets"
    cp -rf "${SCRIPT_DIR}/Assets/"* "${STAGE_DIR}/Assets/"
fi

echo "[+] Staged shell registration, Windows 11 Sparse package, and cleanup scripts"
echo "======================================================================"
echo "[✓] ALL CORE ARTIFACTS VERIFIED AND STAGED WITH ZERO TOLERANCE FOR STUBS!"
echo "======================================================================"
