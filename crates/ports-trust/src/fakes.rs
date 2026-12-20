//! Test doubles for the ports of the trust core.

use std::ops::Range;
use std::sync::Mutex;

use crate::{
    ApprovalAnswer, ApprovalChannel, ApprovalRequest, AuditEntry, AuditError, AuditLog, Decision,
    PolicyEngine, PolicyRequest, SecretMatcher,
};

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // A test that panicked while holding the lock must not hide the real failure.
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Finds fixed secrets, or returns fixed ranges.
pub struct FakeSecretMatcher {
    secrets: Vec<String>,
    ranges: Option<Vec<Range<usize>>>,
}

impl FakeSecretMatcher {
    /// Finds every occurrence of each of `secrets`.
    pub fn new(secrets: &[&str]) -> Self {
        Self {
            secrets: secrets.iter().map(|secret| (*secret).to_owned()).collect(),
            ranges: None,
        }
    }

    /// Always answers the one range `start..end`, however wrong, to test how the caller copes.
    pub fn with_range(start: usize, end: usize) -> Self {
        Self {
            secrets: Vec::new(),
            ranges: Some(vec![Range { start, end }]),
        }
    }
}

impl SecretMatcher for FakeSecretMatcher {
    fn find(&self, text: &str) -> Vec<Range<usize>> {
        if let Some(ranges) = &self.ranges {
            return ranges.clone();
        }
        self.secrets
            .iter()
            .filter(|secret| !secret.is_empty())
            .flat_map(|secret| {
                text.match_indices(secret.as_str())
                    .map(|(start, found)| start..start + found.len())
            })
            .collect()
    }
}

/// Keeps the entries in memory, or refuses them.
pub struct FakeAuditLog {
    entries: Mutex<Vec<AuditEntry>>,
    writable: bool,
}

impl FakeAuditLog {
    /// A log that accepts every entry.
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
            writable: true,
        }
    }

    /// A log that cannot be written.
    pub fn unwritable() -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
            writable: false,
        }
    }

    /// The entries written so far, in order.
    pub fn entries(&self) -> Vec<AuditEntry> {
        locked(&self.entries).clone()
    }
}

impl Default for FakeAuditLog {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditLog for FakeAuditLog {
    fn record(&self, entry: &AuditEntry) -> Result<(), AuditError> {
        if !self.writable {
            return Err(AuditError::Unwritable);
        }
        locked(&self.entries).push(entry.clone());
        Ok(())
    }
}

/// Gives every request the same decision and remembers the requests.
pub struct FakePolicyEngine {
    decision: Decision,
    requests: Mutex<Vec<PolicyRequest>>,
}

impl FakePolicyEngine {
    /// An engine that always decides `decision`.
    pub fn always(decision: Decision) -> Self {
        Self {
            decision,
            requests: Mutex::new(Vec::new()),
        }
    }

    /// The requests decided so far, in order.
    pub fn requests(&self) -> Vec<PolicyRequest> {
        locked(&self.requests).clone()
    }
}

impl PolicyEngine for FakePolicyEngine {
    fn decide(&self, request: &PolicyRequest) -> Decision {
        locked(&self.requests).push(request.clone());
        self.decision
    }
}

/// Gives every request the same answer and remembers the requests.
pub struct FakeApprovalChannel {
    answer: ApprovalAnswer,
    requests: Mutex<Vec<ApprovalRequest>>,
}

impl FakeApprovalChannel {
    /// A channel whose user always answers `answer`.
    pub fn answering(answer: ApprovalAnswer) -> Self {
        Self {
            answer,
            requests: Mutex::new(Vec::new()),
        }
    }

    /// The requests shown so far, in order.
    pub fn requests(&self) -> Vec<ApprovalRequest> {
        locked(&self.requests).clone()
    }
}

impl ApprovalChannel for FakeApprovalChannel {
    fn ask(&self, request: &ApprovalRequest) -> ApprovalAnswer {
        locked(&self.requests).push(request.clone());
        self.answer
    }
}
