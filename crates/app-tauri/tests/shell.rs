//! Acceptance tests of the desktop shell. The window runs on Tauri's mock runtime with the real configuration
//! and the real permissions that were compiled in, so a refused command is refused by Tauri itself.
#![allow(non_snake_case)] // criterion IDs in test names

use app::{Core, CoreConfig};
use app_tauri::{allow_list::COMMANDS, context, install};
use serde_json::{Value, json};
use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponseBody};
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{WebviewWindow, WebviewWindowBuilder};

/// A core whose model server is not there: the session pauses when it is asked, which is what the tests expect.
fn core() -> Core {
    Core::start(&CoreConfig {
        model_address: "127.0.0.1:9".parse().unwrap(),
        model: "test-model".to_owned(),
    })
}

fn window() -> WebviewWindow<tauri::test::MockRuntime> {
    let app = install(mock_builder(), core())
        .build(context())
        .expect("build the shell");
    let app = Box::leak(Box::new(app));
    WebviewWindowBuilder::new(app, "main", Default::default())
        .build()
        .expect("open the window")
}

/// What the window gets when it calls `command`: the answer, or the refusal.
fn call_with(
    window: &WebviewWindow<tauri::test::MockRuntime>,
    command: &str,
    arguments: Value,
) -> Result<String, String> {
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().unwrap(),
        body: InvokeBody::Json(arguments),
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

fn call(window: &WebviewWindow<tauri::test::MockRuntime>, command: &str) -> Result<String, String> {
    call_with(window, command, json!({}))
}

/// Valid arguments of each allowed command. A new command has to be added here, or the test below fails.
fn arguments_of(command: &str) -> Value {
    match command {
        "app_version" => json!({}),
        "send_message" => json!({ "text": "hi" }),
        "events_after" => json!({ "after": 0 }),
        other => panic!("{other} has no arguments in this test"),
    }
}

#[test]
fn E01_C25_a_command_on_the_allow_list_is_answered() {
    let window = window();
    for command in COMMANDS {
        let answer = call_with(&window, command, arguments_of(command));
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
        .manage(core())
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

#[test]
fn E02_C20_the_window_gets_the_events_after_a_number_with_their_type_and_content() {
    let window = window();
    call_with(&window, "send_message", json!({ "text": "hi" })).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let events: Vec<Value> = loop {
        let answer = call_with(&window, "events_after", json!({ "after": 0 })).unwrap();
        let events: Vec<Value> = serde_json::from_str(&answer).unwrap();
        // The user message, then the state changes of the session when the model cannot be reached.
        if events.len() >= 3 {
            break events;
        }
        assert!(std::time::Instant::now() < deadline, "no events: {answer}");
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let first = events
        .iter()
        .find(|event| event["typeName"] == "conversation.user_message")
        .expect("the message of the user");
    assert_eq!(first["content"]["text"], "hi");
    let sequences: Vec<u64> = events
        .iter()
        .map(|e| e["sequence"].as_u64().unwrap())
        .collect();
    assert_eq!(sequences, (1..=sequences.len() as u64).collect::<Vec<_>>());

    let later = call_with(&window, "events_after", json!({ "after": 1 })).unwrap();
    let later: Vec<Value> = serde_json::from_str(&later).unwrap();
    assert_eq!(
        later.first().map(|e| e["sequence"].as_u64().unwrap()),
        Some(2)
    );
}
