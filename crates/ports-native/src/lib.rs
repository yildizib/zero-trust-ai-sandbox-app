//! Interfaces of the native windows: the user types a secret or confirms an action in a window that the
//! webview cannot see, read or answer.

#[cfg(all(feature = "fakes", not(debug_assertions)))]
compile_error!("the `fakes` feature is for tests only: a release build must not contain fakes");

#[cfg(feature = "fakes")]
pub mod fakes;

use zeroize::Zeroizing;

/// Why a window gave no answer.
#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq, Eq)]
pub enum NativeError {
    /// The user closed the window or pressed cancel.
    #[error("the window was cancelled")]
    Cancelled,
    /// The window could not be shown.
    #[error("the window is not available")]
    Unavailable,
}

/// What the secret window asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretPrompt {
    /// The title of the window.
    pub title: String,
    /// What the user is asked to type, such as `Password of the vault`.
    pub label: String,
}

/// A value the user typed in a native window. It has no `Debug`, `Display` or `Clone` and is wiped when
/// dropped.
pub struct SecretInput(Zeroizing<Vec<u8>>);

impl SecretInput {
    /// Wraps typed bytes.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// The typed bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// How many characters the user typed (bytes, when the value is not text).
    pub fn char_count(&self) -> usize {
        match std::str::from_utf8(&self.0) {
            Ok(text) => text.chars().count(),
            Err(_) => self.0.len(),
        }
    }
}

/// What the confirmation window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmRequest {
    /// The title of the window.
    pub title: String,
    /// What the user is asked to confirm.
    pub text: String,
}

/// The windows of the app that are not part of the webview.
pub trait NativeWindows: Send + Sync {
    /// Shows a window with a hidden text field and waits for the user to type.
    fn ask_secret(&self, prompt: &SecretPrompt) -> Result<SecretInput, NativeError>;

    /// Shows a window with two buttons and waits. Only the user can answer it.
    fn confirm(&self, request: &ConfirmRequest) -> Result<bool, NativeError>;
}
