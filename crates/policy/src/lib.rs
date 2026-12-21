//! Rule evaluation as a pure function: stores nothing and calls no other module.
//!
//! The thin slice has one kind of rule: a list of actions that are allowed. Everything else is
//! denied, so a call without a matching allow rule never runs.

use ports_trust::{Decision, PolicyEngine, PolicyRequest};

/// Allows the actions on its list and denies all others.
#[derive(Debug, Clone, Default)]
pub struct AllowList {
    allowed: Vec<String>,
}

impl AllowList {
    /// A list that allows exactly `actions`.
    pub fn new(actions: &[&str]) -> Self {
        Self {
            allowed: actions.iter().map(|action| (*action).to_owned()).collect(),
        }
    }
}

impl PolicyEngine for AllowList {
    fn decide(&self, request: &PolicyRequest) -> Decision {
        if self.allowed.contains(&request.action) {
            Decision::Allow
        } else {
            Decision::Deny
        }
    }
}
