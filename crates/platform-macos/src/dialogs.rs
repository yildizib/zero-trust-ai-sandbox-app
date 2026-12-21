//! The system dialogs of macOS, shown through `osascript` in a process of their own, outside the webview.
//! What is typed goes from that process to the caller and nowhere else.

use std::process::Command;

use ports_native::{ConfirmRequest, NativeError, NativeWindows, SecretInput, SecretPrompt};
use zeroize::Zeroizing;

/// The windows of the app on macOS.
pub struct MacWindows;

// The scripts read their texts from the arguments, so no text is ever put into the script itself.
const SECRET_SCRIPT: [&str; 3] = [
    "on run argv",
    "text returned of (display dialog (item 1 of argv) default answer \"\" with hidden answer with title (item 2 of argv) with icon note)",
    "end run",
];
const CONFIRM_SCRIPT: [&str; 3] = [
    "on run argv",
    "button returned of (display dialog (item 1 of argv) buttons {\"Cancel\", \"Confirm\"} default button \"Cancel\" cancel button \"Cancel\" with title (item 2 of argv) with icon caution)",
    "end run",
];

/// The arguments of the `osascript` call: the script lines, then the two texts.
fn osascript_args(script: &[&str], text: &str, title: &str) -> Vec<String> {
    let mut args = Vec::new();
    for line in script {
        args.push("-e".to_owned());
        args.push((*line).to_owned());
    }
    args.push(text.to_owned());
    args.push(title.to_owned());
    args
}

fn run(args: &[String]) -> Result<Zeroizing<Vec<u8>>, NativeError> {
    let output = Command::new("/usr/bin/osascript")
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|_| NativeError::Unavailable)?;
    let stdout = Zeroizing::new(output.stdout);
    if output.status.success() {
        Ok(stdout)
    } else {
        // osascript exits with 1 when the user presses cancel
        Err(NativeError::Cancelled)
    }
}

impl NativeWindows for MacWindows {
    fn ask_secret(&self, prompt: &SecretPrompt) -> Result<SecretInput, NativeError> {
        let out = run(&osascript_args(
            &SECRET_SCRIPT,
            &prompt.label,
            &prompt.title,
        ))?;
        let typed = out.strip_suffix(b"\n").unwrap_or(&out);
        Ok(SecretInput::new(typed.to_vec()))
    }

    fn confirm(&self, request: &ConfirmRequest) -> Result<bool, NativeError> {
        match run(&osascript_args(
            &CONFIRM_SCRIPT,
            &request.text,
            &request.title,
        )) {
            Ok(out) => Ok(out.starts_with(b"Confirm")),
            Err(NativeError::Cancelled) => Ok(false),
            Err(other) => Err(other),
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use super::{CONFIRM_SCRIPT, SECRET_SCRIPT, osascript_args};

    #[test]
    fn E03_C25_the_texts_go_as_arguments_and_never_into_the_script() {
        let hostile = "x\" & (do shell script \"touch /tmp/pwned\") & \"";
        for script in [&SECRET_SCRIPT, &CONFIRM_SCRIPT] {
            let args = osascript_args(script, hostile, "Title");
            let (text, rest) = args.split_at(args.len() - 2);
            assert!(text.iter().all(|part| !part.contains("pwned")));
            assert_eq!(rest[0], hostile);
        }
    }

    #[test]
    fn E03_C25_the_secret_dialog_hides_what_is_typed() {
        assert!(
            SECRET_SCRIPT
                .iter()
                .any(|line| line.contains("with hidden answer"))
        );
    }
}
