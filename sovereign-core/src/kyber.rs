use crate::errors::CryptoError;
use crate::zeroize::ZeroizingBuf;

// ---------------------------------------------------------------------------
// Real ML-KEM-1024 (FIPS 203 / CRYSTALS-Kyber) — Pure Rust, zero C deps.
// Feature "real-kyber" (default). Uses RustCrypto `ml-kem` v0.2 crate.
// ---------------------------------------------------------------------------
#[cfg(feature = "real-kyber")]
mod inner {
    use super::*;
    use ml_kem::{MlKem1024, KemCore, EncodedSizeUser};
    use ml_kem::kem::{EncapsulationKey, DecapsulationKey};
    use ::kem::{Encapsulate, Decapsulate};
    use rand_core::OsRng;

    type EK = EncapsulationKey<ml_kem::MlKem1024Params>;
    type DK = DecapsulationKey<ml_kem::MlKem1024Params>;

    pub fn kyber_generate_keypair() -> Result<(Vec<u8>, ZeroizingBuf<Vec<u8>>), CryptoError> {
        let (dk, ek) = MlKem1024::generate(&mut OsRng);
        let ek_bytes = ek.as_bytes().as_slice().to_vec();
        let dk_bytes = dk.as_bytes().as_slice().to_vec();
        Ok((ek_bytes, ZeroizingBuf::new(dk_bytes)))
    }

    pub fn kyber_encapsulate(recipient_pub_key: &[u8]) -> Result<(ZeroizingBuf<Vec<u8>>, Vec<u8>), CryptoError> {
        // Build the Array<u8, EK_SIZE> using clone_from_slice
        let ek_arr = <ml_kem::Encoded<EK>>::clone_from_slice(recipient_pub_key);
        let ek = EK::from_bytes(&ek_arr);
        let (ct, ss) = ek.encapsulate(&mut OsRng)
            .map_err(|_| CryptoError::EncryptionFailed)?;
        Ok((ZeroizingBuf::new(ss.as_slice().to_vec()), ct.as_slice().to_vec()))
    }

    pub fn kyber_decapsulate(ciphertext: &[u8], priv_key_bytes: &[u8]) -> Result<ZeroizingBuf<Vec<u8>>, CryptoError> {
        let dk_arr = <ml_kem::Encoded<DK>>::clone_from_slice(priv_key_bytes);
        let dk = DK::from_bytes(&dk_arr);

        // Ciphertext is also an Array type; use clone_from_slice
        let ct = <ml_kem::Ciphertext<MlKem1024>>::clone_from_slice(ciphertext);
        let ss = dk.decapsulate(&ct)
            .map_err(|_| CryptoError::DecryptionFailed)?;
        Ok(ZeroizingBuf::new(ss.as_slice().to_vec()))
    }
}

// ---------------------------------------------------------------------------
// Pure-Rust HKDF mock (no "real-kyber" feature). NOT quantum-safe.
// For development / desktop testing only.
// ---------------------------------------------------------------------------
#[cfg(not(feature = "real-kyber"))]
mod inner {
    use super::*;
    use hkdf::Hkdf;
    use sha2::Sha256;
    use rand::RngCore;

    const MOCK_PK_LEN: usize = 1568;
    const MOCK_SK_LEN: usize = 3168;
    const MOCK_CT_LEN: usize = 1568;
    const SS_LEN: usize = 32;

    pub fn kyber_generate_keypair() -> Result<(Vec<u8>, ZeroizingBuf<Vec<u8>>), CryptoError> {
        let mut pk = vec![0u8; MOCK_PK_LEN];
        let mut sk = vec![0u8; MOCK_SK_LEN];
        rand::thread_rng().fill_bytes(&mut pk);
        rand::thread_rng().fill_bytes(&mut sk);
        sk[..MOCK_PK_LEN].copy_from_slice(&pk);
        Ok((pk, ZeroizingBuf::new(sk)))
    }

    pub fn kyber_encapsulate(recipient_pub_key: &[u8]) -> Result<(ZeroizingBuf<Vec<u8>>, Vec<u8>), CryptoError> {
        let mut ephemeral = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut ephemeral);
        let mut ct = vec![0u8; MOCK_CT_LEN];
        ct[..32].copy_from_slice(&ephemeral);
        let mut ikm = Vec::with_capacity(32 + recipient_pub_key.len());
        ikm.extend_from_slice(&ephemeral);
        ikm.extend_from_slice(recipient_pub_key);
        let hkdf = Hkdf::<Sha256>::new(None, &ikm);
        let mut ss = vec![0u8; SS_LEN];
        hkdf.expand(b"mock-kyber-ss", &mut ss).map_err(|_| CryptoError::EncryptionFailed)?;
        Ok((ZeroizingBuf::new(ss), ct))
    }

    pub fn kyber_decapsulate(ciphertext: &[u8], priv_key_bytes: &[u8]) -> Result<ZeroizingBuf<Vec<u8>>, CryptoError> {
        if ciphertext.len() < 32 || priv_key_bytes.len() < MOCK_PK_LEN {
            return Err(CryptoError::DecryptionFailed);
        }
        let ephemeral = &ciphertext[..32];
        let recipient_pk = &priv_key_bytes[..MOCK_PK_LEN];
        let mut ikm = Vec::with_capacity(32 + MOCK_PK_LEN);
        ikm.extend_from_slice(ephemeral);
        ikm.extend_from_slice(recipient_pk);
        let hkdf = Hkdf::<Sha256>::new(None, &ikm);
        let mut ss = vec![0u8; SS_LEN];
        hkdf.expand(b"mock-kyber-ss", &mut ss).map_err(|_| CryptoError::DecryptionFailed)?;
        Ok(ZeroizingBuf::new(ss))
    }
}

// ---------------------------------------------------------------------------
// Public API — identical regardless of backend.
// ---------------------------------------------------------------------------

/// Generate an ML-KEM-1024 keypair.
/// Returns (encapsulation_key_bytes, decapsulation_key_bytes).
pub fn kyber_generate_keypair() -> Result<(Vec<u8>, ZeroizingBuf<Vec<u8>>), CryptoError> {
    inner::kyber_generate_keypair()
}

/// Encapsulate a shared secret to the recipient's public key.
/// Returns (shared_secret_bytes, ciphertext_bytes).
pub fn kyber_encapsulate(recipient_pub_key: &[u8]) -> Result<(ZeroizingBuf<Vec<u8>>, Vec<u8>), CryptoError> {
    inner::kyber_encapsulate(recipient_pub_key)
}

/// Decapsulate a ciphertext using the private key.
/// Returns the shared secret.
pub fn kyber_decapsulate(ciphertext: &[u8], priv_key_bytes: &[u8]) -> Result<ZeroizingBuf<Vec<u8>>, CryptoError> {
    inner::kyber_decapsulate(ciphertext, priv_key_bytes)
}
