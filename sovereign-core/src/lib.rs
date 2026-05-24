pub mod aes_gcm;
pub mod encryption;
pub mod errors;
pub mod identity;
pub mod kyber;
pub mod session;
pub mod zeroize;

// Public API surface exposed via FFI bridge (to be used by sovereign-ffi)
pub use errors::CryptoError;
pub use identity::Identity;
pub use session::Session;
pub use encryption::{encrypt_message, decrypt_message, EncryptedBlob};
pub use kyber::kyber_generate_keypair;

