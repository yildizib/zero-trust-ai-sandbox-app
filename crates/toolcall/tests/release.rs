//! The test tool stays out of a release build (E02-T05).
#![allow(non_snake_case)] // criterion IDs in test names

use std::path::PathBuf;
use std::process::Command;

fn build(features: Option<&str>, target: &std::path::Path) -> std::process::Output {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut command = Command::new(env!("CARGO"));
    command.args([
        "build",
        "--release",
        "--locked",
        "--quiet",
        "-p",
        "toolcall",
    ]);
    if let Some(features) = features {
        command.args(["--features", features]);
    }
    command
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("start cargo")
}

#[test]
fn E02_C17_a_release_build_with_the_test_tool_fails_and_one_without_passes() {
    let target = std::env::temp_dir().join(format!("toolcall-release-{}", std::process::id()));
    let clean = build(None, &target);
    let with_tool = build(Some("test-tool"), &target);
    // Best effort: a leftover folder in the temp directory is harmless.
    let _ = std::fs::remove_dir_all(&target);

    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(
        !with_tool.status.success(),
        "a release build contains the test tool"
    );
    assert!(
        String::from_utf8_lossy(&with_tool.stderr).contains("test-tool"),
        "the build fails, but not because of the test tool"
    );
}
