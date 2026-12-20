//! Acceptance tests of the desktop shell. The window runs on Tauri's mock runtime with the real configuration
//! and the real permissions that were compiled in, so a refused command is refused by Tauri itself.
#![allow(non_snake_case)] // criterion IDs in test names

use app_tauri::{allow_list::COMMANDS, context, install};
use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponseBody};
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{WebviewWindow, WebviewWindowBuilder};

fn window() -> WebviewWindow<tauri::test::MockRuntime> {
    let app = install(mock_builder())
        .build(context())
        .expect("build the shell");
    let app = Box::leak(Box::new(app));
    WebviewWindowBuilder::new(app, "main", Default::default())
        .build()
        .expect("open the window")
}

/// What the window gets when it calls `command`: the answer, or the refusal.
fn call(window: &WebviewWindow<tauri::test::MockRuntime>, command: &str) -> Result<String, String> {
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().unwrap(),
        body: InvokeBody::default(),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(window, request)
        .map(|body| match body {
            InvokeResponseBody::Json(json) => json,
            InvokeResponseBody::Raw(raw) => String::from_utf8_lossy(&raw).into_owned(),
        })
        .map_err(|error| error.to_string())
}

#[test]
fn E01_C25_a_command_on_the_allow_list_is_answered() {
    let window = window();
    for command in COMMANDS {
        let answer = call(&window, command);
        assert!(answer.is_ok(), "{command} is refused: {answer:?}");
    }
    assert_eq!(
        call(&window, "app_version").unwrap(),
        format!("{{\"version\":\"{}\"}}", app::version())
    );
}

#[test]
fn E01_C25_every_other_command_is_refused() {
    let window = window();
    for command in [
        "read_secret",
        "app_version_extra",
        "plugin:fs|read_file",
        "plugin:shell|execute",
        "plugin:http|fetch",
        "plugin:event|listen",
        "plugin:window|close",
        "plugin:app|app_hide",
    ] {
        assert!(call(&window, command).is_err(), "{command} was answered");
    }
}

/// A command that a developer registered but did not put on the allow list.
#[tauri::command]
fn not_on_the_list() -> &'static str {
    "reached"
}

#[test]
fn E01_C25_a_registered_command_that_is_not_on_the_allow_list_is_refused() {
    let app = mock_builder()
        .invoke_handler(tauri::generate_handler![not_on_the_list])
        .build(context())
        .expect("build the shell");
    let app = Box::leak(Box::new(app));
    let window = WebviewWindowBuilder::new(app, "main", Default::default())
        .build()
        .expect("open the window");

    let answer = call(&window, "not_on_the_list");

    assert!(answer.is_err(), "the window reached it: {answer:?}");
}
