//! Test doubles for the ports of the model pipeline.

use std::sync::Mutex;

use crate::{
    Flow, HttpRequest, HttpResponse, ModelClient, ModelError, ModelReply, ModelRequest, Network,
    NetworkError, StreamEvent, ToolCall,
};

/// Gives every request the same answer and remembers the requests.
pub struct FakeModelClient {
    answer: Result<ModelReply, ModelError>,
    requests: Mutex<Vec<ModelRequest>>,
}

impl FakeModelClient {
    /// A model that always answers `text`, with 1 token in and 1 token out.
    pub fn replying(text: &str) -> Self {
        let reply = ModelReply {
            text: text.to_owned(),
            tool_calls: Vec::new(),
            tokens_in: 1,
            tokens_out: 1,
        };
        Self {
            answer: Ok(reply),
            requests: Mutex::new(Vec::new()),
        }
    }

    /// A model that always answers "text" and asks for "call".
    pub fn replying_with_call(text: &str, call: ToolCall) -> Self {
        let mut model = Self::replying(text);
        if let Ok(reply) = &mut model.answer {
            reply.tool_calls.push(call);
        }
        model
    }

    /// A model that always fails with `error`.
    pub fn failing(error: ModelError) -> Self {
        Self {
            answer: Err(error),
            requests: Mutex::new(Vec::new()),
        }
    }

    /// The requests sent so far, in order.
    pub fn requests(&self) -> Vec<ModelRequest> {
        // A test that panicked while holding the lock must not hide the real failure.
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl ModelClient for FakeModelClient {
    fn complete(&self, request: &ModelRequest) -> Result<ModelReply, ModelError> {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(request.clone());
        self.answer.clone()
    }

    fn stream(
        &self,
        request: &ModelRequest,
        sink: &mut dyn FnMut(StreamEvent) -> Flow,
    ) -> Result<(), ModelError> {
        let reply = self.complete(request)?;
        let events = std::iter::once(StreamEvent::Text(reply.text))
            .chain(reply.tool_calls.into_iter().map(StreamEvent::ToolCall))
            .chain([
                StreamEvent::Usage {
                    tokens_in: reply.tokens_in,
                    tokens_out: reply.tokens_out,
                },
                StreamEvent::End,
            ]);
        for event in events {
            if sink(event) == Flow::Stop {
                break;
            }
        }
        Ok(())
    }
}

/// Gives every request the same answer and remembers the requests.
pub struct FakeNetwork {
    answer: Result<HttpResponse, NetworkError>,
    requests: Mutex<Vec<HttpRequest>>,
}

impl FakeNetwork {
    /// A network that always answers with status 200 and `body`.
    pub fn replying(body: &[u8]) -> Self {
        Self {
            answer: Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: body.to_vec(),
            }),
            requests: Mutex::new(Vec::new()),
        }
    }

    /// A network that always fails with `error`.
    pub fn failing(error: NetworkError) -> Self {
        Self {
            answer: Err(error),
            requests: Mutex::new(Vec::new()),
        }
    }

    /// The requests sent so far, in order.
    pub fn requests(&self) -> Vec<HttpRequest> {
        // A test that panicked while holding the lock must not hide the real failure.
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl Network for FakeNetwork {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, NetworkError> {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(request.clone());
        self.answer.clone()
    }
}
