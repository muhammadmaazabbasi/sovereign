use crate::errors::CryptoError;
use crate::zeroize::ZeroizingBuf;

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};

/// # Security
/// AES-256-GCM provides both confidentiality and data authenticity (AEAD).
/// The GCM auth tag prevents ciphertext tampering. We enforce 96-bit unique IVs
/// generated cryptographically per message using OsRng (OS CSPRNG).
pub fn aes256gcm_encrypt(key: &[u8; 32], plaintext: &[u8]) -> Result<(Vec<u8>, [u8; 12]), CryptoError> {
    let aes_key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(aes_key);

    // Generate a cryptographically random 96-bit nonce (12 bytes).
    let nonce_gen = Aes256Gcm::generate_nonce(&mut OsRng);
    let mut iv = [0u8; 12];
    iv.copy_from_slice(&nonce_gen);

    let ciphertext = cipher
        .encrypt(&nonce_gen, plaintext)
        .map_err(|_| CryptoError::EncryptionFailed)?;

    Ok((ciphertext, iv))
}

pub fn aes256gcm_decrypt(key: &[u8; 32], ciphertext: &[u8], iv: &[u8; 12]) -> Result<ZeroizingBuf<Vec<u8>>, CryptoError> {
    let aes_key = Key::<Aes256Gcm>::from_slice(key);
    let cipher = Aes256Gcm::new(aes_key);
    let nonce = Nonce::from_slice(iv);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| CryptoError::DecryptionFailed)?;

    Ok(ZeroizingBuf::new(plaintext))
}

