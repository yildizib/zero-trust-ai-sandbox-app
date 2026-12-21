//! Interface of the key protectors. A protector is hardware (Touch ID with the Secure Enclave, a security key)
//! that can wrap a key so that only this computer, and a person who is there, can unwrap it again.
//! The vault works without one; it takes one as a third key slot.

#[cfg(all(feature = "fakes", not(debug_assertions)))]
compile_error!("the `fakes` feature is for tests only: a release build must not contain fakes");

#[cfg(feature = "fakes")]
pub mod fakes;

use zeroize::Zeroizing;

/// Length of the key that a protector wraps.
pub const KEY_LEN: usize = 32;

/// Why a protector gave no key.
#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq, Eq)]
pub enum ProtectorError {
    /// There is no such hardware on this computer, or it cannot be reached now.
    #[error("the key protector is not available")]
    Unavailable,
    /// The person did not prove who they are, or the wrapped key is not one of this protector's.
    #[error("the key protector refused")]
    Refused,
}

/// A key on its way to or from a protector. It has no `Debug`, `Display` or `Clone` and is wiped when
/// dropped.
pub struct ProtectedKey(Zeroizing<[u8; KEY_LEN]>);

impl ProtectedKey {
    /// Wraps the bytes of a key.
    pub fn new(bytes: [u8; KEY_LEN]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// The bytes of the key.
    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

/// Hardware that can hold a key slot of the vault.
pub trait KeyProtector: Send + Sync {
    /// A stable name that tells protectors apart, such as `secure-enclave`. It is stored in the vault file.
    fn id(&self) -> &str;

    /// Wraps `key`; the result is safe to store in the vault file and is useless without this hardware.
    fn wrap(&self, key: &ProtectedKey) -> Result<Vec<u8>, ProtectorError>;

    /// Unwraps what `wrap` returned. This is where the person has to be present.
    fn unwrap(&self, wrapped: &[u8]) -> Result<ProtectedKey, ProtectorError>;
}
