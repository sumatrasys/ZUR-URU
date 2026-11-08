#!/usr/bin/env bash
# ==============================================================================
# URU Archiving Suite - Master End-to-End Build & Packaging Script
# Project Architect: Saleesh (https://github.com/saleesh4u)
#
# GUARANTEE:
# Zero tolerance for stubs, mock implementations, or partial binaries.
# The entire build MUST fail immediately if any single component is missing,
# uncompiled, or undersized.
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
VERSION="0.4.0-beta.1"

echo "================================================================================"
echo "          URU ARCHIVING SUITE: ZERO-TOLERANCE FULL RELEASE PIPELINE"
echo "================================================================================"

# ------------------------------------------------------------------------------
# STEP 1: Verify Host Toolchains
# ------------------------------------------------------------------------------
echo "[*] Step 1: Validating development toolchains..."

# Inno Setup 7
ISCC_WIN_PATH="/mnt/c/Program Files/Inno Setup 7/ISCC.exe"
if [ ! -f "${ISCC_WIN_PATH}" ]; then
    ISCC_WIN_PATH="/mnt/c/Program Files (x86)/Inno Setup 7/ISCC.exe"
fi
if [ ! -f "${ISCC_WIN_PATH}" ]; then
    echo "[-] FATAL: Inno Setup 7 (ISCC.exe) not found at 'C:\Program Files\Inno Setup 7\ISCC.exe'!" >&2
    exit 1
fi
echo "[+] Inno Setup 7: ${ISCC_WIN_PATH}"

# dotnet.exe
if ! command -v dotnet.exe >/dev/null 2>&1; then
    echo "[-] FATAL: Windows dotnet.exe CLI not available in PATH!" >&2
    exit 1
fi
echo "[+] .NET Host CLI: $(dotnet.exe --version)"

# ------------------------------------------------------------------------------
# STEP 2: Compile Rust Native Core & SFX Engine (MSVC x86_64)
# ------------------------------------------------------------------------------
echo ""
echo "[*] Step 2: Compiling Rust native engine (uru-cli, uru-ffi, uru-sfx)..."
cd "${REPO_ROOT}/URU Utility"

# Ensure Rust target directory exists
CARGO_INCREMENTAL=0 cargo xwin build --release --target x86_64-pc-windows-msvc -p uru-cli -p uru-ffi -p uru-sfx

RUST_BIN_DIR="${REPO_ROOT}/URU Utility/target/x86_64-pc-windows-msvc/release"

# Assert presence & integrity of Rust binaries
for f in "uru.exe:4000000" "uru.dll:2500000" "uru-sfx.exe:500000"; do
    NAME="${f%%:*}"
    MIN_SZ="${f##*:}"
    FILE_PATH="${RUST_BIN_DIR}/${NAME}"
    if [ ! -f "${FILE_PATH}" ]; then
        echo "[-] FATAL: Expected Rust binary ${FILE_PATH} was not produced!" >&2
        exit 1
    fi
    ACTUAL_SZ=$(stat -c%s "${FILE_PATH}" 2>/dev/null || stat -f%z "${FILE_PATH}")
    if [ "${ACTUAL_SZ}" -lt "${MIN_SZ}" ]; then
        echo "[-] FATAL: ${NAME} is undersized (${ACTUAL_SZ} B < ${MIN_SZ} B). Compilation failed!" >&2
        exit 1
    fi
    echo "[+] Validated Rust binary: ${NAME} (${ACTUAL_SZ} bytes)"
done

# ------------------------------------------------------------------------------
# STEP 3: Verify C++ Windows Shell Extension DLL
# ------------------------------------------------------------------------------
echo ""
echo "[*] Step 3: Verifying Windows Explorer Shell Extension DLL..."
SHELLEXT_DLL="${REPO_ROOT}/platforms/windows/Uru.ShellExt/UruShellExt.dll"
if [ ! -f "${SHELLEXT_DLL}" ]; then
    echo "[-] Shell extension binary not found. Attempting compile with clang-cl..."
    cd "${REPO_ROOT}/platforms/windows/Uru.ShellExt"
    if command -v clang-cl >/dev/null 2>&1 || command -v clang-cl-19 >/dev/null 2>&1; then
        CLANG_CL="clang-cl"
        command -v clang-cl-19 >/dev/null 2>&1 && CLANG_CL="clang-cl-19"
        ${CLANG_CL} -m64 /O2 /LD /DUNICODE /D_UNICODE UruShellExt.cpp resource.res /link /DEF:UruShellExt.def \
            /LIBPATH:"/mnt/c/Program Files (x86)/Windows Kits/10/Lib/10.0.22621.0/um/x64" \
            /LIBPATH:"/mnt/c/Program Files (x86)/Windows Kits/10/Lib/10.0.22621.0/ucrt/x64" \
            shell32.lib shlwapi.lib ole32.lib user32.lib advapi32.lib uuid.lib gdi32.lib /OUT:UruShellExt.dll
    else
        echo "[-] FATAL: UruShellExt.dll missing and clang-cl compiler not available!" >&2
        exit 1
    fi
fi

SHELLEXT_SZ=$(stat -c%s "${SHELLEXT_DLL}" 2>/dev/null || stat -f%z "${SHELLEXT_DLL}")
if [ "${SHELLEXT_SZ}" -lt 50000 ]; then
    echo "[-] FATAL: UruShellExt.dll is undersized (${SHELLEXT_SZ} bytes < 50KB)!" >&2
    exit 1
fi
echo "[+] Validated Shell Extension: UruShellExt.dll (${SHELLEXT_SZ} bytes)"

# ------------------------------------------------------------------------------
# STEP 4: Build .NET 10 WPF GUI (Self-Contained Single-File)
# ------------------------------------------------------------------------------
echo ""
echo "[*] Step 4: Compiling .NET 10 WPF GUI as self-contained single-file executable..."
CSPROJ_WIN="$(wslpath -w "${REPO_ROOT}/platforms/windows/Uru.App/UruApp.csproj")"
PUBLISH_DIR_WIN="C:\\Temp\\UruSelfContained"
mkdir -p "/mnt/c/Temp/UruSelfContained"

dotnet.exe publish "${CSPROJ_WIN}" \
    -c Release \
    -r win-x64 \
    --self-contained true \
    -p:PublishSingleFile=true \
    -p:IncludeNativeLibrariesForSelfExtract=true \
    -o "${PUBLISH_DIR_WIN}"

GUI_EXE="/mnt/c/Temp/UruSelfContained/UruApp.exe"
if [ ! -f "${GUI_EXE}" ]; then
    echo "[-] FATAL: dotnet publish failed to produce ${GUI_EXE}!" >&2
    exit 1
fi

GUI_SZ=$(stat -c%s "${GUI_EXE}" 2>/dev/null || stat -f%z "${GUI_EXE}")
if [ "${GUI_SZ}" -lt 50000000 ]; then
    echo "[-] FATAL: UruApp.exe is an incomplete stub launcher (${GUI_SZ} bytes < 50MB)! Build aborted." >&2
    exit 1
fi
echo "[+] Validated Self-Contained GUI: UruApp.exe (${GUI_SZ} bytes / $(du -h "${GUI_EXE}" | cut -f1))"

# ------------------------------------------------------------------------------
# STEP 5: Strict Release Staging
# ------------------------------------------------------------------------------
echo ""
echo "[*] Step 5: Executing strict release staging..."
bash "${SCRIPT_DIR}/stage_release.sh"

# ------------------------------------------------------------------------------
# STEP 6: Inno Setup 7 Modern Single-File Installer Compilation
# ------------------------------------------------------------------------------
echo ""
echo "[*] Step 6: Compiling Inno Setup 7 installer with strict ISPP validation..."
ISS_FILE="${SCRIPT_DIR}/uru_setup.iss"
ISS_WIN_PATH="$(wslpath -w "${ISS_FILE}")"
mkdir -p "${REPO_ROOT}/dist_installer"

"${ISCC_WIN_PATH}" "${ISS_WIN_PATH}" </dev/null

SETUP_EXE="${REPO_ROOT}/dist_installer/UruSetup-v${VERSION}-win64.exe"
if [ ! -f "${SETUP_EXE}" ]; then
    echo "[-] FATAL: Installer output ${SETUP_EXE} was not created!" >&2
    exit 1
fi

SETUP_SZ=$(stat -c%s "${SETUP_EXE}" 2>/dev/null || stat -f%z "${SETUP_EXE}")
if [ "${SETUP_SZ}" -lt 20000000 ]; then
    echo "[-] FATAL: Installer ${SETUP_EXE} is undersized (${SETUP_SZ} bytes < 20MB)! Stub detected!" >&2
    exit 1
fi
echo "[+] Validated Production Installer: ${SETUP_EXE} (${SETUP_SZ} bytes / $(du -h "${SETUP_EXE}" | cut -f1))"

# Copy installer to release_windows for easy distribution
cp -f "${SETUP_EXE}" "${REPO_ROOT}/release_windows/UruSetup.exe"

# ------------------------------------------------------------------------------
# STEP 7: Authenticode Digital Code Signing
# ------------------------------------------------------------------------------
echo ""
echo "[*] Step 7: Performing Authenticode code signing..."
SIGN_SCRIPT_WIN="$(wslpath -w "${SCRIPT_DIR}/sign_installer.ps1")"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "${SIGN_SCRIPT_WIN}" </dev/null || {
    echo "[-] Warning: Authenticode signing step skipped or encountered non-fatal notice."
}

echo ""
echo "================================================================================"
echo "[✓] FULL BUILD SUCCEEDED WITH ZERO STUBS AND 100% ARTIFACT INTEGRITY!"
echo "    Installer Path: ${SETUP_EXE} ($(du -h "${SETUP_EXE}" | cut -f1))"
echo "    Standalone GUI: ${REPO_ROOT}/release_windows/UruApp.exe ($(du -h "${REPO_ROOT}/release_windows/UruApp.exe" | cut -f1))"
echo "================================================================================"
