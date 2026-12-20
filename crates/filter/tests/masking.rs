//! Acceptance test of running a module against fakes only: the filter has no vault, only the
//! `SecretMatcher` port, and here the matcher is a fake.
#![allow(non_snake_case)] // criterion IDs in test names

use filter::{MASK, mask};
use ports_trust::fakes::FakeSecretMatcher;

#[test]
fn E01_C15_filter_masks_what_the_fake_matcher_finds() {
    let matcher = FakeSecretMatcher::new(&["hunter2", "sk-live-1"]);

    assert_eq!(
        mask("password hunter2 and key sk-live-1.", &matcher),
        format!("password {MASK} and key {MASK}.")
    );
}

#[test]
fn E01_C15_filter_leaves_text_without_a_hit_unchanged() {
    let matcher = FakeSecretMatcher::new(&["hunter2"]);

    assert_eq!(mask("nothing to see", &matcher), "nothing to see");
}

#[test]
fn E01_C15_overlapping_hits_become_one_mask() {
    let matcher = FakeSecretMatcher::new(&["abcd", "cdef"]);

    assert_eq!(mask("xabcdefx", &matcher), format!("x{MASK}x"));
}

#[test]
fn E01_C15_filter_masks_everything_when_the_matcher_answers_nonsense() {
    let matcher = FakeSecretMatcher::with_range(3, 99);

    assert_eq!(mask("short", &matcher), MASK);
}

#[test]
fn E01_C15_a_range_inside_a_character_masks_everything() {
    // "é" takes two bytes; a range that ends in the middle of it is not a valid cut.
    let matcher = FakeSecretMatcher::with_range(0, 1);

    assert_eq!(mask("é secret", &matcher), MASK);
}
