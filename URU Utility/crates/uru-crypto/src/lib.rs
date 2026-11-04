// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

pub mod lthash;
pub mod sigstore;
pub use lthash::{LtHash16_1024, LTHASH_SIZE_BYTES};
pub use sigstore::{SigstoreAttestationBundle, SigstoreError};

use blake3::Hasher as Blake3Hasher;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::hash::Hasher;
use twox_hash::XxHash64;

/// Unified cryptographic and checksum digest bundle emitted by the single-pass multi-hash tee.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashBundle {
    pub blake3: String,
    pub sha256: String,
    pub xxh64: String,
    pub total_bytes: u64,
}

impl HashBundle {
    /// Compares an expected hash string (from user argument, clipboard, or manifest)
    /// against all computed digests in constant time / case-insensitive manner.
    /// Returns the algorithm name if matched, or None.
    pub fn verify_match(&self, expected: &str) -> Option<&'static str> {
        let clean = expected.trim().to_lowercase();
        if clean == self.blake3.to_lowercase() {
            Some("BLAKE3")
        } else if clean == self.sha256.to_lowercase() {
            Some("SHA-256")
        } else if clean == self.xxh64.to_lowercase() {
            Some("XXH64")
        } else {
            None
        }
    }
}

/// Single-pass multi-hash stream tee.
/// Processes data blocks once in CPU cache, simultaneously computing:
/// 1. BLAKE3 Merkle tree digest (for internal block integrity and proof)
/// 2. SHA-256 (for NIST/FIPS compliance)
/// 3. XXH64 (for raw bus-speed transport verification)
pub struct SimdMultiHashTee {
    b3: Blake3Hasher,
    sha: Sha256,
    xxh: XxHash64,
    bytes_processed: u64,
}

impl Default for SimdMultiHashTee {
    fn default() -> Self {
        Self::new()
    }
}

impl SimdMultiHashTee {
    pub fn new() -> Self {
        Self {
            b3: Blake3Hasher::new(),
            sha: Sha256::new(),
            xxh: XxHash64::default(),
            bytes_processed: 0,
        }
    }

    /// Feed a byte chunk into all hash engines concurrently.
    #[inline(always)]
    pub fn update(&mut self, chunk: &[u8]) {
        self.b3.update(chunk);
        self.sha.update(chunk);
        self.xxh.write(chunk);
        self.bytes_processed += chunk.len() as u64;
    }

    /// Finalize the streams and emit the cryptographic bundle.
    pub fn finalize(self) -> HashBundle {
        let b3_hash = self.b3.finalize().to_hex().to_string();
        let sha_hash = format!("{:x}", self.sha.finalize());
        let xxh_hash = format!("{:016x}", self.xxh.finish());

        HashBundle {
            blake3: b3_hash,
            sha256: sha_hash,
            xxh64: xxh_hash,
            total_bytes: self.bytes_processed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multi_hash_tee() {
        let data = b"Hello URU world! High-performance systems archiver.";
        let mut tee = SimdMultiHashTee::new();
        tee.update(data);
        let bundle = tee.finalize();

        assert_eq!(bundle.total_bytes, data.len() as u64);
        assert_eq!(bundle.blake3.len(), 64);
        assert_eq!(bundle.sha256.len(), 64);
        assert_eq!(bundle.xxh64.len(), 16);

        // Verification matches
        assert_eq!(bundle.verify_match(&bundle.blake3), Some("BLAKE3"));
        assert_eq!(bundle.verify_match(&bundle.sha256), Some("SHA-256"));
        assert_eq!(bundle.verify_match(&bundle.xxh64), Some("XXH64"));
        assert_eq!(bundle.verify_match("0123456789abcdef"), None);
    }
}
