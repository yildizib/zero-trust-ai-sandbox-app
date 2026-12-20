//! Helpers of the acceptance tests.
#![allow(dead_code)] // each test file uses a part

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use workspace_checks::workspace_root;

/// Folder that is removed when the test ends, also when it fails.
pub struct TempFolder(pub PathBuf);

impl TempFolder {
    pub fn new(name: &str) -> Self {
        Self::in_folder(&std::env::temp_dir(), name)
    }

    /// A folder in `target/` of the workspace. A container runtime on a Mac shares the home folder
    /// with its virtual machine, but not the system's temporary folder.
    pub fn in_target(name: &str) -> Self {
        Self::in_folder(&workspace_root().join("target/test-folders"), name)
    }

    fn in_folder(parent: &Path, name: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!("{name}-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create the temporary folder");
        Self(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn run(command: &mut Command) {
    let output = command.output().expect("start the command");
    assert!(
        output.status.success(),
        "{command:?} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Writes the staged files, and nothing else from the working folder, to `target`.
pub fn export_staged_files(target: &Path) {
    let prefix = format!("--prefix={}/", target.display());
    run(Command::new("git")
        .args(["checkout-index", "--all", &prefix])
        .current_dir(workspace_root()));
}
