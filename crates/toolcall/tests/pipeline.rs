//! Acceptance tests of the tool call pipeline (E02-T05).
#![allow(non_snake_case)] // criterion IDs in test names

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ports_orchestrator::{ToolCall, ToolError, ToolExecutor};
use ports_trust::fakes::FakePolicyEngine;
use ports_trust::{Decision, PolicyEngine};
use serde_json::{Value, json};
use toolcall::{Kind, Pipeline, Schema, Tool};
use types::SessionId;

const SESSION: SessionId = SessionId(7);

fn call(name: &str, arguments: Value) -> ToolCall {
    ToolCall {
        session: SESSION,
        name: name.to_owned(),
        arguments,
    }
}

/// A tool that counts how often it ran.
struct Counting {
    runs: Arc<AtomicUsize>,
    schema: Schema,
}

impl Counting {
    fn new() -> (Self, Arc<AtomicUsize>) {
        let runs = Arc::new(AtomicUsize::new(0));
        let tool = Self {
            runs: Arc::clone(&runs),
            schema: Schema::new()
                .required("path", Kind::String)
                .optional("limit", Kind::Integer),
        };
        (tool, runs)
    }
}

impl Tool for Counting {
    fn name(&self) -> &str {
        "files.read"
    }

    fn schema(&self) -> &Schema {
        &self.schema
    }

    fn run(&self, _arguments: &Value) -> Result<Value, ToolError> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        Ok(json!("done"))
    }
}

fn pipeline(decision: Decision) -> (Pipeline, Arc<FakePolicyEngine>, Arc<AtomicUsize>) {
    let policy = Arc::new(FakePolicyEngine::always(decision));
    let (tool, runs) = Counting::new();
    let engine: Arc<dyn PolicyEngine> = policy.clone();
    (Pipeline::new(engine).with_tool(tool), policy, runs)
}

#[test]
fn E02_C14_arguments_that_do_not_match_the_schema_are_refused_and_the_tool_does_not_run() {
    let (pipeline, policy, runs) = pipeline(Decision::Allow);
    let bad = [
        json!({}),
        json!({ "path": 5 }),
        json!({ "path": "a", "limit": "ten" }),
        json!({ "path": "a", "extra": true }),
        json!(["a"]),
        json!("a"),
        Value::Null,
    ];
    for arguments in bad {
        let result = pipeline.execute(&call("files.read", arguments.clone()));
        assert_eq!(result, Err(ToolError::InvalidArgs), "{arguments}");
    }
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(
        policy.requests().is_empty(),
        "the policy is asked only about calls with valid arguments"
    );
}

#[test]
fn E02_C14_arguments_that_match_the_schema_reach_the_tool() {
    let (pipeline, _, runs) = pipeline(Decision::Allow);
    for arguments in [json!({ "path": "a" }), json!({ "path": "a", "limit": 3 })] {
        assert_eq!(
            pipeline.execute(&call("files.read", arguments)),
            Ok(json!("done"))
        );
    }
    assert_eq!(runs.load(Ordering::SeqCst), 2);
}

#[test]
fn E02_C15_a_call_without_an_allow_rule_is_refused_and_the_tool_does_not_run() {
    let cases = [
        (Decision::Deny, ToolError::Denied),
        (Decision::Ask, ToolError::NeedsApproval),
    ];
    for (decision, expected) in cases {
        let (pipeline, policy, runs) = pipeline(decision);
        let result = pipeline.execute(&call("files.read", json!({ "path": "a" })));
        assert_eq!(result, Err(expected), "{decision:?}");
        assert_eq!(runs.load(Ordering::SeqCst), 0, "{decision:?}");
        let asked = policy.requests();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].session, SESSION);
        assert_eq!(asked[0].action, "files.read");
    }
}

#[test]
fn E02_C15_a_tool_nobody_registered_is_refused_without_asking_the_policy() {
    let (pipeline, policy, runs) = pipeline(Decision::Allow);
    let result = pipeline.execute(&call("shell.run", json!({ "cmd": "ls" })));
    assert_eq!(result, Err(ToolError::Denied));
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(policy.requests().is_empty());
}
