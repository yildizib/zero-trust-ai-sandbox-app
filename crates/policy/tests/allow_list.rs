//! Acceptance tests of the allow list (E02-T06, used by the thin slice).
#![allow(non_snake_case)] // criterion IDs in test names

use policy::AllowList;
use ports_trust::{Decision, PolicyEngine, PolicyRequest};
use types::SessionId;

fn request(action: &str) -> PolicyRequest {
    PolicyRequest {
        session: SessionId(1),
        action: action.to_owned(),
        target: None,
    }
}

#[test]
fn E02_C15_an_action_on_the_list_is_allowed() {
    let policy = AllowList::new(&["test.fixed"]);
    assert_eq!(policy.decide(&request("test.fixed")), Decision::Allow);
}

#[test]
fn E02_C15_an_action_that_is_not_on_the_list_is_denied() {
    let policy = AllowList::new(&["test.fixed"]);
    for action in ["files.write", "test.fixed2", "", "TEST.FIXED"] {
        assert_eq!(policy.decide(&request(action)), Decision::Deny, "{action}");
    }
}

#[test]
fn E02_C15_an_empty_list_denies_everything_and_the_same_request_gets_the_same_decision() {
    let policy = AllowList::default();
    let asked = request("test.fixed");
    assert_eq!(policy.decide(&asked), Decision::Deny);
    assert_eq!(policy.decide(&asked), Decision::Deny);
}
