use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ed25519_dalek::{SigningKey, VerifyingKey, Signer};
use rand::rngs::OsRng;

use crate::hsm_interface::{HsmInterface, KeyHandle};
use crate::HsmError;

/// In-memory software HSM for desktop builds and unit tests.
///
/// # Security
/// This is NOT suitable for production mobile use. On Android, use `AndroidKeystore`.
/// On iOS, use `IosSecureEnclave`. This implementation stores private keys in heap
/// memory, which is acceptable for a test/desktop environment but provides no
/// hardware-level tamper resistance.
pub struct SoftwareHsm {
    keys: Arc<Mutex<HashMap<String, SigningKey>>>,
}

impl SoftwareHsm {
    pub fn new() -> Self {
        Self {
            keys: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl Default for SoftwareHsm {
    fn default() -> Self {
        Self::new()
    }
}

impl HsmInterface for SoftwareHsm {
    fn generate_keypair(&self, alias: &str) -> Result<KeyHandle, HsmError> {
        let mut rng = OsRng;
        let signing_key = SigningKey::generate(&mut rng);
        let mut store = self.keys.lock().map_err(|_| HsmError::HardwareError)?;
        store.insert(alias.to_string(), signing_key);
        Ok(KeyHandle(alias.to_string()))
    }

    fn get_public_key(&self, handle: &KeyHandle) -> Result<Vec<u8>, HsmError> {
        let store = self.keys.lock().map_err(|_| HsmError::HardwareError)?;
        let signing_key = store.get(&handle.0).ok_or(HsmError::KeyNotFound)?;
        let verifying_key: VerifyingKey = signing_key.verifying_key();
        Ok(verifying_key.to_bytes().to_vec())
    }

    fn sign(&self, handle: &KeyHandle, data: &[u8]) -> Result<Vec<u8>, HsmError> {
        let store = self.keys.lock().map_err(|_| HsmError::HardwareError)?;
        let signing_key = store.get(&handle.0).ok_or(HsmError::KeyNotFound)?;
        let signature = signing_key.sign(data);
        Ok(signature.to_bytes().to_vec())
    }

    fn delete_key(&self, handle: &KeyHandle) -> Result<(), HsmError> {
        let mut store = self.keys.lock().map_err(|_| HsmError::HardwareError)?;
        store.remove(&handle.0);
        Ok(())
    }

    fn delete_all_sovereign_keys(&self) -> Result<(), HsmError> {
        let mut store = self.keys.lock().map_err(|_| HsmError::HardwareError)?;
        // Remove all keys with the sovereign namespace prefix
        store.retain(|key, _| !key.starts_with("sovereign-"));
        Ok(())
    }
}
