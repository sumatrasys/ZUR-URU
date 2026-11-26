# Project Architect: Saleesh (https://github.com/saleesh4u)
# Project Contact: Sumatra Singularity (https://github.com/sumatrasys)
# Target Repository: https://github.com/sumatrasys/ZUR-URU

"""
URU Compression & Archive Universal Python Bindings
High-throughput, memory-governed archive operations and silicon telemetry prober.
Copyright (c) 2026 Saleesh (https://github.com/saleesh4u) — Sumatra Singularity (https://github.com/sumatrasys). Licensed under Apache-2.0 (see LICENSE-APACHE & NOTICE).
"""

import ctypes
import json
import os
import sys
from ctypes import (
    POINTER,
    c_char,
    c_char_p,
    c_double,
    c_int32,
    c_size_t,
    c_uint32,
    create_string_buffer,
)
from typing import Any, Dict, List, Optional, Tuple

# Locate compiled liburu library (.so, .dylib, .dll)
def _find_liburu() -> ctypes.CDLL:
    custom_path = os.environ.get("LIBURU_PATH")
    if custom_path and os.path.exists(custom_path):
        return ctypes.CDLL(custom_path)

    pkg_dir = os.path.dirname(os.path.abspath(__file__))
    candidates = [
        os.path.join(pkg_dir, "liburu.so"),
        os.path.join(pkg_dir, "liburu.dylib"),
        os.path.join(pkg_dir, "uru.dll"),
        os.path.join(pkg_dir, "..", "..", "..", "target", "release", "liburu.so"),
        os.path.join(pkg_dir, "..", "..", "..", "target", "debug", "liburu.so"),
        os.path.join(pkg_dir, "..", "..", "target", "release", "liburu.so"),
        os.path.join(pkg_dir, "..", "..", "target", "debug", "liburu.so"),
    ]

    for candidate in candidates:
        abs_p = os.path.abspath(candidate)
        if os.path.exists(abs_p):
            return ctypes.CDLL(abs_p)

    # Fallback to system dynamic library loader
    try:
        return ctypes.CDLL("liburu.so")
    except OSError:
        pass

    raise RuntimeError(
        "Could not locate 'liburu.so'. Please compile URU with 'cargo build -p uru-ffi' "
        "or set the LIBURU_PATH environment variable."
    )

_lib = None

def _get_lib() -> ctypes.CDLL:
    global _lib
    if _lib is None:
        _lib = _find_liburu()

        # Signature definitions
        _lib.uru_version.restype = c_char_p
        _lib.uru_version.argtypes = []

        _lib.uru_probe_hardware_json.restype = c_int32
        _lib.uru_probe_hardware_json.argtypes = [c_char_p, c_size_t]

        _lib.uru_extract.restype = c_int32
        _lib.uru_extract.argtypes = [c_char_p, c_char_p, c_char_p, c_char_p, c_size_t]

        _lib.uru_create.restype = c_int32
        _lib.uru_create.argtypes = [
            c_char_p,
            POINTER(c_char_p),
            c_size_t,
            c_char_p,
            c_int32,
            c_char_p,
            c_char_p,
            c_size_t,
        ]

        _lib.uru_verify.restype = c_int32
        _lib.uru_verify.argtypes = [c_char_p, c_char_p, c_char_p, c_size_t, c_char_p, c_size_t]

        _lib.uru_entropy_analysis.restype = c_int32
        _lib.uru_entropy_analysis.argtypes = [
            c_char_p,
            POINTER(c_double),
            POINTER(c_uint32),
            c_size_t,
            c_char_p,
            c_size_t,
        ]

    return _lib


# Pre-warm dynamic library at module import time to avoid first-call latency spike.
try:
    _lib = _get_lib()
except Exception:
    # Deferred load: library might be compiled after installation or specified via LIBURU_PATH
    pass


class UruError(Exception):
    """Base exception for URU operations."""
    pass


def version() -> str:
    """Returns the URU engine version string."""
    lib = _get_lib()
    raw = lib.uru_version()
    return raw.decode("utf-8") if raw else "unknown"


def probe_hardware() -> Dict[str, Any]:
    """Probes the host silicon topology and returns detailed hardware capabilities."""
    lib = _get_lib()
    buf_size = 8192
    buf = create_string_buffer(buf_size)
    rc = lib.uru_probe_hardware_json(buf, buf_size)
    if rc != 0:
        raise UruError(f"Hardware probe failed with status code {rc}")
    return json.loads(buf.value.decode("utf-8"))


def extract(
    archive_path: str,
    output_dir: str,
    max_memory: Optional[str] = None
) -> None:
    """
    Safely extracts an archive (.zur, .tar, .tar.zst, .zip) with directory traversal protection.

    :param archive_path: Path to the archive file.
    :param output_dir: Directory where files should be extracted.
    :param max_memory: Optional memory ceiling (e.g. '512MB', '2GB').
    """
    lib = _get_lib()
    err_buf = create_string_buffer(1024)

    arc_b = archive_path.encode("utf-8")
    out_b = output_dir.encode("utf-8")
    mem_b = max_memory.encode("utf-8") if max_memory else None

    rc = lib.uru_extract(arc_b, out_b, mem_b, err_buf, len(err_buf))
    if rc != 0:
        err_msg = err_buf.value.decode("utf-8", errors="replace")
        raise UruError(f"Extraction failed (code {rc}): {err_msg}")


def create(
    archive_path: str,
    input_paths: List[str],
    codec: str = "zstd",
    level: int = 3,
    sign_key_path: Optional[str] = None
) -> None:
    """
    Creates an archive from a collection of files or directories.

    :param archive_path: Path of the archive to produce.
    :param input_paths: List of file and directory paths to package.
    :param codec: Compression codec ('zstd', 'store').
    :param level: Compression level (1-22).
    :param sign_key_path: Path to Ed25519 signing key for .zur archives.
    """
    lib = _get_lib()
    err_buf = create_string_buffer(1024)

    arc_b = archive_path.encode("utf-8")
    codec_b = codec.encode("utf-8")
    sign_b = sign_key_path.encode("utf-8") if sign_key_path else None

    c_paths = [c_char_p(p.encode("utf-8")) for p in input_paths]
    paths_array = (c_char_p * len(c_paths))(*c_paths)

    rc = lib.uru_create(
        arc_b,
        paths_array,
        len(input_paths),
        codec_b,
        level,
        sign_b,
        err_buf,
        len(err_buf),
    )
    if rc != 0:
        err_msg = err_buf.value.decode("utf-8", errors="replace")
        raise UruError(f"Archive creation failed (code {rc}): {err_msg}")


def verify(
    archive_path: str,
    pubkey_hex: Optional[str] = None
) -> str:
    """
    Verifies container structure, CRC integrity, and optional Ed25519 cryptographic signatures.

    :param archive_path: Path to the archive.
    :param pubkey_hex: Optional 64-char hex Ed25519 public key.
    :return: 64-character hexadecimal Root Hash string.
    """
    lib = _get_lib()
    err_buf = create_string_buffer(1024)
    root_buf = create_string_buffer(128)

    arc_b = archive_path.encode("utf-8")
    pk_b = pubkey_hex.encode("utf-8") if pubkey_hex else None

    rc = lib.uru_verify(arc_b, pk_b, root_buf, len(root_buf), err_buf, len(err_buf))
    if rc != 0:
        err_msg = err_buf.value.decode("utf-8", errors="replace")
        raise UruError(f"Verification failed (code {rc}): {err_msg}")

    return root_buf.value.decode("utf-8")


def entropy_analysis(
    archive_path: str,
    bucket_count: int = 20
) -> Tuple[float, List[int]]:
    """
    Performs Shannon entropy analysis on an archive.

    :param archive_path: Path to the target archive.
    :param bucket_count: Number of bucket samples for distribution profiling.
    :return: (overall_entropy_bits, list_of_bucket_percentages)
    """
    lib = _get_lib()
    err_buf = create_string_buffer(1024)
    arc_b = archive_path.encode("utf-8")

    out_ent = c_double(0.0)
    buckets_arr = (c_uint32 * bucket_count)()

    rc = lib.uru_entropy_analysis(
        arc_b,
        ctypes.byref(out_ent),
        buckets_arr,
        bucket_count,
        err_buf,
        len(err_buf),
    )
    if rc != 0:
        err_msg = err_buf.value.decode("utf-8", errors="replace")
        raise UruError(f"Entropy analysis failed (code {rc}): {err_msg}")

    return float(out_ent.value), [int(buckets_arr[i]) for i in range(bucket_count)]
