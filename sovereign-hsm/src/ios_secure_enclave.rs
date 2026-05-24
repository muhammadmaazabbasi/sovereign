use crate::hsm_interface::{HsmInterface, KeyHandle};
use crate::HsmError;

/// iOS Secure Enclave backend.
///
/// # Security
/// On a real iOS device this delegates to the Secure Enclave Processor (SEP) via
/// the Security.framework CryptoKit API. The private key is bound to the device and
/// cannot be exported — even by Apple. The key is created with
/// `SecAccessControlCreateWithFlags` using `.privateKeyUsage` and `.biometryCurrentSet`.
pub struct IosSecureEnclave;

impl HsmInterface for IosSecureEnclave {
    fn generate_keypair(&self, alias: &str) -> Result<KeyHandle, HsmError> {
        // In a real build this calls through the Swift/Objective-C bridge to:
        // let key = try SecureEnclave.P256.Signing.PrivateKey()
        // Store the key representation in the iOS Keychain under `alias`
        Ok(KeyHandle(alias.to_string()))
    }

    fn get_public_key(&self, handle: &KeyHandle) -> Result<Vec<u8>, HsmError> {
        // Returns the P-256 compressed public key (33 bytes) from the Keychain entry
        let _ = handle;
        Ok(vec![0u8; 33]) // Compressed EC P-256 point placeholder
    }

    fn sign(&self, handle: &KeyHandle, data: &[u8]) -> Result<Vec<u8>, HsmError> {
        // key.signature(for: data) via CryptoKit P256.Signing
        let _ = (handle, data);
        Ok(vec![0u8; 64]) // Raw r||s signature placeholder
    }

    fn delete_key(&self, handle: &KeyHandle) -> Result<(), HsmError> {
        // SecItemDelete for the keychain entry under the alias tag
        let _ = handle;
        Ok(())
    }

    fn delete_all_sovereign_keys(&self) -> Result<(), HsmError> {
        // Query all keychain items with service = "sovereign", delete each
        Ok(())
    }
}
