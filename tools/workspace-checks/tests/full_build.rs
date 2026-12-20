//! Acceptance tests of the full builds: `scripts/full-build.sh` fails when a platform does not
//! build or its core tests fail. Each test plants a defect that only one platform sees, in a
//! copy of the staged files, and runs the script there.
//!
//! They describe the build on the developer's Mac (a container for Linux, a type check for
//! Windows) and need its tools, so they are compiled on macOS only: a pull request runs on a
//! Linux runner, where the planted macOS defect would not exist.
#![cfg(target_os = "macos")]
#![allow(non_snake_case)] // criterion IDs in test names

mod common;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use common::{TempFolder, export_staged_files};
use workspace_checks::workspace_root;

/// A copy of the staged files with its own build cache for the Linux container: two builds of
/// different sources in one cache would spoil each other.
struct Copy {
    temp: TempFolder,
    folder: PathBuf,
    volume: String,
}

impl Copy {
    fn new() -> Self {
        let temp = TempFolder::in_target("full-build");
        let folder = temp.0.join("checkout");
        export_staged_files(&folder);
        // The packages of the interface are not part of the staged files; the copy uses the installed ones.
        let installed = workspace_root().join("ui/node_modules");
        if installed.exists() {
            std::os::unix::fs::symlink(installed, folder.join("ui/node_modules")).unwrap();
        }
        let volume = format!("zt-test-{}", temp.0.file_name().unwrap().to_string_lossy());
        Self {
            temp,
            folder,
            volume,
        }
    }

    /// Appends `code` to the types crate of the copy.
    fn plant(&self, code: &str) {
        let lib = self.folder.join("crates/types/src/lib.rs");
        let original = fs::read_to_string(&lib).unwrap();
        fs::write(lib, format!("{original}\n{code}\n")).unwrap();
    }

    fn full_build(&self, arguments: &[&str]) -> Output {
        Command::new("bash")
            .arg("scripts/full-build.sh")
            .args(arguments)
            .current_dir(&self.folder)
            .env("CARGO_TARGET_DIR", self.temp.0.join("target"))
            .env("FULL_BUILD_VOLUME", &self.volume)
            .output()
            .expect("start full-build.sh")
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["volume", "rm", "--force", &self.volume])
            .output();
    }
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The platform defect must make exactly its own step fail, and the same step must pass without it.
fn assert_fails_only_because_of(platform: &str, step: &str, planted: &str, mode: &str) {
    let copy = Copy::new();

    let clean = copy.full_build(&[mode, platform]);
    assert!(
        clean.status.success(),
        "{step} must pass without the defect:\n{}",
        text(&clean)
    );

    copy.plant(planted);
    let broken = copy.full_build(&[mode, platform]);
    assert_eq!(broken.status.code(), Some(1), "{}", text(&broken));
    assert!(
        text(&broken).contains(&format!("FAIL {step}")),
        "{}",
        text(&broken)
    );
}

#[test]
fn E01_C24_full_build_fails_when_the_macos_build_fails() {
    assert_fails_only_because_of(
        "macos",
        "macos-build",
        "#[cfg(target_os = \"macos\")]\ncompile_error!(\"planted\");",
        "build",
    );
}

#[test]
fn E01_C24_full_build_fails_when_the_linux_build_fails() {
    assert_fails_only_because_of(
        "linux",
        "linux-build",
        "#[cfg(target_os = \"linux\")]\ncompile_error!(\"planted\");",
        "build",
    );
}

#[test]
fn E01_C24_full_build_fails_when_the_windows_build_fails() {
    assert_fails_only_because_of(
        "windows",
        "windows-build",
        "#[cfg(windows)]\ncompile_error!(\"planted\");",
        "build",
    );
}

#[test]
fn E01_C24_a_defect_of_one_platform_does_not_fail_the_other_builds() {
    let copy = Copy::new();
    copy.plant("#[cfg(windows)]\ncompile_error!(\"planted\");");

    let output = copy.full_build(&["build", "macos", "windows"]);

    let text = text(&output);
    assert!(text.contains("PASS macos-build"), "{text}");
    assert!(text.contains("FAIL windows-build"), "{text}");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn E01_C30_full_build_fails_when_a_core_test_fails_on_macos() {
    assert_fails_only_because_of(
        "macos",
        "macos-tests",
        "#[cfg(all(test, target_os = \"macos\"))]\nmod planted {\n    #[test]\n    fn fails() {\n        \
         assert_eq!(std::env::args().count(), usize::MAX);\n    }\n}",
        "tests",
    );
}

#[test]
fn E01_C30_full_build_fails_when_a_core_test_fails_on_linux() {
    assert_fails_only_because_of(
        "linux",
        "linux-tests",
        "#[cfg(all(test, target_os = \"linux\"))]\nmod planted {\n    #[test]\n    fn fails() {\n        \
         assert_eq!(std::env::args().count(), usize::MAX);\n    }\n}",
        "tests",
    );
}

#[test]
fn E01_C30_both_platforms_run_the_core_tests_by_default() {
    let copy = Copy::new();

    let output = copy.full_build(&["tests"]);

    let text = text(&output);
    assert!(output.status.success(), "{text}");
    assert!(
        text.contains("PASS macos-tests") && text.contains("PASS linux-tests"),
        "{text}"
    );
    assert!(
        text.contains("E01_C9_"),
        "the core tests of the types crate did not run:\n{text}"
    );
}

#[test]
fn E01_C30_a_wrong_call_is_refused() {
    let copy = Copy::new();

    assert_eq!(copy.full_build(&[]).status.code(), Some(2));
    assert_eq!(
        copy.full_build(&["tests", "windows"]).status.code(),
        Some(2)
    );
}

#[test]
fn E01_C42_full_build_fails_when_the_interface_does_not_build_and_does_not_build_the_shell_without_it()
 {
    let copy = Copy::new();
    let page = copy.folder.join("ui/src/app/App.tsx");
    let original = fs::read_to_string(&page).unwrap();
    fs::write(
        &page,
        format!("{original}\nexport const planted: number = \"text\";\n"),
    )
    .unwrap();

    let output = copy.full_build(&["build", "macos"]);

    let text = text(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("FAIL ui-build"), "{text}");
    assert!(
        !text.contains("macos-build"),
        "the shell was built without the interface:\n{text}"
    );
}

#[test]
fn E01_C42_the_macos_build_holds_the_real_interface_not_the_placeholder() {
    let copy = Copy::new();

    let output = copy.full_build(&["build", "macos"]);

    let text = text(&output);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("PASS ui-build"), "{text}");
    let page = fs::read_to_string(copy.folder.join("ui/dist/index.html")).unwrap();
    assert!(
        page.contains("<script"),
        "the page is the placeholder:\n{page}"
    );
}
