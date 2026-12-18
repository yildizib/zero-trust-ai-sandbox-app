//! Throwaway prototype for plan sub-task P0-01.1.
//!
//! Two ideas from the architecture, in the smallest form that teaches something:
//! - [`vault`]: secrets can be *used* (sign, verify, redact) but never read back.
//! - [`policy`]: a pure decision function that fails closed.
//!
//! This code is not part of the product and is removed or archived in the epic
//! acceptance sub-task (P0-01.7).

#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod policy;
pub mod vault;
