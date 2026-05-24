# STRIDE Threat Model

## Spoofing
- **Threat**: An attacker impersonates a user.
- **Mitigation**: QR key exchange + safety numbers ensure out-of-band TOFU (Trust On First Use).

## Tampering
- **Threat**: Messages are modified in transit.
- **Mitigation**: AES-256-GCM AEAD tags provide cryptographic proof of message integrity.

## Repudiation
- **Threat**: A user denies sending a message.
- **Mitigation**: Signatures verify origin, though deniability features exist to allow repudiation post-receipt.

## Information Disclosure
- **Threat**: Metadata (sender, receiver, time) leaks.
- **Mitigation**: Tor transport routes messages anonymously, and the blind relay stores zero knowledge of identities.

## Denial of Service
- **Threat**: The service is disrupted.
- **Mitigation**: Relay redundancy and rate limiting are implemented.

## Elevation of Privilege
- **Threat**: An attacker escalates privileges to read keys.
- **Mitigation**: Hardware Security Modules (HSM) isolate private key material from the OS.
