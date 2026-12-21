//! The event types of the session module.

use serde::{Deserialize, Serialize};
use types::{EventPayload, SchemaVersion};

use crate::{PauseReason, State};

macro_rules! payload {
    ($type:ty, $name:literal) => {
        impl EventPayload for $type {
            const TYPE_NAME: &'static str = $name;
            const SCHEMA_VERSION: SchemaVersion = SchemaVersion(1);
        }
    };
}

/// The session moved from one state to another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateChanged {
    pub from: State,
    pub to: State,
    /// Set when `to` is `Paused`.
    pub reason: Option<PauseReason>,
}
payload!(StateChanged, "session.state_changed");

/// The user wrote a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserMessage {
    pub text: String,
}
payload!(UserMessage, "conversation.user_message");

/// The text of an answer. `complete` is false when the answer was stopped or cut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssistantText {
    pub text: String,
    pub complete: bool,
}
payload!(AssistantText, "conversation.assistant_text");

/// A part of the answer that came in. The window shows the parts as they arrive; the final
/// `AssistantText` of the answer replaces them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssistantDelta {
    pub text: String,
}
payload!(AssistantDelta, "conversation.assistant_delta");

/// The model asked for a tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCallRequested {
    pub call_id: String,
    pub name: String,
    /// The arguments as JSON text.
    pub arguments: String,
}
payload!(ToolCallRequested, "conversation.tool_call");

/// What came of a tool call: its result, or the code of the reason it did not run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResultRecorded {
    pub call_id: String,
    pub name: String,
    pub ok: bool,
    /// The result as JSON text, or the error code.
    pub result: String,
}
payload!(ToolResultRecorded, "conversation.tool_result");
