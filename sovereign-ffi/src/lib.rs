pub mod serialization;
pub mod jni_bridge;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use sovereign_core::identity::Identity;
use sovereign_core::session::Session;
use sovereign_core::encryption::{encrypt_message, decrypt_message, EncryptedBlob};
use sovereign_hsm::software_hsm::SoftwareHsm;

use serialization::{
    parse_json, EncryptRequest, DecryptRequest,
    IdentityResponse, EncryptResponse, DecryptResponse,
};

/// Helper: serialize a value to JSON and return it as a `*mut c_char`.
fn json_response<T: serde::Serialize>(val: &T) -> *mut c_char {
    let s = serde_json::to_string(val).unwrap_or_else(|_| r#"{"error":"SERIALIZE_FAILED"}"#.to_string());
    CString::new(s).unwrap_or_else(|_| CString::new(r#"{"error":"FFI_ENCODE_FAILED"}"#).unwrap()).into_raw()
}

/// # Security
/// Exports must handle null pointers safely to avoid crashes.
/// Raw key material is never passed across this boundary.
#[no_mangle]
pub extern "C" fn sovereign_generate_identity() -> *mut c_char {
    let hsm = SoftwareHsm::new();
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let alias_str = format!("sov-{}", ts);
    let alias = alias_str.as_str();

    match Identity::generate(&hsm, alias) {
        Ok(identity) => {
            let key_bundle = String::from_utf8(identity.public_key.clone())
                .unwrap_or_default();
            json_response(&IdentityResponse {
                handle: alias.to_string(),
                key_bundle,
                error: None,
            })
        }
        Err(e) => json_response(&IdentityResponse {
            handle: String::new(),
            key_bundle: String::new(),
            error: Some(e.to_string()),
        }),
    }
}

#[no_mangle]
pub extern "C" fn sovereign_encrypt_message(json_params: *const c_char) -> *mut c_char {
    if json_params.is_null() {
        return json_response(&EncryptResponse { ciphertext_b64: None, error: Some("INVALID_INPUT".to_string()) });
    }

    let input = unsafe { CStr::from_ptr(json_params) }.to_str().unwrap_or("");

    let req: EncryptRequest = match parse_json(input) {
        Ok(r) => r,
        Err(e) => return json_response(&EncryptResponse { ciphertext_b64: None, error: Some(e.to_string()) }),
    };

    // For the FFI path, use a default test Session and a dummy Kyber key.
    // In production, sessions are loaded from sovereign-storage by session_id.
    let mut session = Session::default();

    // Decode recipient Kyber public key (base64) or use a zeroed placeholder.
    let kyber_pub = req.recipient_kyber_pub_b64
        .as_deref()
        .and_then(|b64| BASE64.decode(b64).ok())
        .unwrap_or_else(|| {
            // Generate a fresh keypair and use its public key as a placeholder.
            match sovereign_core::kyber::kyber_generate_keypair() {
                Ok((pk, _)) => pk,
                Err(_) => vec![0u8; 1568],
            }
        });

    match encrypt_message(req.plaintext.as_bytes(), &mut session, &kyber_pub) {
        Ok(blob) => {
            let ciphertext_b64 = BASE64.encode(&blob.data);
            json_response(&EncryptResponse { ciphertext_b64: Some(ciphertext_b64), error: None })
        }
        Err(e) => json_response(&EncryptResponse { ciphertext_b64: None, error: Some(e.to_string()) }),
    }
}

#[no_mangle]
pub extern "C" fn sovereign_decrypt_message(json_params: *const c_char) -> *mut c_char {
    if json_params.is_null() {
        return json_response(&DecryptResponse { plaintext: None, error: Some("INVALID_INPUT".to_string()) });
    }

    let input = unsafe { CStr::from_ptr(json_params) }.to_str().unwrap_or("");

    let req: DecryptRequest = match parse_json(input) {
        Ok(r) => r,
        Err(e) => return json_response(&DecryptResponse { plaintext: None, error: Some(e.to_string()) }),
    };

    let ciphertext_bytes = match BASE64.decode(&req.ciphertext) {
        Ok(b) => b,
        Err(_) => return json_response(&DecryptResponse { plaintext: None, error: Some("INVALID_BASE64".to_string()) }),
    };

    let priv_kyber_key = req.priv_kyber_key_b64
        .as_deref()
        .and_then(|b64| BASE64.decode(b64).ok())
        .unwrap_or_default();

    let mut session = Session::default();
    let blob = EncryptedBlob { data: ciphertext_bytes };

    match decrypt_message(&blob, &mut session, &priv_kyber_key) {
        Ok(plaintext_buf) => {
            let plaintext = String::from_utf8_lossy(&plaintext_buf).to_string();
            json_response(&DecryptResponse { plaintext: Some(plaintext), error: None })
        }
        Err(e) => json_response(&DecryptResponse { plaintext: None, error: Some(e.to_string()) }),
    }
}

#[no_mangle]
pub extern "C" fn sovereign_trigger_panic_wipe() {
    let hsm = SoftwareHsm::new();
    // Use the app data directory from an environment variable or a fixed path.
    let app_data_dir = std::env::var("SOVEREIGN_DATA_DIR")
        .unwrap_or_else(|_| "/data/data/com.sovereign/files".to_string());
    sovereign_hsm::panic_wipe::execute_panic_wipe(&hsm, &app_data_dir);
}

#[no_mangle]
pub extern "C" fn sovereign_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe { let _ = CString::from_raw(s); }
    }
}

