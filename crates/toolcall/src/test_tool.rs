//! The tool of the thin slice: it only returns a fixed text.

use ports_orchestrator::ToolError;
use serde_json::{Value, json};

use crate::{Kind, Schema, Tool};

/// Name the model calls the tool by.
pub const NAME: &str = "test.fixed";

/// What the tool returns, whatever it is asked.
pub const TEXT: &str = "fixed text from the test tool";

/// Returns [`TEXT`] and nothing else. It touches no file, no network and no secret.
pub struct TestTool {
    schema: Schema,
}

impl TestTool {
    pub fn new() -> Self {
        Self {
            schema: Schema::new().required("note", Kind::String),
        }
    }
}

impl Default for TestTool {
    fn default() -> Self {
        Self::new()
    }
}

impl Tool for TestTool {
    fn name(&self) -> &str {
        NAME
    }

    fn schema(&self) -> &Schema {
        &self.schema
    }

    fn run(&self, _arguments: &Value) -> Result<Value, ToolError> {
        Ok(json!(TEXT))
    }
}

#[cfg(test)]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use std::sync::Arc;

    use ports_orchestrator::{ToolCall, ToolError, ToolExecutor};
    use ports_trust::fakes::FakePolicyEngine;
    use ports_trust::{Decision, PolicyEngine};
    use serde_json::{Value, json};
    use types::SessionId;

    use super::{NAME, TEXT};
    use crate::Pipeline;

    fn call(arguments: Value) -> ToolCall {
        ToolCall {
            session: SessionId(7),
            name: NAME.to_owned(),
            arguments,
        }
    }

    #[test]
    fn E02_C16_the_allowed_test_tool_runs_and_returns_its_fixed_text() {
        let policy = Arc::new(FakePolicyEngine::always(Decision::Allow));
        let engine: Arc<dyn PolicyEngine> = policy.clone();
        let pipeline = Pipeline::new(engine).with_test_tool();
        let result = pipeline.execute(&call(json!({ "note": "hello" })));
        assert_eq!(result, Ok(json!(TEXT)));
        let asked = policy.requests();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].action, NAME);
    }

    #[test]
    fn E02_C16_the_test_tool_is_refused_like_any_other_when_the_policy_says_no() {
        let engine: Arc<dyn PolicyEngine> = Arc::new(FakePolicyEngine::always(Decision::Deny));
        let pipeline = Pipeline::new(engine).with_test_tool();
        let result = pipeline.execute(&call(json!({ "note": "hello" })));
        assert_eq!(result, Err(ToolError::Denied));
    }
}
