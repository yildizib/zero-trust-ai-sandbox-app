//! Acceptance tests of the event log in memory (E02-T01).
#![allow(non_snake_case)] // criterion IDs in test names

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use eventlog::MemoryEventLog;
use ports_data::{EventLog, NewEvent};
use serde_json::json;
use types::{SchemaVersion, SequenceNumber, SessionId, Timestamp, TypeName};

fn counting_log() -> MemoryEventLog {
    let ticks = AtomicI64::new(0);
    MemoryEventLog::new(move || Timestamp(ticks.fetch_add(1, Ordering::SeqCst) + 1))
}

fn event(session: u64, text: &str) -> NewEvent {
    NewEvent {
        session: SessionId(session),
        type_name: TypeName::new("conversation.user_message"),
        schema_version: SchemaVersion(1),
        content: json!({ "text": text }),
    }
}

#[test]
fn E02_C1_sequence_numbers_start_at_one_and_have_no_gaps() {
    let log = counting_log();
    let mut numbers = Vec::new();
    for round in 0..5 {
        numbers.push(log.append(event(1, "a")).unwrap().sequence.0);
        // Another session in between must not take a number of session 1.
        log.append(event(2, "b")).unwrap();
        assert_eq!(numbers.len(), round + 1);
    }
    assert_eq!(numbers, vec![1, 2, 3, 4, 5]);
}

#[test]
fn E02_C1_every_session_counts_on_its_own() {
    let log = counting_log();
    log.append(event(1, "a")).unwrap();
    log.append(event(1, "a")).unwrap();
    let first_of_other = log.append(event(2, "b")).unwrap();
    assert_eq!(first_of_other.sequence, SequenceNumber(1));
}

#[test]
fn E02_C1_ids_are_unique_across_sessions_and_time_comes_from_the_clock() {
    let log = counting_log();
    let one = log.append(event(1, "a")).unwrap();
    let two = log.append(event(2, "b")).unwrap();
    assert_ne!(one.id, two.id);
    assert_eq!(one.time, Timestamp(1));
    assert_eq!(two.time, Timestamp(2));
}

#[test]
fn E02_C1_parallel_writers_still_get_gapless_numbers() {
    let log = Arc::new(counting_log());
    let writers: Vec<_> = (0..4)
        .map(|_| {
            let log = Arc::clone(&log);
            std::thread::spawn(move || {
                for _ in 0..25 {
                    log.append(event(1, "a")).unwrap();
                }
            })
        })
        .collect();
    for writer in writers {
        writer.join().unwrap();
    }
    let all = log.read_after(SessionId(1), SequenceNumber(0)).unwrap();
    let numbers: Vec<u64> = all.iter().map(|e| e.sequence.0).collect();
    assert_eq!(numbers, (1..=100).collect::<Vec<u64>>());
}

#[test]
fn E02_C2_what_was_read_stays_as_written_after_later_appends() {
    let log = counting_log();
    let written = log.append(event(1, "first")).unwrap();
    log.append(event(1, "second")).unwrap();
    let mut read = log.read_after(SessionId(1), SequenceNumber(0)).unwrap();
    assert_eq!(read[0], written);
    // Changing what a reader holds does not reach the log.
    read[0].content = json!({ "text": "changed" });
    read.clear();
    let again = log.read_after(SessionId(1), SequenceNumber(0)).unwrap();
    assert_eq!(again.len(), 2);
    assert_eq!(again[0], written);
}

#[test]
fn E02_C3_read_after_returns_exactly_the_later_events_in_order() {
    let log = counting_log();
    for text in ["a", "b", "c", "d"] {
        log.append(event(1, text)).unwrap();
    }
    log.append(event(2, "other")).unwrap();
    let later = log.read_after(SessionId(1), SequenceNumber(2)).unwrap();
    let texts: Vec<_> = later.iter().map(|e| e.content["text"].clone()).collect();
    assert_eq!(texts, vec![json!("c"), json!("d")]);
    assert!(later.iter().all(|e| e.session == SessionId(1)));
}

#[test]
fn E02_C3_read_after_the_last_event_or_of_an_unknown_session_is_empty() {
    let log = counting_log();
    log.append(event(1, "a")).unwrap();
    assert!(
        log.read_after(SessionId(1), SequenceNumber(1))
            .unwrap()
            .is_empty()
    );
    assert!(
        log.read_after(SessionId(1), SequenceNumber(99))
            .unwrap()
            .is_empty()
    );
    assert!(
        log.read_after(SessionId(7), SequenceNumber(0))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn E02_C3_read_after_zero_returns_everything() {
    let log = counting_log();
    log.append(event(1, "a")).unwrap();
    log.append(event(1, "b")).unwrap();
    assert_eq!(
        log.read_after(SessionId(1), SequenceNumber(0))
            .unwrap()
            .len(),
        2
    );
}
