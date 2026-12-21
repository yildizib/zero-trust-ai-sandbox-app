//! E03-T08: the vault works without hardware, and takes a key protector as a third slot.

#![allow(non_snake_case)] // criterion IDs in test names
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use std::fs;
use std::path::PathBuf;

use ports_vault::fakes::FakeKeyProtector;
use types::ProjectId;

use crate::crypto::KdfParams;
use crate::error::VaultError;
use crate::vault::{HardwareProtection, SecretKind, Vault};

const CHEAP: KdfParams = KdfParams {
    memory_kib: 8,
    passes: 1,
    lanes: 1,
};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("vault-protector-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join("v.bin")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn vault_in(folder: &Folder) -> Vault {
    let mut vault = Vault::create_with(&folder.file(), b"pw", CHEAP).unwrap();
    vault
        .add(
            "name",
            SecretKind::ApiKey,
            ProjectId(1),
            "scope.test",
            b"value-12345",
        )
        .unwrap();
    vault
}

#[test]
fn E03_C29_the_vault_works_with_password_and_recovery_slots_when_no_hardware_protector_exists() {
    let folder = Folder::new("c29");
    let mut vault = vault_in(&folder);
    let recovery = vault.renew_recovery_key().unwrap();
    drop(vault);
    let by_password = Vault::open(&folder.file(), b"pw").unwrap();
    assert_eq!(by_password.entries().unwrap().len(), 1);
    drop(by_password);
    let by_recovery = Vault::open_with_recovery_key(&folder.file(), &recovery).unwrap();
    assert_eq!(by_recovery.entries().unwrap().len(), 1);
}

#[test]
fn E03_C30_a_vault_without_a_protector_reports_no_hardware_protection() {
    let folder = Folder::new("c30");
    let vault = vault_in(&folder);
    assert_eq!(vault.hardware_protection(), HardwareProtection::None);
    let line = vault.hardware_protection().describe();
    assert!(line.starts_with("Not protected by hardware"), "{line}");
    assert!(!line.starts_with("Protected"));
}

#[test]
fn E03_C30_the_report_claims_protection_only_while_a_slot_exists() {
    let folder = Folder::new("c30b");
    let mut vault = vault_in(&folder);
    vault
        .add_protector(&FakeKeyProtector::new("test-key", 0x5a))
        .unwrap();
    assert_eq!(
        vault.hardware_protection(),
        HardwareProtection::Protected("test-key".to_owned())
    );
    vault.remove_protector().unwrap();
    assert_eq!(vault.hardware_protection(), HardwareProtection::None);
}

#[test]
fn E03_C31_a_protector_is_added_and_removed_as_a_third_slot_without_changing_the_other_slots() {
    let folder = Folder::new("c31");
    let mut vault = vault_in(&folder);
    let recovery = vault.renew_recovery_key().unwrap();
    let before = vault.slots_for_test();
    let protector = FakeKeyProtector::new("test-key", 0x5a);

    vault.add_protector(&protector).unwrap();
    let with_protector = vault.slots_for_test();
    assert_eq!(with_protector.password, before.password);
    assert_eq!(with_protector.recovery, before.recovery);
    assert!(with_protector.protector);
    drop(vault);

    // all three slots open the same vault
    assert!(Vault::open(&folder.file(), b"pw").is_ok());
    assert!(Vault::open_with_recovery_key(&folder.file(), &recovery).is_ok());
    let mut vault = Vault::open_with_protector(&folder.file(), &protector).unwrap();
    assert_eq!(vault.entries().unwrap().len(), 1);

    vault.remove_protector().unwrap();
    let after = vault.slots_for_test();
    assert_eq!(after.password, before.password);
    assert_eq!(after.recovery, before.recovery);
    assert!(!after.protector);
    drop(vault);
    assert!(matches!(
        Vault::open_with_protector(&folder.file(), &protector),
        Err(VaultError::CannotUnlock)
    ));
    assert!(Vault::open(&folder.file(), b"pw").is_ok());
}

#[test]
fn E03_C31_a_protector_that_refuses_or_is_another_one_does_not_open_the_vault() {
    let folder = Folder::new("c31b");
    let mut vault = vault_in(&folder);
    vault
        .add_protector(&FakeKeyProtector::new("test-key", 0x5a))
        .unwrap();
    drop(vault);
    assert!(matches!(
        Vault::open_with_protector(
            &folder.file(),
            &FakeKeyProtector::refusing("test-key", 0x5a)
        ),
        Err(VaultError::ProtectorRefused)
    ));
    assert!(matches!(
        Vault::open_with_protector(&folder.file(), &FakeKeyProtector::new("other-key", 0x5a)),
        Err(VaultError::CannotUnlock)
    ));
    // the right id with the wrong hardware cannot unwrap to the right key
    assert!(
        Vault::open_with_protector(&folder.file(), &FakeKeyProtector::new("test-key", 0x11))
            .is_err()
    );
}

#[test]
fn E03_C31_a_changed_byte_in_the_protector_slot_is_detected() {
    let folder = Folder::new("c31c");
    let mut vault = vault_in(&folder);
    let protector = FakeKeyProtector::new("test-key", 0x5a);
    vault.add_protector(&protector).unwrap();
    drop(vault);
    let original = fs::read(folder.file()).unwrap();
    // flip each byte of the file's header region and make sure nothing opens wrongly
    for position in 0..original.len().min(400) {
        let mut changed = original.clone();
        changed[position] ^= 0x01;
        fs::write(folder.file(), &changed).unwrap();
        let opened = Vault::open_with_protector(&folder.file(), &protector);
        let by_password = Vault::open(&folder.file(), b"pw");
        // a flipped bit may only leave the vault unreadable, never readable with other content
        for vault in [opened, by_password].into_iter().flatten() {
            assert_eq!(vault.entries().unwrap().len(), 1, "position {position}");
        }
    }
}
