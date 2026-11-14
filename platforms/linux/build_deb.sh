#!/usr/bin/env bash
# ==============================================================================
# URU Archiving Suite - Linux Debian Package (.deb) & Distribution Builder
# Project Architect: Saleesh (https://github.com/saleesh4u)
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
DEB_ROOT="${SCRIPT_DIR}/debian"
DIST_DIR="${REPO_ROOT}/dist"
VERSION="0.4.5beta"

echo "======================================================================"
echo "    URU Archiving Suite — Debian Linux Package (.deb) Builder        "
echo "======================================================================"
echo "[*] Repository Root: ${REPO_ROOT}"
echo "[*] Output Directory: ${DIST_DIR}"

mkdir -p "${DIST_DIR}"

# 1. Compile Native Rust Release Binaries
echo "[*] 1/7: Compiling native Rust release binaries (uru, liburu.so, uru-sfx)..."
cd "${REPO_ROOT}/URU Utility"
CARGO_INCREMENTAL=0 cargo build --release -p uru-cli -p uru-ffi -p uru-sfx

# 2. Compile C99 Minimal Reader Libraries
echo "[*] 2/7: Compiling C99 libzur-minimal (libzur.so, libzur.a)..."
cd "${REPO_ROOT}/ZUR Format/libzur-minimal"
make clean && make
gcc -Wall -Wextra -pedantic -std=c99 -O2 -fPIC -shared -Iinclude \
    src/libzur.c src/archive_read_support_format_zur.c -o libzur.so

# 3. Stage Binaries and Libraries into Debian Tree
echo "[*] 3/7: Staging binaries, shared libraries, and headers..."
mkdir -p "${DEB_ROOT}/usr/bin" \
         "${DEB_ROOT}/usr/lib/x86_64-linux-gnu" \
         "${DEB_ROOT}/usr/include/uru" \
         "${DEB_ROOT}/usr/share/man/man1" \
         "${DEB_ROOT}/usr/share/doc/uru"

# Binaries
cp -f "${REPO_ROOT}/URU Utility/target/release/uru" "${DEB_ROOT}/usr/bin/uru"
cp -f "${REPO_ROOT}/URU Utility/target/release/uru-sfx" "${DEB_ROOT}/usr/bin/uru-sfx"
chmod 755 "${DEB_ROOT}/usr/bin/uru" "${DEB_ROOT}/usr/bin/uru-sfx"
if [ -f "${REPO_ROOT}/URU Utility/target/release/uru-gui" ]; then
    cp -f "${REPO_ROOT}/URU Utility/target/release/uru-gui" "${DEB_ROOT}/usr/bin/uru-gui"
    chmod 755 "${DEB_ROOT}/usr/bin/uru-gui"
    strip --strip-unneeded "${DEB_ROOT}/usr/bin/uru-gui" 2>/dev/null || true
fi

# Strip binaries to optimize size
strip --strip-unneeded "${DEB_ROOT}/usr/bin/uru" 2>/dev/null || true
strip --strip-unneeded "${DEB_ROOT}/usr/bin/uru-sfx" 2>/dev/null || true

# Shared and Static Libraries
cp -f "${REPO_ROOT}/URU Utility/target/release/liburu.so" "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/liburu.so"
cp -f "${REPO_ROOT}/ZUR Format/libzur-minimal/libzur.so" "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/libzur.so"
cp -f "${REPO_ROOT}/ZUR Format/libzur-minimal/libzur.a" "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/libzur.a"
chmod 755 "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/liburu.so" "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/libzur.so"
chmod 644 "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/libzur.a"

# C-API Headers
cp -f "${REPO_ROOT}/URU Utility/crates/uru-ffi/include/uru.h" "${DEB_ROOT}/usr/include/uru/uru.h"
cp -f "${REPO_ROOT}/ZUR Format/libzur-minimal/include/libzur.h" "${DEB_ROOT}/usr/include/uru/libzur.h"
chmod 644 "${DEB_ROOT}/usr/include/uru/"*.h

# 4. Generate Man Page Archive
echo "[*] 4/7: Compressing UNIX manual page (uru.1.gz)..."
gzip -9 -n -c "${DEB_ROOT}/usr/share/man/man1/uru.1" > "${DEB_ROOT}/usr/share/man/man1/uru.1.gz"

# 5. Render Multi-Resolution Freedesktop App and Mime Icons
echo "[*] 5/7: Generating Freedesktop standard icon caches..."
SRC_LOGO="${REPO_ROOT}/platforms/windows/Uru.App/logo.png"
for RES in 16x16 32x32 48x48 64x64 128x128 256x256; do
    mkdir -p "${DEB_ROOT}/usr/share/icons/hicolor/${RES}/apps"
    mkdir -p "${DEB_ROOT}/usr/share/icons/hicolor/${RES}/mimetypes"
    convert "${SRC_LOGO}" -resize "${RES}" "${DEB_ROOT}/usr/share/icons/hicolor/${RES}/apps/uru.png"
    convert "${SRC_LOGO}" -resize "${RES}" "${DEB_ROOT}/usr/share/icons/hicolor/${RES}/mimetypes/application-x-zur.png"
    convert "${SRC_LOGO}" -resize "${RES}" "${DEB_ROOT}/usr/share/icons/hicolor/${RES}/mimetypes/application-x-urpatch.png"
done

# 6. Documentation and Metadata
echo "[*] 6/7: Staging documentation, changelog, and license..."
cp -f "${REPO_ROOT}/README.md" "${DEB_ROOT}/usr/share/doc/uru/README"
cp -f "${REPO_ROOT}/CHANGELOG.md" "${DEB_ROOT}/usr/share/doc/uru/changelog"
gzip -9 -n -f "${DEB_ROOT}/usr/share/doc/uru/changelog"

cat << 'EOF' > "${DEB_ROOT}/usr/share/doc/uru/copyright"
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: uru
Upstream-Contact: Sumatra Singularity <https://github.com/sumatrasys>
Source: https://github.com/sumatrasys/ZUR-URU

Files: *
Copyright: 2026 Saleesh (https://github.com/saleesh4u) and Sumatra Singularity (https://github.com/sumatrasys)
License: MIT or Apache-2.0

License: MIT
 Permission is hereby granted, free of charge, to any person obtaining a copy
 of this software and associated documentation files (the "Software"), to deal
 in the Software without restriction, including without limitation the rights
 to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 copies of the Software, and to permit persons to whom the Software is
 furnished to do so, subject to the following conditions:
 .
 The above copyright notice and this permission notice shall be included in all
 copies or substantial portions of the Software.

License: Apache-2.0
 Licensed under the Apache License, Version 2.0.
EOF
chmod 644 "${DEB_ROOT}/usr/share/doc/uru/copyright"

# Calculate Installed-Size dynamically (in KB)
INSTALLED_SIZE=$(du -sk "${DEB_ROOT}" | cut -f1)
sed -i "s/^Installed-Size:.*/Installed-Size: ${INSTALLED_SIZE}/" "${DEB_ROOT}/DEBIAN/control"

# Set root permissions for packaging
chmod 755 "${DEB_ROOT}/DEBIAN/postinst" "${DEB_ROOT}/DEBIAN/postrm"
chmod 644 "${DEB_ROOT}/DEBIAN/control"

# Generate md5sums for package integrity
cd "${DEB_ROOT}"
find usr etc -type f ! -path 'DEBIAN/*' -exec md5sum {} + > "${DEB_ROOT}/DEBIAN/md5sums"
chmod 644 "${DEB_ROOT}/DEBIAN/md5sums"

# 7. Build Debian Binary Package with dpkg-deb
echo "[*] 7/7: Packaging Debian binary archive with dpkg-deb..."
DEB_PACKAGE="${DIST_DIR}/uru_${VERSION}_amd64.deb"
dpkg-deb --root-owner-group --build "${DEB_ROOT}" "${DEB_PACKAGE}"

echo "[✓] Debian package built: ${DEB_PACKAGE} ($(du -h "${DEB_PACKAGE}" | cut -f1))"

# 8. Also build Standalone Portable Linux Tarball (.tar.gz)
echo "[*] Packaging portable release tarball (uru-v${VERSION}-linux-x86_64.tar.gz)..."
TAR_STAGING="${DIST_DIR}/uru-v${VERSION}-linux-x86_64"
rm -rf "${TAR_STAGING}"
mkdir -p "${TAR_STAGING}/bin" \
         "${TAR_STAGING}/lib" \
         "${TAR_STAGING}/include" \
         "${TAR_STAGING}/doc" \
         "${TAR_STAGING}/etc" \
         "${TAR_STAGING}/completions"

cp -f "${DEB_ROOT}/usr/bin/"* "${TAR_STAGING}/bin/"
cp -f "${DEB_ROOT}/usr/lib/x86_64-linux-gnu/"* "${TAR_STAGING}/lib/"
cp -f "${DEB_ROOT}/usr/include/uru/"* "${TAR_STAGING}/include/"
cp -rf "${DEB_ROOT}/usr/share" "${TAR_STAGING}/"
cp -rf "${DEB_ROOT}/etc/uru/"* "${TAR_STAGING}/etc/"
cp -f "${DEB_ROOT}/usr/share/bash-completion/completions/uru" "${TAR_STAGING}/completions/uru.bash"
cp -f "${DEB_ROOT}/usr/share/zsh/site-functions/_uru" "${TAR_STAGING}/completions/_uru.zsh"
cp -f "${DEB_ROOT}/usr/share/fish/vendor_completions.d/uru.fish" "${TAR_STAGING}/completions/uru.fish"

# Create standalone installer script for tarball
cat << 'EOF' > "${TAR_STAGING}/install.sh"
#!/usr/bin/env bash
# URU Archiving Suite - Standalone Linux Installer
set -euo pipefail

PREFIX="${1:-/usr/local}"
echo "[*] Installing URU into ${PREFIX}..."

mkdir -p "${PREFIX}/bin" "${PREFIX}/lib" "${PREFIX}/include/uru" "${PREFIX}/etc/uru" "${PREFIX}/share"
install -m 755 bin/* "${PREFIX}/bin/"
install -m 755 lib/*.so "${PREFIX}/lib/" 2>/dev/null || true
install -m 644 lib/*.a "${PREFIX}/lib/" 2>/dev/null || true
install -m 644 include/* "${PREFIX}/include/uru/"
install -m 644 etc/* "${PREFIX}/etc/uru/"

# Install desktop entry, MIME types, right-click file manager extensions, and icons
if [ -d "share" ]; then
    cp -rf share/* "${PREFIX}/share/"
fi

# Install completions if available
if [ -d "/etc/bash_completion.d" ]; then
    install -m 644 completions/uru.bash /etc/bash_completion.d/uru 2>/dev/null || true
fi

# Update system desktop & MIME databases
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${PREFIX}/share/applications" 2>/dev/null || true
command -v update-mime-database >/dev/null 2>&1 && update-mime-database "${PREFIX}/share/mime" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -q "${PREFIX}/share/icons/hicolor" 2>/dev/null || true

ldconfig 2>/dev/null || true
echo "[✓] URU successfully installed! Type 'uru --help' or open URU from your application launcher."
EOF
chmod 755 "${TAR_STAGING}/install.sh"

cat << 'EOF' > "${TAR_STAGING}/uninstall.sh"
#!/usr/bin/env bash
# URU Archiving Suite - Standalone Linux Uninstaller
set -euo pipefail

PREFIX="${1:-/usr/local}"
echo "[*] Removing URU from ${PREFIX}..."

rm -f "${PREFIX}/bin/uru" "${PREFIX}/bin/uru-sfx" "${PREFIX}/bin/uru-gui"
rm -f "${PREFIX}/lib/liburu.so" "${PREFIX}/lib/libzur.so" "${PREFIX}/lib/libzur.a"
rm -rf "${PREFIX}/include/uru"
rm -rf "${PREFIX}/etc/uru"
rm -f "${PREFIX}/share/applications/uru.desktop"
rm -f "${PREFIX}/share/mime/packages/application-x-zur.xml"
rm -f "${PREFIX}/share/kio/servicemenus/uru.desktop"
rm -f "${PREFIX}/share/nautilus-python/extensions/uru_nautilus.py"
rm -f /etc/bash_completion.d/uru 2>/dev/null || true

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${PREFIX}/share/applications" 2>/dev/null || true
command -v update-mime-database >/dev/null 2>&1 && update-mime-database "${PREFIX}/share/mime" 2>/dev/null || true

ldconfig 2>/dev/null || true
echo "[✓] URU successfully uninstalled."
EOF
chmod 755 "${TAR_STAGING}/uninstall.sh"

TARBALL="${DIST_DIR}/uru-v${VERSION}-linux-x86_64.tar.gz"
tar -czf "${TARBALL}" -C "${DIST_DIR}" "uru-v${VERSION}-linux-x86_64"
rm -rf "${TAR_STAGING}"

echo "[✓] Portable tarball built: ${TARBALL} ($(du -h "${TARBALL}" | cut -f1))"

echo "======================================================================"
echo "[✓] ALL LINUX ARTIFACTS SUCCESSFULLY PRODUCED IN: ${DIST_DIR}"
ls -lh "${DIST_DIR}"
echo "======================================================================"
