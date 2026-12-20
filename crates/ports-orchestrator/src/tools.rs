//! Running a tool call through the whole pipeline.

use serde_json::Value;
use types::SessionId;

/// A tool call as the model asked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub session: SessionId,
    /// Name of the command, such as `files.read`.
    pub name: String,
    pub arguments: Value,
}

/// Why a tool call gave no result. The codes are fixed (design 2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ToolError {
    #[error("denied")]
    Denied,
    #[error("needs_approval")]
    NeedsApproval,
    #[error("invalid_args")]
    InvalidArgs,
    #[error("timeout")]
    Timeout,
    #[error("plugin_crash")]
    PluginCrash,
}

impl ToolError {
    /// The code the model sees.
    pub fn code(self) -> &'static str {
        match self {
            Self::Denied => "denied",
            Self::NeedsApproval => "needs_approval",
            Self::InvalidArgs => "invalid_args",
            Self::Timeout => "timeout",
            Self::PluginCrash => "plugin_crash",
        }
    }
}

/// The tool call pipeline as the session sees it.
pub trait ToolExecutor: Send + Sync {
    /// Runs `call` and returns its result, or the reason it did not run.
    fn execute(&self, call: &ToolCall) -> Result<Value, ToolError>;
}
