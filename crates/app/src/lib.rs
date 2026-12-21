//! Wires the modules together and starts the core. Contains no business logic.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use eventlog::MemoryEventLog;
use ports_data::{EventLog, EventLogError};
use ports_model::Network;
use ports_orchestrator::ToolExecutor;
use providers::openai::OpenAiCompatible;
use proxy::Proxy;
use session::{SessionConfig, SessionError, SessionHandle};
use toolcall::Pipeline;
use types::{EventEnvelope, SequenceNumber, SessionId, Timestamp};

/// The version of the core, as the window shows it.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Hardens the process before any secret is loaded: core dumps are turned off for good, so a crash leaves
/// no file that could hold a secret. The shell calls this first.
pub fn protect_process() -> std::io::Result<()> {
    platform_macos::disable_core_dumps()
}

/// The one session of the thin slice.
const SESSION: SessionId = SessionId(1);

/// What the core needs to know to start.
#[derive(Debug, Clone)]
pub struct CoreConfig {
    /// Where the model server listens. It is the only address the proxy lets through.
    pub model_address: SocketAddr,
    /// Name of the model at its vendor, such as `gemma4:e2b`.
    pub model: String,
}

/// The running core: one session, its event log, and the way to the model.
pub struct Core {
    log: Arc<dyn EventLog>,
    session: SessionHandle,
}

impl Core {
    /// Wires the modules and starts the session.
    pub fn start(config: &CoreConfig) -> Self {
        Self::start_with(config, Arc::new(Proxy::new(config.model_address)))
    }

    /// Like `start`, with another way to the network. Tests use it to need no connection.
    pub fn start_with(config: &CoreConfig, network: Arc<dyn Network>) -> Self {
        Self::start_with_tools(config, network, Arc::new(tool_pipeline()))
    }

    /// Like `start_with`, with another tool pipeline. Tests use it to run a tool that the build
    /// does not carry.
    pub fn start_with_tools(
        config: &CoreConfig,
        network: Arc<dyn Network>,
        tools: Arc<dyn ToolExecutor>,
    ) -> Self {
        let log: Arc<dyn EventLog> = Arc::new(MemoryEventLog::new(now));
        let model = Arc::new(OpenAiCompatible::new(network, config.model_address));
        let session = SessionHandle::start(
            SessionConfig {
                session: SESSION,
                model: config.model.clone(),
            },
            Arc::clone(&log),
            model,
            tools,
        );
        Self { log, session }
    }

    /// Hands a message of the user to the session.
    pub fn send_message(&self, text: &str) -> Result<(), SessionError> {
        self.session.send_message(text)
    }

    /// The events of the session after number `after`, in order. `0` gives all of them.
    pub fn events_after(&self, after: u64) -> Result<Vec<EventEnvelope>, EventLogError> {
        self.log.read_after(SESSION, SequenceNumber(after))
    }
}

/// The tools the model may use, and the actions the policy allows. Without the `test-tool` feature
/// there is no tool and the policy allows nothing.
fn tool_pipeline() -> impl ToolExecutor {
    #[cfg(feature = "test-tool")]
    {
        let policy = policy::AllowList::new(&[toolcall::test_tool::NAME]);
        Pipeline::new(Arc::new(policy)).with_test_tool()
    }
    #[cfg(not(feature = "test-tool"))]
    {
        Pipeline::new(Arc::new(policy::AllowList::new(&[])))
    }
}

fn now() -> Timestamp {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        });
    Timestamp(millis)
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod hardening_tests {
    #[test]
    fn E03_C19_protecting_the_process_turns_core_dumps_off() {
        super::protect_process().expect("the limit can be set");
        assert_eq!(
            platform_macos::core_dump_limits().expect("the limit can be read"),
            (0, 0)
        );
    }
}
