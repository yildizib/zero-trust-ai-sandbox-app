//! Acceptance tests of the workspace structure.
#![allow(non_snake_case)] // criterion IDs in test names

mod common;

use std::process::Command;

use common::{TempFolder, export_staged_files, run};
use workspace_checks::{Graph, check_workspace, workspace_root};

#[test]
fn E01_C1_builds_from_a_fresh_checkout() {
    let temp = TempFolder::new("workspace-checks");
    let checkout = temp.0.join("checkout");
    export_staged_files(&checkout);
    run(Command::new(env!("CARGO"))
        .args(["build", "--workspace", "--locked"])
        .current_dir(&checkout)
        .env("CARGO_TARGET_DIR", temp.0.join("target")));
}

#[test]
fn E01_C2_security_modules_are_separate_crates() {
    let graph = Graph::load(&workspace_root(), true).expect("load the package graph");
    let members = graph.member_names();
    for name in ["vault", "policy", "filter", "proxy"] {
        assert!(members.contains(&name), "{name} is not a crate");
    }
}

#[test]
fn E01_C3_only_the_shell_depends_on_tauri() {
    let graph = Graph::load(&workspace_root(), true).expect("load the package graph");
    assert!(
        graph
            .member_names()
            .contains(&workspace_checks::SHELL_CRATE)
    );
    assert_eq!(graph.tauri_outside_shell(), [""; 0]);
}

#[test]
fn E01_C8_the_real_workspace_passes_all_four_checks() {
    let problems = check_workspace(&workspace_root(), true).expect("check the workspace");
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The libraries chosen in ADR 0005 for the vault.
const CRYPTO: &[&str] = &[
    "chacha20poly1305",
    "argon2",
    "hkdf",
    "hmac",
    "sha2",
    "ed25519-dalek",
];

#[test]
fn E03_C2_the_chosen_cryptography_libraries_are_pure_rust_with_allowed_licenses() {
    let graph = Graph::load(&workspace_root(), true).expect("load the package graph");
    let vault = graph
        .packages
        .iter()
        .find(|(_, package)| package.member && package.name == "vault")
        .map(|(id, _)| id.clone())
        .expect("the vault crate");
    let mut seen = std::collections::BTreeSet::new();
    let mut open = vec![vault];
    while let Some(id) = open.pop() {
        if seen.insert(id.clone()) {
            open.extend(graph.dependencies.get(&id).cloned().unwrap_or_default());
        }
    }
    let names: Vec<&str> = seen
        .iter()
        .filter_map(|id| graph.packages.get(id))
        .map(|package| package.name.as_str())
        .collect();
    for library in CRYPTO {
        assert!(names.contains(library), "{library} is not used by vault");
    }
    // pure Rust: nothing that compiles C or links a system library
    let native: Vec<&&str> = names
        .iter()
        .filter(|name| {
            matches!(**name, "cc" | "cmake" | "bindgen" | "pkg-config") || name.ends_with("-sys")
        })
        .collect();
    assert!(
        native.is_empty(),
        "native code in the vault tree: {native:?}"
    );
    let problems: Vec<String> = workspace_checks::licenses(&graph)
        .into_iter()
        .filter(|problem| {
            names
                .iter()
                .any(|name| problem.starts_with(&format!("{name}:")))
        })
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Ports crates of the groups that have a port so far. The ports of the other groups come with
/// their first trait (native windows in E03-T07, key protector in E03-T08, projects in E04-T06, tool pipeline in E02-T05).
const PORTS: &[&str] = &[
    "ports-trust",
    "ports-data",
    "ports-model",
    "ports-orchestrator",
    "ports-native",
];

#[test]
fn E01_C14_every_group_with_ports_has_its_own_ports_crate() {
    let graph = Graph::load(&workspace_root(), true).expect("load the package graph");
    let members = graph.member_names();
    for name in PORTS {
        assert!(members.contains(name), "{name} is not a crate");
    }
    let found: Vec<_> = members
        .iter()
        .filter(|name| name.starts_with("ports"))
        .collect();
    assert_eq!(
        found.len(),
        PORTS.len(),
        "a ports crate is not in the list above: {found:?}"
    );
}

#[test]
fn E01_C14_no_ports_crate_of_the_workspace_depends_on_a_module() {
    let problems = check_workspace(&workspace_root(), true).expect("check the workspace");
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn E01_C16_a_release_build_with_fakes_fails_and_one_without_passes() {
    let temp = TempFolder::new("workspace-checks-release");
    let checkout = temp.0.join("checkout");
    export_staged_files(&checkout);
    let build = |features: Option<String>| {
        let mut command = Command::new(env!("CARGO"));
        command.args(["build", "--release", "--locked", "--quiet", "--workspace"]);
        if let Some(features) = features {
            command.args(["--features", &features]);
        }
        command
            .current_dir(&checkout)
            .env("CARGO_TARGET_DIR", temp.0.join("target"))
            .output()
            .expect("start cargo")
    };

    let clean = build(None);
    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    for name in PORTS {
        let with_fakes = build(Some(format!("{name}/fakes")));
        assert!(
            !with_fakes.status.success(),
            "{name} lets a release build contain its fakes"
        );
        assert!(
            String::from_utf8_lossy(&with_fakes.stderr).contains("fakes"),
            "{name} fails, but not because of the fakes"
        );
    }
}

#[test]
fn E01_C33_a_locked_build_fails_when_the_lock_file_does_not_match_the_manifests() {
    let temp = TempFolder::new("workspace-checks-lock");
    let checkout = temp.0.join("checkout");
    export_staged_files(&checkout);
    // `serde` is locked for other crates, so cargo needs no network to see the mismatch.
    let manifest = checkout.join("crates/vault/Cargo.toml");
    let original = std::fs::read_to_string(&manifest).unwrap();
    assert!(
        !original.contains("serde"),
        "pick a crate that does not use serde yet"
    );
    std::fs::write(
        &manifest,
        format!("{original}\n[dependencies.serde]\nworkspace = true\n"),
    )
    .unwrap();

    let output = Command::new(env!("CARGO"))
        .args(["build", "--workspace", "--locked"])
        .current_dir(&checkout)
        .env("CARGO_TARGET_DIR", temp.0.join("target"))
        .output()
        .expect("start cargo");

    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.contains("lock file") && text.contains("--locked"),
        "{text}"
    );
}
