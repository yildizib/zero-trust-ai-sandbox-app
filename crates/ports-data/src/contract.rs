//! Contract of the event log: what every implementation, the fake and the real one, must do.
//!
//! The suites take a function that builds the implementation, so the same checks run on both
//! sides (E02-C23). A failed check panics: this is test support, not product code.
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use serde_json::json;
use types::{SchemaVersion, SequenceNumber, SessionId, TypeName};

use crate::{EventLog, NewEvent};

fn event(session: u64, text: &str) -> NewEvent {
    NewEvent {
        session: SessionId(session),
        type_name: TypeName::new("conversation.user_message"),
        schema_version: SchemaVersion(1),
        content: json!({ "text": text }),
    }
}

/// Sequence numbers start at 1, have no gaps, and every session counts on its own.
pub fn numbers_are_gapless_per_session(make: impl Fn() -> Box<dyn EventLog>) {
    let log = make();
    let mut first = Vec::new();
    for _ in 0..3 {
        first.push(log.append(event(1, "a")).unwrap().sequence.0);
        log.append(event(2, "b")).unwrap();
    }
    assert_eq!(first, vec![1, 2, 3]);
    let other = log.read_after(SessionId(2), SequenceNumber(0)).unwrap();
    let numbers: Vec<u64> = other.iter().map(|stored| stored.sequence.0).collect();
    assert_eq!(numbers, vec![1, 2, 3]);
}

/// IDs are unique across sessions.
pub fn ids_are_unique(make: impl Fn() -> Box<dyn EventLog>) {
    let log = make();
    let one = log.append(event(1, "a")).unwrap();
    let two = log.append(event(2, "b")).unwrap();
    assert_ne!(one.id, two.id);
}

/// "read_after" gives exactly the later events of the session, in order, as they were written.
pub fn read_after_gives_the_later_events(make: impl Fn() -> Box<dyn EventLog>) {
    let log = make();
    let mut written = Vec::new();
    for text in ["a", "b", "c", "d"] {
        written.push(log.append(event(1, text)).unwrap());
    }
    log.append(event(2, "other")).unwrap();
    let later = log.read_after(SessionId(1), SequenceNumber(2)).unwrap();
    assert_eq!(later, written[2..].to_vec());
    let none = log.read_after(SessionId(1), SequenceNumber(4)).unwrap();
    assert!(none.is_empty());
}

/// What a reader holds is a copy: changing it does not reach the log.
pub fn reads_are_copies(make: impl Fn() -> Box<dyn EventLog>) {
    let log = make();
    let written = log.append(event(1, "first")).unwrap();
    let mut read = log.read_after(SessionId(1), SequenceNumber(0)).unwrap();
    read[0].content = json!({ "text": "changed" });
    let again = log.read_after(SessionId(1), SequenceNumber(0)).unwrap();
    assert_eq!(again, vec![written]);
}

/// Every check of the contract.
pub fn all(make: impl Fn() -> Box<dyn EventLog>) {
    numbers_are_gapless_per_session(&make);
    ids_are_unique(&make);
    read_after_gives_the_later_events(&make);
    reads_are_copies(&make);
}
