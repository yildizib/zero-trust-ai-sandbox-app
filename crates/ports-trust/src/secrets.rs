//! Finding secrets in text.

use std::ops::Range;

/// Finds the secrets the vault knows in a text, without telling anyone what they are.
pub trait SecretMatcher: Send + Sync {
    /// Byte ranges of the secrets in `text`. A range starts and ends at a character border.
    /// Ranges may overlap and come in any order.
    fn find(&self, text: &str) -> Vec<Range<usize>>;
}
