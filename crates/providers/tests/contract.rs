//! The model client port keeps its contract on both sides (E02-T07, E02-C23).
#![allow(non_snake_case)] // criterion IDs in test names

use std::sync::Arc;

use ports_model::contract::{
    complete_gives_the_whole_answer, stop_ends_the_stream, stream_gives_text_call_and_an_end,
    unreachable_model_is_an_error,
};
use ports_model::fakes::{FakeModelClient, FakeNetwork};
use ports_model::{ModelClient, ModelError, NetworkError, ToolCall};
use providers::openai::OpenAiCompatible;

fn fake(text: &str, call: Option<ToolCall>) -> Box<dyn ModelClient> {
    Box::new(match call {
        Some(call) => FakeModelClient::replying_with_call(text, call),
        None => FakeModelClient::replying(text),
    })
}

/// The answer as the vendor format sends it: the text in two pieces, then the call.
fn real(text: &str, call: Option<ToolCall>) -> Box<dyn ModelClient> {
    let (first, second) = text.split_at(text.len() / 2);
    let mut body = String::new();
    for piece in [first, second] {
        body.push_str(&format!(
            "data: {{\"choices\":[{{\"delta\":{{\"content\":\"{piece}\"}}}}]}}\n\n"
        ));
    }
    if let Some(call) = call {
        let arguments = call.arguments.replace('"', "\\\"");
        body.push_str(&format!(
            "data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"id\":\"{}\",\"function\":{{\"name\":\"{}\",\"arguments\":\"{arguments}\"}}}}]}}}}]}}\n\n",
            call.id, call.name
        ));
    }
    body.push_str("data: [DONE]\n\n");
    let network = Arc::new(FakeNetwork::replying(body.as_bytes()));
    Box::new(OpenAiCompatible::new(
        network,
        "127.0.0.1:11434".parse().unwrap(),
    ))
}

fn unreachable_fake() -> Box<dyn ModelClient> {
    Box::new(FakeModelClient::failing(ModelError::Unavailable))
}

fn unreachable_real() -> Box<dyn ModelClient> {
    let network = Arc::new(FakeNetwork::failing(NetworkError::Unavailable));
    Box::new(OpenAiCompatible::new(
        network,
        "127.0.0.1:11434".parse().unwrap(),
    ))
}

#[test]
fn E02_C23_the_fake_model_keeps_the_contract() {
    stream_gives_text_call_and_an_end(&fake);
    complete_gives_the_whole_answer(&fake);
    stop_ends_the_stream(&fake);
    unreachable_model_is_an_error(&unreachable_fake);
}

#[test]
fn E02_C23_the_openai_adapter_keeps_the_contract() {
    stream_gives_text_call_and_an_end(&real);
    complete_gives_the_whole_answer(&real);
    stop_ends_the_stream(&real);
    unreachable_model_is_an_error(&unreachable_real);
}
