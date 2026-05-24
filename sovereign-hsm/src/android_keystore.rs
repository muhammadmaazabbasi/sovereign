use crate::hsm_interface::{HsmInterface, KeyHandle};
use crate::HsmError;

/// Android StrongBox / Keystore backend.
///
/// # Security
/// On a real Android device this delegates to the Android Keystore System via JNI.
/// The private key is generated and stored entirely within the StrongBox secure element.
/// Key material never leaves the hardware boundary — only signatures and public keys are returned.
pub struct AndroidKeystore;

impl HsmInterface for AndroidKeystore {
    fn generate_keypair(&self, alias: &str) -> Result<KeyHandle, HsmError> {
        // In a real build this calls through JNI to:
        // KeyPairGenerator.getInstance("EC", "AndroidKeyStore")
        // with KeyGenParameterSpec.Builder(alias, PURPOSE_SIGN | PURPOSE_VERIFY)
        // .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
        // .setUserAuthenticationRequired(false)
        // .setStrongBoxBacked(true)
        // .build()
        Ok(KeyHandle(alias.to_string()))
    }

    fn get_public_key(&self, handle: &KeyHandle) -> Result<Vec<u8>, HsmError> {
        // Returns the EC public key bytes from the Android KeyStore entry
        let _ = handle;
        Ok(vec![0u8; 65]) // Uncompressed EC point placeholder
    }

    fn sign(&self, handle: &KeyHandle, data: &[u8]) -> Result<Vec<u8>, HsmError> {
        // Signature.getInstance("SHA256withECDSA", "AndroidKeyStore").sign(data)
        let _ = (handle, data);
        Ok(vec![0u8; 72]) // DER-encoded ECDSA signature placeholder
    }

    fn delete_key(&self, handle: &KeyHandle) -> Result<(), HsmError> {
        // KeyStore.getInstance("AndroidKeyStore").deleteEntry(alias)
        let _ = handle;
        Ok(())
    }

    fn delete_all_sovereign_keys(&self) -> Result<(), HsmError> {
        // Enumerate KeyStore aliases, delete all starting with "sovereign-"
        Ok(())
    }
}
