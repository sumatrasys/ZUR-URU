#!/usr/bin/env sh
# URU Official CLI Installer — Sumatra Singularity (https://uru.sumatrasys.com)
# Usage: curl -fsSL https://uru.sumatrasys.com/install.sh | sh
# Optional env: URU_PREFIX=/usr/local  (defaults to /usr/local if writable, else ~/.local)

set -eu

VERSION="v0.4.2-beta1"
REPO_BASE="https://github.com/sumatrasys/ZUR-URU/releases/download/${VERSION}"

log() {
  printf '%s\n' "$*"
}

err() {
  printf 'Error: %s\n' "$*" >&2
  exit 1
}

OS_RAW=$(uname -s)
ARCH_RAW=$(uname -m)

case "$OS_RAW" in
  Linux)  OS="linux" ;;
  Darwin) OS="macos" ;;
  *)
    err "Unsupported OS '$OS_RAW' for sh installer. Download packages at https://uru.sumatrasys.com/downloads"
    ;;
esac

case "$ARCH_RAW" in
  x86_64|amd64)  ARCH="x86_64" ;;
  arm64|aarch64) ARCH="arm64" ;;
  *)
    err "Unsupported architecture '$ARCH_RAW'. Download packages at https://uru.sumatrasys.com/downloads"
    ;;
esac

ASSET="uru-cli-${VERSION}-${OS}-${ARCH}.tar.gz"
case "${OS}-${ARCH}" in
  linux-x86_64) expected_sha256="c826363e5ee224e9d7c0bb63f093570905954a59ef3b325cb0f79c423c89ded8" ;;
  linux-arm64)  expected_sha256="62672fd669fb1ec9c2d0d23655f5fe4f23b3454f91086c456e66416d14e137fe" ;;
  macos-arm64)  expected_sha256="c2fbff146fcafa6fe4c8bd27531e6e40e2e5ecfe2b8c683f12e1151fb38b3fc9" ;;
  macos-x86_64) expected_sha256="3bbc031dcfd75c8dcf63407aa989dbf5b62276c5d767ca8112dc2dac75a33ebd" ;;
  *) err "No CLI archive mapping for ${OS}-${ARCH}." ;;
esac

if [ -n "${URU_PREFIX:-}" ]; then
  PREFIX="$URU_PREFIX"
elif [ -w "/usr/local/bin" ] || [ "$(id -u)" -eq 0 ]; then
  PREFIX="/usr/local"
else
  PREFIX="${HOME}/.local"
fi

URL="${REPO_BASE}/${ASSET}"
TMPDIR=$(mktemp -d)
trap 'rm -rf "$TMPDIR"' EXIT INT TERM

log ""
log "==> Installing URU (${VERSION}) for ${OS}/${ARCH}"
log "    Source : ${URL}"
log "    Prefix : ${PREFIX}"

ARCHIVE="${TMPDIR}/${ASSET}"
if command -v curl >/dev/null 2>&1; then
  curl -fsSL "$URL" -o "$ARCHIVE"
elif command -v wget >/dev/null 2>&1; then
  wget -qO "$ARCHIVE" "$URL"
else
  err "Neither curl nor wget was found in PATH."
fi

log "==> Verifying SHA-256 checksum..."
if command -v sha256sum >/dev/null 2>&1; then
  actual_sha256=$(sha256sum "$ARCHIVE" | awk '{print $1}')
elif command -v shasum >/dev/null 2>&1; then
  actual_sha256=$(shasum -a 256 "$ARCHIVE" | awk '{print $1}')
else
  err "Cannot verify integrity: neither sha256sum nor shasum found."
fi

if [ "$actual_sha256" != "$expected_sha256" ]; then
  err "SHA-256 mismatch! Expected ${expected_sha256}, got ${actual_sha256}"
fi
log "    SHA-256 verified: ${actual_sha256}"

log "==> Extracting archive..."
tar -xzf "$ARCHIVE" -C "$TMPDIR"
UNPACK_DIR=$(find "$TMPDIR" -mindepth 1 -maxdepth 1 -type d | head -n 1)
[ -n "$UNPACK_DIR" ] || err "Failed to locate extracted directory."

mkdir -p "${PREFIX}/bin" "${PREFIX}/lib" "${PREFIX}/include/uru" "${PREFIX}/share"
cp -f "${UNPACK_DIR}/bin/"* "${PREFIX}/bin/"
chmod 755 "${PREFIX}/bin/"*
if [ -d "${UNPACK_DIR}/lib" ]; then
  cp -f "${UNPACK_DIR}/lib/"* "${PREFIX}/lib/" 2>/dev/null || true
fi
if [ -d "${UNPACK_DIR}/include" ]; then
  cp -f "${UNPACK_DIR}/include/"* "${PREFIX}/include/uru/" 2>/dev/null || true
fi
if [ -d "${UNPACK_DIR}/share" ]; then
  cp -rf "${UNPACK_DIR}/share/"* "${PREFIX}/share/" 2>/dev/null || true
fi

log ""
log "[OK] URU ${VERSION} installed to ${PREFIX}/bin/uru"

case ":${PATH}:" in
  *":${PREFIX}/bin:"*)
    if "${PREFIX}/bin/uru" --version >/dev/null 2>&1; then
      log "     Verified: $("${PREFIX}/bin/uru" --version)"
    fi
    ;;
  *)
    log ""
    log "Add ${PREFIX}/bin to your PATH to run 'uru' from any shell:"
    log "  export PATH=\"${PREFIX}/bin:\$PATH\""
    ;;
esac
