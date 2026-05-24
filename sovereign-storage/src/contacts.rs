use crate::StorageError;
use std::time::{SystemTime, UNIX_EPOCH};

pub type ContactId = Vec<u8>;
pub type KeyBundle = Vec<u8>;
pub type Fingerprint = String;

pub struct Contact {
    pub id: ContactId,
    pub public_key_bundle: KeyBundle,
    pub fingerprint: Fingerprint,
    pub created_at: u64,
}

/// Insert or replace a contact record.
pub fn store_contact(db: &crate::db::DatabaseConnection, contact: &Contact) -> Result<ContactId, StorageError> {
    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    db.execute(
        "INSERT OR REPLACE INTO contacts (id, key_bundle, fingerprint, created_at) VALUES (?1, ?2, ?3, ?4)",
        &[
            &contact.id as &dyn rusqlite::types::ToSql,
            &contact.public_key_bundle,
            &contact.fingerprint,
            &created_at,
        ],
    )?;

    Ok(contact.id.clone())
}

/// Load the raw key bundle for a given contact ID.
pub fn load_contact(db: &crate::db::DatabaseConnection, id: &ContactId) -> Result<KeyBundle, StorageError> {
    let result = db.query_row_opt(
        "SELECT key_bundle FROM contacts WHERE id = ?1",
        &[id as &dyn rusqlite::types::ToSql],
        |row| row.get::<_, Vec<u8>>(0),
    )?;

    result.ok_or(StorageError::NotFound)
}

/// List all contacts as (id, fingerprint) pairs.
pub fn list_contacts(db: &crate::db::DatabaseConnection) -> Result<Vec<(ContactId, Fingerprint)>, StorageError> {
    db.query_rows(
        "SELECT id, fingerprint FROM contacts ORDER BY created_at DESC",
        &[],
        |row| {
            let id: Vec<u8> = row.get(0)?;
            let fp: String = row.get(1)?;
            Ok((id, fp))
        },
    )
}

/// Delete a contact by ID.
pub fn delete_contact(db: &crate::db::DatabaseConnection, id: &ContactId) -> Result<(), StorageError> {
    db.execute(
        "DELETE FROM contacts WHERE id = ?1",
        &[id as &dyn rusqlite::types::ToSql],
    )?;
    Ok(())
}

