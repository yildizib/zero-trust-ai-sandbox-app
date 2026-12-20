//! Acceptance tests of the workspace structure.
#![allow(non_snake_case)] // criterion IDs in test names

mod common;

use std::process::Command;

use common::{TempFolder, export_staged_files, run};
use workspace_checks::{Graph, check_workspace, vendor_problems, workspace_root};

#[test]
fn E01_C1_builds_offline_from_a_fresh_checkout() {
    let temp = TempFolder::new("workspace-checks");
    let checkout = temp.0.join("checkout");
    export_staged_files(&checkout);
    // The empty cargo home proves that nothing comes from the cache of this machine.
    run(Command::new(env!("CARGO"))
        .args(["build", "--workspace", "--locked", "--offline"])
        .current_dir(&checkout)
        .env("CARGO_HOME", temp.0.join("cargo-home"))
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
fn E01_C31_vendor_holds_exactly_the_locked_packages() {
    let problems = vendor_problems(&workspace_root()).expect("check the vendored packages");
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn E01_C31_changes_in_vendor_are_found() {
    let temp = TempFolder::new("workspace-checks-vendor");
    export_staged_files(&temp.0);
    let vendor = temp.0.join("vendor");
    let mut folders: Vec<_> = std::fs::read_dir(&vendor)
        .expect("read vendor")
        .map(|entry| entry.expect("read an entry of vendor").path())
        .collect();
    folders.sort();
    let name = |index: usize| folders[index].file_name().unwrap().to_str().unwrap();

    std::fs::write(vendor.join("notes.txt"), "x").unwrap();
    std::fs::write(folders[0].join("src/extra.rs"), "x").unwrap();
    std::fs::write(folders[1].join("src/lib.rs"), "x").unwrap();
    std::fs::remove_file(folders[2].join("src/lib.rs")).unwrap();
    std::fs::remove_dir_all(&folders[3]).unwrap();
    let list = folders[4].join(".cargo-checksum.json");
    let text = std::fs::read_to_string(&list).unwrap();
    let start = text.find("\"package\":\"").expect("package checksum") + 11;
    std::fs::write(&list, format!("{}0000\"}}", &text[..start])).unwrap();

    let mut problems = vendor_problems(&temp.0).expect("check the changed copy");
    problems.sort();
    let mut expected = [
        "vendor/notes.txt: not in Cargo.lock".to_owned(),
        format!("vendor/{}/src/extra.rs: not part of the package", name(0)),
        format!("vendor/{}/src/lib.rs: changed", name(1)),
        format!("vendor/{}/src/lib.rs: missing", name(2)),
        format!("vendor/{}: missing", name(3)),
        format!("vendor/{}: checksum differs from Cargo.lock", name(4)),
    ];
    expected.sort();
    assert_eq!(problems, expected);
}

#[test]
fn E01_C8_the_real_workspace_passes_all_four_checks() {
    let problems = check_workspace(&workspace_root(), true).expect("check the workspace");
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Ports crates of the groups that have a port so far. The ports of the other groups come with
/// their first trait (key protector in E03-T08, projects in E04-T06, tool pipeline in E02-T05).
const PORTS: &[&str] = &[
    "ports-trust",
    "ports-data",
    "ports-model",
    "ports-orchestrator",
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
        command.args([
            "build",
            "--release",
            "--locked",
            "--offline",
            "--quiet",
            "--workspace",
        ]);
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
