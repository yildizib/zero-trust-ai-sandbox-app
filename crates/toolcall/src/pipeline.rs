//! The tool call pipeline.

use std::sync::Arc;

use ports_orchestrator::{ToolCall, ToolError, ToolExecutor};
use ports_trust::{Decision, PolicyEngine, PolicyRequest};
use serde_json::Value;

use crate::Schema;

/// A command a model may ask for.
pub trait Tool: Send + Sync {
    /// Name of the command, such as `files.read`.
    fn name(&self) -> &str;
    /// The arguments the command accepts.
    fn schema(&self) -> &Schema;
    /// Does the work. Called only after the schema check and an `Allow` decision.
    fn run(&self, arguments: &Value) -> Result<Value, ToolError>;
}

/// Checks a call against the schema of its tool and the policy before the tool runs.
pub struct Pipeline {
    tools: Vec<Box<dyn Tool>>,
    policy: Arc<dyn PolicyEngine>,
}

impl Pipeline {
    /// A pipeline with no tools: every call is refused.
    pub fn new(policy: Arc<dyn PolicyEngine>) -> Self {
        Self {
            tools: Vec::new(),
            policy,
        }
    }

    /// Makes `tool` available to the model.
    #[must_use]
    pub fn with_tool(mut self, tool: impl Tool + 'static) -> Self {
        self.tools.push(Box::new(tool));
        self
    }

    /// Makes the tool that returns a fixed text available.
    #[cfg(any(test, feature = "test-tool"))]
    #[must_use]
    pub fn with_test_tool(self) -> Self {
        self.with_tool(crate::test_tool::TestTool::new())
    }
}

impl ToolExecutor for Pipeline {
    fn execute(&self, call: &ToolCall) -> Result<Value, ToolError> {
        // A name that no tool has gets the same answer as a call the policy refuses, so the
        // model learns nothing about tools it may not use.
        let tool = self
            .tools
            .iter()
            .find(|tool| tool.name() == call.name)
            .ok_or(ToolError::Denied)?;
        if !tool.schema().accepts(&call.arguments) {
            return Err(ToolError::InvalidArgs);
        }
        let request = PolicyRequest {
            session: call.session,
            action: call.name.clone(),
            target: None,
        };
        match self.policy.decide(&request) {
            Decision::Allow => tool.run(&call.arguments),
            Decision::Ask => Err(ToolError::NeedsApproval),
            Decision::Deny => Err(ToolError::Denied),
        }
    }
}
