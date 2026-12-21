//! Interfaces of the orchestrator: running a tool call. Depends only on types.
//!
//! The ports are provisional until the interfaces are frozen after the thin slice (E02-T07).

#[cfg(all(feature = "fakes", not(debug_assertions)))]
compile_error!("the `fakes` feature is for tests only: a release build must not contain fakes");

mod tools;

#[cfg(feature = "fakes")]
pub mod contract;
#[cfg(feature = "fakes")]
pub mod fakes;

pub use tools::{ToolCall, ToolError, ToolExecutor};
