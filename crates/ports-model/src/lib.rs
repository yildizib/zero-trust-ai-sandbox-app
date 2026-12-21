//! Interfaces of the model pipeline: the client of a model vendor. Depends only on types.
//!
//! The ports are provisional until the interfaces are frozen after the thin slice (E02-T07).

#[cfg(all(feature = "fakes", not(debug_assertions)))]
compile_error!("the `fakes` feature is for tests only: a release build must not contain fakes");

mod client;
mod network;
mod stream;

#[cfg(feature = "fakes")]
pub mod contract;
#[cfg(feature = "fakes")]
pub mod fakes;

pub use client::{Flow, Message, ModelClient, ModelError, ModelReply, ModelRequest, Role};
pub use network::{HttpRequest, HttpResponse, Method, Network, NetworkError};
pub use stream::{StreamError, StreamEvent, ToolCall};
