//! Contract of the model client and the network: what every implementation, the fake and the real one, must do.
//!
//! The suites take a function that builds the implementation, so the same checks run on both
//! sides (E02-C23). A failed check panics: this is test support, not product code.
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use std::net::SocketAddr;

use crate::{
    Flow, HttpRequest, Message, Method, ModelClient, ModelError, ModelRequest, Network,
    NetworkError, Role, StreamEvent, ToolCall,
};

fn question() -> ModelRequest {
    ModelRequest {
        model: "contract-model".to_owned(),
        messages: vec![Message {
            role: Role::User,
            text: "hi".to_owned(),
        }],
    }
}

fn the_call() -> ToolCall {
    ToolCall {
        id: "c1".to_owned(),
        name: "test.fixed".to_owned(),
        arguments: "{\"note\":\"x\"}".to_owned(),
    }
}

/// A model built to answer a text and, if given, to ask for a call.
pub type MakeModel<'a> = &'a dyn Fn(&str, Option<ToolCall>) -> Box<dyn ModelClient>;

/// The stream gives the text in pieces, then the call, and ends with "End" as its last event.
pub fn stream_gives_text_call_and_an_end(make: MakeModel<'_>) {
    let call = the_call();
    let model = make("Hello", Some(call.clone()));
    let mut events = Vec::new();
    model
        .stream(&question(), &mut |event| {
            events.push(event);
            Flow::Continue
        })
        .unwrap();
    let text: String = events
        .iter()
        .filter_map(|event| match event {
            StreamEvent::Text(piece) => Some(piece.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Hello");
    let calls: Vec<&ToolCall> = events
        .iter()
        .filter_map(|event| match event {
            StreamEvent::ToolCall(call) => Some(call),
            _ => None,
        })
        .collect();
    assert_eq!(calls, vec![&call]);
    assert_eq!(events.last(), Some(&StreamEvent::End));
    assert_eq!(events.iter().filter(|e| **e == StreamEvent::End).count(), 1);
}

/// "complete" gives the same text and calls as the stream.
pub fn complete_gives_the_whole_answer(make: MakeModel<'_>) {
    let call = the_call();
    let model = make("Hello", Some(call.clone()));
    let reply = model.complete(&question()).unwrap();
    assert_eq!(reply.text, "Hello");
    assert_eq!(reply.tool_calls, vec![call]);
}

/// After the sink says "Stop", nothing more is passed to it.
pub fn stop_ends_the_stream(make: MakeModel<'_>) {
    let model = make("Hello", None);
    let mut passed = 0;
    model
        .stream(&question(), &mut |_| {
            passed += 1;
            Flow::Stop
        })
        .unwrap();
    assert_eq!(passed, 1);
}

/// A model that cannot be reached gives "Unavailable", before any event.
pub fn unreachable_model_is_an_error(make_unreachable: &dyn Fn() -> Box<dyn ModelClient>) {
    let model = make_unreachable();
    let mut passed = 0;
    let result = model.stream(&question(), &mut |_| {
        passed += 1;
        Flow::Continue
    });
    assert_eq!(result, Err(ModelError::Unavailable));
    assert_eq!(passed, 0);
    assert_eq!(model.complete(&question()), Err(ModelError::Unavailable));
}

fn get(address: SocketAddr) -> HttpRequest {
    HttpRequest {
        method: Method::Get,
        address,
        path: "/".to_owned(),
        headers: Vec::new(),
        body: Vec::new(),
    }
}

/// A network that answers a body with status 200 for the address it gives back.
pub type MakeNetwork<'a> = &'a dyn Fn(&[u8]) -> (Box<dyn Network>, SocketAddr);

/// The answer comes back whole, with its status and body.
pub fn network_returns_the_answer(make: MakeNetwork<'_>) {
    let (network, address) = make(b"hello");
    let response = network.send(&get(address)).unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"hello".to_vec());
}

/// A request that cannot be sent gives "error", and no answer.
pub fn network_fails_with(
    make: &dyn Fn(NetworkError) -> (Box<dyn Network>, SocketAddr),
    error: NetworkError,
) {
    let (network, address) = make(error);
    assert_eq!(network.send(&get(address)), Err(error));
}
