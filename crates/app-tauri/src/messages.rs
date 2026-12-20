//! The data the window and the shell exchange. The TypeScript types of the interface are generated from these
//! types (`ui/src/generated/`) and are never written by hand; a test fails when they differ.

use serde::Serialize;
use ts_rs::TS;

/// The answer of `app_version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VersionInfo {
    /// Version of the core, for example `0.0.0`.
    pub version: String,
}

/// The folder (relative to the crate) that holds the generated TypeScript types.
pub const GENERATED_DIR: &str = "../../ui/src/generated";

/// Writes the TypeScript types of every message into `folder`.
pub fn export_types(folder: &std::path::Path) -> Result<(), ts_rs::ExportError> {
    let config = ts_rs::Config::new().with_out_dir(folder);
    VersionInfo::export_all(&config)
}
