//! Immutable FFI record types for Sovereign Layer 1.
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// Cleartext entering the crypto core from the UI.
#[derive(Clone)]
pub struct MessagePayload {
    pub sender: String,
    pub recipient: String,
    pub timestamp: String,
    pub content: String,
}

/// Ciphertext with explicit nonce and MAC tag (AES-GCM–style AEAD shape).
#[derive(Clone)]
pub struct EncryptedBlob {
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub mac_tag: Vec<u8>,
    pub pq_ciphertext: Vec<u8>,
}

/// Ed25519 identity as opaque public/private byte blobs over the FFI.
#[derive(Clone)]
pub struct UserIdentity {
    pub ed25519_public_key: Vec<u8>,
    pub ed25519_private_key: Vec<u8>,
    pub pq_public_key: Vec<u8>,
    pub pq_private_key: Vec<u8>,
}

impl Zeroize for UserIdentity {
    fn zeroize(&mut self) {
        self.ed25519_private_key.zeroize();
        self.pq_private_key.zeroize();
    }
}

/// Post-quantum ML-KEM-1024 public key (encapsulation key) as opaque bytes.
#[derive(Clone)]
pub struct PQPublicKey(pub Vec<u8>);

/// Post-quantum ML-KEM-1024 secret key (decapsulation key), wiped on drop.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct PQSecretKey(pub Zeroizing<Vec<u8>>);

/// Post-quantum ML-KEM-1024 encapsulated secret (ciphertext payload) as opaque bytes.
#[derive(Clone)]
pub struct PQEncapsulatedSecret(pub Vec<u8>);
