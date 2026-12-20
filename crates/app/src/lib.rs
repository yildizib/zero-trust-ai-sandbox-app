//! Wires the modules together and starts the core. Contains no business logic.

/// The version of the core, as the window shows it.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
