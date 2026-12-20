//! Acceptance tests of the event envelope: it survives a write and read, and what this version
//! cannot understand is kept as it is.
#![allow(non_snake_case)] // criterion IDs in test names

use serde::{Deserialize, Serialize};
use serde_json::json;
use types::{
    EventEnvelope, EventId, EventPayload, Read, SchemaVersion, SequenceNumber, SessionId,
    Timestamp, TypeName, UnreadableReason,
};

/// A payload made for the tests: modules own the real ones.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct UserMessage {
    text: String,
}

impl EventPayload for UserMessage {
    const TYPE_NAME: &'static str = "test.user_message";
    const SCHEMA_VERSION: SchemaVersion = SchemaVersion(2);
}

fn envelope(type_name: &str, schema_version: u32, content: serde_json::Value) -> EventEnvelope {
    EventEnvelope {
        id: EventId(7),
        session: SessionId(3),
        sequence: SequenceNumber(41),
        time: Timestamp(1_766_000_000_123),
        type_name: TypeName::new(type_name),
        schema_version: SchemaVersion(schema_version),
        content,
    }
}

#[test]
fn E01_C9_envelope_keeps_every_field_through_write_and_read() {
    let before = envelope("test.user_message", 2, json!({ "text": "hello" }));

    let written = serde_json::to_string(&before).unwrap();
    let after: EventEnvelope = serde_json::from_str(&written).unwrap();

    assert_eq!(after, before);
    assert_eq!(after.id, EventId(7));
    assert_eq!(after.session, SessionId(3));
    assert_eq!(after.sequence, SequenceNumber(41));
    assert_eq!(after.time, Timestamp(1_766_000_000_123));
    assert_eq!(after.type_name.as_str(), "test.user_message");
    assert_eq!(after.schema_version, SchemaVersion(2));
}

#[test]
fn E01_C9_large_numbers_and_negative_times_survive() {
    let mut before = envelope("test.user_message", 2, json!({ "text": "x" }));
    before.id = EventId(u64::MAX);
    before.sequence = SequenceNumber(u64::MAX);
    before.time = Timestamp(-1);

    let after: EventEnvelope =
        serde_json::from_str(&serde_json::to_string(&before).unwrap()).unwrap();

    assert_eq!(after, before);
}

#[test]
fn E01_C10_known_type_with_current_schema_is_read() {
    let known = envelope("test.user_message", 2, json!({ "text": "hello" }));

    assert_eq!(
        known.read_as::<UserMessage>(),
        Read::Known(UserMessage {
            text: "hello".into()
        })
    );
}

#[test]
fn E01_C10_older_schema_version_is_still_read() {
    let older = envelope("test.user_message", 1, json!({ "text": "hello" }));

    assert_eq!(
        older.read_as::<UserMessage>(),
        Read::Known(UserMessage {
            text: "hello".into()
        })
    );
}

#[test]
fn E01_C10_unknown_type_is_read_without_losing_its_content() {
    let content = json!({ "anything": [1, 2, { "deep": null }], "text": "kept" });
    let unknown = envelope("future.something_else", 1, content.clone());

    let written = serde_json::to_string(&unknown).unwrap();
    let back: EventEnvelope = serde_json::from_str(&written).unwrap();

    assert_eq!(
        back.read_as::<UserMessage>(),
        Read::Unreadable(UnreadableReason::UnknownType)
    );
    assert_eq!(back.content, content);
    assert_eq!(back, unknown);
}

#[test]
fn E01_C10_newer_schema_version_is_read_without_losing_its_content() {
    // The newer version added a field and renamed another one.
    let content = json!({ "body": "hello", "language": "tr" });
    let newer = envelope("test.user_message", 3, content.clone());

    let back: EventEnvelope =
        serde_json::from_str(&serde_json::to_string(&newer).unwrap()).unwrap();

    assert_eq!(
        back.read_as::<UserMessage>(),
        Read::Unreadable(UnreadableReason::NewerSchema {
            found: SchemaVersion(3)
        })
    );
    assert_eq!(back.content, content);
    assert_eq!(back, newer);
}

#[test]
fn E01_C10_broken_content_of_a_known_type_is_reported_not_guessed() {
    let broken = envelope("test.user_message", 2, json!({ "text": 5 }));

    assert_eq!(
        broken.read_as::<UserMessage>(),
        Read::Unreadable(UnreadableReason::InvalidContent)
    );
    assert_eq!(broken.content, json!({ "text": 5 }));
}
