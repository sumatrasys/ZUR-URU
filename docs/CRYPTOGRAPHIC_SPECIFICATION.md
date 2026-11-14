# URU & ZUR Format — Formal Cryptographic Specification & Security Architecture
**Document Version:** `1.0.0-FORMAL`  
**Security Classification:** Public / Open Standard  
**Project Architect:** Saleesh ([https://github.com/saleesh4u](https://github.com/saleesh4u))  
**Project Contact:** Sumatra Singularity ([https://github.com/sumatrasys](https://github.com/sumatrasys))  
**Target Specifications:** NIST FIPS 203 (ML-KEM), NIST FIPS 204 (ML-DSA), RFC 8439 (ChaCha20-Poly1305), RFC 9106 (Argon2id), BLAKE3 Merkle Specification, CycloneDX CBOM v1.6.

---

## 1. Threat Model & Security Posture

The `.zur` archival container and URU ecosystem are engineered to defend against a powerful adversary characterized by:
1. **Full Untrusted Transport & Cold Storage:** Adversary controls the storage medium, network stream (MITM), and cloud proxies.
2. **Cryptanalytic Capabilities:** Classical computational resources bounded by $2^{128}$ operations, plus a future Cryptographically Relevant Quantum Computer (CRQC) capable of executing Shor's and Grover's algorithms.
3. **Adaptive Chosen-Ciphertext Attacks (IND-CCA2):** The adversary can submit mutated, truncated, or spliced containers to parsing and decryption engines.
4. **Boundary Probing Attacks (Deduplication Side-Channels):** In multi-tenant environments, adversaries attempt chosen-plaintext boundary probing to deduce file contents via chunk boundary alignment.
5. **Untrusted Search Delegation:** Untrusted cloud workers search container filenames and paths without learning search terms, plaintext directory names, or master encryption keys.

---

## 2. Cryptographic Primitives & Parameters

| Purpose | Classical Primitive | Post-Quantum Primitive | Hybrid Composition | Standard / Reference |
|---|---|---|---|---|
| **Password KDF** | Argon2id (RFC 9106) | — | — | $t=3$ passes, $m=64\text{ MiB}$, $p=4$ lanes |
| **Symmetric AEAD** | XChaCha20-Poly1305 | — | — | 256-bit key, 192-bit extended nonce (HChaCha20) |
| **Integrity Hashing** | BLAKE3 (256-bit tree) | — | — | Tree-hashing, 1 KiB chunk leaf nodes, SIMD-vectorized |
| **Key Encapsulation** | X25519 (RFC 7748) | ML-KEM-1024 (FIPS 203) | Dual Concatenation + BLAKE3 KDF | NIST Security Category 5 ($\ge 256$-bit security) |
| **Digital Signatures**| Ed25519 (RFC 8032) | ML-DSA-87 (FIPS 204) | Joint Dual Attestation (Logical AND) | NIST Security Category 5 lattice signatures |
| **Searchable Index**  | Keyed BLAKE3 HMAC | — | 256-bit Bloom Trapdoors | Zero-Knowledge Trapdoor SSE |
| **Homomorphic Seal**  | LtHash16_1024 | — | Lattice Incremental Checksum | $\mathbb{Z}_{2^{16}}^{1024}$ vector addition |

---

## 3. Key Derivation & Key Hierarchy

### 3.1 Password-Based Key Derivation (Argon2id)
When an archive is protected by a user passphrase $P$:
1. A cryptographically secure 16-byte salt $S \leftarrow \{0,1\}^{128}$ is generated.
2. The Key Encryption Key ($KEK$) is derived via Argon2id:
   $$KEK = \text{Argon2id}(P, S, t=3, m=65536, p=4, \text{out\_len}=32)$$
3. The Master Container Key ($K_{\text{master}} \leftarrow \{0,1\}^{256}$) is randomly generated and wrapped using XChaCha20-Poly1305 under $KEK$.

### 3.2 Post-Quantum Hybrid Key Encapsulation (ML-KEM-1024 + X25519)
For multi-recipient public-key encryption:
1. Each recipient publishes a dual public key $(pk_{\text{X25519}}, pk_{\text{ML-KEM}})$.
2. The sender generates:
   - Ephemeral X25519 pair $(sk_{\text{eph}}, pk_{\text{eph}})$, computing shared secret $ss_1 = \text{X25519}(sk_{\text{eph}}, pk_{\text{X25519}})$.
   - ML-KEM-1024 encapsulation $(c_{\text{kem}}, ss_2) = \text{Encaps}(pk_{\text{ML-KEM}})$.
3. The combined shared secret is derived using BLAKE3 in keyed mode:
   $$K_{\text{recipient}} = \text{BLAKE3-DeriveKey}(ss_1 \mathbin{\Vert} ss_2, \text{context}=\text{"ZUR-HYBRID-KEM-v1"})$$
4. $K_{\text{master}}$ is wrapped under $K_{\text{recipient}}$ in a dedicated `KEYSLOTS` frame (Type `0x08`).

### 3.3 Domain Separation & Subkey Derivation
From $K_{\text{master}}$, dedicated subkeys are derived using keyed BLAKE3 with domain separation:
* **Frame Encryption Key:** $K_{\text{frame}} = \text{BLAKE3-Keyed}(K_{\text{master}}, \text{"ZUR-FRAME-ENCRYPTION-KEY-V1"})$
* **Blind Index Search Key:** $K_{\text{search}} = \text{BLAKE3-Keyed}(K_{\text{master}}, \text{"ZUR-BLIND-INDEX-SEARCH-KEY-V1"})$
* **FastCDC Boundary Key:** $K_{\text{gear}} = \text{BLAKE3-Keyed}(K_{\text{master}}, \text{"ZUR-KEYED-GEAR-TABLE-v1"})$
* **LtHash Seed:** $K_{\text{lthash}} = \text{BLAKE3-Keyed}(K_{\text{master}}, \text{"ZUR-LTHASH16-1024-SEAL-V1"})$

---

## 4. Cryptographic Keyed FastCDC (Boundary Privacy)

Standard Content-Defined Chunking uses a fixed public Gear table $G[256]$. An adversary who knows candidate plaintexts can craft inputs that reveal chunk boundaries or measure file similarity across encrypted archives.

To achieve provable boundary privacy:
1. The 256 64-bit Gear constants are derived from $K_{\text{gear}}$ using the BLAKE3 eXtendable Output Function (XOF):
   $$G_{\text{keyed}}[0..255] = \text{BLAKE3-XOF}(K_{\text{gear}}, \text{length}=2048\text{ bytes})$$
2. Chunk boundaries are calculated via rolling fingerprint:
   $$fp_n = (fp_{n-1} \ll 1) + G_{\text{keyed}}[B_n]$$
3. Dynamic normalization masks test bits $1..=k$ (avoiding bit 0 parity traps).
4. **Security Property:** Without knowledge of $K_{\text{gear}}$, the location of chunk boundaries is pseudorandom and decorrelated across distinct archives.

---

## 5. AEAD Frame Encryption & Nonce Construction

All payload frames (macro-blocks, index pages, page tables) are encrypted using XChaCha20-Poly1305.

### 5.1 Nonce Invariant
To prevent nonce reuse under all crash, salvage, or streaming scenarios:
- A 192-bit nonce $N$ is derived deterministically from:
  $$N = \text{BLAKE3-KDF}(K_{\text{frame}} \mathbin{\Vert} \text{FrameType} \mathbin{\Vert} \text{FrameOffset} \mathbin{\Vert} \text{SequenceNum})[0..24]$$
- Because `FrameOffset` and `SequenceNum` are strictly monotonic in valid streams, no two frames can ever share a nonce.

### 5.2 Authenticated Associated Data (AAD)
The 24-byte Frame Header (`frame_magic`, `frame_type`, `flags`, `frame_len`, `payload_crc32`) serves as the AAD input to XChaCha20-Poly1305. Any tampering with frame metadata or length fields causes Poly1305 authentication failure before decompression.

---

## 6. Post-Quantum Hybrid Digital Signatures (ML-DSA-87 + Ed25519)

Container integrity can be authenticated with a hybrid signature residing in `SIGNATURE` frames (Type `0x07`):
1. **Payload to Sign:** The container's 32-byte BLAKE3 Merkle Root from the trailer index.
2. **Signature Pair:**
   $$\sigma = (\sigma_{\text{Ed25519}}, \sigma_{\text{ML-DSA-87}})$$
3. **Verification Criterion (Strict Conjunction):**
   $$\text{Valid}(\sigma) \iff \text{Ed25519-Verify}(pk_{\text{Ed}}, \text{Root}, \sigma_{\text{Ed25519}}) \land \text{ML-DSA-Verify}(pk_{\text{DSA}}, \text{Root}, \sigma_{\text{ML-DSA-87}})$$
   If either algorithm fails or returns false, the entire container is rejected.

---

## 7. Searchable Symmetric Encryption (Blind Index)

The Blind Index allows zero-knowledge keyword search over encrypted archives.

1. **Tokenization:** Path segments, file names, file extensions, and normalized tokens $T = \{t_1, t_2, \dots, t_m\}$ are extracted.
2. **Trapdoor Hash Function:**
   $$h_j(t_i) = \text{BLAKE3-Keyed}(K_{\text{search}}, t_i \mathbin{\Vert} \text{salt}_j) \pmod{256}$$
3. **Bloom Filter:** A 256-bit bitmask $B$ is initialized to 0. For each token $t_i$ and each hash function $h_j$ ($j \in \{0, 1, 2, 3\}$), bit $h_j(t_i)$ is set to 1.
4. **Search Query:** The user computes the 256-bit trapdoor query mask $Q$ for search term $w$ using $K_{\text{search}}$ and submits $Q$ to the cloud search worker.
5. **Search Evaluation:**
   $$\text{Match}(B, Q) \iff (B \land Q) == Q$$
   Evaluates in a single SIMD AVX2/NEON instruction (`_mm256_and_si256` / `vandq_u8`).
6. **Information Leakage:** The cloud worker learns only whether an entry matches $Q$, without learning $w$, the filename, or $K_{\text{master}}$.

---

## 8. Incremental Homomorphic Seal (LtHash16_1024)

LtHash is an incremental lattice-based hashing scheme operating in the ring $\mathbb{Z}_{2^{16}}^{1024}$ (2,048 bytes).

### 8.1 Element Mapping
Each archive entry $E_i = (\text{name}, \text{size}, \text{hash})$ is projected into a 1,024-dimension vector $V_i \in \mathbb{Z}_{2^{16}}^{1024}$ using BLAKE3 in XOF mode with domain separator $K_{\text{lthash}}$.

### 8.2 Homomorphic Addition and Removal
The master seal $S$ is the component-wise addition modulo $2^{16}$ of all active element vectors:
$$S = \bigoplus_{i=1}^N V_i$$
When file $E_{\text{old}}$ is modified or replaced with $E_{\text{new}}$:
$$S' = S \ominus V(E_{\text{old}}) \oplus V(E_{\text{new}})$$
**Complexity:** $O(1)$ constant time (under 1 microsecond) regardless of archive size or file count.

---

## 9. Cryptographic Bill of Materials (CBOM)

To comply with US Executive Order 14028, NIST SP 800-218 (SSDF), and CycloneDX CBOM standards, every `.zur` container generates a machine-readable CBOM manifest declaring:
- All symmetric and asymmetric cipher suites
- Key encapsulation mechanisms and quantum security bits
- Hash functions and Merkle tree parameters
- Digital signature algorithms and public key fingerprints
- SSE blind index presence and parameters
- Homomorphic seal parameters

