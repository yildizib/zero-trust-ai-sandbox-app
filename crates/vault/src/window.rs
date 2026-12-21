//! Secrets typed in a native window: the value goes from the window to the vault and nowhere else.

use ports_native::{NativeError, NativeWindows, SecretPrompt};
use types::ProjectId;

use crate::error::VaultError;
use crate::vault::{LockedVault, SecretId, SecretKind, Vault};

/// A secret shorter than this many characters cannot be masked reliably in texts.
pub const MASKABLE_LENGTH: usize = 8;

/// What is stored, without the value: the value is typed in the window.
#[derive(Debug, Clone)]
pub struct NewSecret {
    pub name: String,
    pub kind: SecretKind,
    pub project: ProjectId,
    pub scope: String,
}

/// A warning that goes with a stored secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    /// The value is short: a text that happens to hold it cannot be told from other text, so it cannot be
    /// masked reliably.
    TooShortToMask,
}

/// What the caller learns about a stored secret. It never holds the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stored {
    pub id: SecretId,
    pub warning: Option<Warning>,
}

fn no_answer(error: NativeError) -> VaultError {
    match error {
        NativeError::Cancelled => VaultError::Cancelled,
        NativeError::Unavailable => VaultError::WindowUnavailable,
    }
}

impl Vault {
    /// Asks for the value in a native window and stores it. A value that is too short is stored too, with a
    /// warning.
    pub fn add_from_window(
        &mut self,
        windows: &dyn NativeWindows,
        secret: &NewSecret,
    ) -> Result<Stored, VaultError> {
        let prompt = SecretPrompt {
            title: "Add a secret".to_owned(),
            label: format!("Value of {}", secret.name),
        };
        let typed = windows.ask_secret(&prompt).map_err(no_answer)?;
        let warning = (typed.char_count() < MASKABLE_LENGTH).then_some(Warning::TooShortToMask);
        let id = self.add(
            &secret.name,
            secret.kind,
            secret.project,
            &secret.scope,
            typed.as_bytes(),
        )?;
        Ok(Stored { id, warning })
    }
}

impl LockedVault {
    /// Asks for the password in a native window and opens the vault. A wrong password gives the usual error;
    /// the caller may ask again.
    pub fn unlock_with_window(self, windows: &dyn NativeWindows) -> Result<Vault, VaultError> {
        let prompt = SecretPrompt {
            title: "Unlock the vault".to_owned(),
            label: "Password of the vault".to_owned(),
        };
        let typed = windows.ask_secret(&prompt).map_err(no_answer)?;
        self.unlock(typed.as_bytes())
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)] // criterion IDs in test names; a failed check must stop the test
mod tests {
    use std::fs;

    use ports_native::fakes::FakeNativeWindows;

    use super::*;
    use crate::crypto::KdfParams;

    const CHEAP: KdfParams = KdfParams {
        memory_kib: 8,
        passes: 1,
        lanes: 1,
    };

    fn new_vault(name: &str) -> (Vault, std::path::PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("vault-window-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let vault = Vault::create_with(&folder.join("v.bin"), b"pw", CHEAP).unwrap();
        (vault, folder)
    }

    fn secret(name: &str) -> NewSecret {
        NewSecret {
            name: name.to_owned(),
            kind: SecretKind::ApiKey,
            project: ProjectId(1),
            scope: "scope.test".to_owned(),
        }
    }

    #[test]
    fn E03_C25_the_typed_value_reaches_the_vault_and_appears_in_no_result_or_error() {
        let (mut vault, folder) = new_vault("c25");
        let windows = FakeNativeWindows::typing(b"marker-value-12345");
        let stored = vault.add_from_window(&windows, &secret("key")).unwrap();
        assert_eq!(
            vault.value(stored.id).unwrap().as_slice(),
            b"marker-value-12345"
        );
        // what the caller (and so any webview command) gets back
        assert!(!format!("{stored:?}").contains("marker"));
        // what the window was shown: the label, never the value
        assert!(
            windows
                .asked()
                .iter()
                .all(|shown| !shown.contains("marker"))
        );
        // a cancelled window gives an error without the value
        let cancelled = FakeNativeWindows::typing_in_turn(&[]);
        let error = vault
            .add_from_window(&cancelled, &secret("other"))
            .unwrap_err();
        assert!(matches!(error, VaultError::Cancelled));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn E03_C25_the_unlock_window_opens_the_vault_with_the_typed_password() {
        let (vault, folder) = new_vault("unlock");
        let locked = vault.lock();
        let wrong = FakeNativeWindows::typing(b"not-the-password");
        let locked = match locked.unlock_with_window(&wrong) {
            Err(VaultError::CannotUnlock) => LockedVault::at(&folder.join("v.bin")),
            _ => panic!("a wrong password must not open the vault"),
        };
        let right = FakeNativeWindows::typing(b"pw");
        assert!(locked.unlock_with_window(&right).is_ok());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn E03_C26_a_secret_shorter_than_8_characters_is_stored_with_a_warning() {
        let (mut vault, folder) = new_vault("c26");
        let short = FakeNativeWindows::typing(b"1234567");
        let stored = vault.add_from_window(&short, &secret("short")).unwrap();
        assert_eq!(stored.warning, Some(Warning::TooShortToMask));
        assert_eq!(vault.value(stored.id).unwrap().as_slice(), b"1234567");
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn E03_C26_a_secret_of_8_characters_or_more_has_no_warning() {
        let (mut vault, folder) = new_vault("c26b");
        let enough = FakeNativeWindows::typing(b"12345678");
        assert_eq!(
            vault
                .add_from_window(&enough, &secret("ok"))
                .unwrap()
                .warning,
            None
        );
        // characters are counted, not bytes: 7 two-byte characters are still short
        let accents = FakeNativeWindows::typing("ççççççç".as_bytes());
        let stored = vault.add_from_window(&accents, &secret("accents")).unwrap();
        assert_eq!(stored.warning, Some(Warning::TooShortToMask));
        let _ = fs::remove_dir_all(&folder);
    }
}
