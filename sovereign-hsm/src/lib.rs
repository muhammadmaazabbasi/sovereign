pub mod android_keystore;
pub mod hsm_interface;
pub mod ios_secure_enclave;
pub mod panic_wipe;
pub mod software_hsm;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum HsmError {
    #[error("Hardware security module error")]
    HardwareError,
    #[error("Key not found in HSM store")]
    KeyNotFound,
    #[error("Signature verification failed")]
    SignatureError,
}

// Re-export the most commonly used types for convenience
pub use hsm_interface::{HsmInterface, KeyHandle};
pub use software_hsm::SoftwareHsm;
