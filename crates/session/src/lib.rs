//! The session actor and its state machine.
//!
//! Every session runs on its own thread and moves only through the states of `State`. Each
//! change of state and each step of the conversation is written to the event log first; if the
//! log cannot be written the session stops before it does anything else.

mod actor;
pub mod events;
mod state;

pub use actor::{SessionConfig, SessionError, SessionHandle};
pub use state::{PauseReason, State};
