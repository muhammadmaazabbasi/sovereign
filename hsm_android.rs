use jni::objects::{JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};
use std::sync::OnceLock;

static JVM: OnceLock<JavaVM> = OnceLock::new();
static HSM_MANAGER_OBJ: OnceLock<jni::objects::GlobalRef> = OnceLock::new();

/// Initializes the JNI environment from the Android startup hook
pub fn init_hsm(vm: JavaVM, manager_obj: jni::objects::GlobalRef) {
    let _ = JVM.set(vm);
    let _ = HSM_MANAGER_OBJ.set(manager_obj);
}

fn get_env() -> Result<jni::AttachGuard<'static>, String> {
    let jvm = JVM.get().ok_or("JVM not initialized")?;
    jvm.attach_current_thread().map_err(|e| format!("JNI attach failed: {:?}", e))
}

/// Bridges to HsmManager.kt to generate and store the key in hardware.
pub fn store_key_in_hsm(key_id: &str, _private_key_bytes: &[u8]) -> bool {
    let mut env = match get_env() {
        Ok(env) => env,
        Err(_) => return false,
    };

    let manager = match HSM_MANAGER_OBJ.get() {
        Some(m) => m.as_obj(),
        None => return false,
    };

    let j_key_id = match env.new_string(key_id) {
        Ok(s) => s,
        Err(_) => return false,
    };

    // Call generateAndStoreKey(String) -> byte[]
    match env.call_method(
        manager,
        "generateAndStoreKey",
        "(Ljava/lang/String;)[B",
        &[JValue::Object(&j_key_id.into())],
    ) {
        Ok(_) => true,
        Err(e) => {
            // Properly handle and clear JNI exceptions to prevent native crashes
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_describe();
                let _ = env.exception_clear();
            }
            eprintln!("HSM Store Error: {:?}", e);
            false
        }
    }
}

/// Bridges to HsmManager.kt to retrieve a key reference.
pub fn retrieve_key_from_hsm(key_id: &str) -> Vec<u8> {
    // Hardware security guarantees that the actual private key bytes NEVER leave StrongBox.
    // Instead of returning the raw private key to application memory, we return a "Key Handle" 
    // (an opaque reference) that the crypto core will use when asking the HSM to perform signing.
    let handle_ref = format!("hsm_handle:{}", key_id);
    handle_ref.into_bytes()
}

/// Deletes all HSM keys for the Panic Protocol
pub fn delete_all_keys() -> bool {
    let mut env = match get_env() {
        Ok(env) => env,
        Err(_) => return false,
    };

    let manager = match HSM_MANAGER_OBJ.get() {
        Some(m) => m.as_obj(),
        None => return false,
    };

    match env.call_method(manager, "deleteAllKeys", "()V", &[]) {
        Ok(_) => true,
        Err(_) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            false
        }
    }
}
