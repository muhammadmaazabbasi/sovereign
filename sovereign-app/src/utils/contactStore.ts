import AsyncStorage from '@react-native-async-storage/async-storage';

export interface Contact {
    id: string;
    name: string;
    handle: string;      // Peer's relay address / identity handle
    keyBundle: string;   // Peer's base64 public key bundle (Kyber + Ed25519)
}

const CONTACTS_KEY = '@sovereign_contacts';

class ContactStore {
    private contacts: Contact[] = [];

    async initialize(): Promise<void> {
        const raw = await AsyncStorage.getItem(CONTACTS_KEY);
        if (raw) {
            this.contacts = JSON.parse(raw);
        }
    }

    async add(contact: Contact): Promise<void> {
        // Prevent duplicate handles
        if (this.contacts.find((c) => c.handle === contact.handle)) return;
        this.contacts.push(contact);
        await this.save();
    }

    async remove(id: string): Promise<void> {
        this.contacts = this.contacts.filter((c) => c.id !== id);
        await this.save();
    }

    private async save(): Promise<void> {
        await AsyncStorage.setItem(CONTACTS_KEY, JSON.stringify(this.contacts));
    }

    getAll(): Contact[] {
        return [...this.contacts];
    }

    getByHandle(handle: string): Contact | undefined {
        return this.contacts.find((c) => c.handle === handle);
    }

    async clear(): Promise<void> {
        this.contacts = [];
        await AsyncStorage.removeItem(CONTACTS_KEY);
    }
}

export const contactStore = new ContactStore();
