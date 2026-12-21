//! Test doubles for the native windows.

use std::sync::Mutex;

use crate::{ConfirmRequest, NativeError, NativeWindows, SecretInput, SecretPrompt};

/// Answers with what it was told, and remembers what it was asked.
pub struct FakeNativeWindows {
    typed: Mutex<Vec<Vec<u8>>>,
    confirms: bool,
    unavailable: bool,
    asked: Mutex<Vec<String>>,
}

impl FakeNativeWindows {
    /// The user types `typed` and confirms everything.
    pub fn typing(typed: &[u8]) -> Self {
        Self {
            typed: Mutex::new(vec![typed.to_vec()]),
            confirms: true,
            unavailable: false,
            asked: Mutex::new(Vec::new()),
        }
    }

    /// The user types each of `typed` in turn, then cancels.
    pub fn typing_in_turn(typed: &[&[u8]]) -> Self {
        let mut all: Vec<Vec<u8>> = typed.iter().map(|one| one.to_vec()).collect();
        all.reverse();
        Self {
            typed: Mutex::new(all),
            ..Self::typing(b"")
        }
    }

    /// The user rejects every confirmation.
    pub fn rejecting() -> Self {
        Self {
            confirms: false,
            ..Self::typing(b"")
        }
    }

    /// The window cannot be shown.
    pub fn unavailable() -> Self {
        Self {
            unavailable: true,
            ..Self::typing(b"")
        }
    }

    /// The labels and texts shown so far.
    pub fn asked(&self) -> Vec<String> {
        locked(&self.asked).clone()
    }
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl NativeWindows for FakeNativeWindows {
    fn ask_secret(&self, prompt: &SecretPrompt) -> Result<SecretInput, NativeError> {
        locked(&self.asked).push(prompt.label.clone());
        if self.unavailable {
            return Err(NativeError::Unavailable);
        }
        match locked(&self.typed).pop() {
            Some(bytes) => Ok(SecretInput::new(bytes)),
            None => Err(NativeError::Cancelled),
        }
    }

    fn confirm(&self, request: &ConfirmRequest) -> Result<bool, NativeError> {
        locked(&self.asked).push(request.text.clone());
        if self.unavailable {
            return Err(NativeError::Unavailable);
        }
        Ok(self.confirms)
    }
}
