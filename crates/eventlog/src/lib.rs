//! Append-only event log of sessions and projects.
//!
//! This module keeps the log in memory. It numbers the events of each session without gaps and
//! offers no way to change or remove an event once it is written.

use std::collections::HashMap;
use std::sync::Mutex;

use ports_data::{EventLog, EventLogError, NewEvent};
use types::{EventEnvelope, EventId, SequenceNumber, SessionId, Timestamp};

/// Reads the time for an event, in milliseconds since 1970-01-01 00:00 UTC.
type Clock = Box<dyn Fn() -> Timestamp + Send + Sync>;

/// The event log in memory.
pub struct MemoryEventLog {
    clock: Clock,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// Number of events written so far, over all sessions; the next ID is one more.
    written: u64,
    /// The events of each session; the event with sequence number n is at position n - 1.
    sessions: HashMap<SessionId, Vec<EventEnvelope>>,
}

impl MemoryEventLog {
    /// An empty log that takes the time of each event from `clock`.
    pub fn new(clock: impl Fn() -> Timestamp + Send + Sync + 'static) -> Self {
        Self {
            clock: Box::new(clock),
            state: Mutex::new(State::default()),
        }
    }
}

impl EventLog for MemoryEventLog {
    fn append(&self, event: NewEvent) -> Result<EventEnvelope, EventLogError> {
        // A poisoned lock means a writer stopped half way: the answer is no, not a guess.
        let mut state = self.state.lock().map_err(|_| EventLogError::Unwritable)?;
        let id = EventId(state.written + 1);
        let time = (self.clock)();
        let events = state.sessions.entry(event.session).or_default();
        let sequence = SequenceNumber(events.len() as u64 + 1);
        let envelope = EventEnvelope {
            id,
            session: event.session,
            sequence,
            time,
            type_name: event.type_name,
            schema_version: event.schema_version,
            content: event.content,
        };
        events.push(envelope.clone());
        state.written += 1;
        Ok(envelope)
    }

    fn read_after(
        &self,
        session: SessionId,
        after: SequenceNumber,
    ) -> Result<Vec<EventEnvelope>, EventLogError> {
        let state = self.state.lock().map_err(|_| EventLogError::Unreadable)?;
        let Some(events) = state.sessions.get(&session) else {
            return Ok(Vec::new());
        };
        // Numbers have no gaps, so the events after n start at position n.
        let start = usize::try_from(after.0).unwrap_or(usize::MAX);
        Ok(events.get(start..).unwrap_or_default().to_vec())
    }
}
