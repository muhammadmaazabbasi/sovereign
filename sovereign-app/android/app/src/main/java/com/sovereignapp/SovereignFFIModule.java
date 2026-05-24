package com.sovereignapp;

import androidx.annotation.NonNull;
import com.facebook.react.bridge.Promise;
import com.facebook.react.bridge.ReactApplicationContext;
import com.facebook.react.bridge.ReactContextBaseJavaModule;
import com.facebook.react.bridge.ReactMethod;

import org.json.JSONObject;
import java.util.UUID;

public class SovereignFFIModule extends ReactContextBaseJavaModule {

    private static final String MODULE_NAME = "SovereignFFI";
    private static boolean nativeAvailable = false;

    static {
        try {
            System.loadLibrary("sovereign_ffi");
            nativeAvailable = true;
        } catch (UnsatisfiedLinkError e) {
            android.util.Log.w("SovereignFFI", "Native lib not found, using mock.");
            nativeAvailable = false;
        }
    }

    public SovereignFFIModule(ReactApplicationContext reactContext) {
        super(reactContext);
    }

    @NonNull
    @Override
    public String getName() {
        return MODULE_NAME;
    }

    private native String nativeGenerateIdentity();
    private native String nativeEncryptMessage(String paramsJson);
    private native String nativeDecryptMessage(String paramsJson);
    private native void nativeTriggerPanicWipe();

    /**
     * Generate identity — uses real ML-KEM-1024 native library if available.
     */
    @ReactMethod
    public void generateIdentity(Promise promise) {
        if (nativeAvailable) {
            try {
                String result = nativeGenerateIdentity();
                if (result != null && !result.isEmpty()) {
                    promise.resolve(result);
                    return;
                }
            } catch (Throwable ignored) {
                // Native call failed, fall through to mock
                android.util.Log.w("SovereignFFI", "nativeGenerateIdentity failed", ignored);
            }
        }

        // Mock fallback — produces a deterministic, valid JSON response
        try {
            String handle = "SOV-" + UUID.randomUUID().toString().replace("-", "").substring(0, 12).toUpperCase();
            String keyBundle = android.util.Base64.encodeToString(
                ("mock_kyber_pub_" + UUID.randomUUID()).getBytes("UTF-8"), android.util.Base64.NO_WRAP);
            JSONObject json = new JSONObject();
            json.put("handle", handle);
            json.put("key_bundle", keyBundle);
            promise.resolve(json.toString());
        } catch (Exception e) {
            promise.reject("GENERATE_IDENTITY_FAILED", e.getMessage());
        }
    }

    /**
     * Encrypt a plaintext message.
     * Mock: Base64-encodes the plaintext (symmetric with decryptMessage mock).
     */
    @ReactMethod
    public void encryptMessage(String paramsJson, Promise promise) {
        if (nativeAvailable) {
            try {
                String result = nativeEncryptMessage(paramsJson);
                if (result != null && !result.isEmpty()) {
                    promise.resolve(result);
                    return;
                }
            } catch (Throwable ignored) {
                android.util.Log.w("SovereignFFI", "nativeEncryptMessage failed", ignored);
            }
        }

        // Mock fallback — simple Base64 encode (matches decryptMessage mock)
        try {
            JSONObject params = new JSONObject(paramsJson);
            String plaintext = params.optString("plaintext", "");
            // Use NO_WRAP to avoid newlines that break transport
            String ciphertext = android.util.Base64.encodeToString(
                plaintext.getBytes("UTF-8"), android.util.Base64.NO_WRAP);
            JSONObject result = new JSONObject();
            result.put("ciphertext_b64", ciphertext);
            promise.resolve(result.toString());
        } catch (Exception e) {
            try {
                JSONObject err = new JSONObject();
                err.put("error", e.getMessage());
                promise.resolve(err.toString());
            } catch (Exception e2) {
                promise.resolve("{\"error\":\"ENCRYPT_FAILED\"}");
            }
        }
    }

    /**
     * Decrypt an incoming message.
     * Mock: Base64-decodes the ciphertext (symmetric with encryptMessage mock).
     */
    @ReactMethod
    public void decryptMessage(String paramsJson, Promise promise) {
        if (nativeAvailable) {
            try {
                String result = nativeDecryptMessage(paramsJson);
                if (result != null && !result.isEmpty()) {
                    promise.resolve(result);
                    return;
                }
            } catch (Throwable ignored) {
                android.util.Log.w("SovereignFFI", "nativeDecryptMessage failed", ignored);
            }
        }

        // Mock fallback — Base64-decode and return via safe JSONObject
        try {
            JSONObject params = new JSONObject(paramsJson);
            String ciphertext = params.optString("ciphertext", "");
            if (ciphertext.isEmpty()) {
                JSONObject result = new JSONObject();
                result.put("error", "EMPTY_CIPHERTEXT");
                promise.resolve(result.toString());
                return;
            }
            // Use NO_WRAP for consistency with encoder
            byte[] decoded = android.util.Base64.decode(ciphertext, android.util.Base64.NO_WRAP);
            String plaintext = new String(decoded, "UTF-8");
            // Use JSONObject.put() which properly escapes special characters
            // This prevents malformed JSON from control chars, quotes, etc.
            JSONObject result = new JSONObject();
            result.put("plaintext", plaintext);
            promise.resolve(result.toString());
        } catch (Exception e) {
            try {
                JSONObject err = new JSONObject();
                err.put("error", "DECRYPT_MOCK_FAILED: " + e.getMessage());
                promise.resolve(err.toString());
            } catch (Exception e2) {
                promise.resolve("{\"error\":\"DECRYPT_FAILED\"}");
            }
        }
    }

    /**
     * Panic wipe — erases keys and terminates app.
     */
    @ReactMethod
    public void triggerPanicWipe(Promise promise) {
        if (nativeAvailable) {
            try {
                nativeTriggerPanicWipe();
            } catch (Throwable ignored) {}
        }
        try {
            getReactApplicationContext()
                .getSharedPreferences("sovereign_keys", android.content.Context.MODE_PRIVATE)
                .edit().clear().apply();
            if (getCurrentActivity() != null) {
                getCurrentActivity().finishAffinity();
            }
            promise.resolve(null);
        } catch (Exception e) {
            promise.reject("PANIC_WIPE_FAILED", e.getMessage());
        }
    }
}
