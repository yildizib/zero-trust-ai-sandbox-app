//! What can go wrong with a vault file.

/// The error of every vault operation. A message never holds a secret, a name or a path.
#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    /// The file could not be read or written.
    #[error("the vault file could not be read or written")]
    Io(#[from] std::io::Error),
    /// The file does not start like a vault.
    #[error("this is not a vault file")]
    NotAVault,
    /// The file was written by a version this program does not know.
    #[error("this vault file version is not supported")]
    UnsupportedVersion(u16),
    /// No key slot opened: the password is wrong, or the slot was changed.
    #[error("the password is wrong or the vault file is damaged")]
    CannotUnlock,
    /// The vault opened, but some byte of the file is not what was written.
    #[error("the vault file is damaged")]
    Damaged,
    /// There is no secret with this ID.
    #[error("there is no such secret")]
    NoSuchSecret,
    /// A vault already exists at this place.
    #[error("a vault already exists here")]
    AlreadyExists,
    /// A name, scope or value is larger than the format allows.
    #[error("a value is too large")]
    TooLarge,
    /// A typed recovery key is wrong in length, in a character or in its check. Nothing was decrypted.
    #[error("the recovery key was typed wrongly")]
    RecoveryKeyMistyped,
    /// The secret is bound to another project than the one that asks.
    #[error("this secret belongs to another project")]
    WrongProject,
    /// The secret is bound to another domain than the one that asks.
    #[error("this secret is not for this domain")]
    WrongDomain,
    /// The secret is of a kind this operation cannot use.
    #[error("this secret cannot be used for this operation")]
    WrongKind,
    /// The audit log could not be written, so the secret was not used.
    #[error("the audit log cannot be written")]
    AuditUnavailable,
    /// The key protector did not give the key: the hardware is absent, or the person did not prove who they are.
    #[error("the key protector refused")]
    ProtectorRefused,
    /// The user closed the window without answering.
    #[error("the window was cancelled")]
    Cancelled,
    /// The native window could not be shown.
    #[error("the window is not available")]
    WindowUnavailable,
    /// The idle time before the screen locks is outside 5 to 60 minutes.
    #[error("the idle time must be from 5 to 60 minutes")]
    IdleTimeOutOfRange,
    /// The time before the vault locks is outside 2 to 24 hours.
    #[error("the vault time must be from 2 to 24 hours")]
    VaultTimeOutOfRange,
    /// The screen is locked: this needs the user to authenticate first.
    #[error("authentication is needed")]
    AuthenticationNeeded,
    /// The vault is locked: it has to be unlocked with the password or the recovery key.
    #[error("the vault is locked")]
    VaultLocked,
    /// The system gave no random numbers.
    #[error("no random numbers are available")]
    NoRandomness,
}
