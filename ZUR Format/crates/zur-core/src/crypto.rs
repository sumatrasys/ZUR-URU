// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::error::ZurError;
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit as AeadKeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use ml_kem::{Decapsulate, KeyExport};
use serde::{Deserialize, Serialize};
use x25519_dalek::{PublicKey as X25519Public, StaticSecret as X25519Secret};

pub const KEYSLOT_TYPE_ARGON2ID: u8 = 0x01;
pub const KEYSLOT_TYPE_PQ_HYBRID: u8 = 0x02;
pub const KEYSLOT_TYPE_PQ_HYBRID_PASSWORD: u8 = 0x03;

/// 1216-byte Post-Quantum Hybrid Recipient Public Key (ML-KEM-768 + X25519)
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PqHybridPublicKey {
    pub ml_kem_ek_bytes: Vec<u8>, // 1184 bytes NIST FIPS 203 ML-KEM-768 encapsulation key
    pub x25519_pk: [u8; 32],      // 32 bytes X25519 ECDH public key
}

impl PqHybridPublicKey {
    pub fn encapsulate_hybrid_kek(
        &self,
        salt: &[u8; 16],
    ) -> Result<(Vec<u8>, [u8; 32], [u8; 32]), ZurError> {
        use rand::Rng;

        // 1. Classical X25519 Ephemeral Key Exchange
        let mut eph_secret_bytes = [0u8; 32];
        rand::thread_rng().fill(&mut eph_secret_bytes);
        let eph_secret = X25519Secret::from(eph_secret_bytes);
        let eph_pk = X25519Public::from(&eph_secret);
        let recipient_pk = X25519Public::from(self.x25519_pk);
        let ss_x25519 = eph_secret.diffie_hellman(&recipient_pk);

        // 2. Post-Quantum ML-KEM-768 Encapsulation
        if self.ml_kem_ek_bytes.len() != 1184 {
            return Err(ZurError::CorruptFrame(format!(
                "Invalid ML-KEM-768 public key length: expected 1184, found {}",
                self.ml_kem_ek_bytes.len()
            )));
        }
        let mut ek_arr = [0u8; 1184];
        ek_arr.copy_from_slice(&self.ml_kem_ek_bytes);
        let ek = ml_kem::ml_kem_768::EncapsulationKey::new(&ek_arr.into())
            .map_err(|e| ZurError::CorruptFrame(format!("Invalid ML-KEM-768 key: {:?}", e)))?;

        let mut m = [0u8; 32];
        rand::thread_rng().fill(&mut m);
        let (ct_mlkem, ss_mlkem) = ek.encapsulate_deterministic(&m.into());

        let eph_pk_bytes = *eph_pk.as_bytes();
        let ct_bytes = ct_mlkem.as_slice().to_vec();

        // 3. Combine classical + post-quantum shared secrets via BLAKE3-KDF
        let kek = derive_hybrid_kek(
            salt,
            ss_mlkem.as_slice(),
            ss_x25519.as_bytes(),
            &eph_pk_bytes,
        );

        Ok((ct_bytes, eph_pk_bytes, kek))
    }
}

/// 96-byte Post-Quantum Hybrid Private Keypair Seed (64 bytes ML-KEM + 32 bytes X25519)
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PqHybridKeypair {
    pub ml_kem_seed: Vec<u8>, // 64 bytes
    pub x25519_secret: [u8; 32],
}

impl PqHybridKeypair {
    pub fn generate() -> Self {
        use rand::Rng;
        let mut ml_kem_seed = vec![0u8; 64];
        let mut x25519_secret = [0u8; 32];
        rand::thread_rng().fill(&mut ml_kem_seed[..]);
        rand::thread_rng().fill(&mut x25519_secret);
        Self {
            ml_kem_seed,
            x25519_secret,
        }
    }

    pub fn public_key(&self) -> PqHybridPublicKey {
        let mut seed_arr = [0u8; 64];
        seed_arr.copy_from_slice(&self.ml_kem_seed[0..64]);
        let dk = ml_kem::ml_kem_768::DecapsulationKey::from_seed(seed_arr.into());
        let ek = dk.encapsulation_key();
        let ek_bytes = ek.to_bytes().to_vec();

        let sk = X25519Secret::from(self.x25519_secret);
        let pk = X25519Public::from(&sk);

        PqHybridPublicKey {
            ml_kem_ek_bytes: ek_bytes,
            x25519_pk: *pk.as_bytes(),
        }
    }

    pub fn decapsulate_hybrid_kek(
        &self,
        eph_x25519_pk: &[u8; 32],
        ct_mlkem: &[u8],
        salt: &[u8; 16],
    ) -> Result<[u8; 32], ZurError> {
        // 1. Classical X25519 ECDH
        let sk = X25519Secret::from(self.x25519_secret);
        let eph_pk = X25519Public::from(*eph_x25519_pk);
        let ss_x25519 = sk.diffie_hellman(&eph_pk);

        // 2. Post-Quantum ML-KEM-768 Decapsulation
        if ct_mlkem.len() != 1088 {
            return Err(ZurError::CorruptFrame(format!(
                "Invalid ML-KEM-768 ciphertext length: expected 1088, found {}",
                ct_mlkem.len()
            )));
        }
        let mut seed_arr = [0u8; 64];
        seed_arr.copy_from_slice(&self.ml_kem_seed[0..64]);
        let dk = ml_kem::ml_kem_768::DecapsulationKey::from_seed(seed_arr.into());
        let mut ct_arr = [0u8; 1088];
        ct_arr.copy_from_slice(ct_mlkem);
        let ss_mlkem = dk.decapsulate(&ct_arr.into());

        // 3. Derive combined hybrid KEK
        Ok(derive_hybrid_kek(
            salt,
            ss_mlkem.as_slice(),
            ss_x25519.as_bytes(),
            eph_x25519_pk,
        ))
    }
}

/// Combines classical X25519 shared secret with NIST FIPS 203 ML-KEM-768 shared secret
pub fn derive_hybrid_kek(
    salt: &[u8; 16],
    ss_mlkem: &[u8],
    ss_x25519: &[u8],
    eph_x25519_pk: &[u8; 32],
) -> [u8; 32] {
    let mut salt_32 = [0u8; 32];
    salt_32[0..16].copy_from_slice(salt);
    let mut hasher = blake3::Hasher::new_keyed(&salt_32);
    hasher.update(b"ZUR-v0.3-PQ-HYBRID-MLKEM768-X25519");
    hasher.update(ss_mlkem);
    hasher.update(ss_x25519);
    hasher.update(eph_x25519_pk);
    *hasher.finalize().as_bytes()
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KeyslotEntry {
    pub slot_id: u32,
    pub slot_type: u8,
    pub salt: [u8; 16],
    pub nonce: [u8; 24],
    pub wrapped_key: Vec<u8>,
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

    /// Adds a Post-Quantum Recipient slot using ML-KEM-768 + X25519 Hybrid Encapsulation
    pub fn add_pq_hybrid_slot(
        &mut self,
        recipient: &PqHybridPublicKey,
        master_key: &[u8; 32],
        salt: [u8; 16],
        nonce: [u8; 24],
    ) -> Result<(), ZurError> {
        let (ct_mlkem, eph_pk, kek) = recipient.encapsulate_hybrid_kek(&salt)?;

        let cipher = XChaCha20Poly1305::new_from_slice(&kek)
            .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
        let xnonce = XNonce::from_slice(&nonce);
        let encrypted_mk = cipher
            .encrypt(xnonce, master_key.as_ref())
            .map_err(|e| ZurError::CorruptFrame(format!("PQ key wrap failed: {}", e)))?;

        let mut wrapped_key = Vec::with_capacity(32 + ct_mlkem.len() + encrypted_mk.len());
        wrapped_key.extend_from_slice(&eph_pk);
        wrapped_key.extend_from_slice(&ct_mlkem);
        wrapped_key.extend_from_slice(&encrypted_mk);

        let slot_id = self.slots.len() as u32;
        self.slots.push(KeyslotEntry {
            slot_id,
            slot_type: KEYSLOT_TYPE_PQ_HYBRID,
            salt,
            nonce,
            wrapped_key,
            hint: format!("pq-hybrid:{}", hex_encode(&recipient.x25519_pk[..8])),
        });

        Ok(())
    }

    /// Adds a Post-Quantum Password slot (Argon2id + ML-KEM-768 + X25519 Dual Vault)
    pub fn add_pq_password_slot(
        &mut self,
        password: &str,
        master_key: &[u8; 32],
        salt: [u8; 16],
        nonce: [u8; 24],
    ) -> Result<(), ZurError> {
        // 1. Generate ephemeral PQ keypair
        let pq_keypair = PqHybridKeypair::generate();
        let pq_pub = pq_keypair.public_key();

        // 2. Encapsulate master key via PQ Hybrid KEM
        let (ct_mlkem, eph_pk, kek) = pq_pub.encapsulate_hybrid_kek(&salt)?;
        let cipher_mk = XChaCha20Poly1305::new_from_slice(&kek)
            .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
        let xnonce = XNonce::from_slice(&nonce);
        let enc_mk = cipher_mk
            .encrypt(xnonce, master_key.as_ref())
            .map_err(|e| ZurError::CorruptFrame(format!("PQ key wrap failed: {}", e)))?;

        // 3. Wrap PQ keypair seed (64 + 32 = 96 bytes) using Argon2id derived from password
        let pwd_kek = derive_kek_argon2id(password, &salt)?;
        let cipher_seed = XChaCha20Poly1305::new_from_slice(&pwd_kek)
            .map_err(|e| ZurError::CorruptFrame(format!("Cipher init failed: {}", e)))?;
        let mut seed_bytes = [0u8; 96];
        seed_bytes[0..64].copy_from_slice(&pq_keypair.ml_kem_seed);
        seed_bytes[64..96].copy_from_slice(&pq_keypair.x25519_secret);
        let enc_seed = cipher_seed
            .encrypt(xnonce, seed_bytes.as_ref())
            .map_err(|e| ZurError::CorruptFrame(format!("PQ seed wrap failed: {}", e)))?;

        // Stored: eph_pk (32) + ct_mlkem (1088) + enc_mk (48) + enc_seed (112)
        let mut wrapped_key = Vec::with_capacity(32 + 1088 + 48 + enc_seed.len());
        wrapped_key.extend_from_slice(&eph_pk);
        wrapped_key.extend_from_slice(&ct_mlkem);
        wrapped_key.extend_from_slice(&enc_mk);
        wrapped_key.extend_from_slice(&enc_seed);

        let slot_id = self.slots.len() as u32;
        self.slots.push(KeyslotEntry {
            slot_id,
            slot_type: KEYSLOT_TYPE_PQ_HYBRID_PASSWORD,
            salt,
            nonce,
            wrapped_key,
            hint: "argon2id-pq-hybrid-mlkem768".to_string(),
        });

        Ok(())
    }

    /// Attempts to unwrap master key from password slot (supports both classical Argon2id and PQ hybrid password)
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
            } else if slot.slot_type == KEYSLOT_TYPE_PQ_HYBRID_PASSWORD {
                // Format: eph_pk (32) + ct_mlkem (1088) + enc_mk (48) + enc_seed (112) = 1280 bytes
                if slot.wrapped_key.len() >= 32 + 1088 + 48 + 112 {
                    if let Ok(pwd_kek) = derive_kek_argon2id(password, &slot.salt) {
                        if let Ok(cipher_seed) = XChaCha20Poly1305::new_from_slice(&pwd_kek) {
                            let xnonce = XNonce::from_slice(&slot.nonce);
                            let enc_seed = &slot.wrapped_key[32 + 1088 + 48..];
                            if let Ok(dec_seed) = cipher_seed.decrypt(xnonce, enc_seed) {
                                if dec_seed.len() == 96 {
                                    let mut ml_kem_seed = [0u8; 64];
                                    let mut x25519_secret = [0u8; 32];
                                    ml_kem_seed.copy_from_slice(&dec_seed[0..64]);
                                    x25519_secret.copy_from_slice(&dec_seed[64..96]);
                                    let keypair = PqHybridKeypair {
                                        ml_kem_seed: ml_kem_seed.to_vec(),
                                        x25519_secret,
                                    };

                                    let mut eph_pk = [0u8; 32];
                                    eph_pk.copy_from_slice(&slot.wrapped_key[0..32]);
                                    let ct_mlkem = &slot.wrapped_key[32..32 + 1088];
                                    let enc_mk = &slot.wrapped_key[32 + 1088..32 + 1088 + 48];

                                    if let Ok(kek) = keypair
                                        .decapsulate_hybrid_kek(&eph_pk, ct_mlkem, &slot.salt)
                                    {
                                        if let Ok(cipher_mk) =
                                            XChaCha20Poly1305::new_from_slice(&kek)
                                        {
                                            if let Ok(dec_mk) = cipher_mk.decrypt(xnonce, enc_mk) {
                                                if dec_mk.len() == 32 {
                                                    let mut master = [0u8; 32];
                                                    master.copy_from_slice(&dec_mk);
                                                    return Ok(master);
                                                }
                                            }
                                        }
                                    }
                                }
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

    /// Unlocks master key from a Post-Quantum Recipient slot using recipient keypair
    pub fn unlock_with_pq_keypair(&self, keypair: &PqHybridKeypair) -> Result<[u8; 32], ZurError> {
        for slot in &self.slots {
            if slot.slot_type == KEYSLOT_TYPE_PQ_HYBRID {
                if slot.wrapped_key.len() < 32 + 1088 + 48 {
                    continue;
                }
                let mut eph_pk = [0u8; 32];
                eph_pk.copy_from_slice(&slot.wrapped_key[0..32]);
                let ct_mlkem = &slot.wrapped_key[32..32 + 1088];
                let enc_mk = &slot.wrapped_key[32 + 1088..32 + 1088 + 48];

                if let Ok(kek) = keypair.decapsulate_hybrid_kek(&eph_pk, ct_mlkem, &slot.salt) {
                    if let Ok(cipher) = XChaCha20Poly1305::new_from_slice(&kek) {
                        let xnonce = XNonce::from_slice(&slot.nonce);
                        if let Ok(decrypted) = cipher.decrypt(xnonce, enc_mk) {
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
            "Authentication failed: invalid Post-Quantum keypair or corrupted keyslot".to_string(),
        ))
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
    cipher.decrypt(xnonce, ciphertext).map_err(|e| {
        ZurError::CorruptFrame(format!("Payload authentication/decryption failed: {}", e))
    })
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

/// Post-Quantum Hybrid Keypair combining classical Ed25519 and NIST FIPS 204 ML-DSA-87
pub struct HybridKeypair {
    pub ed25519: Ed25519Keypair,
    pub ml_dsa_seed: [u8; 32],
}

impl HybridKeypair {
    pub fn generate() -> Self {
        use rand::Rng;
        let ed25519 = Ed25519Keypair::generate();
        let mut ml_dsa_seed = [0u8; 32];
        rand::thread_rng().fill(&mut ml_dsa_seed);
        Self {
            ed25519,
            ml_dsa_seed,
        }
    }

    pub fn from_seeds(ed_seed: &[u8; 32], ml_dsa_seed: &[u8; 32]) -> Self {
        let ed25519 = Ed25519Keypair::from_bytes(ed_seed);
        Self {
            ed25519,
            ml_dsa_seed: *ml_dsa_seed,
        }
    }

    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.ed25519.public_key_bytes()
    }

    pub fn sign_root_hash(&self, root_hash: &[u8; 32]) -> zur_spec::SignatureRecord {
        use ed25519_dalek::Signer;
        use ml_dsa::signature::Signer as PqSigner;
        use ml_dsa::{Keypair, MlDsa87};

        let ed_sig = self.ed25519.signing_key.sign(root_hash);

        let ml_dsa_sk = ml_dsa::SigningKey::<MlDsa87>::from_seed(&self.ml_dsa_seed.into());
        let ml_dsa_vk = ml_dsa_sk.verifying_key();
        let enc_vk = ml_dsa_vk.encode();

        let ml_dsa_sig = ml_dsa_sk.sign(root_hash);
        let enc_sig = ml_dsa_sig.encode();

        // Wire layout for hybrid signature_bytes:
        // [ed25519_sig (64 bytes)] || [ml_dsa_vk_len (u32 LE, 4 bytes)] || [ml_dsa_vk bytes] || [ml_dsa_sig bytes]
        let mut sig_bytes = Vec::with_capacity(64 + 4 + enc_vk.len() + enc_sig.len());
        sig_bytes.extend_from_slice(&ed_sig.to_bytes());
        sig_bytes.extend_from_slice(&(enc_vk.len() as u32).to_le_bytes());
        sig_bytes.extend_from_slice(enc_vk.as_slice());
        sig_bytes.extend_from_slice(enc_sig.as_slice());

        let timestamp_sec = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        zur_spec::SignatureRecord {
            sig_alg: zur_spec::sig_algs::HYBRID_ED25519_ML_DSA,
            key_id: self.ed25519.public_key_bytes(),
            timestamp_sec,
            signature_bytes: sig_bytes,
        }
    }
}

pub fn verify_signature_record(
    record: &zur_spec::SignatureRecord,
    root_hash: &[u8; 32],
) -> Result<bool, ZurError> {
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};
    use ml_dsa::signature::Verifier as PqVerifier;
    use ml_dsa::MlDsa87;

    match record.sig_alg {
        zur_spec::sig_algs::ED25519 => {
            let verifying_key = VerifyingKey::from_bytes(&record.key_id).map_err(|e| {
                ZurError::CorruptFrame(format!("Invalid Ed25519 public key ID: {}", e))
            })?;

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
        zur_spec::sig_algs::HYBRID_ED25519_ML_DSA => {
            if record.signature_bytes.len() < 64 + 4 {
                return Err(ZurError::CorruptFrame(
                    "Hybrid signature header truncated".to_string(),
                ));
            }

            // 1. Verify Classical Ed25519
            let verifying_key = VerifyingKey::from_bytes(&record.key_id).map_err(|e| {
                ZurError::CorruptFrame(format!("Invalid Ed25519 public key ID: {}", e))
            })?;

            let mut ed_sig_arr = [0u8; 64];
            ed_sig_arr.copy_from_slice(&record.signature_bytes[0..64]);
            let ed_sig = Signature::from_bytes(&ed_sig_arr);
            if verifying_key.verify(root_hash, &ed_sig).is_err() {
                return Ok(false);
            }

            // 2. Verify Post-Quantum ML-DSA-87
            let vk_len = u32::from_le_bytes(
                record.signature_bytes[64..68]
                    .try_into()
                    .map_err(|_| ZurError::CorruptFrame("Invalid slice for vk_len".to_string()))?,
            ) as usize;

            if record.signature_bytes.len() < 68 + vk_len {
                return Err(ZurError::CorruptFrame(
                    "Hybrid ML-DSA public key truncated".to_string(),
                ));
            }

            let vk_bytes = &record.signature_bytes[68..68 + vk_len];
            let sig_bytes = &record.signature_bytes[68 + vk_len..];

            let enc_vk =
                ml_dsa::EncodedVerifyingKey::<MlDsa87>::try_from(vk_bytes).map_err(|_| {
                    ZurError::CorruptFrame("Invalid ML-DSA-87 verifying key length".to_string())
                })?;
            let ml_dsa_vk = ml_dsa::VerifyingKey::<MlDsa87>::decode(&enc_vk);

            let enc_sig =
                ml_dsa::EncodedSignature::<MlDsa87>::try_from(sig_bytes).map_err(|_| {
                    ZurError::CorruptFrame("Invalid ML-DSA-87 signature length".to_string())
                })?;
            let ml_dsa_sig = match ml_dsa::Signature::<MlDsa87>::decode(&enc_sig) {
                Some(s) => s,
                None => return Ok(false),
            };

            match ml_dsa_vk.verify(root_hash, &ml_dsa_sig) {
                Ok(_) => Ok(true),
                Err(_) => Ok(false),
            }
        }
        other => Err(ZurError::CorruptFrame(format!(
            "Unsupported signature algorithm ID: {}",
            other
        ))),
    }
}

/// Generates a Cryptographic Bill of Materials (CBOM) per NIST SP 800-218 and CycloneDX standards
pub fn generate_cbom(
    header: &zur_spec::ZurHeader,
    signatures: &[zur_spec::SignatureRecord],
    lthash_present: bool,
    blind_index_present: bool,
) -> zur_spec::CryptographicBillOfMaterials {
    let symmetric_cipher = match header.enc_suite {
        zur_spec::enc_suites::NONE => "None".to_string(),
        zur_spec::enc_suites::XCHACHA20_POLY1305_ARGON2ID => {
            "XChaCha20-Poly1305 (256-bit AEAD)".to_string()
        }
        zur_spec::enc_suites::HYBRID_PQ_MLKEM768_X25519 => {
            "XChaCha20-Poly1305 (256-bit AEAD)".to_string()
        }
        _ => "Unknown".to_string(),
    };

    let key_encapsulation =
        if header.critical_features & zur_spec::features::CRITICAL_POST_QUANTUM != 0 {
            "ML-KEM-768 + X25519 (Hybrid NIST FIPS 203)".to_string()
        } else if header.critical_features & zur_spec::features::CRITICAL_ENCRYPTED != 0 {
            "Argon2id (RFC 9106, 16MB/2-lane memory-hard KDF)".to_string()
        } else {
            "None".to_string()
        };

    let mut sig_algs = Vec::new();
    for s in signatures {
        let name = match s.sig_alg {
            zur_spec::sig_algs::ED25519 => "Ed25519 (RFC 8032)".to_string(),
            zur_spec::sig_algs::ML_DSA => "ML-DSA-87 (NIST FIPS 204)".to_string(),
            zur_spec::sig_algs::SLH_DSA => "SLH-DSA (NIST FIPS 205)".to_string(),
            zur_spec::sig_algs::HYBRID_ED25519_ML_DSA => {
                "Hybrid Ed25519 + ML-DSA-87 (Dual Classical & Post-Quantum)".to_string()
            }
            _ => format!("Algorithm-0x{:02x}", s.sig_alg),
        };
        if !sig_algs.contains(&name) {
            sig_algs.push(name);
        }
    }
    if sig_algs.is_empty() {
        sig_algs.push("None".to_string());
    }

    let hashing_algorithms = vec![
        "BLAKE3 (256-bit tree hash)".to_string(),
        "CRC32-Castagnoli (Outer frame integrity)".to_string(),
    ];

    let homomorphic_seal = if lthash_present
        || (header.optional_features & zur_spec::features::FEAT_LTHASH_SEAL != 0)
    {
        Some("LtHash16_1024 (Lattice-based Homomorphic Set Hash)".to_string())
    } else {
        None
    };

    let post_quantum_ready = (header.critical_features & zur_spec::features::CRITICAL_POST_QUANTUM
        != 0)
        || signatures.iter().any(|s| {
            s.sig_alg == zur_spec::sig_algs::ML_DSA
                || s.sig_alg == zur_spec::sig_algs::HYBRID_ED25519_ML_DSA
        });

    let quantum_security_bits = if post_quantum_ready { 192 } else { 0 };

    let blind_index_enabled = blind_index_present
        || (header.optional_features & zur_spec::features::FEAT_BLIND_INDEX != 0);

    let container_uuid = format!(
        "{:016x}-{:016x}",
        header.optional_features, header.critical_features
    );

    zur_spec::CryptographicBillOfMaterials {
        spec_version: "ZUR-0.4.2".to_string(),
        container_uuid,
        symmetric_cipher,
        key_encapsulation,
        signature_algorithms: sig_algs,
        hashing_algorithms,
        homomorphic_seal,
        post_quantum_ready,
        quantum_security_bits,
        blind_index_enabled,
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

    #[test]
    fn test_ml_kem_api() {
        use ml_kem::Decapsulate;
        use rand::Rng;
        let mut seed = [0u8; 64];
        rand::thread_rng().fill(&mut seed);
        let dk = ml_kem::ml_kem_768::DecapsulationKey::from_seed(seed.into());
        let ek = dk.encapsulation_key();

        let mut m = [0u8; 32];
        rand::thread_rng().fill(&mut m);
        let (ct, ss) = ek.encapsulate_deterministic(&m.into());
        let ss2 = dk.decapsulate(&ct);
        assert_eq!(ss.as_slice(), ss2.as_slice());
    }

    #[test]
    fn test_pq_hybrid_recipient_key_wrap_and_unlock() {
        let master_key = [0x77u8; 32];
        let salt = [0x12u8; 16];
        let nonce = [0x34u8; 24];

        // 1. Generate recipient Post-Quantum Hybrid keypair
        let recipient_keypair = PqHybridKeypair::generate();
        let recipient_pub = recipient_keypair.public_key();

        // 2. Add PQ recipient keyslot
        let mut frame = KeyslotsFrame::new();
        frame
            .add_pq_hybrid_slot(&recipient_pub, &master_key, salt, nonce)
            .unwrap();
        assert_eq!(frame.slots.len(), 1);
        assert_eq!(frame.slots[0].slot_type, KEYSLOT_TYPE_PQ_HYBRID);

        // 3. Recipient unlocks master key
        let recovered = frame.unlock_with_pq_keypair(&recipient_keypair).unwrap();
        assert_eq!(recovered, master_key);

        // 4. Unauthorized recipient key fails
        let wrong_keypair = PqHybridKeypair::generate();
        assert!(frame.unlock_with_pq_keypair(&wrong_keypair).is_err());

        // 5. Tampered keyslot fails AEAD authentication
        let mut tampered_frame = frame.clone();
        let last_idx = tampered_frame.slots[0].wrapped_key.len() - 1;
        tampered_frame.slots[0].wrapped_key[last_idx] ^= 0x01;
        assert!(tampered_frame
            .unlock_with_pq_keypair(&recipient_keypair)
            .is_err());
    }

    #[test]
    fn test_pq_password_vault_wrap_and_unlock() {
        let master_key = [0x88u8; 32];
        let password = "UltraSecurePostQuantumPassphrase2026!#$";
        let salt = [0xABu8; 16];
        let nonce = [0xCDu8; 24];

        // 1. Add dual-vault PQ password slot (Argon2id + ML-KEM-768 + X25519)
        let mut frame = KeyslotsFrame::new();
        frame
            .add_pq_password_slot(password, &master_key, salt, nonce)
            .unwrap();
        assert_eq!(frame.slots.len(), 1);
        assert_eq!(frame.slots[0].slot_type, KEYSLOT_TYPE_PQ_HYBRID_PASSWORD);

        // 2. Correct password unwraps identical master key
        let recovered = frame.unlock_with_password(password).unwrap();
        assert_eq!(recovered, master_key);

        // 3. Incorrect password fails
        assert!(frame.unlock_with_password("WrongPassword123").is_err());

        // 4. Tampering with encrypted ML-KEM seed fails authentication
        let mut tampered = frame.clone();
        tampered.slots[0].wrapped_key[50] ^= 0xFF;
        assert!(tampered.unlock_with_password(password).is_err());
    }

    #[test]
    fn test_ml_dsa_api() {
        use ml_dsa::signature::{Signer, Verifier};
        use ml_dsa::{Keypair, MlDsa87};

        let seed = [0x42u8; 32];
        let signing_key = ml_dsa::SigningKey::<MlDsa87>::from_seed(&seed.into());
        let verifying_key = signing_key.verifying_key();
        let enc_vk = verifying_key.encode();

        let msg = b"Testing NIST FIPS 204 ML-DSA-87 digital signature";
        let sig = signing_key.sign(msg);
        let enc_sig = sig.encode();

        let vk_recovered = ml_dsa::VerifyingKey::<MlDsa87>::decode(&enc_vk);
        let sig_recovered = ml_dsa::Signature::<MlDsa87>::decode(&enc_sig).unwrap();

        assert!(vk_recovered.verify(msg, &sig_recovered).is_ok());
    }

    #[test]
    fn test_hybrid_ed25519_ml_dsa_sign_verify_and_cbom() {
        let keypair = HybridKeypair::generate();
        let root_hash = [0x7Eu8; 32];

        // 1. Sign root hash with Hybrid (Ed25519 + ML-DSA-87)
        let record = keypair.sign_root_hash(&root_hash);
        assert_eq!(record.sig_alg, zur_spec::sig_algs::HYBRID_ED25519_ML_DSA);
        assert_eq!(record.key_id, keypair.public_key_bytes());
        assert!(record.signature_bytes.len() > 100);

        // 2. Verification succeeds
        let valid = verify_signature_record(&record, &root_hash).unwrap();
        assert!(valid, "Hybrid signature verification must succeed");

        // 3. Verification fails on tampered root hash
        let corrupted_hash = [0x7Fu8; 32];
        let invalid = verify_signature_record(&record, &corrupted_hash).unwrap();
        assert!(!invalid, "Hybrid signature must fail on tampered root hash");

        // 4. Verification fails on corrupted signature byte
        let mut corrupted_record = record.clone();
        corrupted_record.signature_bytes[10] ^= 0xFF;
        let corrupted_res = verify_signature_record(&corrupted_record, &root_hash).unwrap();
        assert!(
            !corrupted_res,
            "Corrupted hybrid signature must fail verification"
        );

        // 5. Generate and verify Cryptographic Bill of Materials (CBOM)
        let mut header = zur_spec::ZurHeader::default();
        header.critical_features |=
            zur_spec::features::CRITICAL_POST_QUANTUM | zur_spec::features::CRITICAL_ENCRYPTED;
        header.optional_features |=
            zur_spec::features::FEAT_LTHASH_SEAL | zur_spec::features::FEAT_BLIND_INDEX;
        header.enc_suite = zur_spec::enc_suites::HYBRID_PQ_MLKEM768_X25519;

        let cbom = generate_cbom(&header, &[record], true, true);
        assert_eq!(cbom.spec_version, "ZUR-0.4.2");
        assert!(cbom.post_quantum_ready);
        assert_eq!(cbom.quantum_security_bits, 192);
        assert!(cbom.blind_index_enabled);
        assert!(cbom.homomorphic_seal.is_some());
        assert!(cbom.signature_algorithms[0].contains("ML-DSA-87"));

        // Verify JSON serialization roundtrip
        let json_cbom = serde_json::to_string_pretty(&cbom).unwrap();
        assert!(json_cbom.contains("ML-DSA-87"));
        assert!(json_cbom.contains("LtHash16_1024"));
    }
}
