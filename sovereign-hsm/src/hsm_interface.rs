use crate::HsmError;

/// A handle to a key stored in the hardware security module.
/// The handle is an alias string (e.g. "sovereign-identity-key").
/// Raw key material NEVER crosses this boundary in a real HSM.
#[derive(Clone, Debug)]
pub struct KeyHandle(pub String);

/// The platform-agnostic interface every HSM backend must implement.
pub trait HsmInterface {
    /// Generate an ED25519 + Kyber-1024 keypair under the given alias.
    /// Returns a handle to the private key material stored inside the HSM.
    fn generate_keypair(&self, alias: &str) -> Result<KeyHandle, HsmError>;

    /// Retrieve the ED25519 public key bytes associated with a handle.
    fn get_public_key(&self, handle: &KeyHandle) -> Result<Vec<u8>, HsmError>;

    /// Sign `data` with the private ED25519 key referenced by `handle`.
    fn sign(&self, handle: &KeyHandle, data: &[u8]) -> Result<Vec<u8>, HsmError>;

    /// Delete a single key from the HSM store.
    fn delete_key(&self, handle: &KeyHandle) -> Result<(), HsmError>;

    /// Delete ALL keys tagged with the sovereign namespace.
    /// Used exclusively by the Panic Wipe sequence.
    fn delete_all_sovereign_keys(&self) -> Result<(), HsmError>;
}
