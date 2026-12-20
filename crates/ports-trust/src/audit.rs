//! The audit log: first the intent, then the action, then the result.

use types::SessionId;

/// Which step of an action an entry describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditPhase {
    /// What is about to happen.
    Intent,
    /// What was started.
    Action,
    /// How it ended.
    Result,
}

/// One line of the audit log. The summary never holds a secret or the content of a conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    pub session: Option<SessionId>,
    pub phase: AuditPhase,
    pub summary: String,
}

/// Why an entry was not written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AuditError {
    /// The log cannot be written; the action it belongs to must not run.
    #[error("the audit log cannot be written")]
    Unwritable,
}

/// Writes entries that nobody can change afterwards.
pub trait AuditLog: Send + Sync {
    /// Appends an entry.
    fn record(&self, entry: &AuditEntry) -> Result<(), AuditError>;
}
