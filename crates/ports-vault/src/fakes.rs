//! A test double for the key protector.

use crate::{KEY_LEN, KeyProtector, ProtectedKey, ProtectorError};

/// Wraps a key by masking it with a fixed byte. That protects nothing; it only lets the vault be tested.
pub struct FakeKeyProtector {
    id: String,
    mask: u8,
    refuses: bool,
}

impl FakeKeyProtector {
    /// A protector that works.
    pub fn new(id: &str, mask: u8) -> Self {
        Self {
            id: id.to_owned(),
            mask,
            refuses: false,
        }
    }

    /// A protector whose person does not prove who they are: it wraps, but never unwraps.
    pub fn refusing(id: &str, mask: u8) -> Self {
        Self {
            refuses: true,
            ..Self::new(id, mask)
        }
    }
}

impl KeyProtector for FakeKeyProtector {
    fn id(&self) -> &str {
        &self.id
    }

    fn wrap(&self, key: &ProtectedKey) -> Result<Vec<u8>, ProtectorError> {
        Ok(key.as_bytes().iter().map(|byte| byte ^ self.mask).collect())
    }

    fn unwrap(&self, wrapped: &[u8]) -> Result<ProtectedKey, ProtectorError> {
        if self.refuses {
            return Err(ProtectorError::Refused);
        }
        let bytes: [u8; KEY_LEN] = wrapped
            .iter()
            .map(|byte| byte ^ self.mask)
            .collect::<Vec<u8>>()
            .try_into()
            .map_err(|_| ProtectorError::Refused)?;
        Ok(ProtectedKey::new(bytes))
    }
}
