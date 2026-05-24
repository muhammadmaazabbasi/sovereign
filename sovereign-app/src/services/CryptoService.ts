import { NativeModules } from 'react-native';
import { RelayService } from './RelayService';

let SovereignFFI = NativeModules.SovereignFFI;

// Web/fallback mock — symmetric Base64 encode/decode, matches Java mock exactly
if (!SovereignFFI) {
    SovereignFFI = {
        generateIdentity: async () => {
            const handle = 'SOV-WebMock' + Date.now().toString(36).toUpperCase();
            const key_bundle = 'mock_web_key_' + Math.random().toString(36);
            return JSON.stringify({ handle, key_bundle });
        },
        encryptMessage: async (p: string) => {
            try {
                const params = JSON.parse(p);
                // Simple Base64 encode — matches the decryptMessage mock below
                const bytes = new TextEncoder().encode(params.plaintext);
                let binary = '';
                for (let i = 0; i < bytes.length; i++) {
                    binary += String.fromCharCode(bytes[i]);
                }
                const ct = btoa(binary);
                return JSON.stringify({ ciphertext_b64: ct });
            } catch (e) {
                return JSON.stringify({ error: 'ENCRYPT_MOCK_FAILED' });
            }
        },
        decryptMessage: async (p: string) => {
            try {
                const params = JSON.parse(p);
                if (!params.ciphertext || params.ciphertext.length === 0) {
                    return JSON.stringify({ error: 'EMPTY_CIPHERTEXT' });
                }
                // Simple Base64 decode — matches the encryptMessage mock above
                const binary = atob(params.ciphertext);
                const bytes = new Uint8Array(binary.length);
                for (let i = 0; i < binary.length; i++) {
                    bytes[i] = binary.charCodeAt(i);
                }
                const plaintext = new TextDecoder().decode(bytes);
                return JSON.stringify({ plaintext });
            } catch (e) {
                return JSON.stringify({ error: 'DECRYPT_MOCK_FAILED' });
            }
        },
        triggerPanicWipe: async () => {},
    };
}

export interface IdentityResponse {
    handle: string;
    key_bundle: string;
    error?: string;
}

export interface EncryptResponse {
    ciphertext_b64?: string;
    error?: string;
}

export interface DecryptResponse {
    plaintext?: string;
    error?: string;
}

export const CryptoService = {
    generateIdentity: async (): Promise<IdentityResponse> => {
        try {
            const raw = await SovereignFFI.generateIdentity();
            return JSON.parse(raw) as IdentityResponse;
        } catch (e) {
            console.error('generateIdentity failed:', e);
            return { handle: '', key_bundle: '', error: String(e) };
        }
    },

    /**
     * Encrypt a plaintext and post the ciphertext to the relay.
     * recipientId = the recipient's handle (their relay mailbox slot).
     */
    encryptAndSend: async (
        recipientId: string,
        plaintext: string,
        recipientKyberPubB64?: string,
    ): Promise<EncryptResponse> => {
        try {
            let actualB64 = recipientKyberPubB64;
            if (recipientKyberPubB64) {
                try {
                    const bundle = JSON.parse(recipientKyberPubB64);
                    if (bundle.kyber_public) {
                        const hexStr = bundle.kyber_public;
                        const bytes = new Uint8Array(Math.ceil(hexStr.length / 2));
                        for (let i = 0; i < bytes.length; i++) bytes[i] = parseInt(hexStr.substr(i * 2, 2), 16);
                        let binary = '';
                        for (let i = 0; i < bytes.length; i++) binary += String.fromCharCode(bytes[i]);
                        actualB64 = btoa(binary);
                    }
                } catch (e) {
                    // Not JSON, might already be base64.
                }
            }

            const params = JSON.stringify({
                recipient_id: recipientId,
                plaintext,
                recipient_kyber_pub_b64: actualB64 ?? null,
            });

            const raw = await SovereignFFI.encryptMessage(params);
            if (!raw) {
                return { error: 'FFI returned null' };
            }

            let response: EncryptResponse;
            try {
                response = JSON.parse(raw) as EncryptResponse;
            } catch (parseErr) {
                console.error('Failed to parse encrypt response:', raw);
                return { error: 'Invalid FFI response' };
            }

            if (response.ciphertext_b64) {
                try {
                    await RelayService.postBlob(recipientId, response.ciphertext_b64);
                } catch (e) {
                    console.error('Relay postBlob failed:', e);
                    return { error: 'Relay unreachable' };
                }
            }

            return response;
        } catch (e) {
            console.error('encryptAndSend failed:', e);
            return { error: String(e) };
        }
    },

    /**
     * Fetch ALL pending blobs for myHandle from the relay and decrypt each one.
     * Returns array of successfully decrypted plaintext strings.
     * Only deletes a blob from the relay after successful decryption.
     */
    fetchAndDecryptAll: async (
        myHandle: string,
        privKyberKeyB64?: string,
    ): Promise<string[]> => {
        const results: string[] = [];
        try {
            const blobs = await RelayService.fetchBlobs(myHandle);
            if (!blobs || blobs.length === 0) return [];

            for (const blob of blobs) {
                try {
                    if (!blob.ciphertext_b64) {
                        console.warn('Blob missing ciphertext_b64, skipping:', blob.blob_id);
                        continue;
                    }

                    const params = JSON.stringify({
                        session_id: myHandle,
                        ciphertext: blob.ciphertext_b64,
                        priv_kyber_key_b64: privKyberKeyB64 ?? null,
                    });

                    const raw = await SovereignFFI.decryptMessage(params);
                    if (!raw) {
                        console.warn('decryptMessage returned null for blob', blob.blob_id);
                        continue;
                    }

                    let response: DecryptResponse;
                    try {
                        response = JSON.parse(raw) as DecryptResponse;
                    } catch (parseErr) {
                        console.error('Failed to parse decrypt response for blob', blob.blob_id, ':', raw);
                        continue;
                    }

                    if (response.plaintext && !response.error) {
                        results.push(response.plaintext);
                        // Only delete from relay AFTER successful decryption
                        try {
                            await RelayService.deleteBlob(blob.blob_id);
                        } catch (e) {
                            console.warn('Failed to delete blob', blob.blob_id, e);
                        }
                    } else {
                        console.warn('Decryption returned error for blob', blob.blob_id, response.error);
                    }
                } catch (blobErr) {
                    console.error('Error processing blob', blob.blob_id, blobErr);
                }
            }
        } catch (e) {
            console.error('fetchAndDecryptAll failed:', e);
        }
        return results;
    },

    triggerPanicWipe: async (): Promise<void> => {
        try {
            await SovereignFFI.triggerPanicWipe();
        } catch (e) {
            console.error('triggerPanicWipe failed:', e);
        }
    },
};
