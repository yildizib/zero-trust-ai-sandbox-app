//! Shared identifiers and the event envelope. Depends on no other crate of the workspace.
//!
//! The envelope is the only part of an event that every module shares. The event types
//! themselves belong to the module that writes them.

mod budget;
mod envelope;
mod ids;
mod permission;
mod session;

pub use budget::Budget;
pub use envelope::{EventEnvelope, EventPayload, Read, UnreadableReason};
pub use ids::{EventId, ProjectId, SchemaVersion, SequenceNumber, SessionId, Timestamp, TypeName};
pub use permission::{Permission, PermissionSet};
pub use session::{SessionOrigin, SessionRecord};
