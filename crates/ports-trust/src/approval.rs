//! Asking the user to approve an action.

use types::SessionId;

/// What the user is asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalRequest {
    pub session: SessionId,
    /// Name of the action, such as `files.write`.
    pub action: String,
    /// What the action works on, such as a path or a host.
    pub target: Option<String>,
}

/// The user's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalAnswer {
    Approved,
    Rejected,
    /// Decide later (a scheduled job waits in the inbox of pending approvals; reserved by K108).
    Later,
}

/// A way to reach the user: a native window now, a phone later.
pub trait ApprovalChannel: Send + Sync {
    /// Shows the request and waits for the answer.
    fn ask(&self, request: &ApprovalRequest) -> ApprovalAnswer;
}
