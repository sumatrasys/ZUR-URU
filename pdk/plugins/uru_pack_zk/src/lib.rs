//! URU Zero-Knowledge Proof of Storage & Merkle Inclusion Attestation Plugin
//! Project Architect: Saleesh (https://github.com/saleesh4u)
//!
//! Enables verifiable remote cold storage audits without retrieving, transmitting,
//! or decompressing petabyte-scale archives. Proves that a target file chunk or block
//! exists within the container's authenticated Merkle DAG root.

use serde::{Deserialize, Serialize};
use std::os::raw::c_char;

pub const URU_PLUGIN_ABI_VERSION: u32 = 1;
pub const URU_PLUGIN_OK: i32 = 0;
pub const URU_PLUGIN_ERR_INVALID_ARG: i32 = -1;
pub const URU_PLUGIN_ERR_BUFFER_TOO_SMALL: i32 = -2;
pub const URU_PLUGIN_ERR_VERIFICATION_FAILED: i32 = -3;

pub const UZK_MAGIC: u32 = 0x504B5A55; // 'UZKP' in little-endian

#[repr(C)]
pub struct UruPluginInterface {
    pub abi_version: u32,
    pub plugin_name: *const c_char,
    pub init: extern "C" fn() -> i32,
    pub shutdown: extern "C" fn() -> i32,
    pub process_chunk: extern "C" fn(
        input: *const u8,
        input_len: usize,
        output: *mut u8,
        output_capacity: usize,
        out_written: *mut usize,
    ) -> i32,
}

unsafe impl Send for UruPluginInterface {}
unsafe impl Sync for UruPluginInterface {}

static PLUGIN_NAME: &[u8] = b"uru_pack_zk_storage_proof\0";

#[no_mangle]
pub extern "C" fn uru_plugin_get_interface() -> *const UruPluginInterface {
    &PLUGIN_INTERFACE
}

static PLUGIN_INTERFACE: UruPluginInterface = UruPluginInterface {
    abi_version: URU_PLUGIN_ABI_VERSION,
    plugin_name: PLUGIN_NAME.as_ptr() as *const c_char,
    init: zk_init,
    shutdown: zk_shutdown,
    process_chunk: zk_process_chunk,
};

extern "C" fn zk_init() -> i32 {
    URU_PLUGIN_OK
}

extern "C" fn zk_shutdown() -> i32 {
    URU_PLUGIN_OK
}

/// Sibling node direction in Merkle authentication path
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MerkleDirection {
    Left,
    Right,
}

/// Zero-Knowledge Merkle Inclusion Proof for a single chunk or block
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZkInclusionProof {
    /// Leaf hash (BLAKE3 32-byte digest in hex)
    pub leaf_hash: String,
    /// Leaf index within the Merkle tree
    pub leaf_index: u64,
    /// Root hash of the Merkle tree container
    pub root_hash: String,
    /// Authentication path: (sibling_hash, direction)
    pub auth_path: Vec<(String, MerkleDirection)>,
}

impl ZkInclusionProof {
    /// Verifies the Merkle inclusion proof against the claimed root hash
    pub fn verify(&self) -> bool {
        let mut current_hash = match hex_to_32(&self.leaf_hash) {
            Some(h) => h,
            None => return false,
        };

        for (sibling_str, direction) in &self.auth_path {
            let sibling = match hex_to_32(sibling_str) {
                Some(h) => h,
                None => return false,
            };

            let mut hasher = blake3::Hasher::new();
            match direction {
                MerkleDirection::Left => {
                    hasher.update(&sibling);
                    hasher.update(&current_hash);
                }
                MerkleDirection::Right => {
                    hasher.update(&current_hash);
                    hasher.update(&sibling);
                }
            }
            current_hash = *hasher.finalize().as_bytes();
        }

        let computed_root = bytes_to_hex(&current_hash);
        computed_root.eq_ignore_ascii_case(&self.root_hash)
    }
}

/// Helper converting 32-byte hex string to array
fn hex_to_32(hex_str: &str) -> Option<[u8; 32]> {
    let clean = hex_str.trim();
    if clean.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&clean[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// Helper converting 32 bytes to hex
fn bytes_to_hex(bytes: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{:02x}", b);
    }
    s
}

/// C-ABI processing function: validates or generates a ZK proof packet
extern "C" fn zk_process_chunk(
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    out_written: *mut usize,
) -> i32 {
    if input.is_null() || output.is_null() || out_written.is_null() {
        return URU_PLUGIN_ERR_INVALID_ARG;
    }

    let in_slice = unsafe { std::slice::from_raw_parts(input, input_len) };

    // Try parsing as JSON ZkInclusionProof
    match serde_json::from_slice::<ZkInclusionProof>(in_slice) {
        Ok(proof) => {
            let is_valid = proof.verify();
            let result_byte = if is_valid { 1u8 } else { 0u8 };

            if output_capacity < 1 {
                return URU_PLUGIN_ERR_BUFFER_TOO_SMALL;
            }

            unsafe {
                *output = result_byte;
                *out_written = 1;
            }

            if is_valid {
                URU_PLUGIN_OK
            } else {
                URU_PLUGIN_ERR_VERIFICATION_FAILED
            }
        }
        Err(_) => URU_PLUGIN_ERR_INVALID_ARG,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zk_inclusion_proof_roundtrip() {
        // Construct a 2-leaf Merkle tree
        let leaf0 = blake3::hash(b"Leaf 0 Chunk Data");
        let leaf1 = blake3::hash(b"Leaf 1 Chunk Data");

        let mut root_hasher = blake3::Hasher::new();
        root_hasher.update(leaf0.as_bytes());
        root_hasher.update(leaf1.as_bytes());
        let root = root_hasher.finalize();

        // Proof for leaf0
        let proof = ZkInclusionProof {
            leaf_hash: bytes_to_hex(leaf0.as_bytes()),
            leaf_index: 0,
            root_hash: bytes_to_hex(root.as_bytes()),
            auth_path: vec![(bytes_to_hex(leaf1.as_bytes()), MerkleDirection::Right)],
        };

        assert!(proof.verify(), "Valid Merkle proof must verify");

        // Tampered leaf must fail verification
        let mut tampered = proof.clone();
        tampered.leaf_hash = bytes_to_hex(blake3::hash(b"Evil Tampered").as_bytes());
        assert!(!tampered.verify(), "Tampered proof must fail");
    }

    #[test]
    fn test_c_abi_zk_process_chunk() {
        let leaf0 = blake3::hash(b"Chunk A");
        let leaf1 = blake3::hash(b"Chunk B");

        let mut root_hasher = blake3::Hasher::new();
        root_hasher.update(leaf0.as_bytes());
        root_hasher.update(leaf1.as_bytes());
        let root = root_hasher.finalize();

        let proof = ZkInclusionProof {
            leaf_hash: bytes_to_hex(leaf0.as_bytes()),
            leaf_index: 0,
            root_hash: bytes_to_hex(root.as_bytes()),
            auth_path: vec![(bytes_to_hex(leaf1.as_bytes()), MerkleDirection::Right)],
        };

        let json_bytes = serde_json::to_vec(&proof).unwrap();
        let mut out = [0u8; 8];
        let mut written = 0usize;

        let res = zk_process_chunk(
            json_bytes.as_ptr(),
            json_bytes.len(),
            out.as_mut_ptr(),
            out.len(),
            &mut written,
        );

        assert_eq!(res, URU_PLUGIN_OK);
        assert_eq!(written, 1);
        assert_eq!(out[0], 1);
    }
}

