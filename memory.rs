use std::sync::{Arc, Mutex, OnceLock};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// A secure wrapper for sensitive plaintext data (e.g., decrypted messages).
/// The ZeroizeOnDrop derive macro ensures that the moment this struct goes out 
/// of scope, its inner memory is explicitly overwritten with 0x00.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SensitiveBuffer {
    pub(crate) data: Vec<u8>,
}

// Global registry of active sensitive buffers.
// We use Arc<Mutex<...>> so the Panic Protocol can access and wipe 
// these buffers from any thread, instantly.
static ACTIVE_BUFFERS: OnceLock<Mutex<Vec<Arc<Mutex<SensitiveBuffer>>>>> = OnceLock::new();

impl SensitiveBuffer {
    /// Creates a new sensitive buffer and registers it in the global tracker.
    pub fn new(data: Vec<u8>) -> Arc<Mutex<Self>> {
        let buffer = Arc::new(Mutex::new(Self { data }));
        
        let registry = ACTIVE_BUFFERS.get_or_init(|| Mutex::new(Vec::new()));
        if let Ok(mut lock) = registry.lock() {
            lock.push(Arc::clone(&buffer));
        }
        
        buffer
    }
}

/// Called by the UI (via UniFFI) when a user closes an ephemeral message view.
/// This explicitly overwrites the RAM buffer with zeros.
pub fn zeroize_buffer(mut buffer: Vec<u8>) {
    // Explicitly overwrite the backing memory with 0x00
    buffer.zeroize();
    
    // The vector is dropped here, and its space is returned to the OS allocator,
    // but the data inside it has already been destroyed.
}

/// Called exclusively by the Panic Protocol.
/// Iterates through every currently active plaintext buffer in the app's RAM
/// and instantly overwrites them with zeros.
pub fn wipe_all_active_buffers() {
    if let Some(registry) = ACTIVE_BUFFERS.get() {
        if let Ok(mut lock) = registry.lock() {
            for arc_buffer in lock.iter() {
                if let Ok(mut buffer) = arc_buffer.lock() {
                    buffer.data.zeroize();
                }
            }
            // Clear the registry to drop all Arc references
            lock.clear();
        }
    }
}
