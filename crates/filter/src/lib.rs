//! Scans content on its way in and out and masks sensitive values. Content does not pass when it fails.
//!
//! So far the filter only masks what a `SecretMatcher` finds; the detectors come with E05.

use std::ops::Range;

use ports_trust::SecretMatcher;

/// What replaces a secret.
pub const MASK: &str = "[secret]";

/// Replaces every secret the matcher finds with [`MASK`]. If the matcher answers a range that
/// is not a valid cut of the text, nothing can be trusted and the whole text is masked.
pub fn mask(text: &str, matcher: &dyn SecretMatcher) -> String {
    let mut ranges = matcher.find(text);
    if ranges.iter().any(|range| !is_valid(text, range)) {
        return MASK.to_owned();
    }
    ranges.retain(|range| !range.is_empty());
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    let mut masked = String::with_capacity(text.len());
    let mut done = 0;
    for range in merged {
        masked.push_str(&text[done..range.start]);
        masked.push_str(MASK);
        done = range.end;
    }
    masked.push_str(&text[done..]);
    masked
}

fn is_valid(text: &str, range: &Range<usize>) -> bool {
    range.start <= range.end && text.get(range.clone()).is_some()
}
