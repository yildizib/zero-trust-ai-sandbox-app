//! Talking to a model.

use crate::{StreamEvent, ToolCall};

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    /// The result of a tool, given back to the model as data.
    Tool,
}

/// One message of a conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub text: String,
}

/// A question to a model, with the conversation so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRequest {
    /// Name of the model at its vendor.
    pub model: String,
    pub messages: Vec<Message>,
}

/// The answer of a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelReply {
    pub text: String,
    /// Tools the model asked for, in the order it asked.
    pub tool_calls: Vec<ToolCall>,
    pub tokens_in: u64,
    pub tokens_out: u64,
}

/// Why a model gave no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ModelError {
    /// The vendor cannot be reached or did not answer in time.
    #[error("the model cannot be reached")]
    Unavailable,
    /// The vendor refused the request.
    #[error("the model refused the request")]
    Refused,
}

/// What the receiver of an answer in progress wants next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Keep sending.
    Continue,
    /// Stop here; what was sent so far stays valid.
    Stop,
}

/// A model of one vendor, reached through the proxy.
pub trait ModelClient: Send + Sync {
    /// Sends `request` and waits for the whole answer.
    fn complete(&self, request: &ModelRequest) -> Result<ModelReply, ModelError>;

    /// Sends `request` and passes the answer to `sink` event by event, until the answer ends
    /// (`End` or `Failed` is the last event) or `sink` says `Stop`. A failure before the
    /// first event is an error; a failure after it is a `Failed` event.
    fn stream(
        &self,
        request: &ModelRequest,
        sink: &mut dyn FnMut(StreamEvent) -> Flow,
    ) -> Result<(), ModelError>;
}
