//! Checks on the structure of the workspace. Not part of the app.

use std::path::{Path, PathBuf};

mod graph;
mod license;
mod rules;
mod source;
mod vendored;

pub use graph::{DependencyKind, Graph, SHELL_CRATE};
pub use rules::{
    check_workspace, fakes_stay_in_tests, licenses, module_borders, network_use, ports_have_fakes,
    unsafe_use,
};
pub use source::code_only;
pub use vendored::vendor_problems;

/// Root folder of the workspace.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
