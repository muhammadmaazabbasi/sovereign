CREATE TABLE contacts (
    id BLOB PRIMARY KEY,
    public_key_bundle BLOB NOT NULL,
    fingerprint TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE sessions (
    session_id BLOB PRIMARY KEY,
    contact_id BLOB NOT NULL REFERENCES contacts(id),
    ratchet_state BLOB NOT NULL,
    last_updated INTEGER NOT NULL
);

CREATE TABLE pending_blobs (
    blob_id TEXT PRIMARY KEY,
    blob_data BLOB NOT NULL,
    recipient_token BLOB NOT NULL,
    created_at INTEGER NOT NULL,
    retry_count INTEGER DEFAULT 0
);
