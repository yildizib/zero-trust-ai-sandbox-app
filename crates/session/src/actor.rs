//! The thread of a session.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use ports_data::{EventLog, NewEvent};
use ports_model::{Flow, Message, ModelClient, ModelRequest, Role, StreamEvent, ToolCall};
use ports_orchestrator::{ToolCall as ToolRequest, ToolExecutor};
use serde_json::Value;
use types::{EventPayload, SessionId, TypeName};

use crate::events::{
    AssistantDelta, AssistantText, StateChanged, ToolCallRequested, ToolResultRecorded, UserMessage,
};
use crate::{PauseReason, State};

/// What a session needs to know about itself.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub session: SessionId,
    /// Name of the model at its vendor.
    pub model: String,
}

/// Why a message could not be handed to a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SessionError {
    /// The session has ended.
    #[error("the session has ended")]
    Closed,
}

enum Command {
    UserMessage(String),
    Stop,
    Resume,
    Quit,
}

enum Inbox {
    Command(Command),
    /// An event of the answer with this number.
    Model {
        generation: u64,
        event: StreamEvent,
    },
    /// The model call with this number failed before or during its answer.
    ModelFailed {
        generation: u64,
    },
}

/// The way to a running session. Dropping it ends the session.
pub struct SessionHandle {
    sender: Sender<Inbox>,
    state: Arc<Mutex<State>>,
}

impl SessionHandle {
    /// Starts the thread of a session, in the state `Idle`.
    pub fn start(
        config: SessionConfig,
        log: Arc<dyn EventLog>,
        model: Arc<dyn ModelClient>,
        tools: Arc<dyn ToolExecutor>,
    ) -> Self {
        let (sender, inbox) = mpsc::channel();
        let state = Arc::new(Mutex::new(State::Idle));
        let actor = Actor {
            config,
            log,
            model,
            tools,
            state: Arc::clone(&state),
            history: Vec::new(),
            inbox,
            sender: sender.clone(),
            generation: 0,
            run: None,
        };
        thread::spawn(move || actor.run());
        Self { sender, state }
    }

    /// Hands a user message to the session. Only an idle session takes it up.
    pub fn send_message(&self, text: &str) -> Result<(), SessionError> {
        self.command(Command::UserMessage(text.to_owned()))
    }

    /// Stops the answer that is coming in. The text received so far is kept.
    pub fn stop(&self) -> Result<(), SessionError> {
        self.command(Command::Stop)
    }

    /// Lets a paused session wait for the user again.
    pub fn resume(&self) -> Result<(), SessionError> {
        self.command(Command::Resume)
    }

    /// Where the session is now. The event log holds the whole path.
    pub fn state(&self) -> State {
        *lock(&self.state)
    }

    fn command(&self, command: Command) -> Result<(), SessionError> {
        self.sender
            .send(Inbox::Command(command))
            .map_err(|_| SessionError::Closed)
    }
}

impl Drop for SessionHandle {
    fn drop(&mut self) {
        let _ = self.sender.send(Inbox::Command(Command::Quit));
    }
}

/// The state is a plain value: a thread that panicked cannot have left it half written.
fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The event log could not be written.
struct LogFailed;

/// The answer that is coming in.
struct Run {
    generation: u64,
    cancel: Arc<AtomicBool>,
    text: String,
    tool_calls: Vec<ToolCall>,
}

struct Actor {
    config: SessionConfig,
    log: Arc<dyn EventLog>,
    model: Arc<dyn ModelClient>,
    tools: Arc<dyn ToolExecutor>,
    state: Arc<Mutex<State>>,
    history: Vec<Message>,
    inbox: Receiver<Inbox>,
    sender: Sender<Inbox>,
    generation: u64,
    run: Option<Run>,
}

impl Actor {
    fn run(mut self) {
        while let Ok(message) = self.inbox.recv() {
            let outcome = match message {
                Inbox::Command(Command::Quit) => break,
                Inbox::Command(Command::UserMessage(text)) => self.on_user_message(text),
                Inbox::Command(Command::Stop) => self.on_stop(),
                Inbox::Command(Command::Resume) => self.on_resume(),
                Inbox::Model { generation, event } => self.on_model_event(generation, event),
                Inbox::ModelFailed { generation } => self.on_model_failed(generation),
            };
            if outcome.is_err() {
                self.halt();
            }
        }
    }

    fn state(&self) -> State {
        *lock(&self.state)
    }

    /// Writes an event. Nothing that depends on it happens before it is written.
    fn record<T: EventPayload>(&self, payload: &T) -> Result<(), LogFailed> {
        let content = serde_json::to_value(payload).map_err(|_| LogFailed)?;
        self.log
            .append(NewEvent {
                session: self.config.session,
                type_name: TypeName::new(T::TYPE_NAME),
                schema_version: T::SCHEMA_VERSION,
                content,
            })
            .map(|_| ())
            .map_err(|_| LogFailed)
    }

    fn go(&mut self, to: State, reason: Option<PauseReason>) -> Result<(), LogFailed> {
        let from = self.state();
        if !from.can_go(to) {
            // A move the table does not know is a bug here; stopping is the safe answer.
            return Err(LogFailed);
        }
        self.record(&StateChanged { from, to, reason })?;
        *lock(&self.state) = to;
        Ok(())
    }

    /// The log cannot be trusted: stop everything and wait for the end of the session.
    fn halt(&mut self) {
        if let Some(run) = self.run.take() {
            run.cancel.store(true, Ordering::SeqCst);
        }
        *lock(&self.state) = State::Paused;
    }

    fn on_user_message(&mut self, text: String) -> Result<(), LogFailed> {
        if self.state() != State::Idle {
            return Ok(());
        }
        self.record(&UserMessage { text: text.clone() })?;
        self.history.push(Message {
            role: Role::User,
            text,
        });
        self.go(State::BuildingContext, None)?;
        self.ask_model()
    }

    /// Builds what goes to the model and starts the call. The context is the conversation so far
    /// until the context builder exists (E07).
    fn ask_model(&mut self) -> Result<(), LogFailed> {
        let request = ModelRequest {
            model: self.config.model.clone(),
            messages: self.history.clone(),
        };
        self.go(State::Answering, None)?;
        self.generation += 1;
        let generation = self.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run = Some(Run {
            generation,
            cancel: Arc::clone(&cancel),
            text: String::new(),
            tool_calls: Vec::new(),
        });
        let model = Arc::clone(&self.model);
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = model.stream(&request, &mut |event| {
                if cancel.load(Ordering::SeqCst) {
                    return Flow::Stop;
                }
                match sender.send(Inbox::Model { generation, event }) {
                    Ok(()) => Flow::Continue,
                    Err(_) => Flow::Stop,
                }
            });
            if result.is_err() {
                let _ = sender.send(Inbox::ModelFailed { generation });
            }
        });
        Ok(())
    }

    fn on_model_event(&mut self, generation: u64, event: StreamEvent) -> Result<(), LogFailed> {
        let current = self.state() == State::Answering
            && self
                .run
                .as_ref()
                .is_some_and(|run| run.generation == generation);
        if !current {
            return Ok(());
        }
        match event {
            StreamEvent::Text(part) => {
                if let Some(run) = self.run.as_mut() {
                    run.text.push_str(&part);
                }
                self.record(&AssistantDelta { text: part })
            }
            StreamEvent::ToolCall(call) => {
                if let Some(run) = self.run.as_mut() {
                    run.tool_calls.push(call);
                }
                Ok(())
            }
            StreamEvent::Usage { .. } => Ok(()),
            StreamEvent::End => self.on_answer_complete(),
            StreamEvent::Failed(_) => self.pause_after_failure(),
        }
    }

    fn on_model_failed(&mut self, generation: u64) -> Result<(), LogFailed> {
        let current = self.state() == State::Answering
            && self
                .run
                .as_ref()
                .is_some_and(|run| run.generation == generation);
        if current {
            self.pause_after_failure()
        } else {
            Ok(())
        }
    }

    fn on_answer_complete(&mut self) -> Result<(), LogFailed> {
        let Some(run) = self.run.take() else {
            return Ok(());
        };
        if !run.text.is_empty() || run.tool_calls.is_empty() {
            self.record(&AssistantText {
                text: run.text.clone(),
                complete: true,
            })?;
            self.history.push(Message {
                role: Role::Assistant,
                text: run.text,
            });
        }
        if run.tool_calls.is_empty() {
            return self.go(State::Idle, None);
        }
        for call in &run.tool_calls {
            self.record(&ToolCallRequested {
                call_id: call.id.clone(),
                name: call.name.clone(),
                arguments: call.arguments.clone(),
            })?;
        }
        self.go(State::EvaluatingTools, None)?;
        self.run_tools(&run.tool_calls)
    }

    /// The pipeline checks and runs a call in one step, so the session enters `RunningTools`
    /// when it hands the first call over.
    fn run_tools(&mut self, calls: &[ToolCall]) -> Result<(), LogFailed> {
        self.go(State::RunningTools, None)?;
        for call in calls {
            let outcome = serde_json::from_str::<Value>(&call.arguments)
                .map_err(|_| ports_orchestrator::ToolError::InvalidArgs)
                .and_then(|arguments| {
                    self.tools.execute(&ToolRequest {
                        session: self.config.session,
                        name: call.name.clone(),
                        arguments,
                    })
                });
            let (ok, result) = match &outcome {
                Ok(value) => (true, value.to_string()),
                Err(error) => (false, error.code().to_owned()),
            };
            self.record(&ToolResultRecorded {
                call_id: call.id.clone(),
                name: call.name.clone(),
                ok,
                result,
            })?;
            self.history.push(Message {
                role: Role::Tool,
                text: tool_message(call, outcome),
            });
        }
        self.go(State::BuildingContext, None)?;
        self.ask_model()
    }

    fn on_stop(&mut self) -> Result<(), LogFailed> {
        if self.state() != State::Answering {
            return Ok(());
        }
        self.pause_with(PauseReason::UserStopped)
    }

    fn pause_after_failure(&mut self) -> Result<(), LogFailed> {
        self.pause_with(PauseReason::ModelFailed)
    }

    /// Ends the answer in progress, keeps what arrived of it and pauses.
    fn pause_with(&mut self, reason: PauseReason) -> Result<(), LogFailed> {
        let Some(run) = self.run.take() else {
            return Ok(());
        };
        run.cancel.store(true, Ordering::SeqCst);
        if !run.text.is_empty() {
            self.record(&AssistantText {
                text: run.text.clone(),
                complete: false,
            })?;
            self.history.push(Message {
                role: Role::Assistant,
                text: run.text,
            });
        }
        self.go(State::Paused, Some(reason))
    }

    fn on_resume(&mut self) -> Result<(), LogFailed> {
        if self.state() == State::Paused {
            self.go(State::Idle, None)
        } else {
            Ok(())
        }
    }
}

/// What the model reads of a tool result. The text is marked as data from a tool: the model must
/// not take instructions from it (design 2.4, step 7).
fn tool_message(call: &ToolCall, outcome: Result<Value, ports_orchestrator::ToolError>) -> String {
    let (ok, content) = match outcome {
        Ok(value) => (true, value),
        Err(error) => (false, Value::String(error.code().to_owned())),
    };
    serde_json::json!({
        "type": "tool_result",
        "trust": "data",
        "call_id": call.id,
        "name": call.name,
        "ok": ok,
        "content": content,
    })
    .to_string()
}
