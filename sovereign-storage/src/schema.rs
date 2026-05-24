/// Runs the initial schema creation using inline SQL DDL.
///
/// Creates four tables:
/// - `contacts`  — peer identity public key bundles
/// - `sessions`  — serialised Double Ratchet state (BLOB)
/// - `blobs`     — outgoing encrypted blobs queued for delivery
/// - `outbox`    — delivery-status tracking
///
/// # Security
/// All stored data is already encrypted by the application layer before it
/// reaches this function. The database itself is also encrypted (SQLCipher).
pub fn run_migrations(db: &crate::db::DatabaseConnection) -> Result<(), crate::StorageError> {
    db.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS contacts (
            id          BLOB PRIMARY KEY,
            key_bundle  BLOB NOT NULL,
            fingerprint TEXT NOT NULL,
            created_at  INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sessions (
            session_id  TEXT PRIMARY KEY,
            state       BLOB NOT NULL,
            updated_at  INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS blobs (
            blob_id         TEXT PRIMARY KEY,
            data            BLOB NOT NULL,
            recipient_token BLOB NOT NULL,
            enqueued_at     INTEGER NOT NULL,
            delivered       INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS outbox (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            blob_id         TEXT NOT NULL REFERENCES blobs(blob_id),
            status          TEXT NOT NULL DEFAULT 'pending',
            last_attempt    INTEGER
        );
        ",
    )
}

