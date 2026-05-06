use sovereign_crypto_core::{
    decrypt_message, encrypt_message, generate_identity, EncryptedBlob, MessagePayload,
};

#[test]
fn test_complete_quantum_resistant_forward_secret_pipeline() {
    let _alice_identity = generate_identity().expect("Failed to generate Alice's identity");
    let bob_identity = generate_identity().expect("Failed to generate Bob's identity");

    let simulated_shared_secret = vec![0x55u8; 32];

    let payload = MessagePayload {
        sender: "alice".to_string(),
        recipient: "bob".to_string(),
        timestamp: "2026-05-06T00:00:00Z".to_string(),
        content: "Sovereign Layer 5 pipeline verification successful.".to_string(),
    };

    let encrypted_blob = encrypt_message(
        payload.clone(),
        simulated_shared_secret.clone(),
        bob_identity.pq_public_key.clone(),
    )
    .expect("Encryption pipeline failed");

    assert!(!encrypted_blob.ciphertext.is_empty());
    assert_eq!(encrypted_blob.nonce.len(), 12);
    assert!(!encrypted_blob.mac_tag.is_empty());
    assert!(!encrypted_blob.pq_ciphertext.is_empty());

    let decrypted_payload = decrypt_message(
        encrypted_blob.clone(),
        simulated_shared_secret.clone(),
        bob_identity.pq_private_key.clone(),
    )
    .expect("Decryption pipeline failed");

    assert_eq!(payload.sender, decrypted_payload.sender);
    assert_eq!(payload.recipient, decrypted_payload.recipient);
    assert_eq!(payload.timestamp, decrypted_payload.timestamp);
    assert_eq!(payload.content, decrypted_payload.content);

    // Tamper with symmetric ciphertext
    let mut tampered1: EncryptedBlob = encrypted_blob.clone();
    tampered1.ciphertext[0] ^= 0x01;
    assert!(decrypt_message(
        tampered1,
        simulated_shared_secret.clone(),
        bob_identity.pq_private_key.clone()
    )
    .is_err());

    // Tamper with PQ ciphertext bundle (should fail via mismatched derived hybrid key => AEAD failure)
    let mut tampered2: EncryptedBlob = encrypted_blob;
    tampered2.pq_ciphertext[0] ^= 0x01;
    assert!(decrypt_message(tampered2, simulated_shared_secret, bob_identity.pq_private_key).is_err());
}