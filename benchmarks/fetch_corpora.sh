#!/usr/bin/env bash
# ==============================================================================
# Canonical Academic Corpora Fetcher & Cryptographic Verifier
# For reproducible evaluation of URU & ZUR archiving format
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET_DIR="${1:-${SCRIPT_DIR}/corpora}"
DOWNLOAD_CACHE="${SCRIPT_DIR}/downloads"
MANIFEST="${SCRIPT_DIR}/manifest.sha256"

mkdir -p "${TARGET_DIR}" "${DOWNLOAD_CACHE}"

echo "=================================================================="
echo "URU Academic Benchmarking: Canonical Corpora Fetcher"
echo "Target Extraction Directory: ${TARGET_DIR}"
echo "Download Cache:              ${DOWNLOAD_CACHE}"
echo "=================================================================="

fetch_and_verify() {
    local url="$1"
    local filename="$2"
    local target_extract="$3"
    local cached_file="${DOWNLOAD_CACHE}/${filename}"

    # Check if file exists in /tmp from previous steps to save bandwidth
    if [[ ! -f "${cached_file}" && -f "/tmp/${filename}" ]]; then
        echo "Found existing download in /tmp/${filename}, copying to cache..."
        cp "/tmp/${filename}" "${cached_file}"
    fi

    if [[ ! -f "${cached_file}" ]]; then
        echo "Downloading ${filename} from ${url}..."
        curl -fSL --retry 3 --connect-timeout 10 "${url}" -o "${cached_file}.tmp"
        mv "${cached_file}.tmp" "${cached_file}"
    else
        echo "Cached download found: ${cached_file}"
    fi

    # Verify cryptographic SHA-256 against manifest
    echo "Verifying SHA-256 digest for ${filename}..."
    local expected_hash
    expected_hash=$(grep "  ${filename}\$" "${MANIFEST}" | awk '{print $1}')
    if [[ -z "${expected_hash}" ]]; then
        echo "ERROR: ${filename} not found in ${MANIFEST}!" >&2
        exit 1
    fi

    local actual_hash
    actual_hash=$(sha256sum "${cached_file}" | awk '{print $1}')

    if [[ "${expected_hash}" != "${actual_hash}" ]]; then
        echo "FATAL: Checksum mismatch for ${filename}!" >&2
        echo "Expected: ${expected_hash}" >&2
        echo "Actual:   ${actual_hash}" >&2
        rm -f "${cached_file}"
        exit 1
    fi
    echo "Checksum VALID: ${actual_hash}"

    # Extract corpus if not already extracted
    if [[ ! -d "${target_extract}" ]]; then
        mkdir -p "${target_extract}"
        echo "Extracting ${filename} to ${target_extract}..."
        if [[ "${filename}" == *.zip ]]; then
            python3 -c "import zipfile; zipfile.ZipFile('${cached_file}').extractall('${target_extract}')"
        elif [[ "${filename}" == *.tar.gz || "${filename}" == *.tgz ]]; then
            tar -xzf "${cached_file}" -C "${target_extract}"
        fi
        echo "Extraction complete for ${filename}."
    else
        echo "Extracted directory already exists: ${target_extract}"
    fi
}

# 1. Silesia Corpus
fetch_and_verify \
    "https://sun.aei.polsl.pl/~sdeor/corpus/silesia.zip" \
    "silesia.zip" \
    "${TARGET_DIR}/silesia"

# 2. Canterbury Corpus
fetch_and_verify \
    "https://corpus.canterbury.ac.nz/resources/cantrbry.tar.gz" \
    "cantrbry.tar.gz" \
    "${TARGET_DIR}/canterbury"

# 3. Enwik8 Corpus
fetch_and_verify \
    "https://mattmahoney.net/dc/enwik8.zip" \
    "enwik8.zip" \
    "${TARGET_DIR}/enwik8"

echo "=================================================================="
echo "All canonical academic corpora successfully verified and staged!"
echo "Directories staged in ${TARGET_DIR}:"
ls -lh "${TARGET_DIR}"
echo "=================================================================="

