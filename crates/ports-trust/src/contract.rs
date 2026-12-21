//! Contract of the policy engine: what every implementation, the fake and the real one, must do.
//!
//! The suites take a function that builds the implementation, so the same checks run on both
//! sides (E02-C23). A failed check panics: this is test support, not product code.
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use types::SessionId;

use crate::{Decision, PolicyEngine, PolicyRequest};

fn request(action: &str) -> PolicyRequest {
    PolicyRequest {
        session: SessionId(1),
        action: action.to_owned(),
        target: None,
    }
}

/// An engine built to give "decision" for "action" gives it, every time, whoever asks and
/// whatever came before: the same request always gets the same decision.
pub fn decides(
    make: impl Fn(&str, Decision) -> Box<dyn PolicyEngine>,
    action: &str,
    decision: Decision,
) {
    let engine = make(action, decision);
    let asked = request(action);
    assert_eq!(engine.decide(&asked), decision);
    assert_eq!(engine.decide(&asked), decision);
    let other_session = PolicyRequest {
        session: SessionId(2),
        ..asked.clone()
    };
    assert_eq!(engine.decide(&other_session), decision);
    let with_target = PolicyRequest {
        target: Some("somewhere".to_owned()),
        ..asked
    };
    assert_eq!(engine.decide(&with_target), decision);
}
