/**
 * SOVEREIGN — Relay HTTP Client
 *
 * Connects the React Native app to the sovereign-relay server via ngrok tunnel.
 * The relay is blind: it stores only encrypted blobs and never
 * knows the sender, receiver, or message content.
 */

const RELAY_BASE_URL = 'https://ranked-legwork-plaything.ngrok-free.dev';

export interface Blob {
    blob_id: string;
    ciphertext_b64: string;
    recipient_token: string;
}

export const RelayService = {
    /**
     * POST /blob — Store an encrypted blob on the relay.
     * The relay never sees the plaintext; it only stores ciphertext_b64.
     */
    postBlob: async (recipientToken: string, ciphertextB64: string): Promise<string> => {
        const response = await fetch(`${RELAY_BASE_URL}/blob`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
                'ngrok-skip-browser-warning': 'true',
            },
            body: JSON.stringify({
                recipient_token: recipientToken,
                ciphertext_b64: ciphertextB64,
            }),
        });
        if (!response.ok) {
            throw new Error(`Relay POST failed: ${response.status}`);
        }
        const data = await response.json() as { blob_id: string };
        return data.blob_id;
    },

    /**
     * GET /blobs/:recipient_token — Fetch all blobs for this session.
     * Returns an array of encrypted blobs; decryption happens in the Rust core.
     */
    fetchBlobs: async (recipientToken: string): Promise<Blob[]> => {
        const response = await fetch(`${RELAY_BASE_URL}/blobs/${recipientToken}`, {
            method: 'GET',
            headers: {
                'ngrok-skip-browser-warning': 'true',
            },
        });
        if (!response.ok) {
            throw new Error(`Relay GET failed: ${response.status}`);
        }
        return response.json() as Promise<Blob[]>;
    },

    /**
     * DELETE /blob/:blob_id — Delete a delivered blob from the relay.
     * Called after successful decryption to enforce forward secrecy.
     */
    deleteBlob: async (blobId: string): Promise<void> => {
        const response = await fetch(`${RELAY_BASE_URL}/blob/${blobId}`, {
            method: 'DELETE',
            headers: {
                'ngrok-skip-browser-warning': 'true',
            },
        });
        if (!response.ok) {
            throw new Error(`Relay DELETE failed: ${response.status}`);
        }
    },

    /** Health check — returns true if the relay is reachable. */
    isReachable: async (): Promise<boolean> => {
        try {
            const response = await fetch(`${RELAY_BASE_URL}/blobs/healthcheck`, {
                method: 'GET',
                headers: {
                    'ngrok-skip-browser-warning': 'true',
                },
            });
            return response.status === 200;
        } catch {
            return false;
        }
    },
};
