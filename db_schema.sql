CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    blob BLOB NOT NULL,
    created_at INTEGER NOT NULL,
    destroyed INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS key_metadata (
    key_id TEXT PRIMARY KEY,
    alias TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
