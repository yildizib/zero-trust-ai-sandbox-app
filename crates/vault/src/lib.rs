//! Secrets, key layers and operations that use a secret without handing it out.

mod codec;
mod confirm;
mod crypto;
mod error;
mod guard;
#[cfg(test)]
mod hygiene;
#[cfg(test)]
mod protector;
mod recovery;
mod usage;
mod vault;
mod window;

pub use confirm::Confirmations;
pub use crypto::KdfParams;
pub use error::VaultError;
pub use guard::{Guard, LockEvent, LockSettings, Phase, Power, Sessions};
pub use recovery::RecoveryKey;
pub use usage::{Operation, Output, UseRequest};
pub use vault::{Entry, HardwareProtection, LockedVault, SecretId, SecretKind, Vault};
pub use window::{NewSecret, Stored, Warning};
