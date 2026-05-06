import sys
import os
import shutil

# 1. WINDOWS DLL SECURITY PATCH (Crucial for Windows Python 3.8+)
# This forces Python to look inside your target/release folder for the raw compiled DLL
dll_dir = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "target", "release"))
if os.path.exists(dll_dir):
    print(f"[DLL] Adding DLL search path: {dll_dir}")
    os.add_dll_directory(dll_dir)
else:
    print(f"[WARN] Could not find target release folder at {dll_dir}")

# UniFFI-generated sovereign.py loads the DLL from the same directory as sovereign.py.
# Mirror the release DLL into this folder when needed.
bindings_dir = os.path.abspath(os.path.dirname(__file__))
source_dll = os.path.join(dll_dir, "sovereign_crypto_core.dll")
target_dll = os.path.join(bindings_dir, "sovereign_crypto_core.dll")
if os.path.exists(source_dll) and not os.path.exists(target_dll):
    shutil.copy2(source_dll, target_dll)
    print(f"[DLL] Copied runtime DLL to bindings folder: {target_dll}")

# Ensure Python can import the sovereign.py file standing in the same folder
sys.path.append(bindings_dir)

try:
    import sovereign
except ImportError as e:
    print(f"[ERROR] Failed to import sovereign module: {e}")
    sys.exit(1)

print("\n[RUN] Sovereign FFI boundary verification")

# 2. Generate PQ/Classic Identities
print("[Step 1] Generating Alice and Bob identities...")
try:
    alice = sovereign.generate_identity()
    bob = sovereign.generate_identity()
    print("   [OK] Identities generated over FFI boundary")
except Exception as e:
    print(f"   [ERROR] Identity generation failed: {e}")
    sys.exit(1)

# 3. Setup a mock 32-byte shared key
mock_shared_secret = bytes([0xAA] * 32)

# 4. Alice encrypts the message
payload = sovereign.MessagePayload(
    sender="alice",
    recipient="bob",
    timestamp="2026-05-06T00:00:00Z",
    content="Quantum computers cannot read this message.",
)
print(f"[Step 2] Alice encrypting content: '{payload.content}'")

try:
    # Pass Bob's public key bytes to encapsulate the message securely.
    # Layer 5 API expects a MessagePayload object, not a raw string.
    encrypted_blob = sovereign.encrypt_message(
        payload,
        mock_shared_secret,
        bob.pq_public_key
    )
    print(f"   [OK] Message encrypted successfully")
    print(f"   -> Ciphertext: {len(encrypted_blob.ciphertext)} bytes")
    print(f"   -> Auth Tag: {len(encrypted_blob.mac_tag)} bytes")
    print(f"   -> PQ Ciphertext: {len(encrypted_blob.pq_ciphertext)} bytes")
except Exception as e:
    print(f"   [ERROR] Encryption failed: {e}")
    sys.exit(1)

# 5. Bob decrypts the message
print("[Step 3] Bob decrypting message...")
try:
    decrypted_payload = sovereign.decrypt_message(
        encrypted_blob,
        mock_shared_secret,
        bob.pq_private_key
    )
    print(f"   -> Decrypted content: '{decrypted_payload.content}'")
except Exception as e:
    print(f"   [ERROR] Decryption failed: {e}")
    sys.exit(1)

# 6. Final Validation Check
if (
    decrypted_payload.sender == payload.sender
    and decrypted_payload.recipient == payload.recipient
    and decrypted_payload.timestamp == payload.timestamp
    and decrypted_payload.content == payload.content
):
    print("\n[PASS] FFI boundary verified: Python runtime successfully drove the Rust core")
else:
    print("\n[FAIL] Verification failed: Decrypted payload mismatch")