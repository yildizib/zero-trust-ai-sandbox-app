//! Acceptance tests of the quality checks: what `quick.sh` refuses, what the test run writes
//! for the evidence, and what the dependency scan finds.
#![allow(non_snake_case)] // criterion IDs in test names

mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use common::{TempFolder, export_staged_files, run};
use workspace_checks::workspace_root;

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// A copy of the staged files that is a git repository of its own, so that the secret scan has
/// staged content to look at.
fn checkout(temp: &TempFolder) -> std::path::PathBuf {
    let folder = temp.0.join("checkout");
    export_staged_files(&folder);
    run(Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&folder));
    // The packages of the interface are not part of the staged files; the copy uses the installed ones.
    let installed = workspace_root().join("ui/node_modules");
    if installed.exists() {
        std::os::unix::fs::symlink(installed, folder.join("ui/node_modules")).unwrap();
    }
    folder
}

/// `quick.sh` of the copy with the project's own commands, except that the tests of the whole
/// workspace are replaced by those of one crate: they include this test, which would start itself.
fn quick(folder: &Path) -> Output {
    let conf = folder.join(".devflow/qa.conf");
    let mut lines: Vec<String> = fs::read_to_string(&conf)
        .expect("read qa.conf")
        .lines()
        .map(str::to_owned)
        .collect();
    let line = lines
        .iter_mut()
        .find(|line| line.starts_with("QUICK_TEST_CMD="))
        .expect("QUICK_TEST_CMD in qa.conf");
    *line = "QUICK_TEST_CMD=\"cargo nextest run -p types --locked\"".to_owned();
    fs::write(&conf, lines.join("\n")).expect("write qa.conf");
    run(Command::new("git").args(["add", "-A"]).current_dir(folder));
    Command::new("bash")
        .arg(".devflow/scripts/quick.sh")
        .current_dir(folder)
        .output()
        .expect("start quick.sh")
}

/// Runs `quick.sh` with `change` applied to `crates/types/src/lib.rs`, then puts the file back.
fn quick_with_change(folder: &Path, change: &str) -> Output {
    let lib = folder.join("crates/types/src/lib.rs");
    let original = fs::read_to_string(&lib).unwrap();
    fs::write(&lib, format!("{original}\n{change}\n")).unwrap();
    let output = quick(folder);
    fs::write(&lib, original).unwrap();
    output
}

/// 36 mixed letters and digits behind the prefix of a GitHub token, made at run time so that
/// this file holds nothing a secret scan would report.
fn fake_token() -> String {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let body: String = (0..36)
        .map(|index| char::from(ALPHABET[(index * 7 + 3) % ALPHABET.len()]))
        .collect();
    format!("ghp_{body}")
}

#[test]
fn E01_C17_quick_layer_fails_for_each_planted_defect_and_passes_without() {
    let temp = TempFolder::new("workspace-checks-quick");
    let folder = checkout(&temp);

    let clean = quick(&folder);
    assert!(
        clean.status.success(),
        "the untouched copy must be green:\n{}",
        text(&clean)
    );

    let formatting = quick_with_change(&folder, "pub fn   spaced( ) {   }");
    assert!(!formatting.status.success(), "a formatting error passed");
    assert!(
        text(&formatting).contains("RED: format"),
        "{}",
        text(&formatting)
    );

    let lint = quick_with_change(
        &folder,
        "pub fn empty(v: &[u8]) -> bool {\n    v.len() == 0\n}",
    );
    assert!(!lint.status.success(), "a lint error passed");
    assert!(text(&lint).contains("RED: static-check"), "{}", text(&lint));

    let test = quick_with_change(
        &folder,
        "#[cfg(test)]\nmod planted {\n    #[test]\n    fn fails() {\n        \
         assert_eq!(std::env::args().count(), usize::MAX);\n    }\n}",
    );
    assert!(!test.status.success(), "a failing unit test passed");
    assert!(
        text(&test).contains("RED: targeted-tests"),
        "{}",
        text(&test)
    );

    let secret_file = folder.join("crates/types/notes.txt");
    fs::write(&secret_file, format!("token = \"{}\"\n", fake_token())).unwrap();
    let secret = quick(&folder);
    fs::remove_file(&secret_file).unwrap();
    assert!(!secret.status.success(), "a planted secret passed");
    assert!(
        text(&secret).contains("RED: static-check"),
        "{}",
        text(&secret)
    );

    let again = quick(&folder);
    assert!(
        again.status.success(),
        "green again after the defects are gone:\n{}",
        text(&again)
    );
}

#[test]
fn E01_C18_test_run_writes_junit_xml_with_the_criterion_ids_of_rust_tests() {
    let temp = TempFolder::new("workspace-checks-junit");
    let folder = checkout(&temp);
    run(Command::new(env!("CARGO"))
        .args(["nextest", "run", "-p", "types", "--locked"])
        .current_dir(&folder));

    let conf = fs::read_to_string(folder.join(".devflow/qa.conf")).unwrap();
    assert!(
        conf.lines()
            .any(|line| line.starts_with("JUNIT_GLOB=\"target/*/*/junit.xml\"")),
        "qa.conf does not point to the file nextest writes"
    );
    let junit = fs::read_to_string(folder.join("target/nextest/default/junit.xml")).unwrap();
    assert!(
        junit.contains(
            "<testcase name=\"E01_C9_envelope_keeps_every_field_through_write_and_read\""
        ),
        "{junit}"
    );
    assert!(junit.contains("E01_C13_"), "{junit}");
}

#[test]
fn E01_C32_interface_test_run_writes_junit_xml_with_the_criterion_ids_of_typescript_tests() {
    let ui = workspace_root().join("ui");
    let junit = workspace_root().join("target/vitest/ui/junit.xml");
    let _ = fs::remove_file(&junit);
    run(Command::new("pnpm").args(["test"]).current_dir(&ui));

    let xml = fs::read_to_string(&junit).expect("vitest wrote no JUnit XML");
    assert!(
        xml.contains("E01-C28 every text key exists in both files"),
        "{xml}"
    );
    // The same glob finds the files of cargo nextest and of vitest, and the criterion ID is read as the tests of Rust are.
    let conf = fs::read_to_string(workspace_root().join(".devflow/qa.conf")).unwrap();
    assert!(
        conf.lines()
            .any(|line| line.starts_with("JUNIT_GLOB=\"target/*/*/junit.xml\"")),
        "qa.conf does not point to the files of both runners"
    );
}

/// A lock file with a version of `smallvec` that has a known vulnerability (RUSTSEC-2018-0018).
const VULNERABLE_LOCK: &str = r#"version = 4

[[package]]
name = "smallvec"
version = "0.6.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "example"
version = "0.0.0"
dependencies = ["smallvec"]
"#;

const CLEAN_LOCK: &str = r#"version = 4

[[package]]
name = "example"
version = "0.0.0"
"#;

fn audit(lock: &str) -> Output {
    let temp = TempFolder::new("workspace-checks-audit");
    let file = temp.0.join("Cargo.lock");
    fs::write(&file, lock).unwrap();
    Command::new(env!("CARGO"))
        .args(["audit", "--deny", "warnings", "--file"])
        .arg(&file)
        .output()
        .expect("start cargo audit")
}

#[test]
fn E01_C19_dependency_scan_fails_for_a_version_with_a_known_vulnerability() {
    let output = audit(VULNERABLE_LOCK);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("RUSTSEC-2018-0018"),
        "failed for another reason:\n{}",
        text(&output)
    );
}

#[test]
fn E01_C19_dependency_scan_passes_when_nothing_is_vulnerable() {
    let output = audit(CLEAN_LOCK);
    assert!(output.status.success(), "{}", text(&output));
}
