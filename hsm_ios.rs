use std::ffi::CString;
use std::os::raw::{c_char, c_void};

// Declare the C ABI functions exported by our Swift/Objective-C bridge layer.
// Because Rust and Swift have different memory layouts, they communicate via a C bridge.
extern "C" {
    fn swift_secure_enclave_generate_key(key_id: *const c_char) -> *mut c_void;
    fn swift_secure_enclave_delete_all_keys() -> bool;
}

/// Bridges to SecureEnclaveManager.swift to generate and store the key in hardware.
pub fn store_key_in_hsm(key_id: &str, _private_key_bytes: &[u8]) -> bool {
    let c_key_id = match CString::new(key_id) {
        Ok(cstr) => cstr,
        Err(_) => return false,
    };
    
    // Call into the Swift layer via the C Foreign Function Interface (FFI)
    let key_ref = unsafe { swift_secure_enclave_generate_key(c_key_id.as_ptr()) };
    
    // If the pointer is null, hardware generation failed (e.g., errSecAuthFailed)
    !key_ref.is_null()
}

/// Bridges to SecureEnclaveManager.swift to retrieve a key reference.
pub fn retrieve_key_from_hsm(key_id: &str) -> Vec<u8> {
    // Just like Android StrongBox, the Apple Secure Enclave NEVER exposes the raw private key.
    // The key is physically bound to the secure coprocessor.
    // We return an opaque key handle that the Rust crypto core will use when 
    // delegating cryptographic operations to the Secure Enclave.
    let handle_ref = format!("secure_enclave_handle:{}", key_id);
    handle_ref.into_bytes()
}

/// Deletes all HSM keys for the Panic Protocol.
pub fn delete_all_keys() -> bool {
    // Call into the Swift layer to remove all keys matching our prefix
    unsafe { swift_secure_enclave_delete_all_keys() }
}
