//! Identifiers and the small values of the envelope.

use serde::{Deserialize, Serialize};

/// Declares a number that is written as a plain number.
macro_rules! number {
    ($(#[$doc:meta])* $name:ident($inner:ty)) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub $inner);
    };
}

number!(
    /// Identifies one event. The module that owns the event log hands the numbers out.
    EventId(u64)
);
number!(
    /// Identifies one session. The module that owns the sessions hands the numbers out.
    SessionId(u64)
);
number!(
    /// Identifies one project. The module that owns the projects hands the numbers out.
    ProjectId(u64)
);
number!(
    /// Position of an event within its session, counted from 1 by the event log.
    SequenceNumber(u64)
);
number!(
    /// Version of the layout of an event's content. A module raises it when it changes the layout.
    SchemaVersion(u32)
);
number!(
    /// Milliseconds since 1970-01-01 00:00 UTC. Whoever writes the event reads the clock.
    Timestamp(i64)
);

/// Name of an event type, such as `conversation.user_message`. The module that owns the type
/// chooses the name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TypeName(String);

impl TypeName {
    /// Wraps a name.
    pub fn new(name: &str) -> Self {
        Self(name.to_owned())
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
