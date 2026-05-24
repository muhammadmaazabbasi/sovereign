use crate::errors::CryptoError;
use crate::session::Session;
use crate::zeroize::ZeroizingBuf;

pub struct EncryptedBlob {
    pub data: Vec<u8>,
}

/// # Security
/// The 4-Layer Encryption Pipeline specifically orders cryptographic primitives to maximize
/// forward secrecy and post-quantum resistance:
/// Step 1: AES-256-GCM (Inner layer: symmetric encryption + auth)
/// Step 2: Double Ratchet (Middle layer: per-message key rotation via HMAC-SHA256)
/// Step 3: Kyber-1024 KEM (Outer layer: post-quantum shared secret XOR wrapping)
///
/// Wire format: [kyber_ciphertext_len(4)] | [kyber_ciphertext] | [ratchet_frame_xored]
pub fn encrypt_message(plaintext: &[u8], session: &mut Session, recipient_kyber_pub_key: &[u8]) -> Result<EncryptedBlob, CryptoError> {
    // Step 1 + 2: Ratchet encrypt (internally derives per-message AES key from chain key).
    let ratchet_frame = session.ratchet_encrypt(plaintext)?;

    // Step 3: Kyber encapsulate — produces a shared secret and ciphertext.
    let (kyber_secret, kyber_ciphertext) = crate::kyber::kyber_encapsulate(recipient_kyber_pub_key)?;

    // XOR the ratchet frame with the Kyber shared secret (cyclic if shorter).
    // This adds a post-quantum encryption layer on top of the classical AES+ratchet.
    let xored_frame: Vec<u8> = ratchet_frame
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ kyber_secret[i % kyber_secret.len()])
        .collect();

    // Wire format: [kyber_ct_len(4 BE)] | [kyber_ciphertext] | [xored_ratchet_frame]
    let mut blob = Vec::with_capacity(4 + kyber_ciphertext.len() + xored_frame.len());
    blob.extend_from_slice(&(kyber_ciphertext.len() as u32).to_be_bytes());
    blob.extend_from_slice(&kyber_ciphertext);
    blob.extend_from_slice(&xored_frame);

    Ok(EncryptedBlob { data: blob })
}

/// Decrypt a blob encrypted with `encrypt_message`.
/// `priv_kyber_key_bytes` is the raw Kyber private key (from SoftwareHsm or Identity.kyber_private_key).
pub fn decrypt_message(blob: &EncryptedBlob, session: &mut Session, priv_kyber_key_bytes: &[u8]) -> Result<ZeroizingBuf<Vec<u8>>, CryptoError> {
    if blob.data.len() < 4 {
        return Err(CryptoError::DecryptionFailed);
    }

    // Parse wire format.
    let kyber_ct_len = u32::from_be_bytes([blob.data[0], blob.data[1], blob.data[2], blob.data[3]]) as usize;
    if blob.data.len() < 4 + kyber_ct_len {
        return Err(CryptoError::DecryptionFailed);
    }

    let kyber_ct = &blob.data[4..4 + kyber_ct_len];
    let xored_frame = &blob.data[4 + kyber_ct_len..];

    // Step 3: Kyber decapsulate — recover shared secret.
    let kyber_secret = crate::kyber::kyber_decapsulate(kyber_ct, priv_kyber_key_bytes)?;

    // Un-XOR to recover the ratchet frame.
    let ratchet_frame: Vec<u8> = xored_frame
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ kyber_secret[i % kyber_secret.len()])
        .collect();

    // Step 2 + 1: Ratchet decrypt (derives per-message AES key from recv chain key).
    let plaintext = session.ratchet_decrypt(&ratchet_frame)?;
    Ok(ZeroizingBuf::new(plaintext))
}

