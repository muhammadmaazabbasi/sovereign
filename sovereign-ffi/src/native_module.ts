export interface KeyBundle {
    handle: string;
    publicKey: string;
}

export interface DecryptedMessage {
    id: string;
    plaintext: string;
    timestamp: number;
}

export interface SafetyNumbers {
    fingerprint: string;
}

export interface CryptoService {
    generateIdentity(): Promise<KeyBundle>;
    encryptMessage(recipientId: string, plaintext: string): Promise<void>;
    fetchAndDecrypt(sessionId: string): Promise<DecryptedMessage[]>;
    initiateKeyExchange(peerBundle: KeyBundle): Promise<SafetyNumbers>;
    triggerPanicWipe(): Promise<never>;
}
