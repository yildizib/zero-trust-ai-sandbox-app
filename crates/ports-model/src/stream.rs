//! What a model sends back while it answers, in the format of the core.

/// A call of a tool that the model asked for, whole and ready to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    /// Identifies the call, so that its result can be matched to it.
    pub id: String,
    /// Name of the tool.
    pub name: String,
    /// The arguments as JSON text; always a valid JSON document.
    pub arguments: String,
}

/// Why an answer stopped in the middle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StreamError {
    /// A part of the answer is not what the vendor format allows.
    #[error("the answer is malformed")]
    Malformed,
    /// The answer ended before its end marker.
    #[error("the answer was cut off")]
    Cut,
    /// The service said that it failed.
    #[error("the service reported an error")]
    Reported,
}

/// One step of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamEvent {
    /// A piece of the text.
    Text(String),
    /// A tool call, complete: its parts are put together before it is passed on.
    ToolCall(ToolCall),
    /// How many tokens the call used.
    Usage { tokens_in: u64, tokens_out: u64 },
    /// The answer is complete. Nothing follows.
    End,
    /// The answer stopped here. Nothing follows.
    Failed(StreamError),
}
