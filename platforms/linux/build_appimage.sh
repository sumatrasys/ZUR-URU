#!/usr/bin/env bash
# ==============================================================================
# URU Archiving Suite - Standalone Linux AppImage Builder
# Project Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
DEB_ROOT="${SCRIPT_DIR}/debian"
DIST_DIR="${REPO_ROOT}/dist"
APPDIR="${REPO_ROOT}/platforms/linux/Uru.AppDir"
VERSION="0.1.5-alpha1"

echo "======================================================================"
echo "    URU Archiving Suite — Standalone Linux AppImage Builder           "
echo "======================================================================"
echo "[*] Repository Root: ${REPO_ROOT}"
echo "[*] AppDir Staging:  ${APPDIR}"
echo "[*] Output Dest:     ${DIST_DIR}"

rm -rf "${APPDIR}"
mkdir -p "${APPDIR}/usr/bin" \
         "${APPDIR}/usr/lib" \
         "${APPDIR}/usr/include/uru" \
         "${APPDIR}/usr/share"

# 1. Copy Binaries
echo "[*] 1/5: Staging release binaries..."
cp -f "${DEB_ROOT}/usr/bin/uru" "${APPDIR}/usr/bin/uru"
cp -f "${DEB_ROOT}/usr/bin/uru-sfx" "${APPDIR}/usr/bin/uru-sfx"
cp -f "${DEB_ROOT}/usr/bin/uru-gui" "${APPDIR}/usr/bin/uru-gui"
chmod 755 "${APPDIR}/usr/bin/"*

# 2. Copy Shared Libraries & C-API Headers
echo "[*] 2/5: Staging shared libraries and C-API headers..."
cp -f "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/"* "${APPDIR}/usr/lib/"
chmod 755 "${APPDIR}/usr/lib/"*.so* 2>/dev/null || true
cp -f "${DEB_ROOT}/usr/include/uru/"* "${APPDIR}/usr/include/uru/"

# 3. Copy Freedesktop Assets (Desktop file, Icons, MIME definitions)
echo "[*] 3/5: Staging icons, desktop metadata, and MIME types..."
cp -rf "${DEB_ROOT}/usr/share/"* "${APPDIR}/usr/share/"

# AppDir root files
cp -f "${DEB_ROOT}/usr/share/applications/uru.desktop" "${APPDIR}/uru.desktop"
cp -f "${DEB_ROOT}/usr/share/icons/hicolor/256x256/apps/uru.png" "${APPDIR}/uru.png"
ln -sf uru.png "${APPDIR}/.DirIcon"

# 4. Create Universal AppRun script
echo "[*] 4/5: Generating universal AppRun launcher..."
cat << 'EOF' > "${APPDIR}/AppRun"
#!/usr/bin/env bash
set -e

HERE="$(dirname "$(readlink -f "${0}")")"
export PATH="${HERE}/usr/bin:${PATH}"
export LD_LIBRARY_PATH="${HERE}/usr/lib:${LD_LIBRARY_PATH:-}"
export XDG_DATA_DIRS="${HERE}/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"

# Detect if invoked as CLI or GUI
ARG1="${1:-}"
case "$ARG1" in
    x|extract|a|add|c|create|l|list|t|test|audit|salvage|mount|diff|seal|verify|bench|entropy|donate|--help|-h|--version|-V)
        exec "${HERE}/usr/bin/uru" "$@"
        ;;
    *)
        exec "${HERE}/usr/bin/uru-gui" "$@"
        ;;
esac
EOF
chmod 755 "${APPDIR}/AppRun"

# 5. Build AppImage using appimagetool
echo "[*] 5/5: Packaging AppImage with appimagetool..."
APPIMAGE_TOOL="$HOME/.local/bin/squashfs-root/AppRun"
if [ ! -f "${APPIMAGE_TOOL}" ]; then
    echo "[-] Error: appimagetool not found at ${APPIMAGE_TOOL}"
    exit 1
fi

export ARCH=x86_64
TARGET_APPIMAGE="${DIST_DIR}/Uru-v${VERSION}-x86_64.AppImage"
rm -f "${TARGET_APPIMAGE}"

"${APPIMAGE_TOOL}" "${APPDIR}" "${TARGET_APPIMAGE}"

chmod +x "${TARGET_APPIMAGE}"
echo "======================================================================"
echo "[✓] AppImage successfully built: ${TARGET_APPIMAGE}"
ls -lh "${TARGET_APPIMAGE}"
echo "======================================================================"

