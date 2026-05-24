import AsyncStorage from '@react-native-async-storage/async-storage';

export interface Identity {
    handle: string;
    keyBundle: string;
}

const IDENTITY_KEY = '@sovereign_identity';

export const identityStore = {
    async save(identity: Identity): Promise<void> {
        await AsyncStorage.setItem(IDENTITY_KEY, JSON.stringify(identity));
    },

    async get(): Promise<Identity | null> {
        const raw = await AsyncStorage.getItem(IDENTITY_KEY);
        return raw ? JSON.parse(raw) : null;
    },

    async clear(): Promise<void> {
        await AsyncStorage.removeItem(IDENTITY_KEY);
    }
};
