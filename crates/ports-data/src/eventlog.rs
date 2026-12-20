//! The event log: append-only, one sequence per session.

use serde_json::Value;
use types::{EventEnvelope, SchemaVersion, SequenceNumber, SessionId, TypeName};

/// An event before the log has numbered and timed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEvent {
    pub session: SessionId,
    pub type_name: TypeName,
    pub schema_version: SchemaVersion,
    pub content: Value,
}

/// Why the log could not be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EventLogError {
    /// The event was not written; whatever depended on it must not happen.
    #[error("the event log cannot be written")]
    Unwritable,
    /// The events could not be read.
    #[error("the event log cannot be read")]
    Unreadable,
}

/// Where everything that happened is written down.
pub trait EventLog: Send + Sync {
    /// Appends `event` and returns it with its ID, sequence number and time. Sequence numbers
    /// of a session start at 1 and have no gaps.
    fn append(&self, event: NewEvent) -> Result<EventEnvelope, EventLogError>;

    /// The events of `session` after `after`, in order.
    fn read_after(
        &self,
        session: SessionId,
        after: SequenceNumber,
    ) -> Result<Vec<EventEnvelope>, EventLogError>;
}
