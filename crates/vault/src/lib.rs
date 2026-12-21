//! Secrets, key layers and operations that use a secret without handing it out.

mod codec;
mod crypto;
mod error;
#[cfg(test)]
mod hygiene;
mod recovery;
mod usage;
mod vault;

pub use crypto::KdfParams;
pub use error::VaultError;
pub use recovery::RecoveryKey;
pub use usage::{Operation, Output, UseRequest};
pub use vault::{Entry, SecretId, SecretKind, Vault};
