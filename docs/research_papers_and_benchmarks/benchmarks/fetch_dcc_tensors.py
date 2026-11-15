#!/usr/bin/env python3
"""
Academic Research: Deep Learning Neural Weight Tensor Acquisition & Verification
================================================================================
Documents the provenance, Hugging Face checkpoint revisions, layer keys,
shapes, dtypes, and SHA-256 hashes of the tensors evaluated in the IEEE DCC study.

Author: Saleesh (https://github.com/saleesh4u, ORCID: 0009-0009-5026-0306)
Project: URU Archiving Suite & ZUR Container Specification
"""

import os
import sys
import hashlib
import urllib.request
import numpy as np
from pathlib import Path

TENSORS_DIR = Path(__file__).resolve().parent / "tensors"
TENSORS_DIR.mkdir(parents=True, exist_ok=True)

# Canonical Manifest of Evaluated Tensors
TENSOR_MANIFEST = {
    "clip_q_proj.bin": {
        "model_id": "openai/clip-vit-large-patch14",
        "revision": "8d052a0f05efba036573d7236940e91e80219722",
        "tensor_key": "vision_model.encoder.layers.0.self_attn.q_proj.weight",
        "shape": [1024, 1024],
        "dtype": "float32 (FP32)",
        "elements": 1048576,
        "bytes": 4194304,
        "license": "MIT",
        "sha256": "381424e7153052efd7959c4666dac3658a8101b857daa6389c03b2c73b1aa538",
    },
    "mistral_k_proj.bin": {
        "model_id": "mistralai/Mistral-7B-v0.1",
        "revision": "26b63de22e4a7d61805da401a78e3f43e30e2ff4",
        "tensor_key": "model.layers.0.self_attn.k_proj.weight",
        "shape": [1024, 4096],
        "dtype": "bfloat16 (BF16)",
        "elements": 4194304,
        "bytes": 8388608,
        "license": "Apache-2.0",
        "sha256": "7d7310d2c78ebcd54ea745915d5300df1870defb0593125ebcf224fe93a9dfed",
    },
    "mistral_q_proj_32mb.bin": {
        "model_id": "mistralai/Mistral-7B-v0.1",
        "revision": "26b63de22e4a7d61805da401a78e3f43e30e2ff4",
        "tensor_key": "model.layers.0.self_attn.q_proj.weight",
        "shape": [4096, 4096],
        "dtype": "bfloat16 (BF16)",
        "elements": 16777216,
        "bytes": 33554432,
        "license": "Apache-2.0",
        "sha256": "5e3fe70e1ca907931aa7bd2d876143835e3188635e093fbb6c316a4e97c1eba9",
    },
    "whisper_q_proj.bin": {
        "model_id": "openai/whisper-large-v3",
        "revision": "af6725227d32c525f2066d5b008d386aa0cb59f8",
        "tensor_key": "model.encoder.layers.0.self_attn.q_proj.weight",
        "shape": [1280, 1280],
        "dtype": "float16 (FP16)",
        "elements": 1638400,
        "bytes": 3276800,
        "license": "MIT",
        "sha256": "7f329a0641f78e10dd18184279c5c8f0839e310bdd7630794e05af7ec344bc80",
    },
    "synthetic_gaussian_bf16.bin": {
        "model_id": "Synthetic Baseline",
        "revision": "i.i.d. Normal Distribution N(0, 0.08^2)",
        "tensor_key": "gaussian_iid_32768_bf16",
        "shape": [32768],
        "dtype": "bfloat16 (BF16)",
        "elements": 32768,
        "bytes": 65536,
        "license": "Public Domain / CC0",
        "sha256": "8440bc013ca223f5b0e259b3e4e7488dbac904828fdce56e2f6ef6bd15611baa",
    },
}


def try_extract_from_safetensors(meta: dict, dest: Path) -> bool:
    """Attempts to download SafeTensors checkpoint from Hugging Face and extract the target tensor key."""
    repo = meta.get("model_id")
    rev = meta.get("revision")
    key = meta.get("tensor_key")
    if not repo or not key or repo.startswith("Synthetic"):
        return False

    safetensors_file = meta.get("safetensors_file", "model.safetensors")
    url = f"https://huggingface.co/{repo}/resolve/{rev}/{safetensors_file}"
    print(f"[*] Attempting SafeTensors acquisition from Hugging Face: {url}...")
    try:
        import tempfile
        try:
            from safetensors import safe_open
        except ImportError:
            print("    Notice: python package 'safetensors' not installed. Install via: pip install safetensors")
            return False

        with tempfile.NamedTemporaryFile(suffix=".safetensors", delete=True) as tmp:
            req = urllib.request.Request(url, headers={"User-Agent": "URU-Research-Provenance/1.2"})
            with urllib.request.urlopen(req, timeout=60) as resp:
                tmp.write(resp.read())
            tmp.flush()

            with safe_open(tmp.name, framework="np") as f:
                if key in f.keys():
                    tensor_np = f.get_tensor(key)
                    raw_bytes = tensor_np.tobytes()
                    if len(raw_bytes) == meta["bytes"]:
                        dest.write_bytes(raw_bytes)
                        print(f"[✔] Successfully extracted tensor '{key}' to {dest.name} ({len(raw_bytes)} B)")
                        return True
                    else:
                        print(f"    Notice: Extracted tensor byte length ({len(raw_bytes)}) != expected ({meta['bytes']})")
                else:
                    print(f"    Notice: Tensor key '{key}' not found in SafeTensors checkpoint.")
    except Exception as e:
        print(f"    Notice: SafeTensors acquisition failed ({e})")
    return False


def try_download_tensor(meta: dict, dest: Path) -> bool:
    """Attempts to acquire missing tensor binary from verified release assets or Hugging Face SafeTensors."""
    filename = dest.name
    # Verified direct release asset URLs
    urls = [
        f"https://github.com/sumatrasys/ZUR-URU/releases/download/v1.1-research/{filename}",
        f"https://github.com/sumatrasys/ZUR-URU/releases/download/v1.2-research/{filename}",
    ]
    for url in urls:
        print(f"[*] Attempting online acquisition from verified release: {url}...")
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "URU-Research-Provenance/1.2"})
            with urllib.request.urlopen(req, timeout=25) as resp:
                data = resp.read()
                if len(data) == meta["bytes"]:
                    dest.write_bytes(data)
                    print(f"[✔] Successfully downloaded: {filename} ({len(data)} B)")
                    return True
        except Exception as e:
            print(f"    Notice: Could not acquire from {url} ({e})")

    # Fallback to SafeTensors extraction from Hugging Face
    return try_extract_from_safetensors(meta, dest)


def verify_or_generate():
    print("=" * 78)
    print("      DCC 2028: Neural Weight Tensor Provenance & Integrity Auditor     ")
    print("=" * 78)

    all_valid = True
    for filename, meta in TENSOR_MANIFEST.items():
        file_path = TENSORS_DIR / filename

        # Generate synthetic tensor if missing
        if not file_path.exists() and filename == "synthetic_gaussian_bf16.bin":
            print(f"[*] Generating synthetic Gaussian baseline: {file_path.name}...")
            rng = np.random.default_rng(42)
            f32_vals = rng.normal(loc=0.0, scale=0.08, size=32768).astype(np.float32)
            # Convert float32 to bfloat16 by bit-shifting top 16 bits
            u32_bits = f32_vals.view(np.uint32)
            bf16_bits = (u32_bits >> 16).astype(np.uint16)
            file_path.write_bytes(bf16_bits.tobytes())

        if not file_path.exists():
            print(f"[-] Missing local binary: {filename}. Attempting acquisition...")
            acquired = try_download_tensor(meta, file_path)
            if not acquired:
                print(f"[-] FAILED to acquire: {filename}")
                print(f"    Source: {meta['model_id']} (rev: {meta['revision'][:8]}...)")
                print(f"    Key:    {meta['tensor_key']}")
                all_valid = False
                continue

        raw_bytes = file_path.read_bytes()
        sha = hashlib.sha256(raw_bytes).hexdigest()
        size_match = len(raw_bytes) == meta["bytes"]
        hash_match = sha.lower() == meta["sha256"].lower()

        if size_match and hash_match:
            print(f"[✔] VALID: {filename:<28} | {meta['dtype']:<14} | {len(raw_bytes):>10} B | SHA: {sha[:16]}...")
        else:
            print(f"[✘] CORRUPT: {filename:<26} | Size match: {size_match} | Hash match: {hash_match}")
            all_valid = False

    print("=" * 78)
    if all_valid:
        print("✔ ALL 5 NEURAL WEIGHT TENSORS VERIFIED WITH 100% BIT-EXACT CRYPTOGRAPHIC FIDELITY.")
    else:
        print("✘ One or more required tensors are missing or corrupted.")
        sys.exit(1)


if __name__ == "__main__":
    verify_or_generate()
