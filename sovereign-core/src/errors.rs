use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Decryption failed (auth tag or key invalid)")]
    DecryptionFailed,
    #[error("Encryption failed")]
    EncryptionFailed,
    #[error("Invalid key or session state")]
    InvalidState,
    #[error("Key generation failed")]
    KeyGenerationFailed,
    #[error("Hardware module error")]
    HardwareError,
    #[error("Key derivation failed (HKDF/HMAC error)")]
    KeyDerivationFailed,
}

// SECURITY: Error enum provides generic variants to ensure no cryptographic 
// state or secret material leaks across the FFI boundary.
