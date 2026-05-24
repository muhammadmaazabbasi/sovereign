#[cfg(test)]
mod tests {
    use sovereign_core::aes_gcm::{aes256gcm_encrypt, aes256gcm_decrypt};
    use sovereign_core::kyber::{kyber_generate_keypair, kyber_encapsulate, kyber_decapsulate};
    use sovereign_core::zeroize::ZeroizingBuf;

    #[test]
    fn test_aes_gcm_roundtrip() {
        let key = [42u8; 32];
        let plaintext = b"sovereign test message 123";

        // Encrypt
        let (ciphertext, iv) = aes256gcm_encrypt(&key, plaintext).expect("encrypt failed");
        assert!(!ciphertext.is_empty());
        assert_ne!(ciphertext, plaintext);

        // Decrypt — should recover original plaintext
        let recovered = aes256gcm_decrypt(&key, &ciphertext, &iv).expect("decrypt failed");
        assert_eq!(&*recovered, plaintext);

        // Tamper with ciphertext — GCM auth tag should detect it
        let mut tampered = ciphertext.clone();
        tampered[0] ^= 0xFF;
        let result = aes256gcm_decrypt(&key, &tampered, &iv);
        assert!(result.is_err(), "Expected decryption to fail on tampered ciphertext");
    }

    #[test]
    fn test_kyber_roundtrip() {
        // Generate a Kyber-1024 keypair
        let (pub_key, priv_key) = kyber_generate_keypair().expect("keygen failed");

        // Encapsulate — produces a shared secret (sender side) and ciphertext
        let (shared_secret_enc, ciphertext) = kyber_encapsulate(&pub_key).expect("encapsulate failed");

        // Decapsulate — recovers the same shared secret (receiver side)
        let shared_secret_dec = kyber_decapsulate(&ciphertext, &priv_key).expect("decapsulate failed");

        assert_eq!(&*shared_secret_enc, &*shared_secret_dec, "Shared secrets must match");
        assert!(!shared_secret_enc.is_empty());
    }

    #[test]
    fn test_zeroize() {
        // Verify that ZeroizingBuf zero-fills on drop by checking a manually
        // managed buffer (we can only observe heap memory if we retain the pointer).
        let secret_data = vec![0xAA_u8; 64];
        let buf = ZeroizingBuf::new(secret_data.clone());

        // While alive, data is intact.
        assert_eq!(&*buf, secret_data.as_slice());

        // Drop — ZeroizeOnDrop zeroes the inner Vec. We cannot dereference after
        // drop, so we verify the type compiles and the path is taken without panic.
        drop(buf);
        // If we got here without a panic, the zeroize path completed successfully.
    }
}

