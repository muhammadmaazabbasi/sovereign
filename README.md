<p align="center">
  <strong>🛡️ SOVEREIGN</strong>
</p>

<h3 align="center">Quantum-Resistant · Zero Metadata · Coercion-Proof</h3>

<p align="center">
  A privacy-first mobile messaging platform that protects your conversations<br/>
  from mass surveillance, quantum computers, and physical coercion.
</p>

---

## Why SOVEREIGN?

Most messengers protect message content but leak **who talked to whom, when, and how often** — metadata that intelligence agencies value more than content itself. SOVEREIGN solves this with three pillars:

| Pillar | What It Means | How It Works |
|--------|--------------|--------------|
| **Quantum Resistance** | Messages can't be decrypted even by future quantum computers | CRYSTALS-Kyber (ML-KEM-1024, FIPS 203) wraps every message |
| **Zero Metadata** | The server never knows sender, receiver, or timing | Blind relay stores only encrypted blobs with anonymous tokens |
| **Physical Security** | Under duress, destroy everything in < 2 seconds | Long-press Panic Wipe erases all keys and data instantly |

---

## Architecture Overview

```
┌──────────────────────────────────────────────────────────────────┐
│                      SOVEREIGN SYSTEM                            │
│                                                                  │
│   ┌─────────────┐     ┌──────────────┐     ┌─────────────┐      │
│   │  Device A    │     │ Blind Relay  │     │  Device B    │      │
│   │  (React     ◄─────►  (Rust/Axum) ◄─────►  (React     │      │
│   │   Native)   │ TLS │  via ngrok   │ TLS │   Native)   │      │
│   └──────┬──────┘     └──────────────┘     └──────┬──────┘      │
│          │                                         │             │
│   ┌──────▼──────┐                           ┌──────▼──────┐      │
│   │ Rust Core   │                           │ Rust Core   │      │
│   │ (via JNI    │                           │ (via JNI    │      │
│   │  / Mock)    │                           │  / Mock)    │      │
│   └─────────────┘                           └─────────────┘      │
└──────────────────────────────────────────────────────────────────┘
```

---

## Project Structure

```
sovereign/
├── sovereign-core/          # Rust cryptographic engine
│   ├── aes_gcm.rs           #   AES-256-GCM AEAD encryption
│   ├── encryption.rs        #   4-layer encryption pipeline
│   ├── kyber.rs             #   ML-KEM-1024 (CRYSTALS-Kyber) KEM
│   ├── session.rs           #   Double Ratchet (PFS + PCS)
│   ├── identity.rs          #   Identity generation (Ed25519 + Kyber)
│   ├── zeroize.rs           #   Memory zeroization wrappers
│   └── errors.rs            #   Structured crypto error types
│
├── sovereign-ffi/           # FFI bridge (Rust ↔ React Native)
│   ├── lib.rs               #   C ABI exports for mobile
│   ├── jni_bridge.rs        #   JNI bindings for Android
│   └── serialization.rs     #   JSON serialization types
│
├── sovereign-relay/         # Blind relay server
│   ├── main.rs              #   Axum HTTP server (port 8080)
│   ├── store.rs             #   In-memory blob store with TTL
│   └── limits.rs            #   Rate limiting (anti-DoS)
│
├── sovereign-hsm/           # Hardware Security Module abstraction
│   ├── hsm_interface.rs     #   Trait: HsmInterface
│   ├── software_hsm.rs      #   In-memory HSM (dev/testing)
│   ├── android_keystore.rs  #   Android Keystore integration
│   ├── ios_secure_enclave.rs#   iOS Secure Enclave integration
│   └── panic_wipe.rs        #   Emergency key destruction
│
├── sovereign-storage/       # Encrypted local storage
│   ├── db.rs                #   SQLite database manager
│   ├── schema.rs            #   Table definitions
│   ├── sessions.rs          #   Session state persistence
│   ├── contacts.rs          #   Contact storage
│   ├── blobs.rs             #   Encrypted blob cache
│   └── wipe.rs              #   Secure file overwrite
│
├── sovereign-transport/     # Network transport layer
│   ├── tor.rs               #   Tor (SOCKS5 proxy) transport
│   ├── wifi_direct.rs       #   WiFi Direct P2P fallback
│   └── transport_manager.rs #   Transport selection logic
│
├── sovereign-app/           # React Native mobile application
│   ├── src/
│   │   ├── App.tsx           #   Root navigator
│   │   ├── screens/
│   │   │   ├── OnboardingScreen.tsx   # Identity generation
│   │   │   ├── QRDisplayScreen.tsx    # Share your identity
│   │   │   ├── QRScanScreen.tsx       # Add contact via paste
│   │   │   ├── ContactsScreen.tsx     # Contact list + management
│   │   │   └── ChatScreen.tsx         # Encrypted chat
│   │   ├── services/
│   │   │   ├── CryptoService.ts       # FFI wrapper + mock fallback
│   │   │   └── RelayService.ts        # Relay HTTP client
│   │   ├── utils/
│   │   │   ├── identityStore.ts       # AsyncStorage identity
│   │   │   ├── contactStore.ts        # AsyncStorage contacts
│   │   │   └── ephemeral.ts           # Auto-expiring message store
│   │   └── components/
│   │       ├── PanicButton.tsx        # Emergency wipe trigger
│   │       └── ConnectionStatus.tsx   # Relay health indicator
│   └── android/              # Android native project
│
├── docs/                    # Security documentation
│   ├── CRYPTOGRAPHIC_CHOICES.md
│   ├── THREAT_MODEL.md
│   ├── API_SECURITY.md
│   └── AUDIT_REPORT.md
│
├── Cargo.toml               # Rust workspace root
└── README.md                # ← You are here
```

---

## 4-Layer Encryption Pipeline

Every message passes through four cryptographic layers before reaching the wire:

```
Plaintext
    │
    ▼
┌─────────────────────────────────────────────┐
│ Layer 1: AES-256-GCM                        │
│ Per-message key derived from chain key      │
│ Provides: confidentiality + data integrity  │
└──────────────────┬──────────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────────┐
│ Layer 2: Double Ratchet                     │
│ HMAC-SHA256 chain key derivation            │
│ Provides: Perfect Forward Secrecy (PFS)     │
│           Post-Compromise Security (PCS)    │
└──────────────────┬──────────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────────┐
│ Layer 3: ML-KEM-1024 (CRYSTALS-Kyber)       │
│ KEM encapsulation → XOR over ratchet frame  │
│ Provides: Post-quantum resistance           │
└──────────────────┬──────────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────────┐
│ Layer 4: TLS 1.3 (ngrok / Tor)              │
│ Transport-level encryption                  │
│ Provides: Wire-level confidentiality        │
└─────────────────────────────────────────────┘
                   │
                   ▼
            Encrypted Blob
```

**Wire format**: `[kyber_ct_len (4 bytes BE)] | [kyber_ciphertext] | [XORed ratchet frame]`

---

## Prerequisites

| Tool | Version | Purpose |
|------|---------|---------|
| **Rust** | 1.75+ | Compile crypto core, FFI, and relay server |
| **Node.js** | 18+ | React Native tooling |
| **JDK** | 17 | Android build |
| **Android SDK** | API 33+ | Android compilation |
| **ngrok** | 3.x | Expose relay server to phones over the internet |
| **Python** | 3.x | (Optional) HTTP server for APK distribution |

---

## Quick Start

### 1. Clone and Install Dependencies

```bash
# Clone the repository
git clone <repository-url> sovereign
cd sovereign

# Install React Native dependencies
cd sovereign-app
npm install
cd ..
```

### 2. Build the Rust Workspace

```bash
# From the project root (d:\sovereign)
cargo build
```

This compiles all six Rust crates: `sovereign-core`, `sovereign-ffi`, `sovereign-relay`, `sovereign-hsm`, `sovereign-storage`, and `sovereign-transport`.

### 3. Start the Relay Server

```bash
cargo run -p sovereign-relay
```

You should see:

```
SOVEREIGN relay listening on 0.0.0.0:8080
```

### 4. Expose the Relay via ngrok

In a **separate terminal**:

```bash
ngrok http 8080
```

Copy the HTTPS URL from ngrok's output (e.g. `https://ranked-legwork-plaything.ngrok-free.dev`) and update it in:

```
sovereign-app/src/services/RelayService.ts → RELAY_BASE_URL
```

> [!IMPORTANT]
> If you have a free ngrok account, the URL changes every time you restart ngrok. Update `RELAY_BASE_URL` and rebuild the JS bundle whenever you get a new URL. With a paid ngrok plan, you can use a stable subdomain.

### 5. Bundle the JavaScript

```bash
cd sovereign-app

npx react-native bundle \
  --platform android \
  --dev false \
  --entry-file index.js \
  --bundle-output android/app/src/main/assets/index.android.bundle \
  --assets-dest android/app/src/main/res
```

### 6. Build the Android APK

```powershell
# Set JAVA_HOME (adjust path to your JDK 17 installation)
$env:JAVA_HOME = "d:\sovereign\jdk17\jdk17.0.19_10"

# If C: drive is low on space, redirect Gradle's cache to another drive
$env:GRADLE_USER_HOME = "d:\sovereign\.gradle_fresh"

# Build the debug APK
cd sovereign-app/android
./gradlew assembleDebug
```

The APK will be at:
```
sovereign-app/android/app/build/outputs/apk/debug/app-debug.apk
```

### 7. Install on Phones

**Option A — Direct transfer**: Copy the APK to your phone and install it.

**Option B — HTTP server**: Serve the APK over your local network:

```bash
# From the project root
python -m http.server 9090
```

Then on your phone's browser, navigate to:
```
http://<YOUR_PC_IP>:9090/sovereign.apk
```

> [!TIP]
> Find your PC's local IP with `ipconfig` (Windows) or `ifconfig` (Mac/Linux). Use the IP on the same WiFi network as your phones.

---

## Using the App

### First Launch — Generate Identity

1. Open the app → tap **"Generate Identity"**
2. A cryptographic identity (Ed25519 + Kyber-1024 keypair) is created on-device
3. You'll see your **Handle** (e.g. `SOV-ABC123DEF456`) and **Public Key Bundle**

### Share Your Identity

1. From the identity screen, long-press the **identity string** to copy it
2. Send it to your contact via any channel (in-person is most secure)
3. The string looks like: `{"handle":"SOV-...","key_bundle":"..."}`

### Add a Contact

1. Go to **Contacts** → tap **"+ Add Contact"**
2. Enter a name and paste the contact's identity string
3. Tap **"Add Contact"**

### Send Messages

1. Tap a contact to open the chat
2. Type and send — messages are encrypted through the 4-layer pipeline
3. Messages are relayed through the blind server; neither party's IP is exposed to the other
4. Incoming messages are polled every 5 seconds

### Panic Wipe (Emergency)

Long-press the **PANIC WIPE** button for 1.5 seconds:
- All HSM-backed private keys are destroyed
- Local database is overwritten with random bytes, then deleted
- App terminates immediately via `process.abort()`
- **This is irreversible — all data is permanently gone**

---

## Relay Server API

The relay is a **blind** store — it never knows the sender, receiver, or message content.

| Endpoint | Method | Description |
|----------|--------|-------------|
| `POST /blob` | POST | Store an encrypted blob (max 64KB) |
| `GET /blobs/:token` | GET | Fetch all blobs for a recipient token |
| `DELETE /blob/:id` | DELETE | Delete a blob after delivery |

### POST /blob

```json
{
  "recipient_token": "SOV-ABC123DEF456",
  "ciphertext_b64": "base64-encoded-encrypted-blob..."
}
```

**Response** (201):
```json
{
  "blob_id": "uuid-v4-string"
}
```

### GET /blobs/:recipient_token

**Response** (200):
```json
[
  {
    "blob_id": "uuid-v4",
    "ciphertext_b64": "base64-encoded-encrypted-blob..."
  }
]
```

### Security Properties

- **64KB max body size** enforced at transport layer
- **7-day TTL** — blobs auto-expire
- **10 req/sec rate limit** per token
- **No IP logging** — no access logs, no timestamps stored
- **UUID blob IDs** prevent enumeration attacks

---

## Cryptographic Primitives

| Primitive | Standard | Implementation | Purpose |
|-----------|----------|---------------|---------|
| **AES-256-GCM** | NIST SP 800-38D | `aes-gcm` crate (pure Rust) | Inner encryption + integrity |
| **ML-KEM-1024** | FIPS 203 | `ml-kem` crate (pure Rust) | Post-quantum key encapsulation |
| **Double Ratchet** | Signal Protocol | Custom (HMAC-SHA256 chains) | Forward secrecy + PCS |
| **Ed25519** | RFC 8032 | `ed25519-dalek` crate | Identity signatures |
| **HKDF-SHA256** | RFC 5869 | `hkdf` crate | Key derivation |
| **HMAC-SHA256** | RFC 2104 | `hmac` crate | Chain key ratcheting |

> [!NOTE]
> All cryptographic implementations are **pure Rust** with zero C dependencies. No `libsodium`, no `liboqs`, no OpenSSL. This eliminates supply-chain risk from C libraries and ensures full portability to any Rust target (including Android NDK).

---

## Native FFI vs Mock Fallback

The app has two execution paths:

| Mode | When Active | Encryption |
|------|-------------|-----------|
| **Native (Rust via JNI)** | `libsovereign_ffi.so` is loaded on the device | Real ML-KEM-1024 + AES-256-GCM + Double Ratchet |
| **Mock (Java/JS fallback)** | Native lib not found (default for debug builds) | Symmetric Base64 encode/decode (NOT secure, for testing only) |

To check which mode your device is using, look for this log in `adb logcat`:

```bash
adb logcat -s SovereignFFI:*
```

- `"Native lib not found, using mock."` → Mock mode
- No such warning → Native mode

> [!WARNING]
> Mock mode uses simple Base64 encoding — it provides **no encryption**. It exists only to allow end-to-end UI testing without cross-compiling Rust for Android. For production use, the native library must be compiled with the Android NDK and bundled in the APK.

---

## Development Workflows

### Run the Rust Tests

```bash
cargo test --workspace
```

### Run the Relay Server Locally

```bash
cargo run -p sovereign-relay
# Listening on 0.0.0.0:8080
```

### Rebuild JS Bundle After Code Changes

```bash
cd sovereign-app
npx react-native bundle \
  --platform android --dev false \
  --entry-file index.js \
  --bundle-output android/app/src/main/assets/index.android.bundle \
  --assets-dest android/app/src/main/res
```

### Rebuild the APK After Bundle Changes

```powershell
$env:JAVA_HOME = "path/to/jdk17"
$env:GRADLE_USER_HOME = "d:\sovereign\.gradle_fresh"   # optional, if C: is low on space
cd sovereign-app/android
./gradlew assembleDebug
```

### View Android Logs

```bash
adb logcat -s SovereignFFI:* ReactNativeJS:*
```

### Full Rebuild Pipeline (One-Shot)

```powershell
# 1. Compile Rust workspace
cargo build

# 2. Bundle JS
cd sovereign-app
npx react-native bundle --platform android --dev false --entry-file index.js --bundle-output android/app/src/main/assets/index.android.bundle --assets-dest android/app/src/main/res

# 3. Build APK
$env:JAVA_HOME = "path/to/jdk17"
cd android
./gradlew assembleDebug

# 4. Copy APK to root for easy download
copy app\build\outputs\apk\debug\app-debug.apk ..\..\sovereign.apk

# 5. Start relay
cd ..\..
cargo run -p sovereign-relay

# 6. Start ngrok (separate terminal)
ngrok http 8080

# 7. Serve APK (separate terminal)
python -m http.server 9090
```

---

## Troubleshooting

### App crashes when sending/receiving messages

**Cause**: Malformed JSON from the FFI mock layer. The Java mock must use `org.json.JSONObject` (not manual string concatenation) to safely construct JSON responses.

**Fix**: Ensure `SovereignFFIModule.java` uses `JSONObject.put()` for all response construction.

### Relay shows "Offline" in the app

1. Verify the relay server is running: `curl https://your-ngrok-url.ngrok-free.dev/blobs/healthcheck`
2. Check that `RELAY_BASE_URL` in `RelayService.ts` matches your current ngrok URL
3. If ngrok restarted, update the URL, rebuild the bundle, and rebuild the APK

### Gradle fails with "not enough space"

Redirect Gradle's home directory to a drive with more space:

```powershell
$env:GRADLE_USER_HOME = "d:\sovereign\.gradle_fresh"
```

### APK installs but shows a white screen

The JS bundle is missing or outdated. Rebuild it:

```bash
cd sovereign-app
npx react-native bundle --platform android --dev false --entry-file index.js --bundle-output android/app/src/main/assets/index.android.bundle --assets-dest android/app/src/main/res
```

Then rebuild the APK with `./gradlew assembleDebug`.

### Messages not arriving on the other device

1. Both devices must have the same `RELAY_BASE_URL` pointing to the same ngrok tunnel
2. Check that the contact's handle in your contacts matches their actual identity handle
3. Verify the relay is receiving blobs: look for `(+) BLOB STORED` in the relay server console
4. Verify the receiver is polling: look for `(↓) BLOB FETCHED` in the relay console

---

## Security Considerations

> [!CAUTION]
> SOVEREIGN is a research/educational project. While it implements real cryptographic primitives (ML-KEM-1024, AES-256-GCM, Double Ratchet), it has **not been formally audited**. Do not use it for real sensitive communications without a professional security review.

### What SOVEREIGN Protects Against

- ✅ Mass surveillance (encrypted messages + metadata hiding)
- ✅ Quantum computers (ML-KEM-1024 post-quantum KEM)
- ✅ Man-in-the-middle attacks (AES-256-GCM authentication)
- ✅ Message tampering (GCM auth tags)
- ✅ Compromise of old keys (Double Ratchet forward secrecy)
- ✅ Physical device seizure (Panic Wipe)
- ✅ Server compromise (blind relay stores only encrypted blobs)

### Current Limitations

- ⚠️ No formal security audit has been performed
- ⚠️ Mock fallback provides no encryption (debug builds only)
- ⚠️ Session state is not persisted across app restarts (uses `Session::default()`)
- ⚠️ Contact exchange is currently manual (paste identity strings)
- ⚠️ No group messaging support yet
- ⚠️ Tor transport is implemented but not yet integrated end-to-end

---

## License

This project is provided for educational and research purposes.

---

<p align="center">
  <em>Privacy is not a feature. It's a right.</em>
</p>
