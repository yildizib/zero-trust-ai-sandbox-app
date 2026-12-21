//! The policy port keeps its contract on both sides (E02-T07, E02-C23).
#![allow(non_snake_case)] // criterion IDs in test names

use policy::AllowList;
use ports_trust::contract::decides;
use ports_trust::fakes::FakePolicyEngine;
use ports_trust::{Decision, PolicyEngine};

fn fake(_action: &str, decision: Decision) -> Box<dyn PolicyEngine> {
    Box::new(FakePolicyEngine::always(decision))
}

/// The allow list can give two of the three decisions: it never asks.
fn real(action: &str, decision: Decision) -> Box<dyn PolicyEngine> {
    match decision {
        Decision::Allow => Box::new(AllowList::new(&[action])),
        Decision::Deny => Box::new(AllowList::default()),
        Decision::Ask => unreachable!("the allow list never asks"),
    }
}

#[test]
fn E02_C23_the_fake_policy_keeps_the_contract() {
    for decision in [Decision::Allow, Decision::Ask, Decision::Deny] {
        decides(fake, "test.fixed", decision);
    }
}

#[test]
fn E02_C23_the_allow_list_keeps_the_contract() {
    for decision in [Decision::Allow, Decision::Deny] {
        decides(real, "test.fixed", decision);
    }
}
