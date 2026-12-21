//! The client of the OpenAI-compatible adapter against a fake network (E02-T03).
#![allow(non_snake_case)] // criterion IDs in test names

use std::net::SocketAddr;
use std::sync::Arc;

use ports_model::fakes::FakeNetwork;
use ports_model::{
    HttpResponse, Message, Method, ModelClient, ModelError, ModelRequest, Network, NetworkError,
    Role, ToolCall,
};
use providers::openai::OpenAiCompatible;
use serde_json::Value;

const ADDRESS: &str = "127.0.0.1:11434";

fn address() -> SocketAddr {
    ADDRESS.parse().unwrap()
}

fn question() -> ModelRequest {
    ModelRequest {
        model: "llama3".to_owned(),
        messages: vec![
            Message {
                role: Role::System,
                text: "Be brief.".to_owned(),
            },
            Message {
                role: Role::User,
                text: "Hi".to_owned(),
            },
        ],
    }
}

const STREAM: &[u8] = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}]}\n\n",
    "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"now\",\"arguments\":\"{}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n\n",
    "data: [DONE]\n\n",
)
.as_bytes();

fn client(network: Arc<FakeNetwork>) -> OpenAiCompatible {
    OpenAiCompatible::new(network, address())
}

#[test]
fn E02_C7_the_request_asks_for_a_stream_with_the_conversation() {
    let network = Arc::new(FakeNetwork::replying(STREAM));
    client(Arc::clone(&network)).complete(&question()).unwrap();

    let sent = network.requests();
    assert_eq!(sent.len(), 1);
    let request = &sent[0];
    assert_eq!(request.method, Method::Post);
    assert_eq!(request.address, address());
    assert_eq!(request.path, "/v1/chat/completions");
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(body["model"], "llama3");
    assert_eq!(body["stream"], true);
    assert_eq!(body["stream_options"]["include_usage"], true);
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][1]["content"], "Hi");
}

#[test]
fn E02_C7_the_reply_has_the_text_the_tool_calls_and_the_token_counts() {
    let network = Arc::new(FakeNetwork::replying(STREAM));
    let reply = client(network).complete(&question()).unwrap();
    assert_eq!(reply.text, "Hello");
    assert_eq!(reply.tokens_in, 7);
    assert_eq!(reply.tokens_out, 3);
    assert_eq!(
        reply.tool_calls,
        vec![ToolCall {
            id: "c1".to_owned(),
            name: "now".to_owned(),
            arguments: "{}".to_owned(),
        }]
    );
}

#[test]
fn E02_C9_a_cut_or_malformed_answer_is_an_error_not_a_partial_reply() {
    let cut = Arc::new(FakeNetwork::replying(
        b"data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\n",
    ));
    assert_eq!(
        client(cut).complete(&question()),
        Err(ModelError::Unavailable)
    );
    let bad = Arc::new(FakeNetwork::replying(b"data: nope\n\n"));
    assert_eq!(
        client(bad).complete(&question()),
        Err(ModelError::Unavailable)
    );
    let reported = Arc::new(FakeNetwork::replying(
        b"data: {\"error\":{\"message\":\"no model\"}}\n\n",
    ));
    assert_eq!(
        client(reported).complete(&question()),
        Err(ModelError::Refused)
    );
}

/// A network that answers with a fixed status.
struct Status(u16);

impl Network for Status {
    fn send(&self, _: &ports_model::HttpRequest) -> Result<HttpResponse, NetworkError> {
        Ok(HttpResponse {
            status: self.0,
            headers: Vec::new(),
            body: STREAM.to_vec(),
        })
    }
}

#[test]
fn E02_C9_an_error_status_is_an_error_even_when_the_body_looks_fine() {
    let ask =
        |status| OpenAiCompatible::new(Arc::new(Status(status)), address()).complete(&question());
    assert!(ask(200).is_ok());
    assert_eq!(ask(404), Err(ModelError::Refused));
    assert_eq!(ask(429), Err(ModelError::Unavailable));
    assert_eq!(ask(500), Err(ModelError::Unavailable));
}

#[test]
fn E02_C9_a_failing_network_is_an_error() {
    let ask = |error| client(Arc::new(FakeNetwork::failing(error))).complete(&question());
    assert_eq!(ask(NetworkError::Refused), Err(ModelError::Refused));
    assert_eq!(ask(NetworkError::NotRunning), Err(ModelError::Unavailable));
    assert_eq!(ask(NetworkError::Unavailable), Err(ModelError::Unavailable));
}
