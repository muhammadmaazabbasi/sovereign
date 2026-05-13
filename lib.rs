// This file connects all of our individual modules together into a single library crate.

pub mod db;
pub mod memory;
pub mod panic_protocol;

#[cfg(target_os = "android")]
pub mod hsm_android;

#[cfg(target_os = "ios")]
pub mod hsm_ios;

// Includes our test file only when running tests
#[cfg(test)]
mod panic_test;

uniffi::include_scaffolding!("hardware");

pub use panic_protocol::execute_panic_protocol;
pub use memory::zeroize_buffer;

pub fn store_key_in_hsm(key_id: String, private_key_bytes: Vec<u8>) -> bool {
    #[cfg(target_os = "android")]
    {
        hsm_android::store_key_in_hsm(&key_id, &private_key_bytes)
    }
    #[cfg(target_os = "ios")]
    {
        hsm_ios::store_key_in_hsm(&key_id, &private_key_bytes)
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = private_key_bytes;
        println!("Mock HSM: Stored key {}.", key_id);
        true
    }
}

pub fn retrieve_key_from_hsm(key_id: String) -> Vec<u8> {
    #[cfg(target_os = "android")]
    {
        hsm_android::retrieve_key_from_hsm(&key_id)
    }
    #[cfg(target_os = "ios")]
    {
        hsm_ios::retrieve_key_from_hsm(&key_id)
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        println!("Mock HSM: Retrieving key {}.", key_id);
        format!("mock_handle:{}", key_id).into_bytes()
    }
}
