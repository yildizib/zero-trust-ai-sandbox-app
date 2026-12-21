//! The event log port keeps its contract on both sides (E02-T07, E02-C23).
#![allow(non_snake_case)] // criterion IDs in test names

use eventlog::MemoryEventLog;
use ports_data::EventLog;
use ports_data::contract;
use ports_data::fakes::FakeEventLog;
use types::Timestamp;

#[test]
fn E02_C23_the_fake_event_log_keeps_the_contract() {
    contract::all(|| Box::new(FakeEventLog::new()) as Box<dyn EventLog>);
}

#[test]
fn E02_C23_the_memory_event_log_keeps_the_contract() {
    contract::all(|| Box::new(MemoryEventLog::new(|| Timestamp(1))) as Box<dyn EventLog>);
}
