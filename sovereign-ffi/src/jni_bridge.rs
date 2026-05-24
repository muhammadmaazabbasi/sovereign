use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::jstring;
use std::ffi::{CStr, CString};
use crate::{sovereign_generate_identity, sovereign_encrypt_message, sovereign_decrypt_message, sovereign_trigger_panic_wipe, sovereign_free_string};

#[no_mangle]
pub extern "system" fn Java_com_sovereignapp_SovereignFFIModule_nativeGenerateIdentity(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let raw_ptr = sovereign_generate_identity();
    let c_str = unsafe { CStr::from_ptr(raw_ptr) };
    let output = env.new_string(c_str.to_str().unwrap_or("{}")).unwrap();
    sovereign_free_string(raw_ptr);
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_sovereignapp_SovereignFFIModule_nativeEncryptMessage(
    mut env: JNIEnv,
    _class: JClass,
    params: JString,
) -> jstring {
    let input: String = env.get_string(&params).expect("Couldn't get java string!").into();
    let c_input = CString::new(input).unwrap();
    
    let raw_ptr = sovereign_encrypt_message(c_input.as_ptr());
    let c_str = unsafe { CStr::from_ptr(raw_ptr) };
    let output = env.new_string(c_str.to_str().unwrap_or("{}")).unwrap();
    sovereign_free_string(raw_ptr);
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_sovereignapp_SovereignFFIModule_nativeDecryptMessage(
    mut env: JNIEnv,
    _class: JClass,
    params: JString,
) -> jstring {
    let input: String = env.get_string(&params).expect("Couldn't get java string!").into();
    let c_input = CString::new(input).unwrap();
    
    let raw_ptr = sovereign_decrypt_message(c_input.as_ptr());
    let c_str = unsafe { CStr::from_ptr(raw_ptr) };
    let output = env.new_string(c_str.to_str().unwrap_or("{}")).unwrap();
    sovereign_free_string(raw_ptr);
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_sovereignapp_SovereignFFIModule_nativeTriggerPanicWipe(
    _env: JNIEnv,
    _class: JClass,
) {
    sovereign_trigger_panic_wipe();
}
