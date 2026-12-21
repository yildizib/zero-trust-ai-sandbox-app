//! The core wired from the real modules, against a network that gives fixed answers (E02-T06).
#![allow(non_snake_case)] // criterion IDs in test names

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use app::{Core, CoreConfig};
use ports_model::{HttpRequest, HttpResponse, Network, NetworkError};
use serde_json::Value;
use types::EventEnvelope;

/// A network that answers each request with the next body of the list.
struct Answers(Mutex<VecDeque<&'static str>>);

impl Network for Answers {
    fn send(&self, _request: &HttpRequest) -> Result<HttpResponse, NetworkError> {
        let body = self
            .0
            .lock()
            .map_err(|_| NetworkError::Unavailable)?
            .pop_front()
            .ok_or(NetworkError::Unavailable)?;
        Ok(HttpResponse {
            status: 200,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    }
}

fn start(bodies: Vec<&'static str>) -> Core {
    let config = CoreConfig {
        model_address: "127.0.0.1:11434".parse().unwrap(),
        model: "test-model".to_owned(),
    };
    Core::start_with(&config, Arc::new(Answers(Mutex::new(bodies.into()))))
}

fn wait_for(
    core: &Core,
    what: &str,
    done: impl Fn(&[EventEnvelope]) -> bool,
) -> Vec<EventEnvelope> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let events = core.events_after(0).unwrap();
        if done(&events) {
            return events;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

fn types(events: &[EventEnvelope]) -> Vec<&str> {
    events
        .iter()
        .map(|event| event.type_name.as_str())
        .collect()
}

const HELLO: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}]}\n\n",
    "data: [DONE]\n\n"
);

#[test]
fn a_question_is_answered_through_the_real_modules() {
    let core = start(vec![HELLO]);
    core.send_message("hi").unwrap();
    let events = wait_for(&core, "the answer", |events| {
        types(events).contains(&"conversation.assistant_text")
    });
    let conversation: Vec<&str> = types(&events)
        .into_iter()
        .filter(|name| name.starts_with("conversation."))
        .collect();
    assert_eq!(
        conversation,
        [
            "conversation.user_message",
            "conversation.assistant_delta",
            "conversation.assistant_delta",
            "conversation.assistant_text"
        ]
    );
    let answer = events
        .iter()
        .find(|event| event.type_name.as_str() == "conversation.assistant_text")
        .expect("the complete answer");
    assert_eq!(answer.content["text"], "Hello");
    assert_eq!(answer.content["complete"], true);
}

#[test]
fn E02_C20_events_after_a_number_give_only_the_later_events() {
    let core = start(vec![HELLO]);
    core.send_message("hi").unwrap();
    let all = wait_for(&core, "the answer", |events| {
        types(events).contains(&"conversation.assistant_text")
    });
    let later = core.events_after(2).unwrap();
    assert_eq!(later.len(), all.len() - 2);
    assert_eq!(later.first().map(|event| event.sequence.0), Some(3));
}

#[cfg(not(feature = "test-tool"))]
#[test]
fn E02_C15_without_a_tool_in_the_build_a_tool_call_of_the_model_is_refused() {
    let core = start(vec![
        concat!(
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",",
            "\"function\":{\"name\":\"test.fixed\",\"arguments\":\"{\\\"note\\\":\\\"x\\\"}\"}}]}}]}\n\n",
            "data: [DONE]\n\n"
        ),
        "data: {\"choices\":[{\"delta\":{\"content\":\"sorry\"}}]}\n\ndata: [DONE]\n\n",
    ]);
    core.send_message("use the tool").unwrap();
    let events = wait_for(&core, "the final answer", |events| {
        types(events).contains(&"conversation.assistant_text")
    });
    let result = events
        .iter()
        .find(|event| event.type_name.as_str() == "conversation.tool_result")
        .expect("a tool result");
    assert_eq!(result.content["ok"], Value::Bool(false));
    assert_eq!(result.content["result"], "denied");
}
