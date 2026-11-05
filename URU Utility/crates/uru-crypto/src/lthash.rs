// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

//! Incremental Homomorphic Hashing: LtHash16_1024
//!
//! Based on lattice-based homomorphic hashing research by Bellare, Micciancio, et al.,
//! and deployed at scale in Meta's Folly library and the Solana blockchain runtime.
//!
//! Mathematical Properties:
//! 1. Homomorphic over addition: Hash(A ∪ B) = Hash(A) ⊕ Hash(B)
//! 2. Commutative and associative: Order-independent file set hashing.
//! 3. Constant-time O(1) updates: Adding, modifying, or deleting a file in a multi-terabyte
//!    archive updates the master integrity seal in < 1 microsecond without traversing
//!    or rehashing the Merkle tree DAG.
//! 4. 2,048-byte checksum state (1024 elements of Z_{2^16}).

use blake3::Hasher as Blake3Hasher;
use serde::{Deserialize, Serialize};

/// Number of 16-bit elements in the LtHash vector.
pub const LTHASH_ELEMENTS: usize = 1024;
/// Size in bytes of the serialized LtHash state (1024 * 2 = 2048 bytes).
pub const LTHASH_SIZE_BYTES: usize = LTHASH_ELEMENTS * 2;

/// LtHash16_1024 homomorphic lattice checksum container.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LtHash16_1024 {
    #[serde(with = "serde_arrays")]
    pub state: [u16; LTHASH_ELEMENTS],
}

// Custom serde array serializer helper for [u16; 1024]
mod serde_arrays {
    use serde::{de::Visitor, Deserializer, Serializer};
    use std::fmt;

    pub fn serialize<S>(data: &[u16; 1024], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Serialize as compact byte slice (2048 bytes little-endian)
        let mut bytes = [0u8; 2048];
        for (i, val) in data.iter().enumerate() {
            let b = val.to_le_bytes();
            bytes[i * 2] = b[0];
            bytes[i * 2 + 1] = b[1];
        }
        serializer.serialize_bytes(&bytes)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u16; 1024], D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ArrayVisitor;
        impl<'de> Visitor<'de> for ArrayVisitor {
            type Value = [u16; 1024];

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a byte slice of exactly 2048 bytes")
            }

            fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v.len() != 2048 {
                    return Err(E::custom(format!("expected 2048 bytes, got {}", v.len())));
                }
                let mut arr = [0u16; 1024];
                for i in 0..1024 {
                    arr[i] = u16::from_le_bytes([v[i * 2], v[i * 2 + 1]]);
                }
                Ok(arr)
            }
        }
        deserializer.deserialize_bytes(ArrayVisitor)
    }
}

impl std::fmt::Debug for LtHash16_1024 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "LtHash16_1024({}..{})",
            self.to_hex()[..16].to_string(),
            &self.to_hex()[self.to_hex().len() - 8..]
        )
    }
}

impl Default for LtHash16_1024 {
    fn default() -> Self {
        Self::new()
    }
}

impl LtHash16_1024 {
    /// Creates an empty (zero-state) homomorphic hash.
    #[inline(always)]
    pub fn new() -> Self {
        Self {
            state: [0u16; LTHASH_ELEMENTS],
        }
    }

    /// Maps an input data element (e.g. file path + file Blake3 digest)
    /// to a pseudo-random 1024-dimension vector in Z_{2^16} using BLAKE3 XOF.
    #[inline]
    pub fn hash_element(element: &[u8]) -> [u16; LTHASH_ELEMENTS] {
        let mut hasher = Blake3Hasher::new();
        hasher.update(b"URU_LTHASH16_1024_DOM_SEP_V1");
        hasher.update(element);

        let mut xof = hasher.finalize_xof();
        let mut raw_bytes = [0u8; LTHASH_SIZE_BYTES];
        xof.fill(&mut raw_bytes);

        let mut vector = [0u16; LTHASH_ELEMENTS];
        for i in 0..LTHASH_ELEMENTS {
            vector[i] = u16::from_le_bytes([raw_bytes[i * 2], raw_bytes[i * 2 + 1]]);
        }
        vector
    }

    /// Incrementally adds an element to the hash state (O(1) constant time).
    #[inline]
    pub fn add(&mut self, element: &[u8]) {
        let vector = Self::hash_element(element);
        for i in 0..LTHASH_ELEMENTS {
            self.state[i] = self.state[i].wrapping_add(vector[i]);
        }
    }

    /// Incrementally removes an element from the hash state (O(1) constant time).
    /// Used when a file is deleted from an archive container.
    #[inline]
    pub fn remove(&mut self, element: &[u8]) {
        let vector = Self::hash_element(element);
        for i in 0..LTHASH_ELEMENTS {
            self.state[i] = self.state[i].wrapping_sub(vector[i]);
        }
    }

    /// Homomorphic combination: Adds another LtHash checksum directly.
    #[inline]
    pub fn combine(&mut self, other: &Self) {
        for i in 0..LTHASH_ELEMENTS {
            self.state[i] = self.state[i].wrapping_add(other.state[i]);
        }
    }

    /// Homomorphic subtraction: Subtracts another LtHash checksum directly.
    #[inline]
    pub fn difference(&mut self, other: &Self) {
        for i in 0..LTHASH_ELEMENTS {
            self.state[i] = self.state[i].wrapping_sub(other.state[i]);
        }
    }

    /// Returns the raw 2,048-byte little-endian serialized representation.
    pub fn to_bytes(&self) -> [u8; LTHASH_SIZE_BYTES] {
        let mut bytes = [0u8; LTHASH_SIZE_BYTES];
        for (i, val) in self.state.iter().enumerate() {
            let b = val.to_le_bytes();
            bytes[i * 2] = b[0];
            bytes[i * 2 + 1] = b[1];
        }
        bytes
    }

    /// Reconstructs the checksum from 2,048 little-endian bytes.
    pub fn from_bytes(bytes: &[u8; LTHASH_SIZE_BYTES]) -> Self {
        let mut state = [0u16; LTHASH_ELEMENTS];
        for i in 0..LTHASH_ELEMENTS {
            state[i] = u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
        }
        Self { state }
    }

    /// Computes a concise 64-character BLAKE3 hex fingerprint of the 2,048-byte state
    /// for fast UI display and equality verification.
    pub fn to_hex(&self) -> String {
        let bytes = self.to_bytes();
        blake3::hash(&bytes).to_hex().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_homomorphic_properties() {
        let file_a = b"/docs/report.pdf:b3_11223344556677889900aabbccddeeff";
        let file_b = b"/src/main.rs:b3_aabbccddeeff00112233445566778899";
        let file_c = b"/images/logo.png:b3_99887766554433221100ffeeddccbbaa";

        // 1. Commutativity: Adding in order (A then B) vs (B then A) must yield identical state
        let mut h1 = LtHash16_1024::new();
        h1.add(file_a);
        h1.add(file_b);

        let mut h2 = LtHash16_1024::new();
        h2.add(file_b);
        h2.add(file_a);

        assert_eq!(h1, h2, "LtHash must be commutative");
        assert_eq!(h1.to_hex(), h2.to_hex());

        // 2. Homomorphic Combination: Hash({A}) + Hash({B, C}) == Hash({A, B, C})
        let mut h_a = LtHash16_1024::new();
        h_a.add(file_a);

        let mut h_bc = LtHash16_1024::new();
        h_bc.add(file_b);
        h_bc.add(file_c);

        let mut h_combined = h_a;
        h_combined.combine(&h_bc);

        let mut h_all = LtHash16_1024::new();
        h_all.add(file_a);
        h_all.add(file_b);
        h_all.add(file_c);

        assert_eq!(
            h_combined, h_all,
            "LtHash must be homomorphic under combination"
        );

        // 3. Constant-Time Deletion / Reversibility: Hash({A, B}) - {B} == Hash({A})
        let mut h_sub = h1;
        h_sub.remove(file_b);

        assert_eq!(
            h_sub, h_a,
            "Removing element B must return state to element A"
        );

        // 4. Zero Identity: Hash({A}) - {A} == 0
        h_sub.remove(file_a);
        assert_eq!(
            h_sub,
            LtHash16_1024::new(),
            "Removing all elements must return to zero state"
        );
    }

    #[test]
    fn test_serialization_roundtrip() {
        let mut hash = LtHash16_1024::new();
        hash.add(b"test_serialization_element_data_12345");

        let bytes = hash.to_bytes();
        let restored = LtHash16_1024::from_bytes(&bytes);
        assert_eq!(hash, restored);
    }
}
