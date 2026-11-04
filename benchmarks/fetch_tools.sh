#!/usr/bin/env bash
# ==============================================================================
# Helper to download official standalone 7-Zip and RAR Linux x86_64 binaries
# For complete academic baseline comparison in URU reproducibility suite
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${SCRIPT_DIR}/bin"
mkdir -p "${BIN_DIR}"

echo "Fetching official 7-Zip (7zz) and RAR (rar) standalone binaries..."

# 1. Official 7-Zip (7zz standalone)
if [[ ! -x "${BIN_DIR}/7zz" ]]; then
    echo "Downloading 7-Zip (x64 Linux)..."
    TMP_7Z=$(mktemp -d)
    curl -sL "https://www.7-zip.org/a/7z2301-linux-x64.tar.xz" -o "${TMP_7Z}/7z.tar.xz"
    tar -xf "${TMP_7Z}/7z.tar.xz" -C "${TMP_7Z}" 7zz
    mv "${TMP_7Z}/7zz" "${BIN_DIR}/7zz"
    chmod +x "${BIN_DIR}/7zz"
    rm -rf "${TMP_7Z}"
    echo "✔ 7-Zip installed: $("${BIN_DIR}/7zz" -version | head -n 2 | tr '\n' ' ')"
else
    echo "✔ 7-Zip already present in ${BIN_DIR}/7zz"
fi

# 2. Official RAR (RAR 7.01 x64 Linux)
if [[ ! -x "${BIN_DIR}/rar" ]]; then
    echo "Downloading RAR (x64 Linux)..."
    TMP_RAR=$(mktemp -d)
    curl -sL "https://www.rarlab.com/rar/rarlinux-x64-701.tar.gz" -o "${TMP_RAR}/rar.tar.gz"
    tar -xzf "${TMP_RAR}/rar.tar.gz" -C "${TMP_RAR}" rar/rar rar/unrar
    mv "${TMP_RAR}/rar/rar" "${BIN_DIR}/rar"
    mv "${TMP_RAR}/rar/unrar" "${BIN_DIR}/unrar"
    chmod +x "${BIN_DIR}/rar" "${BIN_DIR}/unrar"
    rm -rf "${TMP_RAR}"
    echo "✔ RAR installed: $("${BIN_DIR}/rar" -? | head -n 2 | tr '\n' ' ')"
else
    echo "✔ RAR already present in ${BIN_DIR}/rar"
fi

echo "=================================================================="
echo "Baseline Archival Tools Successfully Staged in ${BIN_DIR}:"
ls -la "${BIN_DIR}"
echo "=================================================================="

