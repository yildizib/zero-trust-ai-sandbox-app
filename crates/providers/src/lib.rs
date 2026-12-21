//! Adapters for the model providers.
//!
//! An adapter turns the format of the core into the format of one vendor and back. It reaches
//! the vendor only through the `Network` port, so the proxy decides where it may connect.

pub mod openai;
