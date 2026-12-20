//! Test doubles for the ports of the orchestrator.

use std::sync::Mutex;

use serde_json::Value;

use crate::{ToolCall, ToolError, ToolExecutor};

/// Gives every call the same result and remembers the calls.
pub struct FakeToolExecutor {
    result: Result<Value, ToolError>,
    calls: Mutex<Vec<ToolCall>>,
}

impl FakeToolExecutor {
    /// An executor whose calls always return `value`.
    pub fn returning(value: Value) -> Self {
        Self {
            result: Ok(value),
            calls: Mutex::new(Vec::new()),
        }
    }

    /// An executor whose calls always fail with `error`.
    pub fn failing(error: ToolError) -> Self {
        Self {
            result: Err(error),
            calls: Mutex::new(Vec::new()),
        }
    }

    /// The calls made so far, in order.
    pub fn calls(&self) -> Vec<ToolCall> {
        // A test that panicked while holding the lock must not hide the real failure.
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl ToolExecutor for FakeToolExecutor {
    fn execute(&self, call: &ToolCall) -> Result<Value, ToolError> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(call.clone());
        self.result.clone()
    }
}
