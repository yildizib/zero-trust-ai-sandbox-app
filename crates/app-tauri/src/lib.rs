//! Desktop shell: a thin layer between the window and the core. The only crate that may use Tauri.
//!
//! The window is not trusted: it can call only the commands in [`allow_list::COMMANDS`], each of them answers with
//! data the core already decided on, and the Tauri configuration allows no remote content and no plugin.

pub mod allow_list;
pub mod messages;

use messages::VersionInfo;

/// The version of the core.
#[tauri::command]
fn app_version() -> VersionInfo {
    VersionInfo {
        version: app::version().to_owned(),
    }
}

/// Gives a builder the command handler. Tests do it on a mock runtime.
pub fn install<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![app_version])
}

/// The configuration, the interface and the permissions that were compiled in.
pub fn context<R: tauri::Runtime>() -> tauri::Context<R> {
    tauri::generate_context!()
}

/// Opens the window and runs until it is closed.
pub fn run() {
    install(tauri::Builder::default())
        .run(context::<tauri::Wry>())
        .expect("run the desktop shell");
}
