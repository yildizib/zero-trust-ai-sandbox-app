//! The adapter for services that speak the OpenAI chat format, such as a local Ollama.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use ports_model::{
    Flow, HttpRequest, Message, Method, ModelClient, ModelError, ModelReply, ModelRequest, Network,
    NetworkError, Role, StreamError, StreamEvent, ToolCall,
};
use serde_json::{Value, json};

const CHAT_PATH: &str = "/v1/chat/completions";

/// Reads the answer of the service as it arrives and turns it into events of the core.
///
/// The bytes may be cut anywhere: the parser waits for a whole line. After the end marker or
/// after an error it ignores everything.
#[derive(Default)]
pub struct StreamParser {
    buffer: Vec<u8>,
    calls: BTreeMap<u64, PartialCall>,
    finished: bool,
}

/// A tool call whose parts are still arriving.
#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    arguments: String,
}

impl StreamParser {
    /// A parser for the start of an answer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the next bytes and returns the events that are complete now.
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<StreamEvent> {
        let mut events = Vec::new();
        if self.finished {
            return events;
        }
        self.buffer.extend_from_slice(bytes);
        while !self.finished {
            let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n') else {
                break;
            };
            let mut line: Vec<u8> = self.buffer.drain(..=end).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            self.handle_line(&line, &mut events);
        }
        events
    }

    /// Tells the parser that no more bytes come. An answer without its end marker was cut.
    pub fn finish(&mut self) -> Vec<StreamEvent> {
        let mut events = Vec::new();
        if !self.finished {
            self.fail(StreamError::Cut, &mut events);
        }
        events
    }

    fn handle_line(&mut self, line: &[u8], events: &mut Vec<StreamEvent>) {
        let Ok(line) = std::str::from_utf8(line) else {
            return self.fail(StreamError::Malformed, events);
        };
        // Blank lines, comments and other fields of the event stream carry no answer.
        let Some(data) = line.strip_prefix("data:") else {
            return;
        };
        let data = data.trim();
        if data == "[DONE]" {
            return match self.flush_calls() {
                Ok(calls) => {
                    events.extend(calls.into_iter().map(StreamEvent::ToolCall));
                    events.push(StreamEvent::End);
                    self.finished = true;
                }
                Err(error) => self.fail(error, events),
            };
        }
        let Ok(chunk) = serde_json::from_str::<Value>(data) else {
            return self.fail(StreamError::Malformed, events);
        };
        if chunk.get("error").is_some() {
            return self.fail(StreamError::Reported, events);
        }
        if let Err(error) = self.handle_chunk(&chunk, events) {
            self.fail(error, events);
        }
    }

    fn handle_chunk(
        &mut self,
        chunk: &Value,
        events: &mut Vec<StreamEvent>,
    ) -> Result<(), StreamError> {
        for choice in chunk
            .get("choices")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(delta) = choice.get("delta") {
                if let Some(text) = delta.get("content").and_then(Value::as_str)
                    && !text.is_empty()
                {
                    events.push(StreamEvent::Text(text.to_owned()));
                }
                for part in delta
                    .get("tool_calls")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    self.add_call_part(part)?;
                }
            }
            if choice
                .get("finish_reason")
                .is_some_and(|reason| !reason.is_null())
            {
                let calls = self.flush_calls()?;
                events.extend(calls.into_iter().map(StreamEvent::ToolCall));
            }
        }
        if let Some(usage) = chunk.get("usage").filter(|usage| !usage.is_null()) {
            let count = |name: &str| usage.get(name).and_then(Value::as_u64);
            let (Some(tokens_in), Some(tokens_out)) =
                (count("prompt_tokens"), count("completion_tokens"))
            else {
                return Err(StreamError::Malformed);
            };
            events.push(StreamEvent::Usage {
                tokens_in,
                tokens_out,
            });
        }
        Ok(())
    }

    fn add_call_part(&mut self, part: &Value) -> Result<(), StreamError> {
        let index = part
            .get("index")
            .and_then(Value::as_u64)
            .ok_or(StreamError::Malformed)?;
        let call = self.calls.entry(index).or_default();
        if let Some(id) = part.get("id").and_then(Value::as_str) {
            id.clone_into(&mut call.id);
        }
        if let Some(function) = part.get("function") {
            if let Some(name) = function.get("name").and_then(Value::as_str) {
                name.clone_into(&mut call.name);
            }
            if let Some(arguments) = function.get("arguments").and_then(Value::as_str) {
                call.arguments.push_str(arguments);
            }
        }
        Ok(())
    }

    /// Puts the collected tool calls together, in the order of their index. Either all of them
    /// are valid or none is passed on.
    fn flush_calls(&mut self) -> Result<Vec<ToolCall>, StreamError> {
        std::mem::take(&mut self.calls)
            .into_values()
            .map(|call| {
                let arguments = if call.arguments.trim().is_empty() {
                    "{}".to_owned()
                } else {
                    call.arguments
                };
                let valid = !call.id.is_empty()
                    && !call.name.is_empty()
                    && serde_json::from_str::<Value>(&arguments).is_ok();
                if valid {
                    Ok(ToolCall {
                        id: call.id,
                        name: call.name,
                        arguments,
                    })
                } else {
                    Err(StreamError::Malformed)
                }
            })
            .collect()
    }

    fn fail(&mut self, error: StreamError, events: &mut Vec<StreamEvent>) {
        events.push(StreamEvent::Failed(error));
        self.finished = true;
        self.buffer.clear();
        self.calls.clear();
    }
}

/// A model behind a service that speaks the OpenAI chat format, reached through the proxy.
pub struct OpenAiCompatible {
    network: Arc<dyn Network>,
    address: SocketAddr,
}

impl OpenAiCompatible {
    /// A client that sends its requests to `address` through `network`.
    pub fn new(network: Arc<dyn Network>, address: SocketAddr) -> Self {
        Self { network, address }
    }
}

impl ModelClient for OpenAiCompatible {
    fn complete(&self, request: &ModelRequest) -> Result<ModelReply, ModelError> {
        let mut events = Vec::new();
        self.stream(request, &mut |event| {
            events.push(event);
            Flow::Continue
        })?;
        collect(events)
    }

    fn stream(
        &self,
        request: &ModelRequest,
        sink: &mut dyn FnMut(StreamEvent) -> Flow,
    ) -> Result<(), ModelError> {
        let response = self
            .network
            .send(&HttpRequest {
                method: Method::Post,
                address: self.address,
                path: CHAT_PATH.to_owned(),
                headers: vec![
                    ("Content-Type".to_owned(), "application/json".to_owned()),
                    ("Accept".to_owned(), "text/event-stream".to_owned()),
                ],
                body: request_body(request),
            })
            .map_err(|error| match error {
                NetworkError::Refused | NetworkError::InvalidRequest => ModelError::Refused,
                _ => ModelError::Unavailable,
            })?;
        match response.status {
            200..=299 => {}
            // Asking again with the same request cannot help, except when the service is busy.
            429 => return Err(ModelError::Unavailable),
            400..=499 => return Err(ModelError::Refused),
            _ => return Err(ModelError::Unavailable),
        }

        // The network port hands over the whole answer, so the events are passed on from it
        // one by one; a network port that streams would pass them on as they arrive.
        let mut parser = StreamParser::new();
        let mut events = parser.feed(&response.body);
        events.extend(parser.finish());
        for event in events {
            if sink(event) == Flow::Stop {
                break;
            }
        }
        Ok(())
    }
}

/// Puts the events of a whole answer together.
fn collect(events: Vec<StreamEvent>) -> Result<ModelReply, ModelError> {
    let mut reply = ModelReply {
        text: String::new(),
        tool_calls: Vec::new(),
        tokens_in: 0,
        tokens_out: 0,
    };
    for event in events {
        match event {
            StreamEvent::Text(part) => reply.text.push_str(&part),
            StreamEvent::ToolCall(call) => reply.tool_calls.push(call),
            StreamEvent::Usage {
                tokens_in,
                tokens_out,
            } => {
                reply.tokens_in = tokens_in;
                reply.tokens_out = tokens_out;
            }
            StreamEvent::End => return Ok(reply),
            StreamEvent::Failed(StreamError::Reported) => return Err(ModelError::Refused),
            StreamEvent::Failed(_) => return Err(ModelError::Unavailable),
        }
    }
    Err(ModelError::Unavailable)
}

/// The body of a chat request that asks for a streamed answer with its token counts.
fn request_body(request: &ModelRequest) -> Vec<u8> {
    let messages: Vec<Value> = request.messages.iter().map(message_json).collect();
    json!({
        "model": request.model,
        "messages": messages,
        "stream": true,
        "stream_options": { "include_usage": true },
    })
    .to_string()
    .into_bytes()
}

fn message_json(message: &Message) -> Value {
    let role = match message.role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    };
    json!({ "role": role, "content": message.text })
}
