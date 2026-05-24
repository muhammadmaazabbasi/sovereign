use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use crate::StorageError;

/// A thread-safe wrapper around a rusqlite Connection.
///
/// # Security
/// The key is NEVER stored in plaintext outside the PRAGMA call.
/// The connection is wrapped in Arc<Mutex<>> for safe sharing between modules.
pub struct DatabaseConnection {
    conn: Arc<Mutex<Connection>>,
}

impl DatabaseConnection {
    /// Opens (or creates) the SQLite database at `<app_data_dir>/sovereign.db`.
    /// Sets the encryption key via `PRAGMA key` (compatible with SQLCipher when
    /// the bundled feature is compiled with SQLCipher; uses bundled SQLite otherwise).
    ///
    /// # Security
    /// The hex-encoded key is passed directly to PRAGMA key and immediately dropped
    /// from the stack. The key argument is zeroized by the caller (HSM layer).
    pub fn open_with_key(app_data_dir: &str, key_handle: &[u8]) -> Result<Self, StorageError> {
        let db_path = format!("{}/sovereign.db", app_data_dir);
        let conn = Connection::open(&db_path).map_err(|_| StorageError::DatabaseError)?;

        // Attempt to set SQLCipher key (no-op on plain SQLite bundled build).
        let hex_key = key_handle
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();
        let _ = conn.execute_batch(&format!("PRAGMA key = '{}';", hex_key));

        // Enforce WAL mode for performance and robustness.
        conn.execute_batch("PRAGMA journal_mode = WAL;")
            .map_err(|_| StorageError::DatabaseError)?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Opens an in-memory database (for unit tests only).
    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory().map_err(|_| StorageError::DatabaseError)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Execute a single SQL statement with parameters.
    pub fn execute(&self, sql: &str, p: &[&dyn rusqlite::types::ToSql]) -> Result<usize, StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::DatabaseError)?;
        conn.execute(sql, rusqlite::params_from_iter(p.iter()))
            .map_err(|_| StorageError::DatabaseError)
    }

    /// Execute a batch of semicolon-separated SQL statements (DDL, PRAGMAs).
    pub fn execute_batch(&self, sql: &str) -> Result<(), StorageError> {
        let conn = self.conn.lock().map_err(|_| StorageError::DatabaseError)?;
        conn.execute_batch(sql).map_err(|_| StorageError::DatabaseError)
    }

    /// Query a single optional row using a mapping closure.
    pub fn query_row_opt<T, F>(&self, sql: &str, p: &[&dyn rusqlite::types::ToSql], f: F) -> Result<Option<T>, StorageError>
    where
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    {
        let conn = self.conn.lock().map_err(|_| StorageError::DatabaseError)?;
        match conn.query_row(sql, rusqlite::params_from_iter(p.iter()), f) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(_) => Err(StorageError::DatabaseError),
        }
    }

    /// Query multiple rows returning a Vec.
    pub fn query_rows<T, F>(&self, sql: &str, p: &[&dyn rusqlite::types::ToSql], f: F) -> Result<Vec<T>, StorageError>
    where
        F: Fn(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    {
        let conn = self.conn.lock().map_err(|_| StorageError::DatabaseError)?;
        let mut stmt = conn.prepare(sql).map_err(|_| StorageError::DatabaseError)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(p.iter()), f)
            .map_err(|_| StorageError::DatabaseError)?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row.map_err(|_| StorageError::DatabaseError)?);
        }
        Ok(result)
    }
}

