#!/usr/bin/env bash
# ==============================================================================
# URU Archiving Suite - Automated Inno Setup 7 Compiler Script (WSL/Linux)
# Project Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../../.." && pwd)"

ISCC_WIN_PATH="/mnt/c/Program Files/Inno Setup 7/ISCC.exe"
if [ ! -f "${ISCC_WIN_PATH}" ]; then
    ISCC_WIN_PATH="/mnt/c/Program Files (x86)/Inno Setup 7/ISCC.exe"
fi

if [ ! -f "${ISCC_WIN_PATH}" ]; then
    echo "[-] Error: Inno Setup 7 compiler (ISCC.exe) not found at expected path."
    echo "    Expected: C:\Program Files\Inno Setup 7\ISCC.exe"
    exit 1
fi

echo "[*] Found Inno Setup 7: ${ISCC_WIN_PATH}"
ISS_FILE="${SCRIPT_DIR}/uru_setup.iss"
ISS_WIN_PATH="$(wslpath -w "${ISS_FILE}")"

mkdir -p "${REPO_ROOT}/dist_installer"

bash "${SCRIPT_DIR}/stage_release.sh"

echo "[*] Compiling URU Single-File Installer..."
"${ISCC_WIN_PATH}" "${ISS_WIN_PATH}" </dev/null

SETUP_EXE="${REPO_ROOT}/dist_installer/UruSetup-v0.4.0-beta.1-win64.exe"
if [ -f "${SETUP_EXE}" ]; then
    cp -f "${SETUP_EXE}" "${REPO_ROOT}/release_windows/UruSetup.exe"
    echo "[+] Installer built successfully!"
    echo "    1. ${SETUP_EXE}"
    echo "    2. ${REPO_ROOT}/release_windows/UruSetup.exe"

    # Automated Digital Code Signing Step
    SIGN_SCRIPT_WIN="$(wslpath -w "${SCRIPT_DIR}/sign_installer.ps1")"
    echo "[*] Triggering automated Authenticode code signing..."
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "${SIGN_SCRIPT_WIN}" </dev/null || true
else
    echo "[-] Build completed, but output file was not found."
    exit 1
fi
