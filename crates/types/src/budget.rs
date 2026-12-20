//! A budget that is split by taking a share out of it.

use serde::{Deserialize, Serialize};

/// What a session may still spend.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    /// Tokens sent to and received from models.
    pub tokens: u64,
    /// Cost in millionths of a US dollar, so that no fraction is lost.
    pub cost_micros: u64,
}

impl Budget {
    /// Takes up to `wanted` out of this budget and returns it as the budget of a child. The
    /// share is removed from here, so the shares and the rest always add up to the original.
    pub fn take(&mut self, wanted: Budget) -> Budget {
        let share = Budget {
            tokens: self.tokens.min(wanted.tokens),
            cost_micros: self.cost_micros.min(wanted.cost_micros),
        };
        self.tokens -= share.tokens;
        self.cost_micros -= share.cost_micros;
        share
    }
}
