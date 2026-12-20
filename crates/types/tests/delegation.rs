//! Acceptance tests of narrowing a session's rights: a child never gets more than its parent.
#![allow(non_snake_case)] // criterion IDs in test names

use types::{Budget, Permission, PermissionSet};

fn set(names: &[&str]) -> PermissionSet {
    names.iter().map(|name| Permission::new(name)).collect()
}

/// Every subset of `all`, as permission sets.
fn all_subsets(all: &[&str]) -> Vec<PermissionSet> {
    (0..1u32 << all.len())
        .map(|mask| {
            let picked: Vec<&str> = all
                .iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, name)| *name)
                .collect();
            set(&picked)
        })
        .collect()
}

#[test]
fn E01_C12_derived_set_keeps_what_the_parent_has_and_was_asked_for() {
    let parent = set(&["files.read", "files.write", "git.commit"]);
    let wanted = set(&["files.read", "git.commit"]);

    assert_eq!(parent.narrow(&wanted), wanted);
}

#[test]
fn E01_C12_derived_set_drops_what_the_parent_lacks() {
    let parent = set(&["files.read"]);
    let wanted = set(&["files.read", "network.send_mail"]);

    let derived = parent.narrow(&wanted);

    assert_eq!(derived, set(&["files.read"]));
    assert!(!derived.contains(&Permission::new("network.send_mail")));
}

#[test]
fn E01_C12_no_request_gives_a_permission_the_parent_lacks() {
    let names = ["a", "b", "c", "d"];
    let sets = all_subsets(&names);

    for parent in &sets {
        for wanted in &sets {
            let derived = parent.narrow(wanted);
            assert!(
                derived.is_subset_of(parent),
                "{derived:?} is not within {parent:?}"
            );
            assert!(
                derived.is_subset_of(wanted),
                "{derived:?} is more than was asked"
            );
        }
    }
}

#[test]
fn E01_C12_a_grandchild_is_within_the_grandparent() {
    let grandparent = set(&["a", "b", "c"]);
    let child = grandparent.narrow(&set(&["b", "c", "x"]));
    let grandchild = child.narrow(&set(&["a", "c", "y"]));

    assert!(grandchild.is_subset_of(&child));
    assert!(grandchild.is_subset_of(&grandparent));
}

#[test]
fn E01_C12_empty_parent_gives_an_empty_set() {
    assert!(PermissionSet::default().narrow(&set(&["a"])).is_empty());
}

#[test]
fn E01_C13_a_split_gives_the_child_what_it_asked_for_when_there_is_enough() {
    let mut parent = Budget {
        tokens: 1_000,
        cost_micros: 500_000,
    };

    let child = parent.take(Budget {
        tokens: 300,
        cost_micros: 100_000,
    });

    assert_eq!(
        child,
        Budget {
            tokens: 300,
            cost_micros: 100_000
        }
    );
    assert_eq!(
        parent,
        Budget {
            tokens: 700,
            cost_micros: 400_000
        }
    );
}

#[test]
fn E01_C13_a_split_gives_at_most_what_is_left() {
    let mut parent = Budget {
        tokens: 100,
        cost_micros: 50,
    };

    let child = parent.take(Budget {
        tokens: 1_000_000,
        cost_micros: 1_000_000,
    });

    assert_eq!(
        child,
        Budget {
            tokens: 100,
            cost_micros: 50
        }
    );
    assert_eq!(
        parent,
        Budget {
            tokens: 0,
            cost_micros: 0
        }
    );
}

#[test]
fn E01_C13_parts_never_add_up_to_more_than_the_parent_and_nothing_is_lost() {
    let original = Budget {
        tokens: 1_000,
        cost_micros: 777,
    };
    let requests = [0u64, 1, 10, 333, 500, 1_000, u64::MAX];

    for first in requests {
        for second in requests {
            for third in requests {
                let mut parent = original;
                let parts = [first, second, third].map(|wanted| {
                    parent.take(Budget {
                        tokens: wanted,
                        cost_micros: wanted,
                    })
                });

                let tokens: u128 = parts.iter().map(|part| u128::from(part.tokens)).sum();
                let cost: u128 = parts.iter().map(|part| u128::from(part.cost_micros)).sum();

                assert!(tokens <= u128::from(original.tokens));
                assert!(cost <= u128::from(original.cost_micros));
                assert_eq!(
                    tokens + u128::from(parent.tokens),
                    u128::from(original.tokens)
                );
                assert_eq!(
                    cost + u128::from(parent.cost_micros),
                    u128::from(original.cost_micros)
                );
            }
        }
    }
}

#[test]
fn E01_C13_a_child_can_split_its_own_share_again() {
    let mut parent = Budget {
        tokens: 1_000,
        cost_micros: 1_000,
    };
    let mut child = parent.take(Budget {
        tokens: 400,
        cost_micros: 400,
    });

    let grandchild = child.take(Budget {
        tokens: 900,
        cost_micros: 900,
    });

    assert_eq!(
        grandchild,
        Budget {
            tokens: 400,
            cost_micros: 400
        }
    );
    assert_eq!(
        child,
        Budget {
            tokens: 0,
            cost_micros: 0
        }
    );
    assert_eq!(
        parent,
        Budget {
            tokens: 600,
            cost_micros: 600
        }
    );
}
