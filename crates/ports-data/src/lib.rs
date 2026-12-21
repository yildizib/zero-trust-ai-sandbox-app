//! Interfaces of the data modules: the event log. Depends only on types.
//!
//! The ports are provisional until the interfaces are frozen after the thin slice (E02-T07).

#[cfg(all(feature = "fakes", not(debug_assertions)))]
compile_error!("the `fakes` feature is for tests only: a release build must not contain fakes");

mod eventlog;

#[cfg(feature = "fakes")]
pub mod contract;
#[cfg(feature = "fakes")]
pub mod fakes;

pub use eventlog::{EventLog, EventLogError, NewEvent};
