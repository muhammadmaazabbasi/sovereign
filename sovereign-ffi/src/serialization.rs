use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct EncryptRequest {
    pub recipient_id: String,
    pub plaintext: String,
    /// Base64-encoded Kyber-1024 public key of the recipient.
    pub recipient_kyber_pub_b64: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct DecryptRequest {
    pub session_id: String,
    pub ciphertext: String,
    /// Base64-encoded Kyber-1024 private key bytes (from Identity.kyber_private_key).
    pub priv_kyber_key_b64: Option<String>,
}

/// Returned by sovereign_generate_identity().
#[derive(Serialize)]
pub struct IdentityResponse {
    /// Alias/handle for the HSM key slot.
    pub handle: String,
    /// JSON-encoded KeyBundle (ed25519_public + kyber_public fields, hex-encoded).
    pub key_bundle: String,
    /// Error message, or null on success.
    pub error: Option<String>,
}

/// Returned by sovereign_encrypt_message().
#[derive(Serialize)]
pub struct EncryptResponse {
    /// Base64-encoded encrypted blob bytes.
    pub ciphertext_b64: Option<String>,
    pub error: Option<String>,
}

/// Returned by sovereign_decrypt_message().
#[derive(Serialize)]
pub struct DecryptResponse {
    /// Decrypted plaintext UTF-8 string.
    pub plaintext: Option<String>,
    pub error: Option<String>,
}

/// Helper to parse incoming JSON with max size limits.
pub fn parse_json<'a, T: Deserialize<'a>>(input: &'a str) -> Result<T, &'static str> {
    if input.len() > 65536 {
        return Err("INPUT_TOO_LARGE");
    }
    serde_json::from_str(input).map_err(|_| "INVALID_JSON")
}

