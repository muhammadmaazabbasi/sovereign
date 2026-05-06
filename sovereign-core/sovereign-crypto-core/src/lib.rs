//! Sovereign cryptographic core — Layer 1 architecture and UniFFI contracts.

mod types;

use aes_gcm::aead::{Aead, AeadCore, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use fips203::ml_kem_1024;
use fips203::traits::{Decaps, Encaps, KeyGen, SerDes};
use hmac::{Hmac, Mac};
use rand_core::OsRng;
use rand_core::RngCore;
use sha2::Sha256;
pub use types::{
    EncryptedBlob, MessagePayload, PQEncapsulatedSecret, PQPublicKey, PQSecretKey, UserIdentity,
};
use sha2::Digest;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

type HmacSha256 = Hmac<Sha256>;

fn bytes_to_array<const N: usize>(bytes: &[u8], label: &str) -> Result<[u8; N], String> {
    if bytes.len() != N {
        return Err(format!(
            "Invalid {label} length: expected {N} bytes, got {}",
            bytes.len()
        ));
    }
    let mut out = [0u8; N];
    out.copy_from_slice(bytes);
    Ok(out)
}

/// Internal boundary type for symmetric keys; memory is wiped on drop.
pub struct SecureKey(pub Zeroizing<[u8; 32]>);

impl SecureKey {
    pub fn try_from_slice(slice: &[u8]) -> Result<Self, String> {
        if slice.len() != 32 {
            return Err(format!(
                "Invalid key length: expected 32 bytes, got {}",
                slice.len()
            ));
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(slice);
        Ok(Self(Zeroizing::new(key)))
    }
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct RatchetSessionState {
    pub chain_key: Zeroizing<[u8; 32]>,
    pub message_counter: u32,
}

impl RatchetSessionState {
    pub fn new(shared_secret: &[u8; 32]) -> Self {
        let mut chain_key = [0u8; 32];
        chain_key.copy_from_slice(shared_secret);
        Self {
            chain_key: Zeroizing::new(chain_key),
            message_counter: 0,
        }
    }

    pub fn derive_next_message_key(&mut self) -> Result<Zeroizing<[u8; 32]>, String> {
        let mut msg_mac = <HmacSha256 as Mac>::new_from_slice(&*self.chain_key)
            .map_err(|e| format!("Ratchet message-key HMAC init failed: {e}"))?;
        msg_mac.update(&[0x01]);
        let msg_result = msg_mac.finalize().into_bytes();
        let mut message_key = Zeroizing::new([0u8; 32]);
        message_key.copy_from_slice(&msg_result);

        let mut ck_mac = <HmacSha256 as Mac>::new_from_slice(&*self.chain_key)
            .map_err(|e| format!("Ratchet chain-key HMAC init failed: {e}"))?;
        ck_mac.update(&[0x02]);
        let ck_result = ck_mac.finalize().into_bytes();
        let mut next_chain_key = Zeroizing::new([0u8; 32]);
        next_chain_key.copy_from_slice(&ck_result);

        self.chain_key.copy_from_slice(&*next_chain_key);
        self.message_counter = self
            .message_counter
            .checked_add(1)
            .ok_or_else(|| "Ratchet counter overflow".to_string())?;

        Ok(message_key)
    }
}

pub fn init_ratchet_session(shared_secret: &[u8; 32]) -> RatchetSessionState {
    RatchetSessionState::new(shared_secret)
}

pub fn derive_ratchet_message_key(
    session: &mut RatchetSessionState,
) -> Result<Zeroizing<[u8; 32]>, String> {
    session.derive_next_message_key()
}

pub struct RatchetSession(std::sync::Mutex<RatchetSessionState>);

impl RatchetSession {
    pub fn new(shared_secret: Vec<u8>) -> Result<Self, SovereignError> {
        let shared = parse_shared_secret(&shared_secret)?;
        Ok(Self(std::sync::Mutex::new(RatchetSessionState::new(&shared))))
    }

    pub fn derive_next_message_key(&self) -> Result<Vec<u8>, SovereignError> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| SovereignError::CryptoFailure("Ratchet session mutex poisoned".to_string()))?;
        let key = guard
            .derive_next_message_key()
            .map_err(|e| SovereignError::CryptoFailure(e))?;
        Ok(key.to_vec())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SovereignError {
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Crypto failure: {0}")]
    CryptoFailure(String),
}

impl From<String> for SovereignError {
    fn from(value: String) -> Self {
        SovereignError::CryptoFailure(value)
    }
}

fn parse_shared_secret(shared_secret: &[u8]) -> Result<[u8; 32], SovereignError> {
    bytes_to_array::<32>(shared_secret, "shared_secret")
        .map_err(|e| SovereignError::InvalidInput(e))
}

fn encode_payload(payload: &MessagePayload) -> Zeroizing<Vec<u8>> {
    fn push_field(buf: &mut Vec<u8>, s: &str) {
        let len = s.as_bytes().len() as u32;
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }
    let mut out = Zeroizing::new(Vec::with_capacity(
        16
            + payload.sender.len()
            + payload.recipient.len()
            + payload.timestamp.len()
            + payload.content.len(),
    ));
    push_field(&mut out, &payload.sender);
    push_field(&mut out, &payload.recipient);
    push_field(&mut out, &payload.timestamp);
    push_field(&mut out, &payload.content);
    out
}

fn decode_payload(bytes: &[u8]) -> Result<MessagePayload, SovereignError> {
    fn read_field(input: &mut &[u8], label: &str) -> Result<String, SovereignError> {
        if input.len() < 4 {
            return Err(SovereignError::InvalidInput(format!(
                "Malformed payload: missing length for {label}"
            )));
        }
        let mut len_bytes = [0u8; 4];
        len_bytes.copy_from_slice(&input[..4]);
        *input = &input[4..];
        let len = u32::from_le_bytes(len_bytes) as usize;
        if input.len() < len {
            return Err(SovereignError::InvalidInput(format!(
                "Malformed payload: truncated field {label}"
            )));
        }
        let field_bytes = &input[..len];
        *input = &input[len..];
        String::from_utf8(field_bytes.to_vec()).map_err(|_| {
            SovereignError::InvalidInput(format!("Malformed payload: {label} is not valid UTF-8"))
        })
    }

    let mut cursor = bytes;
    let sender = read_field(&mut cursor, "sender")?;
    let recipient = read_field(&mut cursor, "recipient")?;
    let timestamp = read_field(&mut cursor, "timestamp")?;
    let content = read_field(&mut cursor, "content")?;
    if !cursor.is_empty() {
        return Err(SovereignError::InvalidInput(
            "Malformed payload: trailing bytes".to_string(),
        ));
    }
    Ok(MessagePayload {
        sender,
        recipient,
        timestamp,
        content,
    })
}

pub fn generate_pq_keypair() -> Result<(PQPublicKey, PQSecretKey), String> {
    let (ek, dk) = ml_kem_1024::KG::try_keygen().map_err(|e| format!("PQ keygen failed: {e:?}"))?;
    Ok((
        PQPublicKey(ek.into_bytes().to_vec()),
        PQSecretKey(Zeroizing::new(dk.into_bytes().to_vec())),
    ))
}

pub fn encapsulate_secret(
    public_key: &PQPublicKey,
) -> Result<(PQEncapsulatedSecret, Zeroizing<[u8; 32]>), String> {
    let ek_bytes = bytes_to_array::<{ ml_kem_1024::EK_LEN }>(&public_key.0, "PQ public key")?;
    let ek = ml_kem_1024::EncapsKey::try_from_bytes(ek_bytes)
        .map_err(|e| format!("Invalid PQ public key: {e:?}"))?;
    let (ss, ct) = ek
        .try_encaps()
        .map_err(|e| format!("PQ encapsulation failed: {e:?}"))?;

    let mut shared = Zeroizing::new([0u8; 32]);
    shared.copy_from_slice(&ss.into_bytes());

    Ok((PQEncapsulatedSecret(ct.into_bytes().to_vec()), shared))
}

pub fn decapsulate_secret(
    ciphertext: &PQEncapsulatedSecret,
    secret_key: &PQSecretKey,
) -> Result<Zeroizing<[u8; 32]>, String> {
    let ct_bytes =
        bytes_to_array::<{ ml_kem_1024::CT_LEN }>(&ciphertext.0, "PQ ciphertext")?;
    let ct = ml_kem_1024::CipherText::try_from_bytes(ct_bytes)
        .map_err(|e| format!("Invalid PQ ciphertext: {e:?}"))?;
    let dk_bytes = Zeroizing::new(bytes_to_array::<{ ml_kem_1024::DK_LEN }>(
        secret_key.0.as_slice(),
        "PQ secret key",
    )?);
    let dk = ml_kem_1024::DecapsKey::try_from_bytes(*dk_bytes)
        .map_err(|e| format!("Invalid PQ secret key: {e:?}"))?;
    let ss = dk
        .try_decaps(&ct)
        .map_err(|e| format!("Decapsulation failed: {e:?}"))?;

    let mut shared = Zeroizing::new([0u8; 32]);
    shared.copy_from_slice(&ss.into_bytes());
    Ok(shared)
}

fn derive_hybrid_key(
    ratchet_key: &Zeroizing<[u8; 32]>,
    pq_shared_secret: &Zeroizing<[u8; 32]>,
) -> Zeroizing<[u8; 32]> {
    let mut hasher = Sha256::new();
    hasher.update(&**ratchet_key);
    hasher.update(&**pq_shared_secret);
    let digest = hasher.finalize();
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(&digest);
    out
}

fn encrypt_payload_bytes(key_slice: &[u8], plaintext: &[u8]) -> Result<EncryptedBlob, String> {
    let secure_key = SecureKey::try_from_slice(key_slice)?;
    let cipher = Aes256Gcm::new_from_slice(&*secure_key.0)
        .map_err(|e| format!("Encryption setup failed: {e}"))?;

    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|_| "Encryption failed".to_string())?;

    if ciphertext.len() < 16 {
        return Err("Encryption failed: ciphertext too short for GCM tag".to_string());
    }
    let mac_tag = ciphertext[ciphertext.len() - 16..].to_vec();

    Ok(EncryptedBlob {
        ciphertext,
        nonce: nonce.to_vec(),
        mac_tag,
        pq_ciphertext: Vec::new(),
    })
}

fn decrypt_payload_bytes(key_slice: &[u8], blob: &EncryptedBlob) -> Result<Zeroizing<Vec<u8>>, String> {
    let secure_key = SecureKey::try_from_slice(key_slice)?;
    let cipher = Aes256Gcm::new_from_slice(&*secure_key.0)
        .map_err(|e| format!("Decryption setup failed: {e}"))?;

    if blob.nonce.len() != 12 {
        return Err(format!(
            "Invalid nonce length: expected 12 bytes, got {}",
            blob.nonce.len()
        ));
    }
    if blob.ciphertext.len() < 16 {
        return Err("Invalid ciphertext: too short for GCM tag".to_string());
    }

    let embedded_tag = &blob.ciphertext[blob.ciphertext.len() - 16..];
    if blob.mac_tag != embedded_tag {
        return Err("Decryption failed: integrity check failed (tag mismatch)".to_string());
    }

    let nonce = Nonce::from_slice(&blob.nonce);
    let plaintext = cipher
        .decrypt(nonce, blob.ciphertext.as_ref())
        .map_err(|_| "Decryption failed: integrity check failed".to_string())?;

    Ok(Zeroizing::new(plaintext))
}

pub fn encrypt_payload(key_slice: &[u8], plaintext: &str) -> Result<EncryptedBlob, String> {
    let secure_key = SecureKey::try_from_slice(key_slice)?;
    let cipher = Aes256Gcm::new_from_slice(&*secure_key.0)
        .map_err(|e| format!("Encryption setup failed: {e}"))?;

    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_bytes())
        .map_err(|_| "Encryption failed".to_string())?;

    if ciphertext.len() < 16 {
        return Err("Encryption failed: ciphertext too short for GCM tag".to_string());
    }
    let mac_tag = ciphertext[ciphertext.len() - 16..].to_vec();

    Ok(EncryptedBlob {
        ciphertext,
        nonce: nonce.to_vec(),
        mac_tag,
        pq_ciphertext: Vec::new(),
    })
}

pub fn decrypt_payload(key_slice: &[u8], blob: &EncryptedBlob) -> Result<String, String> {
    let secure_key = SecureKey::try_from_slice(key_slice)?;
    let cipher = Aes256Gcm::new_from_slice(&*secure_key.0)
        .map_err(|e| format!("Decryption setup failed: {e}"))?;

    if blob.nonce.len() != 12 {
        return Err(format!(
            "Invalid nonce length: expected 12 bytes, got {}",
            blob.nonce.len()
        ));
    }
    if blob.ciphertext.len() < 16 {
        return Err("Invalid ciphertext: too short for GCM tag".to_string());
    }

    let embedded_tag = &blob.ciphertext[blob.ciphertext.len() - 16..];
    if blob.mac_tag != embedded_tag {
        return Err("Decryption failed: integrity check failed (tag mismatch)".to_string());
    }

    let nonce = Nonce::from_slice(&blob.nonce);
    let plaintext = cipher
        .decrypt(nonce, blob.ciphertext.as_ref())
        .map_err(|_| "Decryption failed: integrity check failed".to_string())?;

    String::from_utf8(plaintext).map_err(|_| "Decryption failed: plaintext is not valid UTF-8".to_string())
}

pub fn generate_identity() -> Result<UserIdentity, SovereignError> {
    // NOTE: Ed25519 keygen is intentionally mocked here (Layer 5 wiring only).
    // Member 4's HSM integration will own real Ed25519 keygen/storage.
    let mut ed_pub = vec![0u8; 32];
    let mut ed_priv = vec![0u8; 32];
    OsRng.fill_bytes(&mut ed_pub);
    OsRng.fill_bytes(&mut ed_priv);

    let (pq_pub, pq_priv) = generate_pq_keypair()
        .map_err(|e| SovereignError::CryptoFailure(format!("PQ keypair generation failed: {e}")))?;

    Ok(UserIdentity {
        ed25519_public_key: ed_pub,
        ed25519_private_key: ed_priv,
        pq_public_key: pq_pub.0,
        pq_private_key: pq_priv.0.to_vec(),
    })
}

pub fn encrypt_message(
    payload: MessagePayload,
    shared_secret: Vec<u8>,
    recipient_pq_public_key: Vec<u8>,
) -> Result<EncryptedBlob, SovereignError> {
    let shared = parse_shared_secret(&shared_secret)?;

    let mut ratchet = RatchetSessionState::new(&shared);
    let ratchet_key = ratchet
        .derive_next_message_key()
        .map_err(|e| SovereignError::CryptoFailure(e))?;

    let (pq_ct, pq_ss) = encapsulate_secret(&PQPublicKey(recipient_pq_public_key))
        .map_err(|e| SovereignError::CryptoFailure(e))?;

    let hybrid = derive_hybrid_key(&ratchet_key, &pq_ss);
    let encoded = encode_payload(&payload);

    let mut blob = encrypt_payload_bytes(&*hybrid, &encoded)
        .map_err(|e| SovereignError::CryptoFailure(e))?;
    blob.pq_ciphertext = pq_ct.0;
    Ok(blob)
}

pub fn decrypt_message(
    blob: EncryptedBlob,
    shared_secret: Vec<u8>,
    recipient_pq_private_key: Vec<u8>,
) -> Result<MessagePayload, SovereignError> {
    let shared = parse_shared_secret(&shared_secret)?;

    let pq_ss = decapsulate_secret(
        &PQEncapsulatedSecret(blob.pq_ciphertext.clone()),
        &PQSecretKey(Zeroizing::new(recipient_pq_private_key)),
    )
    .map_err(|e| SovereignError::CryptoFailure(e))?;

    let mut ratchet = RatchetSessionState::new(&shared);
    let ratchet_key = ratchet
        .derive_next_message_key()
        .map_err(|e| SovereignError::CryptoFailure(e))?;

    let hybrid = derive_hybrid_key(&ratchet_key, &pq_ss);
    let plaintext_bytes = decrypt_payload_bytes(&*hybrid, &blob)
        .map_err(|e| SovereignError::CryptoFailure(e))?;

    decode_payload(&plaintext_bytes)
}

uniffi::include_scaffolding!("sovereign");

#[cfg(test)]
mod tests {
    use super::{
        decrypt_payload, derive_ratchet_message_key, encrypt_payload, init_ratchet_session,
        decapsulate_secret, encapsulate_secret, generate_pq_keypair, PQEncapsulatedSecret,
        RatchetSessionState,
    };

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let key = [7u8; 32];
        let msg = "Sovereign baseline payload encryption";

        let blob = encrypt_payload(&key, msg).expect("encryption should succeed");
        let decrypted = decrypt_payload(&key, &blob).expect("decryption should succeed");

        assert_eq!(decrypted, msg);
    }

    #[test]
    fn nonce_is_12_bytes() {
        let key = [11u8; 32];
        let blob = encrypt_payload(&key, "nonce-size-check").expect("encryption should succeed");
        assert_eq!(blob.nonce.len(), 12);
    }

    #[test]
    fn tampered_ciphertext_or_tag_fails() {
        let key = [19u8; 32];
        let msg = "integrity check";

        let blob = encrypt_payload(&key, msg).expect("encryption should succeed");

        let mut tampered_ciphertext = blob.clone();
        tampered_ciphertext.ciphertext[0] ^= 0x01;
        assert!(decrypt_payload(&key, &tampered_ciphertext).is_err());

        let mut tampered_tag = blob;
        tampered_tag.mac_tag[0] ^= 0x01;
        assert!(decrypt_payload(&key, &tampered_tag).is_err());
    }

    #[test]
    fn ratchet_agreement_same_secret_same_sequence() {
        let shared = [0x42u8; 32];
        let mut alice = RatchetSessionState::new(&shared);
        let mut bob = RatchetSessionState::new(&shared);

        for _ in 0..5 {
            let alice_key = alice
                .derive_next_message_key()
                .expect("alice should derive message key");
            let bob_key = bob
                .derive_next_message_key()
                .expect("bob should derive message key");
            assert_eq!(&*alice_key, &*bob_key);
        }
        assert_eq!(alice.message_counter, bob.message_counter);
    }

    #[test]
    fn ratchet_forward_progression_keys_are_distinct() {
        let shared = [0xABu8; 32];
        let mut session = init_ratchet_session(&shared);

        let key1 = derive_ratchet_message_key(&mut session).expect("key1 should derive");
        let key2 = derive_ratchet_message_key(&mut session).expect("key2 should derive");
        let key3 = derive_ratchet_message_key(&mut session).expect("key3 should derive");

        assert_ne!(&*key1, &*key2);
        assert_ne!(&*key2, &*key3);
        assert_ne!(&*key1, &*key3);
    }

    #[test]
    fn ratchet_chain_key_changes_every_derivation() {
        let shared = [0x11u8; 32];
        let mut session = RatchetSessionState::new(&shared);

        let ck0 = (*session.chain_key).to_vec();
        session
            .derive_next_message_key()
            .expect("first key derivation should succeed");
        let ck1 = (*session.chain_key).to_vec();
        session
            .derive_next_message_key()
            .expect("second key derivation should succeed");
        let ck2 = (*session.chain_key).to_vec();

        assert_ne!(ck0, ck1);
        assert_ne!(ck1, ck2);
        assert_eq!(session.message_counter, 2);
    }

    #[test]
    fn pq_keygen_encaps_decaps_agree() {
        let (pk, sk) = generate_pq_keypair().expect("pq keygen should succeed");
        let (ct, ss1) = encapsulate_secret(&pk).expect("encapsulation should succeed");
        assert_eq!(ss1.len(), 32);
        assert!(!ct.0.is_empty());

        let ss2 = decapsulate_secret(&ct, &sk).expect("decapsulation should succeed");
        assert_eq!(&*ss1, &*ss2);
    }

    #[test]
    fn pq_decaps_tampered_ciphertext_changes_secret() {
        let (pk, sk) = generate_pq_keypair().expect("pq keygen should succeed");
        let (mut ct, ss1) = encapsulate_secret(&pk).expect("encapsulation should succeed");

        ct.0[0] ^= 0x01;
        let ss2 = decapsulate_secret(&ct, &sk).expect("decapsulation should not panic");
        assert_ne!(&*ss1, &*ss2);
    }

    #[test]
    fn pq_decaps_malformed_ciphertext_fails() {
        let (_pk, sk) = generate_pq_keypair().expect("pq keygen should succeed");
        let ct = PQEncapsulatedSecret(vec![0u8; 3]); // invalid length
        assert!(decapsulate_secret(&ct, &sk).is_err());
    }
}
