//! Test doubles for the ports of the model pipeline.

use std::sync::Mutex;

use crate::{ModelClient, ModelError, ModelReply, ModelRequest};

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
            tokens_in: 1,
            tokens_out: 1,
        };
        Self {
            answer: Ok(reply),
            requests: Mutex::new(Vec::new()),
        }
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
}
