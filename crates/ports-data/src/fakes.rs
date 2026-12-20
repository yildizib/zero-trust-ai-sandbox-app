//! Test doubles for the ports of the data modules.

use std::sync::Mutex;

use types::{EventEnvelope, EventId, SequenceNumber, SessionId, Timestamp};

use crate::{EventLog, EventLogError, NewEvent};

/// An event log in memory. IDs count up from 1; the time of an event is its ID in milliseconds.
pub struct FakeEventLog {
    events: Mutex<Vec<EventEnvelope>>,
    writable: bool,
}

impl FakeEventLog {
    /// An empty log that accepts every event.
    pub fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
            writable: true,
        }
    }

    /// A log that cannot be written.
    pub fn unwritable() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
            writable: false,
        }
    }

    fn events(&self) -> std::sync::MutexGuard<'_, Vec<EventEnvelope>> {
        // A test that panicked while holding the lock must not hide the real failure.
        self.events
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Default for FakeEventLog {
    fn default() -> Self {
        Self::new()
    }
}

impl EventLog for FakeEventLog {
    fn append(&self, event: NewEvent) -> Result<EventEnvelope, EventLogError> {
        if !self.writable {
            return Err(EventLogError::Unwritable);
        }
        let mut events = self.events();
        let id = events.len() as u64 + 1;
        let sequence = events
            .iter()
            .filter(|stored| stored.session == event.session)
            .count() as u64
            + 1;
        let envelope = EventEnvelope {
            id: EventId(id),
            session: event.session,
            sequence: SequenceNumber(sequence),
            time: Timestamp(id as i64),
            type_name: event.type_name,
            schema_version: event.schema_version,
            content: event.content,
        };
        events.push(envelope.clone());
        Ok(envelope)
    }

    fn read_after(
        &self,
        session: SessionId,
        after: SequenceNumber,
    ) -> Result<Vec<EventEnvelope>, EventLogError> {
        Ok(self
            .events()
            .iter()
            .filter(|event| event.session == session && event.sequence > after)
            .cloned()
            .collect())
    }
}
