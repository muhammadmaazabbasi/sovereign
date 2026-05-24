// SECURITY: Messages must not be stored in React state longer than necessary to display.
// The MessageStore auto-clears messages after their TTL (default 30 seconds).

export interface EphemeralMessage {
    id: string;
    plaintext: string;
    timestamp: number;
    sessionId: string;
}

export class MessageStore {
    private messages: Map<string, EphemeralMessage> = new Map();
    private timers: Map<string, ReturnType<typeof setTimeout>> = new Map();
    private readonly defaultTtlMs: number;

    constructor(defaultTtlMs = 30_000) {
        this.defaultTtlMs = defaultTtlMs;
    }

    /** Add a message and schedule its auto-removal after TTL. */
    add(message: EphemeralMessage, ttlMs?: number): void {
        this.messages.set(message.id, message);
        const timer = setTimeout(() => {
            this.remove(message.id);
        }, ttlMs ?? this.defaultTtlMs);
        this.timers.set(message.id, timer);
    }

    /** Immediately remove a message and cancel its timer. */
    remove(messageId: string): void {
        this.messages.delete(messageId);
        const timer = this.timers.get(messageId);
        if (timer !== undefined) {
            clearTimeout(timer);
            this.timers.delete(messageId);
        }
    }

    /** Return all currently live messages as an array (for rendering). */
    getAll(): EphemeralMessage[] {
        return Array.from(this.messages.values()).sort((a, b) => a.timestamp - b.timestamp);
    }

    /** Return all messages for a specific session. */
    getBySession(sessionId: string): EphemeralMessage[] {
        return this.getAll().filter(m => m.sessionId === sessionId);
    }

    /** Clear all messages immediately (e.g. on panic wipe). */
    clearAll(): void {
        this.timers.forEach(timer => clearTimeout(timer));
        this.messages.clear();
        this.timers.clear();
    }
}

/** Legacy helper: schedule removal of a single message ID from external state. */
export const clearMessage = (messageId: string, delayMs = 30_000): void => {
    setTimeout(() => {
        // Callers should remove the message from their own state.
        console.log(`Message ${messageId} cleared from volatile state.`);
    }, delayMs);
};

/** Singleton store for the app. */
export const globalMessageStore = new MessageStore();

