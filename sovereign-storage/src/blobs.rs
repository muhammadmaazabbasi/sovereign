use crate::StorageError;
use uuid::Uuid;
use std::time::{SystemTime, UNIX_EPOCH};

pub type BlobId = String;

/// Enqueue an encrypted blob for delivery to a recipient (identified by token).
///
/// # Security
/// Only the encrypted blob bytes and a hash token (NOT an identity) are stored.
/// The blob ID is a UUID to prevent enumeration attacks.
pub fn enqueue_blob(db: &crate::db::DatabaseConnection, blob: &[u8], recipient_token: &[u8]) -> Result<BlobId, StorageError> {
    let blob_id = Uuid::new_v4().to_string();
    let enqueued_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    db.execute(
        "INSERT INTO blobs (blob_id, data, recipient_token, enqueued_at, delivered) VALUES (?1, ?2, ?3, ?4, 0)",
        &[
            &blob_id as &dyn rusqlite::types::ToSql,
            &blob,
            &recipient_token,
            &enqueued_at,
        ],
    )?;

    Ok(blob_id)
}

/// Fetch the raw encrypted bytes for a blob by ID.
pub fn dequeue_blob(db: &crate::db::DatabaseConnection, blob_id: &BlobId) -> Result<Vec<u8>, StorageError> {
    let result = db.query_row_opt(
        "SELECT data FROM blobs WHERE blob_id = ?1",
        &[blob_id as &dyn rusqlite::types::ToSql],
        |row| row.get::<_, Vec<u8>>(0),
    )?;

    result.ok_or(StorageError::NotFound)
}

/// Mark a blob as delivered (will be excluded from list_pending).
pub fn mark_delivered(db: &crate::db::DatabaseConnection, blob_id: &BlobId) -> Result<(), StorageError> {
    db.execute(
        "UPDATE blobs SET delivered = 1 WHERE blob_id = ?1",
        &[blob_id as &dyn rusqlite::types::ToSql],
    )?;
    Ok(())
}

/// List all blob IDs that have NOT yet been delivered.
pub fn list_pending(db: &crate::db::DatabaseConnection) -> Result<Vec<BlobId>, StorageError> {
    db.query_rows(
        "SELECT blob_id FROM blobs WHERE delivered = 0 ORDER BY enqueued_at ASC",
        &[],
        |row| row.get::<_, String>(0),
    )
}

