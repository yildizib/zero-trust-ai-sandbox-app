//! Desktop shell: a thin layer between the window and the core. The only crate that may use Tauri.
//!
//! The window is not trusted: it can call only the commands in [`allow_list::COMMANDS`], each of them answers with
//! data the core already decided on, and the Tauri configuration allows no remote content and no plugin.

pub mod allow_list;
pub mod messages;

use app::{Core, CoreConfig};
use messages::{EventView, VersionInfo};
use tauri::State;

/// The version of the core.
#[tauri::command]
fn app_version() -> VersionInfo {
    VersionInfo {
        version: app::version().to_owned(),
    }
}

/// Hands a message of the user to the session. The refusal is a short code, never a detail of the core.
#[tauri::command]
fn send_message(core: State<'_, Core>, text: String) -> Result<(), String> {
    core.send_message(&text)
        .map_err(|_| "session_closed".to_owned())
}

/// The events of the session after number `after`; `0` gives all of them.
#[tauri::command]
fn events_after(core: State<'_, Core>, after: u64) -> Result<Vec<EventView>, String> {
    let events = core
        .events_after(after)
        .map_err(|_| "log_unreadable".to_owned())?;
    Ok(events
        .into_iter()
        .map(|event| EventView {
            sequence: event.sequence.0,
            type_name: event.type_name.as_str().to_owned(),
            content: event.content,
        })
        .collect())
}

/// Gives a builder the command handler and the core. Tests do it on a mock runtime.
pub fn install<R: tauri::Runtime>(builder: tauri::Builder<R>, core: Core) -> tauri::Builder<R> {
    builder
        .manage(core)
        .invoke_handler(tauri::generate_handler![
            app_version,
            send_message,
            events_after
        ])
}

/// Where the model server of the thin slice listens (Ollama's default).
const MODEL_ADDRESS: &str = "127.0.0.1:11434";

/// A small local model that supports tool calls. Never an Ollama `:cloud` model: it sends the text to ollama.com.
const MODEL: &str = "gemma4:e2b";

/// The configuration, the interface and the permissions that were compiled in.
pub fn context<R: tauri::Runtime>() -> tauri::Context<R> {
    tauri::generate_context!()
}

/// Opens the window and runs until it is closed.
pub fn run() {
    app::protect_process().expect("turn core dumps off");
    let core = Core::start(&CoreConfig {
        model_address: MODEL_ADDRESS
            .parse()
            .expect("the model address is a valid socket address"),
        model: MODEL.to_owned(),
    });
    install(tauri::Builder::default(), core)
        .run(context::<tauri::Wry>())
        .expect("run the desktop shell");
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    /// E03-C25: a secret is typed in a native window, so no command of the webview takes or gives one.
    #[test]
    fn E03_C25_no_webview_command_carries_a_secret_value() {
        let code = include_str!("lib.rs");
        let production = code.split("\n#[cfg(test)]").next().unwrap_or(code);
        let mut commands = 0;
        let mut lines = production.lines();
        while let Some(line) = lines.next() {
            if line.trim() != "#[tauri::command]" {
                continue;
            }
            commands += 1;
            let mut signature = String::new();
            for next in lines.by_ref() {
                signature.push_str(next);
                if next.contains('{') {
                    break;
                }
            }
            let lower = signature.to_lowercase();
            for word in ["secret", "password", "passphrase", "recovery"] {
                assert!(
                    !lower.contains(word),
                    "a command mentions {word}: {signature}"
                );
            }
        }
        assert!(commands > 0, "the scan found no command");
    }
}
