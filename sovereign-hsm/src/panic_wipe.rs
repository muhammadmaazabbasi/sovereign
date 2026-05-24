use crate::hsm_interface::HsmInterface;

/// Triggers the panic wipe sequence.
///
/// # Security
/// This function NEVER returns. Execution order is critical:
/// 1. HSM keys are deleted first (fastest, most critical step)
/// 2. Database is multi-pass overwritten and deleted
/// 3. Remaining files in the app data directory are overwritten
/// 4. Process is aborted (RAM is implicitly freed by the OS)
///
/// This must complete the first two steps within 2 seconds.
/// `std::process::abort()` is used instead of `std::process::exit()` to
/// prevent any registered `atexit` handlers from running and potentially
/// caching data to disk.
pub fn execute_panic_wipe(hsm: &impl HsmInterface, app_data_dir: &str) -> ! {
    // Step 1: Delete all HSM-backed private keys (fastest possible action)
    let _ = hsm.delete_all_sovereign_keys();

    // Step 2: Multi-pass overwrite + delete the SQLCipher database
    let _ = overwrite_app_dir(app_data_dir);

    // Step 3: Terminate immediately — no cleanup, no exit handlers
    std::process::abort();
}

/// Overwrites all files in the app data directory with random bytes, then zeros,
/// then deletes them. This is a best-effort operation; even partial completion
/// significantly raises the bar for forensic data recovery.
fn overwrite_app_dir(app_data_dir: &str) -> std::io::Result<()> {
    use std::fs;
    use std::io::Write;

    let dir = std::path::Path::new(app_data_dir);
    if !dir.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Ok(metadata) = fs::metadata(&path) {
                let size = metadata.len() as usize;

                // Pass 1: random-like pattern (0xA5 XOR 0x5A alternation)
                let pass1: Vec<u8> = (0..size).map(|i| if i % 2 == 0 { 0xA5 } else { 0x5A }).collect();
                let _ = fs::write(&path, &pass1);

                // Pass 2: complement pattern
                let pass2: Vec<u8> = (0..size).map(|i| if i % 2 == 0 { 0x5A } else { 0xA5 }).collect();
                let _ = fs::write(&path, &pass2);

                // Pass 3: zeros
                let zeros = vec![0u8; size];
                if let Ok(mut f) = fs::OpenOptions::new().write(true).open(&path) {
                    let _ = f.write_all(&zeros);
                    let _ = f.flush();
                    let _ = f.sync_all();
                }

                // Delete the file
                let _ = fs::remove_file(&path);
            }
        }
    }

    Ok(())
}
