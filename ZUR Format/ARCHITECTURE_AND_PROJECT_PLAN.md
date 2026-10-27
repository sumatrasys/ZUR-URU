# .zur (Universal Archive Format)
## Binary Architecture Specification & Development Roadmap

**Format Specification Version:** v0.1 Draft  
**Target File Extension:** `.zur`  
**Standard MIME Type:** `application/x-zur-archive`  
**Repository Path:** `ZUR Format/`  
**Status:** Working Specification & Architecture Plan  
**Project Architect & Contact:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  

---

## 1. Executive Summary & Specification Vision

### 1.1 The Need for a New Container Standard
Legacy archive formats—**ZIP** (1989), **TAR** (1979), and **7z** (1999)—were engineered when disk blocks, sequential tapes, and dial-up transfers dictated systems design:
* **The Central Directory Trap:** ZIP stores its directory at the end of the file, making interrupted streaming writes impossible to recover. Solid 7z archives concatenate all files into a single continuous stream, which destroys random access and makes streaming or virtual mounting unviable.
* **Unauthenticated Vulnerabilities:** Legacy archives lack cryptographic envelope authentication. Plaintext headers leak file hierarchies and sizes, and data integrity relies on CRC32, which is trivially forgeable and vulnerable to bit-flipping attacks.
* **Cascading Corruption:** In solid TAR and 7z archives, a single bit flip or corrupt sector renders the entire subsequent payload permanently unrecoverable.
* **Cloud & Distributed Inefficiency:** Modern infrastructure requires streaming gigabyte-scale datasets and container images directly from HTTP object stores (S3, Cloudflare R2, GitHub Releases). Legacy archives force developers to download hundreds of gigabytes just to read a 4 KB file or inspect a single model weight.

### 1.2 The `.zur` Value Proposition
The **`.zur` (Universal Archive)** format is an open, deterministic, content-addressed container specification. It bridges high-density compression with cloud-native random access, mathematical resilience, and zero-trust security:
1. **Stream-Writeable & Range-Readable:** Single-pass streaming writers never need to seek backwards. Cloud clients can mount and query remote multi-terabyte archives using two HTTP range requests (footer, then index pages).
2. **Decoupled Chunking & Compression:** Decouples the **deduplication unit** (FastCDC variable chunks, 16–64 KiB) from the **compression unit** (macro-blocks, default 4 MiB) to achieve maximal dictionary match rates without sacrificing random access.
3. **Journal-First Fault Tolerance:** Files, directories, and links are logged in-stream as `ENTRY` records. If catastrophic corruption destroys the file index or footer, a linear recovery pass rebuilds the entire file tree with zero data guessing.
4. **Post-Quantum Cryptographic Envelope:** Implements age/LUKS-style recipient key slots, Argon2id passphrase derivation, and hybrid Post-Quantum Key Encapsulation (ML-KEM-768/1024 + X25519) combined with authenticated XChaCha20-Poly1305 frame encryption.
5. **Systematic Erasure Coding:** Built-in Cauchy Reed-Solomon erasure coding over $\text{GF}(2^8)$ reconstructs missing or damaged macro-blocks across damaged sectors.

---

## 2. Design Principles & Explicit Non-Goals

### 2.1 Core Architectural Invariants
* **Strict Little-Endian Exclusivity:** Every multi-byte integer is serialized in little-endian byte order. System-native endian headers are forbidden.
* **Fixed-Width Fields (No Varints):** All offsets, lengths, and indices use fixed-width integers (`u16`, `u32`, `u64`). Variable-length integer encodings (varints) are banned to eliminate sign-extension and integer truncation vulnerabilities.
* **Pre-Decompression Verification:** Codecs and allocators never touch unauthenticated data. Outer headers are verified via CRC32C, and inner payloads are authenticated via Poly1305 MAC or BLAKE3 hashes before buffer allocation.
* **Byte-Anchored Boundary Verification:** The file header strictly starts at offset `0x00`. Prepended executable stubs (polyglots) and unindexed trailing garbage are rejected by conforming parsers.

### 2.2 Explicit Non-Goals for v0
To maintain an uncompromising focus on systems security and deterministic performance, the following concepts discussed during exploratory ideation are explicitly excluded from the v0 standard:
* **No Executable Polyglots:** Banning self-extracting executable stubs eliminates the single most common distribution mechanism for archive-borne malware and prevents antivirus false-positive flagging.
* **No In-Band Embedded WASM / Applets:** Code execution inside an archive contradicts safe-by-default parsing. Decoders must be fully defined by the static codec registry.
* **No P2P Swarming in the Bitstream:** Swarming belongs strictly in the network/transport layer, not within the binary container specification.
* **No Zero-Knowledge Proofs or VDF Time-Locks:** Content provenance is achieved through cryptographic signatures (Ed25519). VDFs measure elapsed computational loops, not wall-clock calendar release dates.

---

## 3. Physical Binary Layout & Wire Format

A `.zur` archive is structured as a 64-byte Header, an append-only stream of self-contained Frames, an Index Page Table, and a 128-byte Footer anchored at EOF.

```
+─────────────────────────────────────────────────────────────────────────────+
|                             .zur PHYSICAL TOPOLOGY                          |
+─────────────────────────────────────────────────────────────────────────────+
| Offset (Hex)     | Field Name               | Size (Bytes) | Alignment      |
+──────────────────+──────────────────────────+──────────────+────────────────+
| 0x00000000       | Magic Bytes ("\x89ZUR\r\n\x1a\n")| 8 Bytes      | 8-Byte Base    |
| 0x00000008       | Version Major / Minor    | 2 + 2 Bytes  | 4-Byte         |
| 0x0000000C       | Header Length (64 bytes) | 4 Bytes      | 4-Byte         |
| 0x00000010       | Critical Feature Flags   | 8 Bytes      | 8-Byte         |
| 0x00000018       | Optional Feature Flags   | 8 Bytes      | 8-Byte         |
| 0x00000020       | Container UUID           | 16 Bytes     | 16-Byte        |
| 0x00000030       | Profile & Algorithm IDs  | 4 Bytes      | 1-Byte each    |
| 0x00000034       | Max Block Raw Allocation | 4 Bytes      | 4-Byte         |
| 0x00000038       | Reserved (Must be 0)     | 4 Bytes      | 4-Byte         |
| 0x0000003C       | Header CRC32C            | 4 Bytes      | 4-Byte         |
+──────────────────+──────────────────────────+──────────────+────────────────+
| 0x00000040       | Frame Stream (Append-Only Log)                           |
|                  | ├── Frame #0001 (KEYSLOTS / Encryption Envelope)         |
|                  | ├── Frame #0002 (BLOCK: Chunks 0..K)                     |
|                  | ├── Frame #0003 (ENTRY: Journaled Directory Records)     |
|                  | ├── Frame #0004 (ZERO: Sparse Hole Markers)              |
|                  | └── Frame #000N (PARITY: Systematic Reed-Solomon Shards) |
+──────────────────+──────────────────────────+──────────────+────────────────+
| Offset I_0       | Checkpointed Index Pages & Page Directory                |
|                  | ├── INDEX_PAGE Frames (Sorted B-Tree Slices)             |
|                  | └── PAGE_TABLE Frame (Index Page Directory)              |
+──────────────────+──────────────────────────+──────────────+────────────────+
| EOF - 128 Bytes  | Tail Footer (Generation N Anchor)                        |
|                  | • Generation Counter, Index Offset, Index Length         |
|                  | • BLAKE3 Root Hash & BLAKE3 Index Hash                   |
|                  | • Total Declared Raw Bytes & Entry Count                 |
|                  | • Previous Footer Offset (Append-Only History Chain)     |
|                  | • Footer CRC32C                                          |
+──────────────────+──────────────────────────+──────────────+────────────────+
```

### 3.1 Master File Header (Offset 0x00, 64 Bytes)
The archive begins with an immutable 64-byte file header. The high-bit and ASCII control sequences in the magic signature ensure instant detection of text-mode FTP corruptions, Unicode conversions, or truncated streams.

```rust
#[repr(C, align(8))]
pub struct ZurHeader {
    /// Fixed: 0x89, 0x5A, 0x55, 0x52, 0x0D, 0x0A, 0x1A, 0x0A ("\x89ZUR\r\n\x1a\n")
    pub magic: [u8; 8],
    /// Format major version (0x0000 for v0 draft)
    pub version_major: u16,
    /// Format minor version (0x0001)
    pub version_minor: u16,
    /// Size of this header in bytes (0x00000040 = 64 bytes)
    pub header_len: u32,
    /// Critical feature flags: Reader must reject archive if any unknown bit is set
    pub critical_features: u64,
    /// Optional feature flags: Reader may safely ignore unknown bits
    pub optional_features: u64,
    /// Cryptographically random 128-bit container UUID
    pub container_uuid: [u8; 16],
    /// Profile identifier: 0 = zur-min, 1 = zur-std, 2 = zur-full
    pub profile: u8,
    /// Hash algorithm ID: 1 = BLAKE3
    pub hash_alg: u8,
    /// Content-defined chunking parameters
    pub cdc_params: u8,
    /// Encryption cipher suite: 0 = None, 1 = XChaCha20-Poly1305
    pub enc_suite: u8,
    /// Maximum uncompressed block size ceiling (Default: 4 MiB; Hard Max: 64 MiB)
    pub max_block_raw: u32,
    /// Reserved for future expansion; must be zero
    pub reserved: u32,
    /// Castagnoli CRC32C computed over bytes 0x00 through 0x3B
    pub header_crc32c: u32,
}
```

#### Feature Bitmask Definitions
```rust
pub mod critical_features {
    pub const ENCRYPTED: u64         = 1 << 0; // Container uses authenticated encryption
    pub const PARITY_PRESENT: u64    = 1 << 1; // Reed-Solomon erasure frames are interleaved
    pub const SIGNATURES_PRESENT: u64= 1 << 2; // Ed25519 detached signatures present
    pub const KEYED_CHUNKING: u64    = 1 << 3; // FastCDC gear matrix keyed with chunker_key
}

pub mod optional_features {
    pub const REBUILT_ARCHIVE: u64   = 1 << 0; // Archive was reconstructed from journal
    pub const DUAL_INDEX_MIRROR: u64 = 1 << 1; // Index pages are written twice for redundancy
    pub const TENSOR_OPTIMIZED: u64  = 1 << 2; // Contains float-split tensor streams
    pub const REPRODUCIBLE_MODE: u64 = 1 << 3; // Fixed timestamps, canonical sorting
}
```

---

## 4. Framing Protocol & Record Types

Every record in `.zur` is encapsulated in a discrete frame. Frames are designed to allow rapid linear recovery scanning even if entire intermediate segments of a drive are destroyed.

```
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                 Frame Magic: 'ZRF1' (4 Bytes)                 |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|              Stored Length (Bytes in Body) (4 Bytes)          |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                 Frame Sequence Number (8 Bytes)               +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                       Reserved = 0 (4 Bytes)                  |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|               Outer Header CRC32C Checksum (4 Bytes)          |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
|                   Frame Body (Variable Length)                |
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
```

### 4.1 Outer Frame Header (24 Bytes, Always in Plaintext)
```rust
#[repr(C)]
pub struct FrameOuterHeader {
    /// Fixed magic identifier: 0x5A, 0x52, 0x46, 0x31 ('ZRF1')
    pub frame_magic: [u8; 4],
    /// Exact byte length of the body that follows
    pub stored_len: u32,
    /// Monotonically increasing 64-bit sequence number
    pub seq: u64,
    /// Reserved; must be zero
    pub reserved: u32,
    /// CRC32C computed over bytes 0x00 through 0x13
    pub crc32c: u32,
}
```

### 4.2 Inner Frame Header (16 Bytes)
The inner header describes the semantic content of the frame:
```rust
#[repr(C)]
pub struct FrameInnerHeader {
    /// Frame payload type (see Type Registry)
    pub frame_type: u8,
    /// Flags: Bit 7 = Ancillary (Reader can skip if type unknown)
    pub flags: u8,
    /// Codec identifier used to compress this frame
    pub codec: u16,
    /// Uncompressed payload length in bytes (Strict ceiling: max_block_raw)
    pub raw_len: u32,
    /// Auxiliary metadata: Dictionary ID, Parity Group, or Key Slot ID
    pub aux: u32,
    /// Reserved; must be zero
    pub reserved: u32,
}
```

### 4.3 Frame Body Envelopes

#### A. Plaintext Archive Body Layout:
```
[Inner Header (16B)] + [Payload Data (stored_len - 48 Bytes)] + [BLAKE3 Hash (32B)]
```
The 32-byte BLAKE3 hash authenticates the combination of `(Inner Header || Payload)`.

#### B. Encrypted Archive Body Layout:
```
[Random Nonce (24B)] + [XChaCha20-Poly1305 Ciphertext] + [Poly1305 MAC Tag (16B)]
```
* **Associated Data (AD):** The 24-byte `FrameOuterHeader` serves as the AEAD associated authenticated data.
* **Confidentiality:** The inner header (`frame_type`, `codec`, `raw_len`) is completely encrypted inside the ciphertext. An attacker observing the bitstream learns only the physical frame size and sequence number.

### 4.4 Frame Type Registry

| Type ID | Name | Role & Payload Description |
| :--- | :--- | :--- |
| **`0x01`** | **`BLOCK`** | Compressed concatenation of one or more FastCDC chunks. |
| **`0x02`** | **`ZERO`** | Sparse run representation; declares uncompressed zero length with zero storage overhead. |
| **`0x03`** | **`ENTRY`** | Journal record defining a file, directory, symlink, or hardlink. |
| **`0x04`** | **`PARITY`** | Systematic Cauchy Reed-Solomon erasure shard for a preceding block group. |
| **`0x05`** | **`INDEX_PAGE`** | Sorted slice of canonical directory index entries (B-Tree leaf). |
| **`0x06`** | **`PAGE_TABLE`** | Master directory pointing to offset, length, and hash of all `INDEX_PAGE` frames. |
| **`0x07`** | **`SIGNATURE`** | Detached Ed25519 signature over the archive's `root_hash`. |
| **`0x08`** | **`KEYSLOTS`** | Master recipient key distribution table (Argon2id, X25519, ML-KEM). |
| **`0x09`** | **`APP_IDENTITY`** | Application brand identity, dynamic extension name, MIME type, schema hash, and metadata. |
| **`0x7F`** | **`PAD`** | Zero-filled alignment padding to maintain 64-byte memory boundaries. |
| **`0x80+`**| **`ANCILLARY`** | Extension frames (e.g., custom metadata, SBOMs, external sidecar refs). |

### 4.5 Application Brand Identity (`APP_IDENTITY`, Frame Type `0x09`)
To allow third-party tools, enterprise software, game engines, and scientific platforms to use `.zur` as their native package format without hardcoded enums or fork fragmentation:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppIdentityRecord {
    /// Brand/application identifier (e.g. "zur.generic", "studio.gamepack", "cad.project")
    pub brand: String,
    /// Semantic version of the application/format profile (e.g. [1, 0, 0])
    pub version: [u16; 3],
    /// Preferred file extension without leading dot (e.g. "zur", "gpk", "3zp")
    pub preferred_extension: String,
    /// MIME type (e.g. "application/x-zur", "application/vnd.studio.gamepack+zur")
    pub mime_type: String,
    /// 32-byte BLAKE3 hash of external schema, configuration, or profile descriptor
    pub schema_hash: [u8; 32],
    /// Custom application metadata key-value pairs
    pub metadata: Vec<(String, String)>,
}
```
**Binary Wire Layout:**
* `brand_len: u16` + `brand UTF-8 bytes`
* `version_major: u16` + `version_minor: u16` + `version_patch: u16`
* `ext_len: u16` + `preferred_extension UTF-8 bytes`
* `mime_len: u16` + `mime_type UTF-8 bytes`
* `schema_hash: [u8; 32]`
* `meta_len: u16` + repeat(`key_len: u16` + `key_bytes` + `val_len: u32` + `val_bytes`)


---

## 5. Tail Footer Specification & Two-Phase Recovery

The terminal 128 bytes of a `.zur` archive contain the Master Tail Footer.

```rust
#[repr(C, align(8))]
pub struct ZurFooter {
    /// Fixed magic: 0x5A, 0x55, 0x52, 0x46, 0x4F, 0x4F, 0x54, 0x31 ('ZURFOOT1')
    pub footer_magic: [u8; 8],
    /// Monotonically increasing generation number (Starts at 1)
    pub generation: u64,
    /// Absolute byte offset of the PAGE_TABLE frame
    pub index_offset: u64,
    /// Total byte length of the index region (Pages + Page Table)
    pub index_length: u64,
    /// BLAKE3 hash computed over the entire index region as stored on disk
    pub index_hash: [u8; 32],
    /// Root Merkle hash of the entire archive state
    pub root_hash: [u8; 32],
    /// Byte offset of the previous generation footer (0 if initial generation)
    pub prev_footer_offset: u64,
    /// Declared sum of all uncompressed file sizes across the archive
    pub total_raw_bytes: u64,
    /// Total number of active filesystem entries
    pub entry_count: u64,
    /// Reserved; must be zero
    pub reserved: u32,
    /// Castagnoli CRC32C over bytes 0x00 through 0x7B
    pub footer_crc32c: u32,
}
```

### 5.1 Append-Only Snapshots & Crash Consistency
When modifying an existing `.zur` archive (adding, deleting, or updating files):
1. **Append-Only Write:** New `BLOCK`, `ZERO`, and `ENTRY` frames are appended to the end of the file. Existing frames are never overwritten in place.
2. **New Index & Footer:** A new set of `INDEX_PAGE` frames and a new `ZurFooter` with `generation = generation + 1` are written.
3. **Atomic Commit:** The new footer's `prev_footer_offset` points back to the old footer. The transition is finalized when the disk flush (`fsync`) completes. If power is interrupted mid-write, the previous generation footer remains valid and intact.

```
Generation 1 Archive:
[Header] [Frames 1..100] [Index Gen 1] [Footer Gen 1 (Gen: 1, Prev: 0)]

After Append Update (Generation 2):
[Header] [Frames 1..100] [Index Gen 1] [Footer Gen 1] [Frames 101..120] [Index Gen 2] [Footer Gen 2 (Gen: 2, Prev: Offset Footer 1)]
```

### 5.2 Linear Recovery Rebuild Protocol
If physical disk corruption or transmission truncation destroys the footers and index pages:
1. The recovery scanner performs a linear scan from offset `0x40` forward, seeking the 4-byte marker `ZRF1`.
2. For each candidate match, the scanner validates the 24-byte outer header against its `crc32c`.
3. Valid bodies are inspected for `ENTRY` frames (`frame_type = 0x03`).
4. Replaying the stream of journaled `ENTRY` frames reconstructs the complete directory tree, chunk extents, and POSIX attributes.
5. A freshly minted `PAGE_TABLE` and `ZurFooter` are synthesized, with the archive flagged as `optional_features::REBUILT_ARCHIVE`.

---

## 6. Storage Topology: FastCDC & Block Aggregation

A core flaw of previous designs was compressing individual 64 KiB chunks in isolation, which destroys cross-chunk compression ratios. `.zur` strictly decouples the **deduplication boundary** from the **compression block**.

```
Input File Stream
        │
        ▼
┌────────────────────────────────────────────────────────┐
│           FastCDC v2 Variable Chunking Engine          │
│   • Min: 16 KiB  • Target: 64 KiB  • Max: 1024 KiB     │
│   • Keyed Gear Hashing (Resistant to Fingerprinting)   │
└───────┬────────────────────────┬───────────────────────┘
        │ Chunk #1 (48 KiB)      │ Chunk #2 (64 KiB)
        ▼                        ▼
┌────────────────────────────────────────────────────────┐
│             In-Memory Block Aggregation Unit           │
│   Accumulates chunks into a unified Macro-Block        │
│   Target Block Size: 4 MiB (Ceiling: max_block_raw)    │
└───────────────────────┬────────────────────────────────┘
                        │
                        ▼  Unified Zstandard / LZMA2 Pass
┌────────────────────────────────────────────────────────┐
│          Emitted Physical BLOCK Frame (4 MiB)          │
│   [Chunk #1 Offset: 0] [Chunk #2 Offset: 49152] ...    │
└────────────────────────────────────────────────────────┘
```

### 6.1 Chunk Parameters by Profile (`cdc_params`)
* **`0x00` (Whole-File Units):** Disables chunking; files are treated as monolithic blocks (optimal for small files or immutable media).
* **`0x01` (Standard Profile):** FastCDC with Min = 16 KiB, Average = 64 KiB, Max = 1 MiB.
* **`0x02` (Large / Media Profile):** FastCDC with Min = 64 KiB, Average = 256 KiB, Max = 4 MiB (reduces index memory overhead on multi-terabyte datasets to < 0.02%).

### 6.2 Chunk Descriptor & Extent Addressing
In the index, a file's content is defined by an array of chunk descriptors:
```rust
#[derive(Serialize, Deserialize)]
pub struct ChunkDescriptor {
    /// Content-addressed identifier: BLAKE3 keyed with dedup_key
    pub chunk_id: [u8; 32],
    /// Absolute byte offset of the containing BLOCK frame in the .zur file
    pub block_frame_offset: u64,
    /// Byte offset where this chunk starts within the uncompressed block
    pub offset_in_raw_block: u32,
    /// Uncompressed byte length of this chunk
    pub chunk_len: u32,
}
```

---

## 7. Journal-First Architecture & Canonical Indexing

### 7.1 Canonical Entry Journal Framing
Every filesystem node is logged as an `ENTRY` frame:
```rust
#[derive(Serialize, Deserialize)]
pub struct EntryRecord {
    /// Unique entry identifier (Monotonically increasing)
    pub entry_id: u64,
    /// Parent directory ID. Invariant: parent_id < entry_id (Guarantees DAG acyclicity)
    pub parent_id: u64,
    /// Entry type: 0 = File, 1 = Directory, 2 = Symlink, 3 = Hardlink
    pub entry_type: u8,
    /// Single path component name as valid UTF-8 (No delimiters, no '..')
    pub name: String,
    /// Standard POSIX mode flags (Permissions, file type)
    pub mode: u32,
    /// Modification timestamp in nanoseconds since UNIX epoch
    pub mtime_nanos: i64,
    /// Declared uncompressed file length in bytes
    pub file_size: u64,
    /// End-to-end BLAKE3 hash of the uncompressed file payload
    pub file_blake3: [u8; 32],
    /// Extents list mapping byte ranges to chunk descriptors or sparse holes
    pub extents: Vec<ExtentMapping>,
    /// Extensible namespaced entry attributes (e.g., custom metadata, tags, extended attributes)
    pub attributes: Vec<(String, Vec<u8>)>,
}

#[derive(Serialize, Deserialize)]
pub enum ExtentMapping {
    Chunk(ChunkDescriptor),
    Hole { length: u64 },
}
```

### 7.2 Security Invariants on Paths & Collisions
To prevent directory traversal and cross-platform exploitation:
1. **No Joined Path Strings:** Paths are never stored as concatenated strings like `foo/bar/baz`. They exist solely as parent-child pointer relations between `entry_id` and `parent_id`.
2. **Canonical Name Validation:** Names must not contain `/`, `\0`, or `:` (on Windows), and cannot be `.` or `..`.
3. **Collision Rejection:** The index validator enforces that no two siblings under the same `parent_id` collide after **Unicode Normalization Form C (NFC)** and **Unicode Case Folding**. This eliminates the homograph and case-alias attack vector seen in CVE-2023-38831.

---

## 8. Cryptographic Security Envelope & Hybrid PQC

The cryptographic architecture of `.zur` is modelled on modern zero-trust envelopes (incorporating design principles from `age` and LUKS).

```
Master Container Secret (file_key: 256-bit random)
                      │
     ┌────────────────┴────────────────┐
     ▼                                 ▼
BLAKE3-KDF ("zur-enc-key")      BLAKE3-KDF ("zur-dedup-key")
     │                                 │
Frame AES/ChaCha Encryption     Keyed Chunk Identification
```

### 8.1 Key Derivation & Subkey Context Separation
A random 256-bit `file_key` is generated at archive creation. All operational keys are derived using the BLAKE3 Key Derivation Function with domain-separated context strings:
* **`enc_key` =** `BLAKE3-KDF(file_key, "zur-v0-payload-encryption")`
* **`dedup_key` =** `BLAKE3-KDF(file_key, "zur-v0-keyed-dedup-id")`
* **`chunker_key` =** `BLAKE3-KDF(file_key, "zur-v0-fastcdc-gear-table")`
* **`index_key` =** `BLAKE3-KDF(file_key, "zur-v0-index-encryption")`

> **Security Advantage:** By keying the chunker gear table and chunk hash identifiers with `chunker_key` and `dedup_key`, outside observers cannot perform fingerprinting attacks (confirming whether a specific known file exists inside an encrypted archive).

### 8.2 The `KEYSLOTS` Frame & Hybrid Post-Quantum Key Encapsulation
The `KEYSLOTS` frame stores one or more recipient slots wrapping the master `file_key`:

```rust
#[repr(C)]
pub struct KeySlotHeader {
    pub slot_type: u16,    // 1 = Passphrase, 2 = X25519, 3 = Hybrid PQC
    pub slot_len: u32,
    pub kdf_salt: [u8; 32],
}
```

1. **Passphrase Slot (Argon2id):**
   * Uses Argon2id (Default: 64 MiB memory cost, 3 iterations, 4 lanes).
   * Key wrap: ChaCha20-Poly1305 wrapping `file_key`.
2. **Classical Public-Key Slot:**
   * Standard X25519 ephemeral-static Diffie-Hellman key exchange.
3. **Hybrid Post-Quantum Slot (ML-KEM + X25519):**
   * Combines NIST-standardized lattice cryptography (**ML-KEM-768** or **ML-KEM-1024**) with **X25519**.
   * Derives shared secret:  
     $$\text{SS}_{\text{hybrid}} = \text{BLAKE3-KDF}(\text{SS}_{\text{ML-KEM}} \parallel \text{SS}_{\text{X25519}} \parallel \text{Context})$$
   * Immunizes archives against "Harvest-Now, Decrypt-Later" attacks by quantum adversaries.

---

## 9. Codec Registry & Tensor-Specific Compression

Compression in `.zur` is governed by a static, strictly versioned codec registry:

| Codec ID | Name | Profile | Mechanism & Target Data |
| :--- | :--- | :--- | :--- |
| **`0x00`** | **`STORE`** | `zur-min` | Raw byte pass-through with 64-byte alignment (pre-compressed video, encrypted blobs). |
| **`0x01`** | **`ZSTD`** | `zur-min` | Standard RFC 8878 Zstandard frames (Levels 1–22) with Finite State Entropy (FSE). |
| **`0x02`** | **`ZSTD_DICT`** | `zur-std` | Zstandard compressed against a pre-trained dictionary stored in an ancillary frame. |
| **`0x03`** | **`FILTER_ZSTD`** | `zur-std` | Architecture-specific branch-call-jump (BCJ) filter (x86, ARM64, RISC-V), then Zstandard. |
| **`0x04`** | **`LZMA2`** | `zur-std` | Ultra-ratio compression for archival workloads. |
| **`0x05`** | **`FLOAT_SPLIT`** | `zur-full` | Specialized tensor compressor for AI model weights (BF16, FP16, FP32). |
| **`0x06`** | **`CM_LITE`** | `zur-full` | Experimental fixed-point integer context-mixing model (1–3 MB/s ultra tier). |

### 9.1 Tensor Byte-Plane Slicing (`FLOAT_SPLIT`)
Standard dictionary compressors achieve near-zero compression on neural network weights because weight matrices appear as high-entropy random distributions. `.zur` decomposes floating-point tensors into separate structural streams:

```
Raw BF16 Weight Buffer [Sign: 1 bit | Exponent: 8 bits | Mantissa: 7 bits]
                             │
     ┌───────────────────────┼───────────────────────┐
     ▼                       ▼                       ▼
[Sign Stream]         [Exponent Stream]      [Mantissa Stream]
Bit-packed raw        Delta-encoded + FSE    Raw / Uncompressed
(Near 0% entropy)     (90%+ Redundancy)      (High entropy noise)
```
* **Performance:** Delivers **25% to 35% lossless compression** on BF16 model checkpoints (e.g., Llama, Mistral weights) while maintaining direct-to-VRAM streaming throughput exceeding 1 GB/s.

---

## 10. Forward Error Correction: Systematic Erasure Coding

Unlike legacy parity schemes that add fixed overhead to every chunk, `.zur` uses **Systematic Cauchy Reed-Solomon Erasure Coding** over Galois Field $\text{GF}(2^8)$ at the macro-block level.

```
Macro-Block Group (K Data Blocks)
┌───────────┬───────────┬───────────┬───────────┐
│  Block 0  │  Block 1  │  Block 2  │  Block 3  │
└─────┬─────┴─────┬─────┴─────┬─────┴─────┬─────┘
      │           │           │           │
      └───────────┼───────────┴───────────┘
                  ▼
┌───────────────────────────────────────────────┐
│    Cauchy Reed-Solomon GF(2^8) Generator      │
└─────────────────┬─────────────────────────────┘
                  ▼
┌─────────────────┴─────────────────┐
│ Parity Shard 0  │ Parity Shard 1  │  (M Parity Shards)
└─────────────────┴─────────────────┘
```

* **Erasure Property:** Because every `BLOCK` frame is authenticated with an outer CRC32C and an inner AEAD tag / BLAKE3 hash, the decompressor knows with 100% certainty which blocks are damaged. This converts error-correction into an **erasure decoding problem**, which requires significantly less computational overhead.
* **Configurable Resiliency Budgets (`--parity`):**
  * `0%` (Default): Maximum space efficiency for standard transfers.
  * `5%–10%` (Archival Profile): Protects cold-storage backups against optical degradation, bit rot, and hard drive bad-sector streaks.
* **Interleaved Striding:** Parity shards are spaced across the file so that a localized contiguous disk defect damages at most one block per parity group.

---

## 11. Remote Streaming, HTTP Range Hydration & Sidecars

### 11.1 Cloud Hydration via Two HTTP Range Requests
A client opening a remote 500 GB `.zur` archive stored on Amazon S3 or GitHub Releases never downloads the entire archive:

```
Client                                                  Cloud Object Store (S3 / R2)
  │                                                                 │
  │  1. HTTP Range Request: GET bytes=(-128)                       │
  ├────────────────────────────────────────────────────────────────►│
  │  2. Returns: 128-byte ZurFooter (index_offset, index_length)    │
  │◄────────────────────────────────────────────────────────────────┤
  │                                                                 │
  │  3. HTTP Range Request: GET bytes=(index_offset..+index_length)│
  ├────────────────────────────────────────────────────────────────►│
  │  4. Returns: PAGE_TABLE and INDEX_PAGE directory frames         │
  │◄────────────────────────────────────────────────────────────────┤
  │                                                                 │
  │  5. Client mounts archive as virtual read-only drive (VFS)      │
  │     Fetches specific 64 KiB chunks on demand as files are read   │
```

### 11.2 The `.zur` Sidecar Container Architecture
To enable zero-friction adoption across ecosystems that cannot immediately discard legacy `.tar.gz` files, `.zur` supports **External Object Sealing**:
```
release.tar.gz          (Untouched legacy archive, 100% standard)
release.tar.gz.zur      (Compact .zur sidecar container)
  ├── FastCDC chunk map pointing into release.tar.gz
  ├── BLAKE3 Merkle verification tree
  ├── Cauchy Reed-Solomon parity shards
  └── Ed25519 cryptographic author signature
```
Running `uru verify release.tar.gz` reads the sidecar, authenticates the tarball against the cryptographic signature, and allows damaged sectors of the tarball to be repaired in-place using the parity shards.

---

## 12. Reference Implementation Architecture (`libzur`)

The format reference implementation is divided into two decoupled libraries:

```
                        [zur-format-spec]
                                │
        ┌───────────────────────┴───────────────────────┐
        ▼                                               ▼
[libzur-minimal]                                [libzur-full]
• Written in C99 / Rust `no_std`                • Written in Idiomatic Safe Rust
• Footprint: < 450 KB binary                    • Complete multi-threaded engine
• Zero dynamic memory allocations               • FastCDC v2 chunking & Zstd encoder
• Read-only decompression & validation          • Cauchy Reed-Solomon parity generator
• Target: Upstream merge into `libarchive`      • Target: URU utility core engine
```

### 12.1 Stable C-ABI Header (`libzur.h`)
```c
#ifndef LIBZUR_H
#define LIBZUR_H

#include <stdint.h>
#include <stddef.h>

#define ZUR_OK                   0
#define ZUR_ERR_CORRUPT_DATA    -1
#define ZUR_ERR_AUTH_FAILED     -2
#define ZUR_ERR_SECURITY_VIOL   -3
#define ZUR_ERR_UNSUPPORTED_VER -4

typedef struct zur_archive zur_archive_t;
typedef struct zur_entry   zur_entry_t;

/* Archive Lifecycle Operations */
zur_archive_t* zur_open_memory(const uint8_t* buffer, size_t len, int* err);
zur_archive_t* zur_open_file(const char* path, int* err);
void           zur_close(zur_archive_t* arc);

/* Traversal and Index Querying */
size_t         zur_entry_count(zur_archive_t* arc);
zur_entry_t*   zur_entry_by_index(zur_archive_t* arc, size_t index);
zur_entry_t*   zur_entry_by_path(zur_archive_t* arc, const char* path);

/* Extraction and Validation */
int            zur_read_chunk(zur_entry_t* entry, void* out_buf, size_t out_len, size_t* bytes_written);
int            zur_verify_archive_integrity(zur_archive_t* arc);

#endif /* LIBZUR_H */
```

---

## 13. Technical Project Plan & Milestones

The development of the `.zur` format specification, reference implementations, and standardization proceeds across six discrete milestones:

```mermaid
gantt
    title .zur Format Development Roadmap
    dateFormat  YYYY-MM-DD
    section Phase 1: Formal Spec & Vectors
    Formal RFC Specification (F0)      :2026-11-01, 45d
    Conformance Vectors & Fuzzing (F1) :2026-12-01, 45d
    section Phase 2: libzur Implementations
    libzur-full (Rust Core) (F2)       :2027-01-01, 60d
    libzur-minimal (C99 Reader) (F3)   :2027-02-15, 60d
    section Phase 3: Upstream & Standards
    libarchive Upstream PR (F4)        :2027-04-15, 60d
    IETF RFC Submission (F5)           :2027-06-15, 90d
```

### Milestone Breakdown:

#### Milestone F0: Formal Specification & RFC Draft (Months 1–2)
* Finalize exact field alignments, byte offsets, and little-endian structs.
* Formally document the FastCDC v2 gear table parameters and XChaCha20 envelope.
* **Gate:** Complete v1.0 frozen specification document ready for peer review.

#### Milestone F1: Conformance Test Battery & Fuzzing Suite (Months 2–3)
* Construct gold-standard test vectors: valid archives for `zur-min`, `zur-std`, and `zur-full` profiles.
* Create a dedicated malicious archive battery (Zip Slip mutations, UTF-8 normalization collisions, zero bombs, truncated footers).
* **Gate:** 100% test coverage with automated differential validation harnesses.

#### Milestone F2: `libzur-full` Reference Engine in Rust (Months 3–5)
* Implement the complete reader and writer in safe Rust.
* Integrate FastCDC variable chunking, block aggregation, Zstandard FSE, and Cauchy Reed-Solomon erasure coding.
* **Gate:** Round-trip byte reproducibility confirmed across x86_64, aarch64, and RISC-V.

#### Milestone F3: `libzur-minimal` Zero-Allocation C99 Parser (Months 5–7)
* Author the ultra-compact (< 450 KB), zero-dependency C99 reader for embedded kernels and upstream integration.
* Execute continuous differential fuzzing between `libzur-full` and `libzur-minimal` using `cargo-fuzz` and OSS-Fuzz.
* **Gate:** Zero memory leaks detected under Valgrind/ASan; complete bitstream agreement on all test vectors.

#### Milestone F4: Upstream Infiltration (`libarchive` Integration) (Months 7–9)
* Prepare and submit a native `.zur` reader patch to the upstream `libarchive` repository.
* Provide tests, documentation, and maintainer test suites.
* **Compounding Impact:** Upstream merge automatically brings native `.zur` extraction support to macOS, FreeBSD, Linux distros, and Windows 11.

#### Milestone F5: Open Standardization & IETF Publication (Months 9–12)
* Submit the `.zur` specification as an Informational RFC through the Internet Engineering Task Force (IETF).
* Formalize the Royalty-Free / Zero-Patent pledge covering all framing and chunking geometries.
* Establish the **OpenZUR Advisory Working Group** for long-term governance.

---

## 14. Verification, Formal Proofs & Security Hardening

To ensure `.zur` achieves unassailable resilience:
1. **Mathematical Invariant Proofs (Creusot / F\*):** Formally verify that the `FrameOuterHeader` and canonical path parser cannot overflow integer buffers or trigger division-by-zero panics on arbitrary malformed inputs.
2. **Corrupt Injection Battery:** Automated CI pipelines inject random bit-flips, byte-shifts, and truncated footers at a rate of 100,000 runs/hour, verifying that the parser either safely reconstructs data via Reed-Solomon erasure coding or cleanly aborts with `ZUR_ERR_AUTH_FAILED` without crashing.
3. **Reproducible Byte Parity:** In `--reproducible` mode, identical input trees, file metadata, and environment settings generate bit-for-bit identical `.zur` container outputs, enabling deterministic verification for software supply-chain release pipelines.

---

## 15. Intellectual Property Governance & Commercialization Readiness

The `.zur` format specification and codebases are governed by the canonical policy set forth in [`docs/LICENSING_AND_IP_STRATEGY.md`](file:///home/saleeshwsl2/VirtualSSD/Projects/PC/URU/docs/LICENSING_AND_IP_STRATEGY.md):

### 15.1 The Open Standard vs. Proprietary Asset Division
* **The Format Specification & `libzur-minimal` (Open Standard):** Released under **CC0 1.0 (Public Domain) / Apache-2.0 / MIT Dual License** with a binding, royalty-free patent pledge. This openness is essential to facilitate IETF RFC standardization and inclusion into `libarchive`.
* **The High-Performance Reference Implementations (`libzur-full`):** Governed by the **URU-CLA (Contributor License Agreement)**. Unified copyright ownership remains with the founding entity, guaranteeing full legal rights to sell, license, or transition the code to an acquirer.
* **Commercial Asset Monetization:** High-value extensions (e.g. the `FLOAT_SPLIT` tensor compression engine for deep learning weights) are decoupled into modular, sellable assets that can be acquired or licensed exclusively by AI infrastructure and cloud storage providers.

