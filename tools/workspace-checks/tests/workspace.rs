//! Acceptance tests of the workspace structure.
#![allow(non_snake_case)] // criterion IDs in test names

use std::path::{Path, PathBuf};
use std::process::Command;

use workspace_checks::{Graph, vendor_problems, workspace_root};

/// Folder that is removed when the test ends, also when it fails.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create the temporary folder");
        Self(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(command: &mut Command) {
    let output = command.output().expect("start the command");
    assert!(
        output.status.success(),
        "{command:?} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Writes the staged files, and nothing else from the working folder, to `target`.
fn export_staged_files(target: &Path) {
    let prefix = format!("--prefix={}/", target.display());
    run(Command::new("git")
        .args(["checkout-index", "--all", &prefix])
        .current_dir(workspace_root()));
}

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
    let graph = Graph::load(&workspace_root()).expect("load the package graph");
    let members = graph.member_names();
    for name in ["vault", "policy", "filter", "proxy"] {
        assert!(members.contains(&name), "{name} is not a crate");
    }
}

#[test]
fn E01_C3_only_the_shell_depends_on_tauri() {
    let graph = Graph::load(&workspace_root()).expect("load the package graph");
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
