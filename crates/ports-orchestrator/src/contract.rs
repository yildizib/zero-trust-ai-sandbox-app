//! Contract of the tool executor: what every implementation, the fake and the real one, must do.
//!
//! The suites take a function that builds the implementation, so the same checks run on both
//! sides (E02-C23). A failed check panics: this is test support, not product code.
#![allow(clippy::unwrap_used, clippy::expect_used)] // a failed check must stop the test

use serde_json::Value;

use crate::{ToolCall, ToolError, ToolExecutor};

/// The executor built for a scenario and the call that leads to its outcome.
pub type Scenario = (Box<dyn ToolExecutor>, ToolCall);

/// The call gets "expected", and gets it again when it is made twice: an error does not stop
/// the executor and a result does not depend on an earlier call.
pub fn gives(make: impl Fn() -> Scenario, expected: &Result<Value, ToolError>) {
    let (executor, call) = make();
    assert_eq!(&executor.execute(&call), expected);
    assert_eq!(&executor.execute(&call), expected);
}

/// The error codes the model sees are fixed.
pub fn codes_are_fixed() {
    let codes = [
        (ToolError::Denied, "denied"),
        (ToolError::NeedsApproval, "needs_approval"),
        (ToolError::InvalidArgs, "invalid_args"),
        (ToolError::Timeout, "timeout"),
        (ToolError::PluginCrash, "plugin_crash"),
    ];
    for (error, code) in codes {
        assert_eq!(error.code(), code);
        assert_eq!(error.to_string(), code);
    }
}
