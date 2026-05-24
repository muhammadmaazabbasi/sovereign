use std::ops::{Deref, DerefMut};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// A simple wrapper to ensure that sensitive data is zeroized when dropped.
/// 
/// # Security
/// Guarantees that intermediate cryptographic state, plaintexts, and session
/// keys are wiped from memory (SecureZeroMemory equivalent) after use or panic.
#[derive(Clone, ZeroizeOnDrop)]
pub struct ZeroizingBuf<T: Zeroize + Default>(T);

impl<T: Zeroize + Default> ZeroizingBuf<T> {
    pub fn new(data: T) -> Self {
        Self(data)
    }
    
    pub fn into_inner(mut self) -> T {
        let val = std::mem::take(&mut self.0);
        self.0.zeroize();
        val
    }
}

impl<T: Zeroize + Default> Deref for ZeroizingBuf<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Zeroize + Default> DerefMut for ZeroizingBuf<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
