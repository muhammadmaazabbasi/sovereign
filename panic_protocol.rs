use std::time::Instant;

use crate::memory::wipe_all_active_buffers;
use crate::db::destroy_entire_database;

// Dynamically link to the correct hardware backend depending on the OS
#[cfg(target_os = "android")]
use crate::hsm_android::delete_all_keys;

#[cfg(target_os = "ios")]
use crate::hsm_ios::delete_all_keys;

// Fallback for local testing (e.g., running `cargo test` on Windows/Mac)
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn delete_all_keys() -> bool {
    println!("Mock HSM: All keys deleted.");
    true
}

/// The single entry point for the emergency destruction sequence.
/// Must complete all stages, even if intermediate stages fail, in under 2000ms.
pub fn execute_panic_protocol() -> u64 {
    let start_time = Instant::now();
    let db_path = "sovereign_secure.db"; 

    // STAGE 1: RAM WIPE (Highest Priority)
    // Instantly overwrite all active plaintext buffers in memory with 0x00.
    // If the device is ripped from the user's hands while the app is open,
    // RAM is the most vulnerable surface. We wipe it first.
    wipe_all_active_buffers();

    // STAGE 2: DISK WIPE (Database)
    // Perform a secure file wipe of the SQLCipher database. 
    // We intentionally ignore the Result here (using let _) because if the file 
    // is locked by the OS and fails to delete, we MUST still proceed to Stage 3.
    // A partial wipe is better than panicking and halting the sequence.
    let _ = destroy_entire_database(db_path);

    // STAGE 3: HARDWARE KEY WIPE (HSM)
    // Delete the root encryption keys from the StrongBox / Secure Enclave.
    // Even if Stage 2 failed and the database file survived, it is completely 
    // useless cryptographically noise without the hardware key that we just destroyed.
    let _ = delete_all_keys();

    // Record and return the execution time for the evaluation panel metrics
    let elapsed_ms = start_time.elapsed().as_millis();
    println!("PANIC PROTOCOL EXECUTED in {} ms", elapsed_ms);
    
    elapsed_ms as u64
}
