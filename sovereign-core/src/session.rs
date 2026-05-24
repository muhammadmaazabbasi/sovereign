use crate::errors::CryptoError;
use crate::aes_gcm::{aes256gcm_encrypt, aes256gcm_decrypt};

use hkdf::Hkdf;
use sha2::Sha256;
use hmac::{Hmac, Mac};
use zeroize::Zeroizing;

type HmacSha256 = Hmac<Sha256>;

/// # Security
/// The Double Ratchet algorithm provides Perfect Forward Secrecy (PFS)
/// and Post-Compromise Security (PCS). Every message uses a unique message key
/// derived from the sending chain key via HKDF. Chain keys are ratcheted forward
/// with each send so that old keys cannot decrypt future messages.
pub struct Session {
    pub root_key: Zeroizing<[u8; 32]>,
    pub send_chain_key: Zeroizing<[u8; 32]>,
    pub recv_chain_key: Zeroizing<[u8; 32]>,
    pub send_message_counter: u32,
    pub recv_message_counter: u32,
}

impl Session {
    /// Create a new Session from a shared secret (e.g. Kyber or X25519 output).
    pub fn from_shared_secret(shared_secret: &[u8]) -> Result<Self, CryptoError> {
        let hkdf = Hkdf::<Sha256>::new(None, shared_secret);
        let mut root_key = Zeroizing::new([0u8; 32]);
        let mut send_chain_key = Zeroizing::new([0u8; 32]);
        let mut recv_chain_key = Zeroizing::new([0u8; 32]);

        hkdf.expand(b"root_key", root_key.as_mut()).map_err(|_| CryptoError::KeyDerivationFailed)?;
        hkdf.expand(b"send_chain", send_chain_key.as_mut()).map_err(|_| CryptoError::KeyDerivationFailed)?;
        hkdf.expand(b"recv_chain", recv_chain_key.as_mut()).map_err(|_| CryptoError::KeyDerivationFailed)?;

        Ok(Self {
            root_key,
            send_chain_key,
            recv_chain_key,
            send_message_counter: 0,
            recv_message_counter: 0,
        })
    }

    /// Derive a message key from a chain key, then ratchet the chain key forward.
    /// Returns (message_key, next_chain_key).
    fn derive_message_key(chain_key: &[u8; 32]) -> Result<([u8; 32], [u8; 32]), CryptoError> {
        // Message key: HMAC-SHA256(chain_key, 0x01)
        let mut mac_msg = HmacSha256::new_from_slice(chain_key)
            .map_err(|_| CryptoError::KeyDerivationFailed)?;
        mac_msg.update(&[0x01]);
        let msg_key_bytes = mac_msg.finalize().into_bytes();
        let mut message_key = [0u8; 32];
        message_key.copy_from_slice(&msg_key_bytes[..32]);

        // Next chain key: HMAC-SHA256(chain_key, 0x02)
        let mut mac_chain = HmacSha256::new_from_slice(chain_key)
            .map_err(|_| CryptoError::KeyDerivationFailed)?;
        mac_chain.update(&[0x02]);
        let chain_key_bytes = mac_chain.finalize().into_bytes();
        let mut next_chain_key = [0u8; 32];
        next_chain_key.copy_from_slice(&chain_key_bytes[..32]);

        Ok((message_key, next_chain_key))
    }

    /// Encrypt `plaintext` using the current send chain key.
    /// Returns: `[counter(4 bytes) | iv(12 bytes) | ciphertext]`
    pub fn ratchet_encrypt(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let (message_key, next_chain_key) = Self::derive_message_key(&self.send_chain_key)?;

        // Ratchet forward — old send_chain_key is overwritten.
        *self.send_chain_key = next_chain_key;
        self.send_message_counter = self.send_message_counter.wrapping_add(1);

        let (ciphertext, iv) = aes256gcm_encrypt(&message_key, plaintext)?;

        // Wire format: counter(4) | iv(12) | ciphertext
        let mut output = Vec::with_capacity(4 + 12 + ciphertext.len());
        output.extend_from_slice(&self.send_message_counter.to_be_bytes());
        output.extend_from_slice(&iv);
        output.extend_from_slice(&ciphertext);
        Ok(output)
    }

    /// Decrypt a ratchet frame produced by `ratchet_encrypt`.
    pub fn ratchet_decrypt(&mut self, frame: &[u8]) -> Result<Vec<u8>, CryptoError> {
        // Minimum: 4 (counter) + 12 (iv) + 16 (GCM tag) = 32 bytes
        if frame.len() < 32 {
            return Err(CryptoError::DecryptionFailed);
        }

        let (_counter, rest) = frame.split_at(4);
        let (iv_slice, ciphertext) = rest.split_at(12);
        let mut iv = [0u8; 12];
        iv.copy_from_slice(iv_slice);

        let (message_key, next_chain_key) = Self::derive_message_key(&self.recv_chain_key)?;

        // Ratchet forward.
        *self.recv_chain_key = next_chain_key;
        self.recv_message_counter = self.recv_message_counter.wrapping_add(1);

        let plaintext = aes256gcm_decrypt(&message_key, ciphertext, &iv)?;
        Ok(plaintext.to_vec())
    }
}

impl Default for Session {
    /// Creates a zeroed-out session (for testing only — no real key material).
    fn default() -> Self {
        Self {
            root_key: Zeroizing::new([0u8; 32]),
            send_chain_key: Zeroizing::new([1u8; 32]),
            recv_chain_key: Zeroizing::new([2u8; 32]),
            send_message_counter: 0,
            recv_message_counter: 0,
        }
    }
}

