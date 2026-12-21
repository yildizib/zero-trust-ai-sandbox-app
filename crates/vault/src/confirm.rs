//! Confirmation windows. Modules ask and get the user's answer; the webview can only ask for a window to be
//! shown, and never learns or gives the answer.

use std::sync::Arc;

use ports_native::{ConfirmRequest, NativeWindows};

use crate::error::VaultError;

/// What happens with the answer of a window that the webview opened.
type Handler = dyn Fn(&ConfirmRequest, bool) + Send + Sync;

/// The way to confirmation windows.
pub struct Confirmations {
    windows: Arc<dyn NativeWindows>,
    on_webview_answer: Box<Handler>,
}

impl Confirmations {
    /// `on_webview_answer` is the module that owns the question; it alone gets the answer to a window that
    /// the webview opened.
    pub fn new(
        windows: Arc<dyn NativeWindows>,
        on_webview_answer: impl Fn(&ConfirmRequest, bool) + Send + Sync + 'static,
    ) -> Self {
        Self {
            windows,
            on_webview_answer: Box::new(on_webview_answer),
        }
    }

    /// For modules: shows the window and returns what the user chose.
    pub fn ask(&self, request: &ConfirmRequest) -> Result<bool, VaultError> {
        self.windows.confirm(request).map_err(|error| match error {
            ports_native::NativeError::Cancelled => VaultError::Cancelled,
            ports_native::NativeError::Unavailable => VaultError::WindowUnavailable,
        })
    }

    /// For a webview command: shows the window. The answer goes to the owning module; the result says only
    /// that the window was shown and closed, the same for yes and no.
    pub fn open_for_webview(&self, request: &ConfirmRequest) -> Result<(), VaultError> {
        match self.ask(request) {
            Ok(answer) => (self.on_webview_answer)(request, answer),
            Err(VaultError::Cancelled) => (self.on_webview_answer)(request, false),
            Err(other) => return Err(other),
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use std::sync::Mutex;

    use ports_native::fakes::FakeNativeWindows;

    use super::*;

    fn request() -> ConfirmRequest {
        ConfirmRequest {
            title: "Confirm".to_owned(),
            text: "Delete the project?".to_owned(),
        }
    }

    #[test]
    fn E03_C27_a_module_asks_and_gets_the_answer_of_the_user() {
        let yes = Confirmations::new(Arc::new(FakeNativeWindows::typing(b"")), |_, _| {});
        assert!(yes.ask(&request()).unwrap());
        let no = Confirmations::new(Arc::new(FakeNativeWindows::rejecting()), |_, _| {});
        assert!(!no.ask(&request()).unwrap());
    }

    #[test]
    fn E03_C27_the_webview_can_open_the_window_but_the_answer_goes_to_the_module_only() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        for windows in [
            FakeNativeWindows::typing(b""),
            FakeNativeWindows::rejecting(),
        ] {
            let sink = Arc::clone(&seen);
            let confirmations = Confirmations::new(Arc::new(windows), move |_, answer| {
                sink.lock().unwrap().push(answer);
            });
            // the webview gets the same result whichever way the user answered
            assert!(matches!(confirmations.open_for_webview(&request()), Ok(())));
        }
        assert_eq!(*seen.lock().unwrap(), vec![true, false]);
    }

    #[test]
    fn E03_C27_nothing_lets_a_caller_hand_in_an_answer() {
        let code = include_str!("confirm.rs");
        let public = code.split("\n#[cfg(test)]").next().unwrap();
        for line in public.lines().filter(|line| line.contains("pub fn")) {
            let parameters = line.split("->").next().unwrap_or(line);
            assert!(
                !parameters.contains("bool"),
                "a public function takes an answer: {line}"
            );
        }
    }

    #[test]
    fn E03_C27_a_window_that_cannot_be_shown_is_an_error_not_a_yes() {
        let confirmations =
            Confirmations::new(Arc::new(FakeNativeWindows::unavailable()), |_, _| {});
        assert!(matches!(
            confirmations.open_for_webview(&request()),
            Err(VaultError::WindowUnavailable)
        ));
    }
}
