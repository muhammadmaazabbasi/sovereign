package com.sovereign.hardware

import android.content.Context
import android.content.pm.PackageManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Log
import java.security.KeyPairGenerator
import java.security.KeyStore

class HsmManager(private val context: Context) {
    private val keyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    private val TAG = "HsmManager"
    private val PREFIX = "SOVEREIGN_"

    /**
     * Checks if the device has a dedicated StrongBox secure hardware chip.
     */
    fun hasStrongBoxSupport(): Boolean {
        return context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE)
    }

    /**
     * Generates an EC P-256 keypair entirely inside the secure hardware.
     * The private key is fused inside the chip and cannot be extracted.
     */
    fun generateAndStoreKey(keyId: String): ByteArray {
        val alias = PREFIX + keyId
        val useStrongBox = hasStrongBoxSupport()
        
        if (!useStrongBox) {
            Log.w(TAG, "StrongBox is not available on this device. Falling back to TEE (Trusted Execution Environment).")
        }

        val kpg: KeyPairGenerator = KeyPairGenerator.getInstance(
            KeyProperties.KEY_ALGORITHM_EC,
            "AndroidKeyStore"
        )
        
        val parameterSpec = KeyGenParameterSpec.Builder(
            alias,
            KeyProperties.PURPOSE_SIGN or KeyProperties.PURPOSE_VERIFY
        )
            .setDigests(KeyProperties.DIGEST_SHA256)
            .setIsStrongBoxBacked(useStrongBox)
            .build()
            
        kpg.initialize(parameterSpec)
        
        val keyPair = kpg.generateKeyPair()
        
        // Only the public key can be extracted; returning its bytes
        return keyPair.public.encoded
    }

    /**
     * Permanently deletes a specific key from the hardware.
     */
    fun deleteKey(keyId: String) {
        val alias = PREFIX + keyId
        if (keyStore.containsAlias(alias)) {
            keyStore.deleteEntry(alias)
        }
    }

    /**
     * Wipes all SOVEREIGN keys during the panic protocol.
     */
    fun deleteAllKeys() {
        val aliases = keyStore.aliases()
        while (aliases.hasMoreElements()) {
            val alias = aliases.nextElement()
            if (alias.startsWith(PREFIX)) {
                keyStore.deleteEntry(alias)
            }
        }
    }
}
