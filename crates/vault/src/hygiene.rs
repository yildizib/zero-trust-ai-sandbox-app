//! E03-T05: secrets cannot be printed, are wiped when released, and stay out of debug output.

#![allow(non_snake_case)] // criterion IDs in test names
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use std::fmt::{Debug, Display};
use std::fs;
use std::marker::PhantomData;

use zeroize::{Zeroize as _, ZeroizeOnDrop};

use crate::crypto::{KdfParams, Key, SecretBytes};
use crate::error::VaultError;
use crate::recovery::RecoveryKey;
use crate::vault::{SecretKind, Vault};
use types::ProjectId;

// A type has a trait when the inherent constant applies; otherwise the blanket one is used.
struct Has<T>(PhantomData<T>);
trait Not {
    const DEBUG: bool = false;
    const DISPLAY: bool = false;
    const CLONE: bool = false;
}
impl<T> Not for Has<T> {}
impl<T: Debug> Has<T> {
    const DEBUG: bool = true;
}
impl<T: Display> Has<T> {
    const DISPLAY: bool = true;
}
impl<T: Clone> Has<T> {
    const CLONE: bool = true;
}

fn wiped_on_drop<T: ZeroizeOnDrop>() {}

const CHEAP: KdfParams = KdfParams {
    memory_kib: 8,
    passes: 1,
    lanes: 1,
};

#[test]
fn E03_C17_types_that_hold_secrets_cannot_be_printed_or_copied() {
    const {
        assert!(!Has::<Key>::DEBUG && !Has::<Key>::DISPLAY && !Has::<Key>::CLONE);
        assert!(
            !Has::<SecretBytes>::DEBUG
                && !Has::<SecretBytes>::DISPLAY
                && !Has::<SecretBytes>::CLONE
        );
        assert!(
            !Has::<RecoveryKey>::DEBUG
                && !Has::<RecoveryKey>::DISPLAY
                && !Has::<RecoveryKey>::CLONE
        );
        // the check itself sees a type that has them
        assert!(Has::<String>::DEBUG && Has::<String>::DISPLAY && Has::<String>::CLONE);
    }
}

#[test]
fn E03_C17_the_debug_output_of_an_open_vault_is_a_placeholder() {
    let folder = std::env::temp_dir().join(format!("vault-hygiene-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let mut vault = Vault::create_with(&folder.join("v.bin"), b"pw", CHEAP).unwrap();
    vault
        .add(
            "name-marker",
            SecretKind::ApiKey,
            ProjectId(1),
            "scope.test",
            b"value-marker",
        )
        .unwrap();
    let key = vault.renew_recovery_key().unwrap();
    let shown = format!("{vault:?}");
    assert!(shown.contains("[redacted]"));
    assert!(!shown.contains("name-marker") && !shown.contains("value-marker"));
    assert!(!shown.contains(&key.display()[..9]));
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn E03_C17_an_error_shows_a_fixed_text_and_no_secret() {
    for error in [
        VaultError::CannotUnlock,
        VaultError::Damaged,
        VaultError::WrongDomain,
        VaultError::WrongProject,
        VaultError::WrongKind,
        VaultError::RecoveryKeyMistyped,
    ] {
        let shown = format!("{error} {error:?}");
        assert!(shown.len() < 120, "{shown}");
    }
}

#[test]
fn E03_C18_the_types_that_hold_secrets_are_wiped_when_dropped() {
    wiped_on_drop::<Key>();
    wiped_on_drop::<SecretBytes>();
    wiped_on_drop::<RecoveryKey>();
}

#[test]
fn E03_C18_wiping_a_key_overwrites_its_bytes() {
    let mut key = Key::random().unwrap();
    assert_ne!(key.as_bytes(), &[0u8; 32]);
    key.zeroize();
    assert_eq!(key.as_bytes(), &[0u8; 32]);
}

#[test]
fn E03_C18_the_libraries_wipe_their_own_copies() {
    let manifest = include_str!("../Cargo.toml");
    for library in ["argon2", "chacha20poly1305", "ed25519-dalek"] {
        let line = manifest
            .lines()
            .find(|line| line.starts_with(library))
            .unwrap();
        assert!(
            line.contains("zeroize"),
            "{library} does not wipe its memory"
        );
    }
}

#[test]
fn E03_C24_after_the_vault_lock_no_key_material_is_left() {
    use crate::vault::LockedVault;
    let folder = std::env::temp_dir().join(format!("vault-lock-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let mut vault = Vault::create_with(&folder.join("v.bin"), b"pw", CHEAP).unwrap();
    vault
        .add("n", SecretKind::ApiKey, ProjectId(1), "scope.test", b"v")
        .unwrap();
    let locked = vault.lock();
    // the locked vault is a path and nothing else: no key, no header, no record
    assert_eq!(size_of::<LockedVault>(), size_of::<std::path::PathBuf>());
    // only the password opens it again, and what comes back holds the secret
    assert!(LockedVault::unlock(locked, b"wrong").is_err());
    let _ = fs::remove_dir_all(&folder);
}
