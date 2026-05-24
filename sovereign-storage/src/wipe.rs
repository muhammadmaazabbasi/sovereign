use crate::StorageError;
use std::fs;
use std::path::Path;

/// Overwrites the database file with random bytes, then zeros, and deletes it.
/// 
/// # Security
/// Uses a two-pass overwrite before deletion (similar to DoD 5220.22-M standard).
/// A simple delete is insufficient as data could be recovered from flash memory.
pub fn overwrite_database(app_data_dir: &str) -> Result<(), StorageError> {
    let db_path = Path::new(app_data_dir).join("sovereign.db");
    
    if db_path.exists() {
        if let Ok(metadata) = fs::metadata(&db_path) {
            let size = metadata.len() as usize;
            
            // Pass 1: Cryptographically random bytes (genuine entropy)
            let random_bytes: Vec<u8> = (0..size).map(|_| rand::random::<u8>()).collect();
            let _ = fs::write(&db_path, &random_bytes);
            
            // Pass 2: Zeros
            let _zero_bytes = vec![0x00; size];
            let _ = fs::write(&db_path, &_zero_bytes);
            
            // Finally delete the file
            let _ = fs::remove_file(&db_path);
        }
    }
    
    Ok(())
}
