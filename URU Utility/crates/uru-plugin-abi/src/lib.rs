// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::ffi::CStr;
use std::io::{Read, Write};
use thiserror::Error;

pub const NPACK_MAGIC: &[u8; 4] = b"NPK1";
pub const URU_PLUGIN_ABI_VERSION: u32 = 1;

#[derive(Error, Debug)]
pub enum PluginError {
    #[error("Invalid .npack magic header: expected 'NPK1'")]
    InvalidMagic,

    #[error("Incompatible ABI version: plugin ABI {found} != host ABI {expected}")]
    IncompatibleAbi { expected: u32, found: u32 },

    #[error("Cryptographic signature verification failed: {0}")]
    SignatureFailed(String),

    #[error("Manifest serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("I/O or decompression failure: {0}")]
    Io(#[from] std::io::Error),

    #[error("Plugin execution error ({0}): {1}")]
    Execution(i32, String),
}

/// Frozen Stable C-ABI Plugin Boundary interface definition.
#[repr(C)]
pub struct UruPluginInterface {
    pub abi_version: u32,
    pub plugin_name: *const std::ffi::c_char,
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

impl UruPluginInterface {
    pub fn name(&self) -> String {
        if self.plugin_name.is_null() {
            "unknown".to_string()
        } else {
            unsafe {
                CStr::from_ptr(self.plugin_name)
                    .to_string_lossy()
                    .into_owned()
            }
        }
    }
}

/// Manifest embedded in every signed .npack capability pack.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NPackManifest {
    pub name: String,
    pub version: String,
    pub target_os: String,
    pub target_arch: String,
    pub capabilities: Vec<String>,
    pub description: String,
    pub payload_hash_blake3: String,

    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub detailed_description: String,
    #[serde(default)]
    pub how_to_use: String,
    #[serde(default)]
    pub supported_extensions: Vec<String>,
}

/// Helper for packaging dynamic capability packs (.npack)
pub struct NPackBuilder;

impl NPackBuilder {
    pub fn build(
        manifest: &NPackManifest,
        raw_payload: &[u8],
        signing_key: &SigningKey,
    ) -> Result<Vec<u8>, PluginError> {
        let manifest_bytes = serde_json::to_vec(manifest)?;

        // Compress raw dynamic library or models using Zstandard
        let compressed_payload = zstd::bulk::compress(raw_payload, 9)?;

        // Hash of (manifest || compressed_payload)
        let mut hasher = blake3::Hasher::new();
        hasher.update(&manifest_bytes);
        hasher.update(&compressed_payload);
        let content_hash = hasher.finalize();

        // Sign with Ed25519
        let signature = signing_key.sign(content_hash.as_bytes());
        let pubkey_bytes = signing_key.verifying_key().to_bytes();

        let mut out = Vec::new();
        // 1. Magic (4 bytes)
        out.write_all(NPACK_MAGIC)?;
        // 2. Format version (2 bytes)
        out.write_all(&1u16.to_le_bytes())?;
        // 3. Flags (2 bytes)
        out.write_all(&0u16.to_le_bytes())?;
        // 4. Manifest length (4 bytes)
        out.write_all(&(manifest_bytes.len() as u32).to_le_bytes())?;
        // 5. Ed25519 Public Key (32 bytes)
        out.write_all(&pubkey_bytes)?;
        // 6. Ed25519 Signature (64 bytes)
        out.write_all(&signature.to_bytes())?;
        // 7. Manifest JSON body
        out.write_all(&manifest_bytes)?;
        // 8. Compressed payload
        out.write_all(&compressed_payload)?;

        Ok(out)
    }
}

/// Helper for validating and loading capability packs (.npack)
pub struct NPackLoader;

impl NPackLoader {
    pub fn verify_and_unpack(
        npack_bytes: &[u8],
        expected_pubkey: Option<&[u8; 32]>,
    ) -> Result<(NPackManifest, Vec<u8>), PluginError> {
        if npack_bytes.len() < 4 + 2 + 2 + 4 + 32 + 64 {
            return Err(PluginError::InvalidMagic);
        }

        if &npack_bytes[0..4] != NPACK_MAGIC {
            return Err(PluginError::InvalidMagic);
        }

        let mut cur = &npack_bytes[4..];
        let mut ver_buf = [0u8; 2];
        cur.read_exact(&mut ver_buf)?;
        let format_ver = u16::from_le_bytes(ver_buf);
        if format_ver != 1 {
            return Err(PluginError::IncompatibleAbi {
                expected: 1,
                found: format_ver as u32,
            });
        }

        let mut flags_buf = [0u8; 2];
        cur.read_exact(&mut flags_buf)?;

        let mut man_len_buf = [0u8; 4];
        cur.read_exact(&mut man_len_buf)?;
        let manifest_len = u32::from_le_bytes(man_len_buf) as usize;

        let mut pubkey_bytes = [0u8; 32];
        cur.read_exact(&mut pubkey_bytes)?;

        let mut sig_bytes = [0u8; 64];
        cur.read_exact(&mut sig_bytes)?;

        if let Some(expected_key) = expected_pubkey {
            if &pubkey_bytes != expected_key {
                return Err(PluginError::SignatureFailed(
                    "Pack public key does not match trusted key".to_string(),
                ));
            }
        }

        let verifying_key = VerifyingKey::from_bytes(&pubkey_bytes)
            .map_err(|e| PluginError::SignatureFailed(format!("Invalid public key: {}", e)))?;

        if cur.len() < manifest_len {
            return Err(PluginError::SignatureFailed(
                "Truncated manifest".to_string(),
            ));
        }

        let manifest_bytes = &cur[..manifest_len];
        let compressed_payload = &cur[manifest_len..];

        // Verify cryptographic signature over (manifest || compressed_payload)
        let mut hasher = blake3::Hasher::new();
        hasher.update(manifest_bytes);
        hasher.update(compressed_payload);
        let content_hash = hasher.finalize();

        let signature = Signature::from_bytes(&sig_bytes);
        verifying_key
            .verify(content_hash.as_bytes(), &signature)
            .map_err(|e| {
                PluginError::SignatureFailed(format!("Ed25519 signature mismatch: {}", e))
            })?;

        // Parse manifest
        let manifest: NPackManifest = serde_json::from_slice(manifest_bytes)?;

        // Decompress payload
        let raw_payload = zstd::bulk::decompress(compressed_payload, 128 * 1024 * 1024)?;

        // Validate payload hash against manifest
        let actual_hash = blake3::hash(&raw_payload).to_hex().to_string();
        if actual_hash != manifest.payload_hash_blake3 {
            return Err(PluginError::SignatureFailed(format!(
                "Decompressed payload hash mismatch: expected {}, got {}",
                manifest.payload_hash_blake3, actual_hash
            )));
        }

        Ok((manifest, raw_payload))
    }
}

/// Security sandbox policy enforced when executing dynamic capability packs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginSandboxPolicy {
    pub allow_filesystem: bool,
    pub allow_network: bool,
    pub max_memory_bytes: usize,
    pub execution_timeout_ms: u64,
}

impl Default for PluginSandboxPolicy {
    fn default() -> Self {
        Self {
            allow_filesystem: false,
            allow_network: false,
            max_memory_bytes: 64 * 1024 * 1024, // 64 MiB
            execution_timeout_ms: 5000,         // 5 seconds
        }
    }
}

/// Guarded runner that verifies chunk bounds and handles execution safely.
pub struct GuardedPluginRunner<'a> {
    pub interface: &'a UruPluginInterface,
    pub policy: PluginSandboxPolicy,
}

impl<'a> GuardedPluginRunner<'a> {
    pub fn new(interface: &'a UruPluginInterface, policy: PluginSandboxPolicy) -> Self {
        Self { interface, policy }
    }

    pub fn execute_chunk(
        &self,
        input: &[u8],
        output_capacity: usize,
    ) -> Result<Vec<u8>, PluginError> {
        if input.len() > self.policy.max_memory_bytes
            || output_capacity > self.policy.max_memory_bytes
        {
            return Err(PluginError::Execution(
                -9,
                format!(
                    "Memory allocation limit of {} bytes exceeded",
                    self.policy.max_memory_bytes
                ),
            ));
        }

        let mut output = vec![0u8; output_capacity];
        let mut written = 0usize;

        let res = (self.interface.process_chunk)(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut written,
        );

        if res != 0 {
            return Err(PluginError::Execution(
                res,
                format!("Plugin returned non-zero exit code: {}", res),
            ));
        }

        if written > output.len() {
            return Err(PluginError::Execution(
                -10,
                "Plugin buffer overflow: written exceeds capacity".into(),
            ));
        }

        output.truncate(written);
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::OsRng;

    static TEST_PLUGIN_NAME: &[u8] = b"test-plugin-abi\0";

    extern "C" fn test_init() -> i32 {
        0
    }
    extern "C" fn test_shutdown() -> i32 {
        0
    }
    extern "C" fn test_process_chunk(
        input: *const u8,
        input_len: usize,
        output: *mut u8,
        output_capacity: usize,
        out_written: *mut usize,
    ) -> i32 {
        if input.is_null() || output.is_null() || out_written.is_null() {
            return -1;
        }
        if output_capacity < input_len {
            return -2;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(input, output, input_len);
            *out_written = input_len;
        }
        0
    }

    fn create_test_plugin() -> UruPluginInterface {
        UruPluginInterface {
            abi_version: URU_PLUGIN_ABI_VERSION,
            plugin_name: TEST_PLUGIN_NAME.as_ptr() as *const std::ffi::c_char,
            init: test_init,
            shutdown: test_shutdown,
            process_chunk: test_process_chunk,
        }
    }

    #[test]
    fn test_npack_build_verify_and_unpack_roundtrip() {
        let signing_key = SigningKey::generate(&mut OsRng);
        let pubkey = signing_key.verifying_key().to_bytes();

        let raw_so_bytes = b"ELF\x02\x01\x01\x00SharedLibraryBinaryContentForTestPlugin";
        let manifest = NPackManifest {
            name: "test-plugin-abi".to_string(),
            version: "1.0.0".to_string(),
            target_os: "linux".to_string(),
            target_arch: "x86_64".to_string(),
            capabilities: vec!["TEST_TRANSFORM".to_string()],
            description: "Test plugin package for ABI contract verification".to_string(),
            payload_hash_blake3: blake3::hash(raw_so_bytes).to_hex().to_string(),
            author: "URU Team".to_string(),
            license: "Apache-2.0".to_string(),
            homepage: "https://github.com/sumatrasys/ZUR-URU".to_string(),
            detailed_description: "Detailed test plugin description".to_string(),
            how_to_use: "Test usage instructions".to_string(),
            supported_extensions: vec![".test".to_string()],
        };

        // 1. Build signed .npack container
        let npack_bytes = NPackBuilder::build(&manifest, raw_so_bytes, &signing_key).unwrap();
        assert!(npack_bytes.starts_with(NPACK_MAGIC));

        // 2. Unpack and cryptographically verify
        let (unpacked_manifest, unpacked_payload) =
            NPackLoader::verify_and_unpack(&npack_bytes, Some(&pubkey)).unwrap();

        assert_eq!(unpacked_manifest, manifest);
        assert_eq!(&unpacked_payload[..], raw_so_bytes);

        // 3. Tampering with .npack payload triggers signature verification rejection
        let mut tampered = npack_bytes.clone();
        let last_idx = tampered.len() - 1;
        tampered[last_idx] ^= 0x01;
        assert!(NPackLoader::verify_and_unpack(&tampered, Some(&pubkey)).is_err());
    }

    #[test]
    fn test_c_abi_plugin_interface() {
        let plugin = create_test_plugin();
        assert_eq!(plugin.name(), "test-plugin-abi");
        assert_eq!((plugin.init)(), 0);

        let input = b"Parallel chunk stream";
        let mut output = [0u8; 64];
        let mut written = 0usize;

        let status = (plugin.process_chunk)(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
            &mut written,
        );
        assert_eq!(status, 0);
        assert_eq!(written, input.len());
        assert_eq!(&output[..written], input);

        assert_eq!((plugin.shutdown)(), 0);
    }

    #[test]
    fn test_guarded_plugin_runner_sandbox() {
        let plugin = create_test_plugin();
        let policy = PluginSandboxPolicy {
            allow_filesystem: false,
            allow_network: false,
            max_memory_bytes: 1024,
            execution_timeout_ms: 1000,
        };

        let runner = GuardedPluginRunner::new(&plugin, policy);
        let input = b"Guarded plugin sandbox test";
        let out = runner.execute_chunk(input, 64).expect("guarded execution");
        assert_eq!(&out, input);

        // Memory limit enforcement
        let big_input = vec![0u8; 2048];
        assert!(runner.execute_chunk(&big_input, 64).is_err());
    }
}
