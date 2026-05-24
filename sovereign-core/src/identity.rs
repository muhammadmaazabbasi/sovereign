use crate::errors::CryptoError;
use crate::kyber::kyber_generate_keypair;
use crate::zeroize::ZeroizingBuf;
use sovereign_hsm::hsm_interface::{HsmInterface, KeyHandle};
use serde::{Serialize, Deserialize};

/// Serializable key bundle exchanged via QR code during contact onboarding.
///
/// Contains BOTH the classical ED25519 public key (for signatures) and
/// the post-quantum Kyber-1024 public key (for KEM).
#[derive(Serialize, Deserialize)]
pub struct KeyBundle {
    /// ED25519 public key (32 bytes), hex-encoded.
    pub ed25519_public: String,
    /// Kyber-1024 public key (~1568 bytes), hex-encoded.
    pub kyber_public: String,
}

/// Represents the local identity with associated HSM handle and public key bundle.
///
/// # Security
/// We use ED25519 for identity to maintain an optimal balance between performance
/// and security. Dilithium signatures are significantly larger and computationally
/// expensive for a mobile environment; Kyber provides the PQ defense.
pub struct Identity {
    pub key_handle: KeyHandle,
    pub public_key: Vec<u8>,
    /// Raw Kyber private key bytes (ZeroizingBuf drops them on exit).
    pub kyber_private_key: ZeroizingBuf<Vec<u8>>,
}

impl Identity {
    /// Generate a fresh identity:
    /// 1. ED25519 keypair via the HSM (private key stays in HSM).
    /// 2. Kyber-1024 keypair via oqs (private key kept in ZeroizingBuf).
    /// 3. Serialize both public keys into a JSON KeyBundle stored in `public_key`.
    pub fn generate(hsm: &impl HsmInterface, alias: &str) -> Result<Self, CryptoError> {
        // Step 1: Generate ED25519 identity key in the HSM.
        let handle = hsm.generate_keypair(alias)
            .map_err(|_| CryptoError::HardwareError)?;

        let ed25519_pub = hsm.get_public_key(&handle)
            .map_err(|_| CryptoError::HardwareError)?;

        // Step 2: Generate Kyber-1024 keypair.
        let (kyber_pub, kyber_priv) = kyber_generate_keypair()?;

        // Step 3: Build and serialize the key bundle.
        let bundle = KeyBundle {
            ed25519_public: hex::encode(&ed25519_pub),
            kyber_public: hex::encode(&kyber_pub),
        };
        let bundle_json = serde_json::to_vec(&bundle)
            .map_err(|_| CryptoError::KeyGenerationFailed)?;

        Ok(Self {
            key_handle: handle,
            public_key: bundle_json,
            kyber_private_key: kyber_priv,
        })
    }
}

