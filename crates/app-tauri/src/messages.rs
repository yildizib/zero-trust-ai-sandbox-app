//! The data the window and the shell exchange. The TypeScript types of the interface are generated from these
//! types (`ui/src/generated/`) and are never written by hand; a test fails when they differ.

use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// The answer of `app_version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VersionInfo {
    /// Version of the core, for example `0.0.0`.
    pub version: String,
}

/// One event of the session, as the window gets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
pub struct EventView {
    /// Number of the event in its session; starts at 1 and has no gaps.
    #[ts(type = "number")]
    pub sequence: u64,
    /// Type of the event, such as `conversation.user_message`.
    pub type_name: String,
    /// What the event holds; its shape depends on the type.
    #[ts(type = "unknown")]
    pub content: Value,
}

/// The folder (relative to the crate) that holds the generated TypeScript types.
pub const GENERATED_DIR: &str = "../../ui/src/generated";

/// Writes the TypeScript types of every message into `folder`.
pub fn export_types(folder: &std::path::Path) -> Result<(), ts_rs::ExportError> {
    let config = ts_rs::Config::new().with_out_dir(folder);
    VersionInfo::export_all(&config)?;
    EventView::export_all(&config)
}
