//! The policy decision about an action.

use types::SessionId;

/// What may happen with an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// The user decides.
    Ask,
    Deny,
}

/// An action to decide about, with the facts the decision needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRequest {
    pub session: SessionId,
    /// Name of the action, such as `files.write`.
    pub action: String,
    /// What the action works on, such as a path or a host.
    pub target: Option<String>,
}

/// Decides without side effects: the same request always gets the same decision.
pub trait PolicyEngine: Send + Sync {
    /// The decision for `request`.
    fn decide(&self, request: &PolicyRequest) -> Decision;
}
