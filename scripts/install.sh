#!/usr/bin/env sh
# Project Architect: Saleesh (https://github.com/saleesh4u)
# Contact: https://github.com/saleesh4u
#
# URU Universal Systems Archiver - POSIX One-Line Installer
# Supports Linux (x86_64, aarch64) and macOS (Apple Silicon, Intel)

set -e

REPO="sumatrasys/ZUR-URU"
GITHUB_URL="https://github.com/${REPO}"
BINARY_NAME="uru"

printf "\033[1;36m"
cat << "EOF"
  _   _  ____   _   _ 
 | | | ||  _ \ | | | |
 | | | || |_) || | | |
 | |_| ||  _ < | |_| |
  \___/ |_| \_\ \___/ 
 Universal aRchiving Utility - Safe-by-default, Hardware-saturating
EOF
printf "\033[0m\n"

# 1. Detect Operating System
OS="$(uname -s)"
case "${OS}" in
    Linux*)     PLATFORM="unknown-linux-musl";;
    Darwin*)    PLATFORM="apple-darwin";;
    *)
        printf "\033[1;31mError: Unsupported operating system '%s'.\033[0m\n" "${OS}"
        printf "URU supports Linux and macOS via this script. For Windows, use install.ps1.\n"
        exit 1
        ;;
esac

# 2. Detect CPU Architecture
ARCH="$(uname -m)"
case "${ARCH}" in
    x86_64|amd64)   ARCH_TARGET="x86_64";;
    aarch64|arm64)  ARCH_TARGET="aarch64";;
    *)
        printf "\033[1;31mError: Unsupported processor architecture '%s'.\033[0m\n" "${ARCH}"
        exit 1
        ;;
esac

TARGET="${ARCH_TARGET}-${PLATFORM}"
printf "==> Detected environment: \033[1;32m%s (%s)\033[0m\n" "${OS}" "${ARCH}"
printf "==> Target binary build:   \033[1;32m%s\033[0m\n" "${TARGET}"

# 3. Determine Installation Directory
if [ -z "${URU_INSTALL_DIR}" ]; then
    if [ "$(id -u)" -eq 0 ]; then
        INSTALL_DIR="/usr/local/bin"
    elif [ -w "/usr/local/bin" ]; then
        INSTALL_DIR="/usr/local/bin"
    else
        INSTALL_DIR="${HOME}/.local/bin"
        mkdir -p "${INSTALL_DIR}"
    fi
else
    INSTALL_DIR="${URU_INSTALL_DIR}"
    mkdir -p "${INSTALL_DIR}"
fi

# 4. Fetch Release Information
TAG="${URU_VERSION:-latest}"
if [ "${TAG}" = "latest" ]; then
    DOWNLOAD_URL="${GITHUB_URL}/releases/latest/download/uru-${TARGET}.tar.gz"
    CHECKSUM_URL="${GITHUB_URL}/releases/latest/download/checksums.txt"
else
    DOWNLOAD_URL="${GITHUB_URL}/releases/download/${TAG}/uru-${TARGET}.tar.gz"
    CHECKSUM_URL="${GITHUB_URL}/releases/download/${TAG}/checksums.txt"
fi

TMP_DIR="$(mktemp -d -t uru-install-XXXXXX)"
cleanup() {
    rm -rf "${TMP_DIR}"
}
trap cleanup EXIT INT TERM

ARCHIVE_FILE="${TMP_DIR}/uru.tar.gz"
printf "==> Fetching URU binary package from %s...\n" "${DOWNLOAD_URL}"

# Check for curl or wget
if command -v curl >/dev/null 2>&1; then
    HTTP_FETCH="curl -sSL --fail"
elif command -v wget >/dev/null 2>&1; then
    HTTP_FETCH="wget -qO-"
else
    printf "\033[1;31mError: Neither 'curl' nor 'wget' was found on your system.\033[0m\n"
    exit 1
fi

if ! ${HTTP_FETCH} "${DOWNLOAD_URL}" > "${ARCHIVE_FILE}" 2>/dev/null; then
    # Fallback to direct raw binary if tarball not published yet
    RAW_URL="${GITHUB_URL}/releases/latest/download/uru-${TARGET}"
    printf "==> Tarball not found, attempting direct binary fetch from %s...\n" "${RAW_URL}"
    if ! ${HTTP_FETCH} "${RAW_URL}" > "${TMP_DIR}/${BINARY_NAME}" 2>/dev/null; then
        printf "\033[1;33mNotice: Release assets not found online.\033[0m\n"
        printf "Building from source or checking local target binaries...\n"
        if command -v cargo >/dev/null 2>&1; then
            printf "==> Rust/Cargo detected. Installing via 'cargo install --locked uru-cli'...\n"
            cargo install --locked uru-cli --root "${INSTALL_DIR}/.."
            printf "\033[1;32m✔ URU successfully compiled and installed from crates.io!\033[0m\n"
            exit 0
        else
            printf "\033[1;31mError: Unable to fetch binary or compile via cargo.\033[0m\n"
            printf "Please visit %s/releases to manually download precompiled binaries.\n" "${GITHUB_URL}"
            exit 1
        fi
    fi
else
    tar -xzf "${ARCHIVE_FILE}" -C "${TMP_DIR}"
fi

# 5. Install Binary
FINAL_BIN="${INSTALL_DIR}/${BINARY_NAME}"
if [ -f "${TMP_DIR}/${BINARY_NAME}" ]; then
    cp "${TMP_DIR}/${BINARY_NAME}" "${FINAL_BIN}"
elif [ -f "${TMP_DIR}/uru-${TARGET}/${BINARY_NAME}" ]; then
    cp "${TMP_DIR}/uru-${TARGET}/${BINARY_NAME}" "${FINAL_BIN}"
fi

chmod +x "${FINAL_BIN}"
printf "==> Installed binary to: \033[1;32m%s\033[0m\n" "${FINAL_BIN}"

# 6. Initialize Zero-Residue Manifest
CONFIG_DIR="${HOME}/.config/uru"
mkdir -p "${CONFIG_DIR}"
MANIFEST_PATH="${CONFIG_DIR}/install-manifest.json"

cat << EOF > "${MANIFEST_PATH}"
{
  "version": "${TAG}",
  "install_time_secs": $(date +%s),
  "binaries": [
    "${FINAL_BIN}"
  ],
  "capability_packs": [],
  "shell_integrations": [],
  "config_files": [
    "${CONFIG_DIR}"
  ],
  "registry_keys": []
}
EOF

# 7. Advanced Configuration: Playful Easter Eggs & Terminal Novelties
ENABLE_EASTER_EGGS=1
for arg in "$@"; do
    case "${arg}" in
        --no-easter-eggs|--disable-easter-eggs)
            ENABLE_EASTER_EGGS=0
            ;;
    esac
done

if [ -t 0 ] && [ -z "${CI}" ] && [ -z "${GITHUB_ACTIONS}" ] && [ "${ENABLE_EASTER_EGGS}" -eq 1 ]; then
    printf "\n\033[1;36m[Advanced Configuration]\033[0m\n"
    printf "Enable playful Easter eggs and novelty animations? [Y/n] (Default: Y): "
    read -r ans || ans="Y"
    case "${ans}" in
        [nN]*) ENABLE_EASTER_EGGS=0 ;;
        *) ENABLE_EASTER_EGGS=1 ;;
    esac
fi

STATE_DIR="${HOME}/.uru"
mkdir -p "${STATE_DIR}"
STATE_FILE="${STATE_DIR}/state.json"
NOW=$(date +%s)
EE_BOOL="true"
if [ "${ENABLE_EASTER_EGGS}" -eq 0 ]; then
    EE_BOOL="false"
fi

if [ ! -f "${STATE_FILE}" ]; then
    cat << EOF > "${STATE_FILE}"
{
  "installed_at_unix": ${NOW},
  "matrix_unlocked": false,
  "matrix_cli_active": false,
  "is_master_edition": false,
  "master_signer": "",
  "master_pledge_time": 0,
  "easter_eggs_enabled": ${EE_BOOL}
}
EOF
elif [ "${ENABLE_EASTER_EGGS}" -eq 0 ]; then
    # Disable via CLI if binary is available, otherwise update JSON
    "${FINAL_BIN}" config --disable-easter-eggs >/dev/null 2>&1 || true
fi

# 8. PATH Check & Completion Advice
printf "\n\033[1;32m✔ URU Installation Complete!\033[0m\n"

case ":${PATH}:" in
    *:"${INSTALL_DIR}":*) ;;
    *)
        printf "\n\033[1;33mNotice: %s is not currently in your system PATH.\033[0m\n" "${INSTALL_DIR}"
        printf "Add it to your shell configuration file (~/.bashrc, ~/.zshrc, or ~/.profile):\n"
        printf "  export PATH=\"%s:\$PATH\"\n" "${INSTALL_DIR}"
        ;;
esac

printf "\nQuick Start:\n"
printf "  uru --help                     # Inspect CLI capabilities\n"
printf "  uru a backup.zur /path/to/dir  # Create hardware-saturating .zur container\n"
printf "  uru l backup.zur               # List container contents and brand identity\n"
printf "  uru x backup.zur -o /out       # Safe-by-default extraction with ratio limits\n"
printf "  uru uninstall                  # Zero-residue complete uninstallation\n\n"
