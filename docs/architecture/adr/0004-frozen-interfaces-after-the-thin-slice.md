# 0004: Interfaces frozen after the thin slice

- Status: proposed (accepted when the user approves it, E02-C24)
- Date: 2026-12-21
- Related issue: #118

## Context
ADR 0002 said the interfaces change often at first and are frozen after the thin slice. The slice (E02) ran one message through the proxy, the model adapter, the session, the tool call pipeline, the policy, the event log and the window. Five ports were used in earnest. The other ports (approval, audit log, secret matching) were not: only their fakes exist, so nothing has proven them.

## Options
1. Freeze every port now: simple to state, but it freezes guesses.
2. Freeze only the ports the slice used, with contract tests on the fake and the real side, and list what is known to be missing.
3. Freeze nothing until the vault and storage epics: no contract for the epics that follow.

## Decision
Option 2.

**Frozen** (changed only by a new decision record, together with the contract tests):
- `ports-data`: `EventLog`, `NewEvent`, `EventLogError`.
- `ports-model`: `Network`, `HttpRequest`, `HttpResponse`, `NetworkError`; `ModelClient` (`stream` and `complete`), `ModelRequest`, `Message`, `Role`, `ModelReply`, `ModelError`, `Flow`; `StreamEvent`, `StreamError`, `ToolCall` (of the model).
- `ports-trust`: `PolicyEngine`, `PolicyRequest`, `Decision`.
- `ports-orchestrator`: `ToolExecutor`, `ToolCall`, `ToolError` with its fixed codes.
- The session event types of the slice (`conversation.*`) and the way a tool result reaches the model: JSON with `trust: data`, the call ID, the name and the outcome.

**Not frozen** (the slice did not use them): `ApprovalChannel`, `AuditLog`, `SecretMatcher` and their types.

**Contract tests** (E02-C23). The suites live in `contract` modules of the ports crates (behind the test-only `fakes` feature) and take a function that builds the implementation. Each real module runs them on its fake and on itself: event log (`eventlog`), network (`proxy`), model client (`providers`), policy (`policy`), tool executor (`toolcall`). A new implementation of a frozen port must pass the same suite.

**What the slice changed** in the interfaces drafted before it:
- `ModelClient` got `stream`; the session uses it so that every part of an answer is an event before the complete text.
- `Network` was added as the one exit, taking an IP and a port (names are not resolved) and returning the whole answer.
- The event log gets its clock injected, because `NewEvent` carries no time.
- `ToolExecutor` checks and runs in one step; the pipeline order is unknown tool, schema, policy decision, run.
- A tool result is data for the model, not an instruction.
- `app::Core` gained `start_with` and `start_with_tools` so tests need no socket and no tool outside the build.
- The test tool exists only with the `test-tool` feature or under `cfg(test)`; a release build refuses the feature.

**Known gaps, not changed here.** Each is settled by the epic named, with a new decision record when it touches a frozen port:
- `Message` has no call ID and `ModelRequest` has no tool definitions; the adapter sends role "tool" without `tool_call_id` (E06 and E10).
- `Decision` has three effects; the design needs `allow_via_outbox` and `ask_strong` (E09).
- `EventEnvelope.session` is required although the design has project-level events; IDs are `u64` counters while persistent IDs are wanted; `read_as` does not convert older schema versions; `AuditEntry` lacks the project (E04).
- A message to a session that is not idle is ignored (E10).
- `Proxy::shutdown` only models "not running"; ADR 0002 says the proxy cannot be switched off. Not a port; it stays until the proxy is wired to a real stop path (E06).
- The window polls events every 250 ms and the model address and name are constants in `app-tauri` (E08, E12).

**Criteria of E03 and later.** The criteria were searched for the terms above (`vendor/`, `allow_via_outbox`, `ask_strong`, call IDs, `EventEnvelope`, `Decision`) and none contradicts the slice. A full read of every later criterion was not done; each epic checks its own criteria when it starts.

## Consequences
- The next epics build on five ports with contract tests, instead of guesses.
- A change of a frozen port needs a decision record, an update of the contract suite and a run on both sides.
- Ports that were not frozen can still change without a record, until the first epic that uses them.
