# Cryptographic Choices

- **Algorithm**: AES-256-GCM
- **Standard**: NIST SP 800-38D
- **Library**: libsodium-sys
- **Rationale**: Provides both confidentiality and authenticity. Standardized and highly performant.

- **Algorithm**: ML-KEM-1024 (CRYSTALS-Kyber)
- **Standard**: FIPS 203
- **Library**: liboqs
- **Rationale**: Post-quantum key encapsulation to protect against "harvest now, decrypt later" attacks.

- **Algorithm**: Double Ratchet
- **Standard**: Signal Protocol
- **Library**: libsignal-protocol
- **Rationale**: Provides Perfect Forward Secrecy (PFS) and Post-Compromise Security (PCS).

- **Algorithm**: ED25519
- **Library**: libsodium-sys
- **Rationale**: Used for identity keys due to smaller signature sizes and faster verification compared to post-quantum signatures like Dilithium, optimizing mobile performance.
