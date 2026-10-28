# ZUR Container Format

[![Specification](https://img.shields.io/badge/Spec-ZUR%20v0.3-blue.svg)](../docs/ZUR_CONTAINER_SPECIFICATION.md)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange.svg)]()
[![C99](https://img.shields.io/badge/C-C99%20Standard-brightgreen.svg)]()
[![License: MIT or Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](../URU%20Utility/LICENSE-MIT)

> **Next-Generation Systems Container Format**  
> Fine-grained content-defined chunking (FastCDC), stream deduplication, cryptographic Merkle tree integrity (BLAKE3), and resilient Reed-Solomon (RS16) bitrot self-healing.

---

## 🏛️ Architecture & Crates

The `ZUR Format` workspace consists of native Rust specification and encoding crates, alongside a standalone pure C99 reader library:

| Component | Language | Description |
|---|---|---|
| [`crates/zur-spec`](crates/zur-spec/) | Rust | Binary container schema, frame constants, magic headers (`ZUR\x01`), metadata structures, and compression profiles. |
| [`crates/zur-core`](crates/zur-core/) | Rust | Reference implementation of the ZUR container engine: FastCDC chunker, BLAKE3 Merkle tree builder, stream deduplication, Cauchy Reed-Solomon RS16 erasure coding, and tensor/numeric prefilters. |
| [`libzur-minimal`](libzur-minimal/) | Pure C99 | Zero-allocation, zero-heap C99 reader library (`libzur.h`, `libzur.c`) designed for embedded systems, bootloaders, and third-party integrations (includes a reference `libarchive` format adapter). |

---

## 🚀 Key Technical Highlights

* **Content-Defined Chunking (FastCDC):** Gear-based chunking with normalized cut boundaries (16 KB min, 32 KB target, 64 KB max) enabling sub-file deduplication across release versions.
* **BLAKE3 Merkle Tree Verification:** Verifies multi-gigabyte files in parallel using tree hashing; detects localized block corruption immediately upon decompression.
* **Bitrot Self-Healing (Cauchy Reed-Solomon):** Configurable parity frames (default 10%) allow bit-exact recovery from damaged physical blocks without full re-download.
* **Pure C99 Minimal Reader:** Standalone C99 reader with zero dynamic heap allocation requirements (`malloc`-free streaming verification).

---

## 📚 Specification

For the complete technical wire format specification, frame layout, and mathematical parity matrices, refer to:
* **[docs/ZUR_CONTAINER_SPECIFICATION.md](../docs/ZUR_CONTAINER_SPECIFICATION.md)**

