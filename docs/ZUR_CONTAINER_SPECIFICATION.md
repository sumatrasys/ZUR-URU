# ZUR Container Format Specification (Draft 4 / Wire v0.3)

> **Document Version:** `0.4.2-beta1`  
> **Specification Draft:** `Draft 4 (Wire Format v0.3)`  
> **Status:** Open Format Specification — Draft Track / Active Evaluation  
> **Notice:** Container specifications prior to v1.0.0 are in active draft status. Backward compatibility between pre-1.0 draft formats is not guaranteed.  
> **Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
> **Project Contact:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
> **Reference Implementations:** Rust (`ZUR Format/crates/zur-core`), C99 (`ZUR Format/libzur-minimal`)  
> **License:** Apache-2.0 (with §3 Patent Grant & NOTICE Attribution; see `LICENSE-APACHE` & `TRADEMARKS.md`)  
> **Repository Root:** `/home/saleeshwsl2/VirtualSSD/Projects/PC/URU`

---

## 📌 Executive Summary

The **ZUR Archival Container (`.zur`)** is a high-throughput, fault-tolerant, content-addressed storage format engineered to replace legacy container formats (Tar, Zip, 7z, RAR) for modern cloud, edge, and high-performance computing workloads.

Key architectural pillars:
1. **Content-Defined Chunking (FastCDC):** Sub-file level deduplication across files and incremental archives.
2. **Deterministic Cryptographic Verification:** End-to-end BLAKE3 Merkle integrity tree and SIMD multi-hash validation.
3. **Hardware Bitrot Self-Healing:** Integrated Cauchy Reed-Solomon Erasure Coding ($GF(2^8)$) for in-place recovery of degraded sectors.
4. **Zero-Allocation C99 Streaming Reader (`libzur-minimal`):** Standalone zero-heap runtime designed for embedded systems, microcontrollers, and `libarchive` / `bsdtar` integration.
5. **Open Substrate & Dynamic Branding (`APP_IDENTITY`):** First-class support for custom domain containers (game archives, genomic datasets, CAD models) with dedicated MIME types and schemas.

### 1.1 Comparative Analysis Against Legacy Formats
Legacy archive formats—**ZIP** (1989), **TAR** (1979), and **7z** (1999)—were engineered when disk blocks, sequential tapes, and dial-up transfers dictated systems design:
* **The Central Directory Trap:** ZIP stores its directory at the end of the file, making interrupted streaming writes impossible to recover. Solid 7z archives concatenate all files into a single continuous stream, which destroys random access and makes streaming or virtual mounting unviable.
* **Unauthenticated Vulnerabilities:** Legacy archives lack cryptographic envelope authentication. Plaintext headers leak file hierarchies and sizes, and data integrity relies on CRC32, which is trivially forgeable and vulnerable to bit-flipping attacks.
* **Cascading Corruption:** In solid TAR and 7z archives, a single bit flip or corrupt sector renders the entire subsequent payload permanently unrecoverable.
* **Cloud & Distributed Inefficiency:** Modern infrastructure requires streaming gigabyte-scale datasets and container images directly from HTTP object stores (S3, Cloudflare R2, GitHub Releases). Legacy archives force developers to download hundreds of gigabytes just to read a 4 KB file or inspect a single model weight.

### 1.2 The `.zur` Value Proposition
The **`.zur`** container bridges high-density compression with cloud-native random access, mathematical resilience, and zero-trust security:
1. **Stream-Writeable & Range-Readable:** Single-pass streaming writers never need to seek backwards. Cloud clients can mount and query remote multi-terabyte archives using two HTTP range requests (footer, then index pages).
2. **Decoupled Chunking & Compression:** Decouples the **deduplication unit** (FastCDC variable chunks, 16–64 KiB) from the **compression unit** (macro-blocks, default 4 MiB) to achieve maximal dictionary match rates without sacrificing random access.
3. **Deterministic Verification:** Frame transport integrity is verified via Castagnoli CRC32-C in the outer header (`FrameOuterHeader`), while individual chunk and macro-block cryptographic integrity is authenticated via 256-bit BLAKE3 digests indexed in the `PAGE_TABLE` (Frame Type `0x06`) and anchored by the Merkle root in the tail footer (`ZurFooter`).
4. **Systematic Forward Error Correction:** Cauchy Reed-Solomon parity shards allow exact recovery of missing or bitrot-damaged chunks directly in place.

---

## 📐 Binary Wire Format & Layout Topography

A valid ZUR archive consists of a 64-byte Master Header, a sequential stream of framed payloads, and a 128-byte Tail Footer pinned to the end of the file:

```
+-------------------------------------------------------------------------+
|                  64-Byte Master Header (Offset 0x00)                    |
| Magic: \x89ZUR\r\n\x1a\n | Version | UUID | Feature Flags | CRC32       |
+-------------------------------------------------------------------------+
|                              FRAME 0                                    |
| [24B Outer Header (ZRF1)] + [16B Inner Header] + [Payload: APP_IDENTITY]|
+-------------------------------------------------------------------------+
|                              FRAME 1                                    |
| [24B Outer Header (ZRF1)] + [16B Inner Header] + [Payload: DATA BLOCK]  |
+-------------------------------------------------------------------------+
|                              FRAME 2                                    |
| [24B Outer Header (ZRF1)] + [16B Inner Header] + [Payload: DATA BLOCK]  |
+-------------------------------------------------------------------------+
|                              FRAME ...                                  |
| [24B Outer Header (ZRF1)] + [16B Inner Header] + [Payload: PARITY FEC]  |
+-------------------------------------------------------------------------+
|                              FRAME N                                    |
| [24B Outer Header (ZRF1)] + [16B Inner Header] + [Payload: INDEX / DIR] |
+-------------------------------------------------------------------------+
|                 128-Byte Tail Footer (Pinned to EOF)                    |
| Magic: ZURFOOT1 | Gen | Index Offset | Index Hash | Merkle Root | CRC32 |
+-------------------------------------------------------------------------+
```

---

## 🏷️ Header, Frame & Footer Structures

All integers are stored in **Little-Endian** byte order. Structures are packed with 1-byte alignment.

### 1. 64-Byte Master File Header (`ZurHeader`)

Offset `0x00000000`:

| Offset | Size (Bytes) | Field Name | Type | Description |
|---|---|---|---|---|
| `0x00` | 8 | `magic` | `[u8; 8]` | Fixed magic sequence: `\x89ZUR\r\n\x1a\n` (`0x89, 0x5A, 0x55, 0x52, 0x0D, 0x0A, 0x1A, 0x0A`). |
| `0x08` | 2 | `version_major` | `u16` | Major specification version (`0`). |
| `0x0A` | 2 | `version_minor` | `u16` | Minor specification version (`1` to `3`). |
| `0x0C` | 4 | `header_len` | `u32` | Total length of header (default `64`). |
| `0x10` | 8 | `critical_features` | `u64` | Bitmask of required features. Readers must abort if unknown bits are set. |
| `0x18` | 8 | `optional_features` | `u64` | Bitmask of optional features. Readers may ignore unrecognized bits. |
| `0x20` | 16 | `container_uuid` | `[u8; 16]` | RFC 4122 random UUID identifying this container instance. |
| `0x30` | 1 | `profile` | `u8` | Archive profile: `1 = Standard`, `2 = Maximum Compression`, `3 = High Throughput`. |
| `0x31` | 1 | `hash_alg` | `u8` | Cryptographic hash algorithm: `1 = BLAKE3-256`, `2 = SHA-256`. |
| `0x32` | 1 | `cdc_params` | `u8` | FastCDC chunking parameters: `1 = Standard 64KiB`, `2 = Small 16KiB`, `3 = Large 256KiB`. |
| `0x33` | 1 | `enc_suite` | `u8` | Encryption cipher: `0 = None (Plaintext)`, `1 = ChaCha20-Poly1305`, `2 = AES-256-GCM`. |
| `0x34` | 4 | `max_block_raw` | `u32` | Maximum uncompressed macro-block size (default `4,194,304` bytes = 4 MiB). |
| `0x38` | 4 | `reserved` | `u32` | Reserved for future alignment (must be `0`). |
| `0x3C` | 4 | `header_crc32` | `u32` | Castagnoli CRC32-C calculated over the preceding 60 bytes (`0x00`..`0x3B`). |

### 2. 24-Byte Outer Frame Header (`FrameOuterHeader`)

Every frame begins with a plaintext 24-byte outer header, even when payload encryption is active:

| Offset | Size (Bytes) | Field Name | Type | Description |
|---|---|---|---|---|
| `0x00` | 4 | `frame_magic` | `[u8; 4]` | Frame marker: ASCII `ZRF1` (`0x5A, 0x52, 0x46, 0x31`). |
| `0x04` | 4 | `stored_len` | `u32` | Byte length of the following payload (including the 16-byte inner header). |
| `0x08` | 8 | `seq` | `u64` | Monotonically increasing frame sequence number (starts at `0`). |
| `0x10` | 4 | `reserved` | `u32` | Reserved (must be `0`). |
| `0x14` | 4 | `crc32` | `u32` | CRC32-C calculated over the first 20 bytes of this outer header. |

### 3. 16-Byte Inner Frame Header (`FrameInnerHeader`)

Located at the start of the frame payload:

| Offset | Size (Bytes) | Field Name | Type | Description |
|---|---|---|---|---|
| `0x00` | 1 | `frame_type` | `u8` | Type of data contained in the payload (see Frame Types below). |
| `0x01` | 1 | `flags` | `u8` | Bit flags: `0x01 = Encrypted`, `0x02 = Sparse`, `0x04 = Continued`. |
| `0x02` | 2 | `codec` | `u16` | Compression codec ID applied to payload (see Codecs below). |
| `0x04` | 4 | `raw_len` | `u32` | Uncompressed byte length of the payload. |
| `0x08` | 4 | `aux` | `u32` | Codec or frame-specific parameter (e.g., dictionary ID or shard index). |
| `0x0C` | 4 | `reserved` | `u32` | Reserved (must be `0`). |

### 4. Frame Types (`frame_types`)

| ID | Constant | Purpose |
|---|---|---|
| `0x01` | `BLOCK` | Compressed macro-block containing one or more deduplicated data chunks. |
| `0x02` | `ZERO` | Sparse zero-filled extent representation (no physical payload stored). |
| `0x03` | `ENTRY` | Filesystem entry metadata record (file names, permissions, mtimes, chunk extents). |
| `0x04` | `PARITY` | Cauchy Reed-Solomon erasure coding parity shard for bitrot self-healing. |
| `0x05` | `INDEX_PAGE` | B-tree index node mapping entry paths to entry IDs. |
| `0x06` | `PAGE_TABLE` | Global chunk address translation table (Chunk BLAKE3 Hash -> Frame Offset). |
| `0x07` | `SIGNATURE` | Cryptographic signature record (Ed25519 or Post-Quantum ML-DSA). |
| `0x08` | `KEYSLOTS` | Encrypted key encapsulation blocks for multi-recipient access. |
| `0x09` | `APP_IDENTITY` | Dynamic container branding record (declares custom MIME, extension, and metadata). |
| `0x0A` | `CHECKPOINT` | Dual-Anchor Head Mirror / Checkpoint Synchronization Frame. |
| `0x0B` | `METADATA` | Extended POSIX attributes, ACLs, and PRONOM signatures. |
| `0x0C` | `BLIND_INDEX` | Encrypted search index for blind query execution. |
| `0x0D` | `VORTEX_COLUMNAR` | Vortex / Parquet columnar tabular stream frame. |
| `0x0E` | `SPATIAL_SPLAT` | 3D Gaussian Splatting & Spatial Computing Frame (SPZ / SOG). |
| `0x0F` | `FLIGHT_PLAN` | ZurFlightPlan Execution Recipe Frame (Zero-Spooling DAG & Flash Preservation). |
| `0x7F` | `PAD` | Alignment padding bytes to enforce 4 KiB direct-I/O sector boundaries. |

### 5. Compression Codecs (`codecs`)

| ID | Constant | Algorithm | Typical Ratio | Throughput |
|---|---|---|---|---|
| `0x00` | `STORE` | No compression (Raw bytes) | 1.00x | > 10 GB/s |
| `0x01` | `ZSTD` | Zstandard (Levels 1–22) | 2.5x–4.0x | 400–1200 MB/s |
| `0x02` | `ZSTD_DICT` | Zstandard with pre-trained dictionary | 3.5x–6.0x | 500–1400 MB/s |
| `0x03` | `FILTER_ZSTD` | BCJ / Delta pre-filter + Zstd | 3.0x–5.5x | 350–900 MB/s |
| `0x04` | `LZMA2` | Maximum compression dictionary engine | 3.5x–5.0x | 20–80 MB/s |
| `0x05` | `FLOAT_SPLIT` | Floating-point mantissa/exponent separator | 1.8x–3.2x | 800–2500 MB/s |

### 6. 128-Byte Tail Footer (`ZurFooter`)

Pinned strictly to the final 128 bytes of the archive (`EOF - 128`):

| Offset | Size (Bytes) | Field Name | Type | Description |
|---|---|---|---|---|
| `0x00` | 8 | `footer_magic` | `[u8; 8]` | Fixed identifier: ASCII `ZURFOOT1` (`0x5A, 0x55, 0x52, 0x46, 0x4F, 0x4F, 0x54, 0x31`). |
| `0x08` | 8 | `generation` | `u64` | Monotonically increasing revision counter (incremented on updates). |
| `0x10` | 8 | `index_offset` | `u64` | Absolute byte offset from file start to the primary Directory Index frame. |
| `0x18` | 8 | `index_length` | `u64` | Total byte length of the Directory Index. |
| `0x20` | 32 | `index_hash` | `[u8; 32]` | BLAKE3 hash of the uncompressed Directory Index payload. |
| `0x40` | 32 | `root_hash` | `[u8; 32]` | Top-level Merkle tree root hash authenticating all data frames. |
| `0x60` | 8 | `prev_footer_offset`| `u64` | Byte offset to preceding footer for append-only snapshot histories (`0` if none). |
| `0x68` | 8 | `total_raw_bytes` | `u64` | Total uncompressed payload byte size of all files inside the container. |
| `0x70` | 8 | `entry_count` | `u64` | Total number of filesystem entries (files, directories, symlinks). |
| `0x78` | 4 | `reserved` | `u32` | Reserved for future alignment (must be `0`). |
| `0x7C` | 4 | `footer_crc32` | `u32` | CRC32-C calculated over preceding 124 bytes (`0x00`..`0x7B`). |

---

## ⚡ FastCDC: Content-Defined Chunking Engine

To achieve deduplication across files without solid block extraction penalties, ZUR utilizes **FastCDC** with a normalized rolling gear hash:

```mermaid
graph LR
    Input[Input Data Stream] --> Rolling[Gear Hash Rolling Window]
    Rolling --> CheckSmall{Offset < 48 KiB?}
    CheckSmall -->|Yes| MaskSmall[Evaluate MASK_SMALL: 17-bit Strict]
    CheckSmall -->|No| MaskLarge[Evaluate MASK_LARGE: 15-bit Relaxed]
    MaskSmall --> Match{Hash matches mask?}
    MaskLarge --> Match
    Match -->|Yes or Reached 1 MiB| Cut[Emit Chunk Boundary]
    Match -->|No| Next[Advance 1 Byte]
    Next --> Rolling
    Cut --> Hash[Compute BLAKE3 Chunk ID]
    Hash --> Dedup{Chunk ID in Index?}
    Dedup -->|Yes| Skip[Reference Existing Chunk Descriptor]
    Dedup -->|No| Pack[Pack Chunk into Macro-Block]
```

### FastCDC Parameters & Normalization
According to the FastCDC specification (Xia et al., USENIX ATC '16), normalized chunking applies asymmetric boundary masks:
1. **Sub-average region (`MIN_CHUNK_SIZE` .. `AVG_CHUNK_SIZE`):** Evaluates a stricter mask (`MASK_SMALL`, 17 bits) with cut probability $1/2^{17}$, suppressing premature chunk fragmentation.
2. **Post-average region (`AVG_CHUNK_SIZE` .. `MAX_CHUNK_SIZE`):** Evaluates a relaxed mask (`MASK_LARGE`, 15 bits) with cut probability $1/2^{15}$, encouraging boundaries to form before hitting the hard 1 MiB ceiling.

* **`MIN_CHUNK_SIZE`:** 16,384 bytes (16 KiB). No boundary can occur before this threshold.
* **`AVG_CHUNK_SIZE`:** 65,536 bytes (64 KiB). Statistical target chunk size.
* **`MAX_CHUNK_SIZE`:** 1,048,576 bytes (1 MiB). Forced boundary if no pattern matches.
* **`MASK_SMALL` (Strict / Sub-average):** `0x0001_FFFF` (17 bits, cut probability $1/2^{17}$).
* **`MASK_LARGE` (Relaxed / Post-average):** `0x0000_7FFF` (15 bits, cut probability $1/2^{15}$).
* **Gear Table:** 256 pre-computed 64-bit pseudo-random values (keyed via BLAKE3-KDF when archive encryption is enabled to prevent chunk boundary leakage).

---

## 🛡️ Fault Tolerance & Bitrot Self-Healing (Cauchy Reed-Solomon)

ZUR incorporates an erasure coding engine based on **Cauchy Reed-Solomon codes** over the Galois Field $GF(2^8)$:

* **Irreducible Polynomial:** $P(x) = x^8 + x^4 + x^3 + x^2 + 1$ (`0x11D`).
* **Matrix Structure:** Uses a Cauchy distribution matrix where $A_{i,j} = \frac{1}{x_i \oplus y_j}$. Cauchy matrices guarantee that any square submatrix is non-singular, enabling recovery from arbitrary combinations of missing or corrupted data frames.
* **Parity Shard Placement:** Encoded in `PARITY` frames (Type `0x04`).
* **Self-Healing Operation:**
  1. During reading, if a frame's outer CRC32-C or payload BLAKE3 hash fails, the reader marks the sequence ID as an erasure.
  2. The recovery engine collects $K$ intact data and parity frames.
  3. It inverts the corresponding $K \times K$ Cauchy submatrix in $GF(2^8)$ and reconstructs the damaged frame payload bit-for-bit.

---

## 🧩 Open Substrate & Dynamic Branding (`APP_IDENTITY`)

Frame Type `0x09` (`APP_IDENTITY`) allows third-party tools and commercial applications to adopt `.zur` as their native document or package substrate:

```rust
pub struct AppIdentityRecord {
    pub brand: String,                  // e.g., "studio.gamepack"
    pub version: [u16; 3],               // e.g., [1, 2, 0]
    pub preferred_extension: String,     // e.g., "gpk"
    pub mime_type: String,               // e.g., "application/vnd.studio.gamepack+zur"
    pub schema_hash: [u8; 32],           // 32-byte BLAKE3 hash of schema
    pub metadata: Vec<(String, String)>, // Key-value pairs
}
```

When present, desktop tools and file managers can associate unique icons, property sheets, and handlers with the file while retaining standard ZUR extraction and repair capabilities.

---

## 💻 Zero-Allocation C99 Streaming Reader (`libzur-minimal`)

For resource-constrained embedded devices, bootloaders, and integration with C libraries (like `libarchive` / `bsdtar`), ZUR provides `libzur-minimal`:

### Public Header (`include/libzur.h`) Key API
```c
/* Archive Lifecycle */
zur_archive_t* zur_open_file(const char* path, int* err);
zur_archive_t* zur_open_memory(const uint8_t* buffer, size_t len, int* err);
void           zur_close(zur_archive_t* arc);

/* Traversal & Queries */
size_t             zur_entry_count(const zur_archive_t* arc);
const zur_entry_t* zur_entry_by_index(const zur_archive_t* arc, size_t index);
const zur_entry_t* zur_entry_by_path(const zur_archive_t* arc, const char* path);
const zur_header_t* zur_get_header(const zur_archive_t* arc);
const zur_footer_t* zur_get_footer(const zur_archive_t* arc);

/* Streaming Extraction & Verification */
int zur_verify_archive_integrity(const zur_archive_t* arc);
int zur_read_entry_chunk(zur_archive_t* arc, const zur_entry_t* entry, 
                         uint64_t offset, uint8_t* out_buf, 
                         size_t out_buf_len, size_t* out_len);
```

### Integration with `libarchive` (`bsdtar`)
The source file `src/archive_read_support_format_zur.c` registers the ZUR reader with `libarchive`:
```c
int archive_read_support_format_zur(struct archive *_a) {
    struct archive_read *a = (struct archive_read *)_a;
    return __archive_read_register_format(a,
        NULL,
        "zur",
        zur_bid,
        NULL,
        zur_read_header,
        zur_read_data,
        zur_read_data_skip,
        NULL,
        zur_cleanup,
        NULL,
        NULL);
}
```
This enables native commands like `tar -tf archive.zur` or `bsdtar -xf archive.zur` out of the box when linked against `libzur`.
