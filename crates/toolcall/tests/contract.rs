//! The tool executor port keeps its contract on both sides (E02-T07, E02-C23).
#![allow(non_snake_case)] // criterion IDs in test names

use std::sync::Arc;

use ports_orchestrator::contract::{Scenario, codes_are_fixed, gives};
use ports_orchestrator::fakes::FakeToolExecutor;
use ports_orchestrator::{ToolCall, ToolError};
use ports_trust::Decision;
use ports_trust::fakes::FakePolicyEngine;
use serde_json::{Value, json};
use toolcall::{Kind, Pipeline, Schema, Tool};
use types::SessionId;

struct Fixed(Schema);

impl Tool for Fixed {
    fn name(&self) -> &str {
        "test.fixed"
    }

    fn schema(&self) -> &Schema {
        &self.0
    }

    fn run(&self, _arguments: &Value) -> Result<Value, ToolError> {
        Ok(json!("done"))
    }
}

fn call(name: &str, arguments: Value) -> ToolCall {
    ToolCall {
        session: SessionId(1),
        name: name.to_owned(),
        arguments,
    }
}

fn good() -> ToolCall {
    call("test.fixed", json!({ "note": "x" }))
}

fn real(decision: Decision, call: ToolCall) -> Scenario {
    let tool = Fixed(Schema::new().required("note", Kind::String));
    let pipeline = Pipeline::new(Arc::new(FakePolicyEngine::always(decision))).with_tool(tool);
    (Box::new(pipeline), call)
}

#[test]
fn E02_C23_the_error_codes_are_fixed() {
    codes_are_fixed();
}

#[test]
fn E02_C23_the_fake_executor_keeps_the_contract() {
    let result = Ok(json!("done"));
    gives(
        || (Box::new(FakeToolExecutor::returning(json!("done"))), good()),
        &result,
    );
    for error in [
        ToolError::Denied,
        ToolError::NeedsApproval,
        ToolError::InvalidArgs,
        ToolError::Timeout,
        ToolError::PluginCrash,
    ] {
        gives(
            || (Box::new(FakeToolExecutor::failing(error)), good()),
            &Err(error),
        );
    }
}

#[test]
fn E02_C23_the_pipeline_keeps_the_contract() {
    gives(|| real(Decision::Allow, good()), &Ok(json!("done")));
    gives(|| real(Decision::Deny, good()), &Err(ToolError::Denied));
    gives(
        || real(Decision::Ask, good()),
        &Err(ToolError::NeedsApproval),
    );
    let bad = call("test.fixed", json!({ "note": 5 }));
    gives(
        || real(Decision::Allow, bad.clone()),
        &Err(ToolError::InvalidArgs),
    );
    let unknown = call("files.write", json!({}));
    gives(
        || real(Decision::Allow, unknown.clone()),
        &Err(ToolError::Denied),
    );
}
