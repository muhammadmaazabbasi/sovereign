pub mod db;
pub mod schema;
pub mod contacts;
pub mod sessions;
pub mod blobs;
pub mod wipe;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Database error occurred")]
    DatabaseError,
    #[error("Encryption or wipe error")]
    SecurityError,
    #[error("Not found")]
    NotFound,
}

// Ensure error details are not leaked.
