//! Acceptance tests of what the shell is configured to load and which parts of Tauri it contains.
#![allow(non_snake_case)] // criterion IDs in test names

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use app_tauri::allow_list::COMMANDS;
use serde_json::Value;

fn crate_file(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn json(path: &str) -> Value {
    let text = fs::read_to_string(crate_file(path)).expect("read the file");
    serde_json::from_str(&text).expect("parse the file")
}

/// The sources of every directive of a content security policy.
fn directives(policy: &str) -> BTreeMap<String, Vec<String>> {
    policy
        .split(';')
        .filter_map(|part| {
            let mut words = part.split_whitespace().map(str::to_owned);
            Some((words.next()?, words.collect()))
        })
        .collect()
}

/// Sources that never leave the machine and never run code that the app did not ship.
const LOCAL_SOURCES: &[&str] = &["'self'", "'none'", "data:", "ipc:", "http://ipc.localhost"];

/// The problems of a policy: a source that is remote, a wildcard or a way to run injected code.
fn policy_problems(policy: &str) -> Vec<String> {
    let directives = directives(policy);
    let mut problems = Vec::new();
    if !directives.contains_key("default-src") {
        problems.push("no default-src".to_owned());
    }
    for (name, sources) in &directives {
        for source in sources {
            if !LOCAL_SOURCES.contains(&source.as_str()) {
                problems.push(format!("{name}: {source}"));
            }
        }
    }
    problems
}

fn policy() -> String {
    json("tauri.conf.json")["app"]["security"]["csp"]
        .as_str()
        .expect("the configuration has a content security policy")
        .to_owned()
}

#[test]
fn E01_C26_the_content_security_policy_has_no_remote_source() {
    assert_eq!(policy_problems(&policy()), Vec::<String>::new());
}

#[test]
fn E01_C26_a_policy_with_a_remote_source_or_a_way_to_inject_code_is_found() {
    for (policy, expected) in [
        (
            "default-src 'self'; script-src 'self' https://cdn.example.test",
            "script-src: https://cdn.example.test",
        ),
        ("default-src *", "default-src: *"),
        (
            "default-src 'self'; script-src 'self' 'unsafe-inline'",
            "script-src: 'unsafe-inline'",
        ),
        (
            "default-src 'self'; connect-src ws://localhost:1420",
            "connect-src: ws://localhost:1420",
        ),
        ("script-src 'self'", "no default-src"),
    ] {
        assert!(
            policy_problems(policy).contains(&expected.to_owned()),
            "{policy}"
        );
    }
}

#[test]
fn E01_C26_the_webview_may_not_load_files_or_reach_the_network_by_other_ways() {
    let config = json("tauri.conf.json");
    let security = &config["app"]["security"];
    assert_eq!(config["app"]["withGlobalTauri"], false);
    assert_eq!(security["freezePrototype"], true);
    assert!(
        security
            .get("assetProtocol")
            .is_none_or(|a| a["enable"] == false)
    );
    assert!(
        security
            .get("dangerousDisableAssetCspModification")
            .is_none()
    );
    assert!(security.get("devCsp").is_none());
    assert!(
        config
            .get("plugins")
            .is_none_or(|p| p.as_object().unwrap().is_empty())
    );
}

#[test]
fn E01_C26_no_plugin_and_no_file_shell_or_network_part_of_tauri_is_in_the_build() {
    let lock = fs::read_to_string(crate_file("../../Cargo.lock")).expect("read Cargo.lock");
    let plugins: Vec<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("name = \""))
        .filter(|name| name.starts_with("tauri-plugin"))
        .collect();
    assert_eq!(plugins, Vec::<&str>::new());

    let manifest = fs::read_to_string(crate_file("Cargo.toml")).expect("read Cargo.toml");
    let workspace = fs::read_to_string(crate_file("../../Cargo.toml")).expect("read Cargo.toml");
    for text in [&manifest, &workspace] {
        for feature in ["protocol-asset", "devtools", "isolation", "tray-icon"] {
            let quoted = format!("\"{feature}\"");
            assert!(!text.contains(&quoted), "feature {feature} is enabled");
        }
    }
}

#[test]
fn E01_C26_the_main_window_gets_the_allowed_commands_and_no_other_permission() {
    let capability = json("capabilities/default.json");
    let granted: Vec<&str> = capability["permissions"]
        .as_array()
        .expect("permissions")
        .iter()
        .map(|p| p.as_str().expect("a permission name"))
        .collect();
    let mut expected: Vec<String> = COMMANDS
        .iter()
        .map(|command| format!("allow-{}", command.replace('_', "-")))
        .collect();
    expected.sort();
    let mut granted_sorted = granted.clone();
    granted_sorted.sort();
    assert_eq!(granted_sorted, expected);
    assert_eq!(capability["windows"], serde_json::json!(["main"]));
    assert!(
        capability.get("remote").is_none(),
        "a remote page gets permissions"
    );
    let files = fs::read_dir(crate_file("capabilities")).unwrap().count();
    assert_eq!(files, 1, "one capability file");
}
