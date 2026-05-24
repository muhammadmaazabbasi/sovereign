use crate::StorageError;
use zeroize::Zeroizing;
use std::time::{SystemTime, UNIX_EPOCH};

pub type RatchetState = Zeroizing<Vec<u8>>;

/// # Security
/// Session state contains key material. It is stored in the SQLCipher database.
/// The RatchetState is zeroized when dropped (Zeroizing<Vec<u8>> guarantees this).
pub fn save_session(db: &crate::db::DatabaseConnection, session_id: &str, state: &RatchetState) -> Result<(), StorageError> {
    let updated_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    // Convert Zeroizing<Vec<u8>> to a &[u8] slice for rusqlite's ToSql impl.
    let state_bytes: &[u8] = state.as_slice();
    db.execute(
        "INSERT OR REPLACE INTO sessions (session_id, state, updated_at) VALUES (?1, ?2, ?3)",
        &[
            &session_id as &dyn rusqlite::types::ToSql,
            &state_bytes as &dyn rusqlite::types::ToSql,
            &updated_at,
        ],
    )?;
    Ok(())
}

pub fn load_session(db: &crate::db::DatabaseConnection, session_id: &str) -> Result<RatchetState, StorageError> {
    let result = db.query_row_opt(
        "SELECT state FROM sessions WHERE session_id = ?1",
        &[&session_id as &dyn rusqlite::types::ToSql],
        |row| row.get::<_, Vec<u8>>(0),
    )?;

    match result {
        Some(bytes) => Ok(Zeroizing::new(bytes)),
        None => Err(StorageError::NotFound),
    }
}

