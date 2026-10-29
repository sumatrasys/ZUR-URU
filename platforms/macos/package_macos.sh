#!/usr/bin/env bash
# ==============================================================================
# URU Archiving Suite — Professional macOS .app & .dmg Packaging Pipeline
# Supports Apple Silicon (M1/M2/M3/M4, aarch64) and Intel Silicon (x86_64)
# Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"
DIST_DIR="${ROOT_DIR}/dist"
VERSION="0.3.0"
TARGET_ARCH="${1:-arm64}" # arm64 or x86_64

echo "======================================================================"
echo " Packaging URU macOS Universal Edition v${VERSION} (${TARGET_ARCH})"
echo "======================================================================"

# Determine binary source paths
RUST_TARGET=""
if [ "${TARGET_ARCH}" = "arm64" ] || [ "${TARGET_ARCH}" = "aarch64" ]; then
    ARCH_LABEL="arm64"
    RUST_TARGET="aarch64-apple-darwin"
elif [ "${TARGET_ARCH}" = "x86_64" ] || [ "${TARGET_ARCH}" = "intel" ]; then
    ARCH_LABEL="x86_64"
    RUST_TARGET="x86_64-apple-darwin"
else
    ARCH_LABEL="${TARGET_ARCH}"
fi

APP_DIR="${SCRIPT_DIR}/Uru.app"
CONTENTS_DIR="${APP_DIR}/Contents"
MACOS_BIN_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"

mkdir -p "${MACOS_BIN_DIR}" "${RESOURCES_DIR}" "${DIST_DIR}"

# Find GUI binary
GUI_BIN=""
if [ -n "${RUST_TARGET}" ] && [ -f "${ROOT_DIR}/URU Utility/target/${RUST_TARGET}/release/uru-gui" ]; then
    GUI_BIN="${ROOT_DIR}/URU Utility/target/${RUST_TARGET}/release/uru-gui"
elif [ -f "${ROOT_DIR}/URU Utility/target/release/uru-gui" ]; then
    GUI_BIN="${ROOT_DIR}/URU Utility/target/release/uru-gui"
fi

# Find CLI binary
CLI_BIN=""
if [ -n "${RUST_TARGET}" ] && [ -f "${ROOT_DIR}/URU Utility/target/${RUST_TARGET}/release/uru" ]; then
    CLI_BIN="${ROOT_DIR}/URU Utility/target/${RUST_TARGET}/release/uru"
elif [ -f "${ROOT_DIR}/URU Utility/target/release/uru" ]; then
    CLI_BIN="${ROOT_DIR}/URU Utility/target/release/uru"
fi

if [ -n "${GUI_BIN}" ] && [ -f "${GUI_BIN}" ]; then
    echo "[✓] Installing macOS GUI executable: ${GUI_BIN}"
    cp "${GUI_BIN}" "${MACOS_BIN_DIR}/uru-gui"
    chmod +x "${MACOS_BIN_DIR}/uru-gui"
fi

if [ -n "${CLI_BIN}" ] && [ -f "${CLI_BIN}" ]; then
    echo "[✓] Installing companion CLI executable: ${CLI_BIN}"
    cp "${CLI_BIN}" "${MACOS_BIN_DIR}/uru"
    chmod +x "${MACOS_BIN_DIR}/uru"
fi

# Generate / verify App Icon
if [ ! -f "${RESOURCES_DIR}/Uru.icns" ] && [ -d "${SCRIPT_DIR}/Uru.iconset" ]; then
    if command -v iconutil >/dev/null 2>&1; then
        echo "[*] Compiling Apple ICNS via iconutil..."
        iconutil -c icns "${SCRIPT_DIR}/Uru.iconset" -o "${RESOURCES_DIR}/Uru.icns"
    fi
fi

# Ensure logo.png is in Resources
if [ -f "${ROOT_DIR}/docs/logo.png" ]; then
    cp "${ROOT_DIR}/docs/logo.png" "${RESOURCES_DIR}/uru.png"
fi

# 1. Package Portable macOS Tarball (.tar.gz)
TARBALL_NAME="uru-v${VERSION}-macos-${ARCH_LABEL}.tar.gz"
echo "[*] Creating portable macOS distribution: ${TARBALL_NAME}..."
tar -C "${SCRIPT_DIR}" -czf "${DIST_DIR}/${TARBALL_NAME}" "Uru.app"
echo "[✓] Generated: ${DIST_DIR}/${TARBALL_NAME} ($(du -h "${DIST_DIR}/${TARBALL_NAME}" | cut -f1))"

# 2. Package Apple Disk Image (.dmg) if on macOS runner
DMG_NAME="Uru-v${VERSION}-macos-${ARCH_LABEL}.dmg"
if command -v hdiutil >/dev/null 2>&1; then
    echo "[*] Building native macOS Apple Disk Image (.dmg)..."
    DMG_STAGING="$(mktemp -d /tmp/uru_dmg_staging.XXXXXX)"
    cp -R "${APP_DIR}" "${DMG_STAGING}/"
    ln -s /Applications "${DMG_STAGING}/Applications"
    
    hdiutil create \
        -volname "URU Archiving Utility" \
        -srcfolder "${DMG_STAGING}" \
        -ov \
        -format UDZO \
        "${DIST_DIR}/${DMG_NAME}"
    
    rm -rf "${DMG_STAGING}"
    echo "[✓] Generated: ${DIST_DIR}/${DMG_NAME} ($(du -h "${DIST_DIR}/${DMG_NAME}" | cut -f1))"
else
    echo "[i] hdiutil not present on current host (Linux). DMG creation is delegated to GitHub Actions Apple Silicon runner."
fi

echo "======================================================================"
echo " macOS Packaging Pipeline Completed Successfully"
echo "======================================================================"

