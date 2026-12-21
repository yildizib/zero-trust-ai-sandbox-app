//! Interfaces of the trust core: policy, approval, audit log and secret matching. Depends only on types.
//!
//! The ports are provisional until the interfaces are frozen after the thin slice (E02-T07).

#[cfg(all(feature = "fakes", not(debug_assertions)))]
compile_error!("the `fakes` feature is for tests only: a release build must not contain fakes");

mod approval;
mod audit;
mod policy;
mod secrets;

#[cfg(feature = "fakes")]
pub mod contract;
#[cfg(feature = "fakes")]
pub mod fakes;

pub use approval::{ApprovalAnswer, ApprovalChannel, ApprovalRequest};
pub use audit::{AuditEntry, AuditError, AuditLog, AuditPhase};
pub use policy::{Decision, PolicyEngine, PolicyRequest};
pub use secrets::SecretMatcher;
