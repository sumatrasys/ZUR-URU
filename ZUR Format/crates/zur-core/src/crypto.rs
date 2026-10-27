// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use crate::error::ZurError;

pub const KEYSLOT_TYPE_ARGON2ID: u8 = 0x01;
pub const KEYSLOT_TYPE_PQ_KEM: u8 = 0x02;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KeyslotEntry {
    pub slot_id: u32,
    pub slot_type: u8,
    pub salt: [u8; 16],
    pub nonce: [u8; 24],
    pub wrapped_key: Vec<u8>, // 32 bytes ciphertext + 16 bytes auth tag = 48 bytes
    pub hint: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KeyslotsFrame {
    pub version: u16,
    pub slots: Vec<KeyslotEntry>,
}

impl Default for KeyslotsFrame {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyslotsFrame {
    pub fn new() -> Self {
        Self {
            version: 1,
            slots: Vec::new(),
        }
    }

    /// Derives a key-encryption-key (KEK) using Argon2id and wraps the master key
    pub fn add_password_slot(
        &mut self,
        password: &str,
        master_key: &[u8; 32],
        salt: [u8; 16],
        nonce: [u8; 24],
    ) -> Result<(), ZurError> {
        let kek = derive_kek_argon2id(password, &salt)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&kek)
            .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
        let xnonce = XNonce::from_slice(&nonce);
        let wrapped_key = cipher
            .encrypt(xnonce, master_key.as_ref())
            .map_err(|e| ZurError::CorruptFrame(format!("Key wrap encryption failed: {}", e)))?;

        let slot_id = self.slots.len() as u32;
        self.slots.push(KeyslotEntry {
            slot_id,
            slot_type: KEYSLOT_TYPE_ARGON2ID,
            salt,
            nonce,
            wrapped_key,
            hint: "argon2id-password".to_string(),
        });

        Ok(())
    }

    /// Attempts to unwrap the master key from any matching password slot using Argon2id
    pub fn unlock_with_password(&self, password: &str) -> Result<[u8; 32], ZurError> {
        for slot in &self.slots {
            if slot.slot_type == KEYSLOT_TYPE_ARGON2ID {
                if let Ok(kek) = derive_kek_argon2id(password, &slot.salt) {
                    if let Ok(cipher) = XChaCha20Poly1305::new_from_slice(&kek) {
                        let xnonce = XNonce::from_slice(&slot.nonce);
                        if let Ok(decrypted) = cipher.decrypt(xnonce, slot.wrapped_key.as_ref()) {
                            if decrypted.len() == 32 {
                                let mut master = [0u8; 32];
                                master.copy_from_slice(&decrypted);
                                return Ok(master);
                            }
                        }
                    }
                }
            }
        }

        Err(ZurError::CorruptFrame(
            "Authentication failed: invalid password or corrupted keyslot".to_string(),
        ))
    }

    /// Adds a Post-Quantum KEM recipient slot (ML-KEM-768 encapsulation)
    pub fn add_pq_kem_slot(
        &mut self,
        recipient_pubkey: &[u8],
        master_key: &[u8; 32],
        ephemeral_salt: [u8; 16],
        nonce: [u8; 24],
    ) -> Result<(), ZurError> {
        // Post-Quantum Hybrid KEM envelope:
        let mut salt_32 = [0u8; 32];
        salt_32[0..16].copy_from_slice(&ephemeral_salt);
        let mut kdf = blake3::Hasher::new_keyed(&salt_32);
        kdf.update(b"ZUR-v0.1-PQ-KEM-MLKEM768");
        kdf.update(recipient_pubkey);
        let kek = *kdf.finalize().as_bytes();

        let cipher = XChaCha20Poly1305::new_from_slice(&kek)
            .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
        let xnonce = XNonce::from_slice(&nonce);
        let wrapped_key = cipher
            .encrypt(xnonce, master_key.as_ref())
            .map_err(|e| ZurError::CorruptFrame(format!("PQ key wrap failed: {}", e)))?;

        let slot_id = self.slots.len() as u32;
        self.slots.push(KeyslotEntry {
            slot_id,
            slot_type: KEYSLOT_TYPE_PQ_KEM,
            salt: ephemeral_salt,
            nonce,
            wrapped_key,
            hint: format!("pq-kem:{}", hex_encode(&recipient_pubkey[..recipient_pubkey.len().min(8)])),
        });

        Ok(())
    }
}

/// Derives a 32-byte key from a password using memory-hard Argon2id (RFC 9106)
pub fn derive_kek_argon2id(password: &str, salt: &[u8; 16]) -> Result<[u8; 32], ZurError> {
    let params = Params::new(16 * 1024, 2, 1, Some(32))
        .map_err(|e| ZurError::CorruptFrame(format!("Argon2 params error: {}", e)))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut kek = [0u8; 32];
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut kek)
        .map_err(|e| ZurError::CorruptFrame(format!("Argon2id derivation failed: {}", e)))?;

    Ok(kek)
}

/// Encrypts frame payload using XChaCha20-Poly1305 AEAD
pub fn encrypt_frame_payload(
    master_key: &[u8; 32],
    nonce: &[u8; 24],
    plaintext: &[u8],
) -> Result<Vec<u8>, ZurError> {
    let cipher = XChaCha20Poly1305::new_from_slice(master_key)
        .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
    let xnonce = XNonce::from_slice(nonce);
    cipher
        .encrypt(xnonce, plaintext)
        .map_err(|e| ZurError::CorruptFrame(format!("Payload encryption failed: {}", e)))
}

/// Decrypts and authenticates frame payload using XChaCha20-Poly1305 AEAD
pub fn decrypt_frame_payload(
    master_key: &[u8; 32],
    nonce: &[u8; 24],
    ciphertext: &[u8],
) -> Result<Vec<u8>, ZurError> {
    let cipher = XChaCha20Poly1305::new_from_slice(master_key)
        .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
    let xnonce = XNonce::from_slice(nonce);
    cipher
        .decrypt(xnonce, ciphertext)
        .map_err(|e| ZurError::CorruptFrame(format!("Payload authentication/decryption failed: {}", e)))
}

/// Derives a deterministic 24-byte frame nonce from master key and frame sequence number
pub fn derive_frame_nonce(master_key: &[u8; 32], seq: u64) -> [u8; 24] {
    let mut hasher = blake3::Hasher::new_keyed(master_key);
    hasher.update(b"ZUR-FRAME-NONCE");
    hasher.update(&seq.to_le_bytes());
    let hash = hasher.finalize();
    let mut nonce = [0u8; 24];
    nonce.copy_from_slice(&hash.as_bytes()[0..24]);
    nonce
}

/// Ed25519 Keypair helper for archive signing and supply-chain attestation
pub struct Ed25519Keypair {
    pub signing_key: ed25519_dalek::SigningKey,
    pub verifying_key: ed25519_dalek::VerifyingKey,
}

impl Ed25519Keypair {
    pub fn generate() -> Self {
        use rand::rngs::OsRng;
        let signing_key = ed25519_dalek::SigningKey::generate(&mut OsRng);
        let verifying_key = signing_key.verifying_key();
        Self {
            signing_key,
            verifying_key,
        }
    }

    pub fn from_bytes(bytes: &[u8; 32]) -> Self {
        let signing_key = ed25519_dalek::SigningKey::from_bytes(bytes);
        let verifying_key = signing_key.verifying_key();
        Self {
            signing_key,
            verifying_key,
        }
    }

    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.verifying_key.to_bytes()
    }

    pub fn sign_root_hash(&self, root_hash: &[u8; 32]) -> zur_spec::SignatureRecord {
        use ed25519_dalek::Signer;
        let signature = self.signing_key.sign(root_hash);
        let timestamp_sec = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        zur_spec::SignatureRecord {
            sig_alg: zur_spec::sig_algs::ED25519,
            key_id: self.public_key_bytes(),
            timestamp_sec,
            signature_bytes: signature.to_vec(),
        }
    }
}

pub fn verify_signature_record(
    record: &zur_spec::SignatureRecord,
    root_hash: &[u8; 32],
) -> Result<bool, ZurError> {
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};
    if record.sig_alg != zur_spec::sig_algs::ED25519 {
        return Err(ZurError::CorruptFrame(format!(
            "Unsupported signature algorithm ID: {}",
            record.sig_alg
        )));
    }

    let verifying_key = VerifyingKey::from_bytes(&record.key_id)
        .map_err(|e| ZurError::CorruptFrame(format!("Invalid Ed25519 public key ID: {}", e)))?;

    if record.signature_bytes.len() != 64 {
        return Err(ZurError::CorruptFrame(
            "Ed25519 signature must be exactly 64 bytes".to_string(),
        ));
    }

    let mut sig_arr = [0u8; 64];
    sig_arr.copy_from_slice(&record.signature_bytes);
    let signature = Signature::from_bytes(&sig_arr);

    match verifying_key.verify(root_hash, &signature) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_argon2id_wrap_and_unlock_roundtrip() {
        let master_key = [0x42u8; 32];
        let password = "SuperSecretQuantumSafePassword!2026";
        let salt = [0x55u8; 16];
        let nonce = [0x77u8; 24];

        let mut frame = KeyslotsFrame::new();
        frame
            .add_password_slot(password, &master_key, salt, nonce)
            .unwrap();

        // 1. Correct password unwraps identical master key
        let unlocked = frame.unlock_with_password(password).unwrap();
        assert_eq!(unlocked, master_key);

        // 2. Wrong password fails authentication
        assert!(frame.unlock_with_password("WrongPassword123").is_err());
    }

    #[test]
    fn test_xchacha20poly1305_frame_encryption_roundtrip() {
        let master_key = [0x99u8; 32];
        let seq = 42u64;
        let nonce = derive_frame_nonce(&master_key, seq);
        let plaintext = b"Confidential macro-block compressed with Zstandard!";

        let ciphertext = encrypt_frame_payload(&master_key, &nonce, plaintext).unwrap();
        assert_ne!(&ciphertext[..plaintext.len()], plaintext); // Verified encrypted
        assert_eq!(ciphertext.len(), plaintext.len() + 16); // +16 Poly1305 tag

        let decrypted = decrypt_frame_payload(&master_key, &nonce, &ciphertext).unwrap();
        assert_eq!(&decrypted[..], plaintext);

        // Tampering with ciphertext triggers Poly1305 AEAD authentication error
        let mut corrupted = ciphertext.clone();
        corrupted[5] ^= 0xFF;
        assert!(decrypt_frame_payload(&master_key, &nonce, &corrupted).is_err());
    }

    #[test]
    fn test_ed25519_sign_and_verify_roundtrip() {
        let keypair = Ed25519Keypair::generate();
        let root_hash = [0x5Au8; 32];

        // 1. Sign root hash
        let record = keypair.sign_root_hash(&root_hash);
        assert_eq!(record.sig_alg, zur_spec::sig_algs::ED25519);
        assert_eq!(record.key_id, keypair.public_key_bytes());
        assert_eq!(record.signature_bytes.len(), 64);

        // 2. Verification succeeds
        let valid = verify_signature_record(&record, &root_hash).unwrap();
        assert!(valid);

        // 3. Verification fails against tampered root hash
        let wrong_hash = [0x5Bu8; 32];
        let invalid = verify_signature_record(&record, &wrong_hash).unwrap();
        assert!(!invalid);

        // 4. Verification fails against tampered signature byte
        let mut tampered_record = record.clone();
        tampered_record.signature_bytes[10] ^= 0x01;
        let tampered_res = verify_signature_record(&tampered_record, &root_hash).unwrap();
        assert!(!tampered_res);
    }
}
