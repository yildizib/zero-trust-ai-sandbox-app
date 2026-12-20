//! The event envelope and how a module reads the content of its own events from it.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ids::{EventId, SchemaVersion, SequenceNumber, SessionId, Timestamp, TypeName};

/// What every event carries, whatever its type. The content stays generic here, so that an
/// event of an unknown type or of a newer schema version is read and written back unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub id: EventId,
    pub session: SessionId,
    pub sequence: SequenceNumber,
    pub time: Timestamp,
    pub type_name: TypeName,
    pub schema_version: SchemaVersion,
    pub content: Value,
}

/// An event type of one module: its name, and the schema version it writes and understands.
pub trait EventPayload: Serialize + DeserializeOwned {
    /// Name written into the envelope.
    const TYPE_NAME: &'static str;
    /// Newest schema version of this type. Older versions are converted when read.
    const SCHEMA_VERSION: SchemaVersion;
}

/// Result of reading an envelope as a certain event type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read<T> {
    /// The event is of this type and this version understands it.
    Known(T),
    /// The event stays untouched in its envelope; the caller keeps it and may show it as unknown.
    Unreadable(UnreadableReason),
}

/// Why an event could not be read as the requested type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnreadableReason {
    /// The event is of another type.
    UnknownType,
    /// The event was written by a newer version than this one understands.
    NewerSchema { found: SchemaVersion },
    /// The type and version fit, but the content does not.
    InvalidContent,
}

impl EventEnvelope {
    /// Reads the content as `T`. The envelope is not changed, so an event that cannot be read
    /// can still be kept, shown or written back as it was.
    pub fn read_as<T: EventPayload>(&self) -> Read<T> {
        if self.type_name.as_str() != T::TYPE_NAME {
            return Read::Unreadable(UnreadableReason::UnknownType);
        }
        if self.schema_version > T::SCHEMA_VERSION {
            return Read::Unreadable(UnreadableReason::NewerSchema {
                found: self.schema_version,
            });
        }
        match T::deserialize(&self.content) {
            Ok(payload) => Read::Known(payload),
            Err(_) => Read::Unreadable(UnreadableReason::InvalidContent),
        }
    }
}
