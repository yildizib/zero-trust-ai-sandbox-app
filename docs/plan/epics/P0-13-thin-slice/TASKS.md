# P0-13 Tasks

Epic issue: #28 · Plan: [PLAN.md](PLAN.md) · Evidence: [EVIDENCE.md](EVIDENCE.md)

Single place for sub-task state. Marks: `[ ]` open · `[x]` merged into `develop` · `[~]` dropped (reason on the line). Update the line **in the PR that completes the sub-task**. IDs are never reused or renumbered; new sub-tasks get the next free number. The last item is always **Epic acceptance**.

Line format (checked by `scripts/plan-check.sh`):
`- [ ] **<ID>.<n>** Title — <Tier> — issue #<n> — PR #<n> — deps: <IDs or none>`

- [ ] **P0-13.1** Provisional types and the common model message format — T-Core — issue #44 — PR - — deps: none
  - acceptance: types cover text, tool call, tool result, usage and stream events; sample streams of both families parse into the format; fields lost are listed; documented as provisional
  - tests: Round-trip and fixture tests for both stream shapes.
- [ ] **P0-13.2** Fakes behind ports: model, plugin, policy, event log — T-Core — issue #45 — PR - — deps: P0-13.1
  - acceptance: each port has a fake that scripts a scenario; fakes are unreachable from a release build (build check); package dependencies follow the module map
  - tests: Unit tests per fake; build check that a release build does not link them.
- [ ] **P0-13.3** Session loop and nine-step tool-call pipeline skeleton — T-Core — issue #46 — PR - — deps: P0-13.2
  - acceptance: session state machine covers idle, building context, answering, evaluating tools, running, paused; steps run in fixed order; a test fails if one is skipped or reordered; every state change and tool step writes an event
  - tests: Order test, state-transition tests, an adversarial test where a fake plugin returns a malformed result.
- [ ] **P0-13.4** Tauri shell, command list and event channel with generated types — T-UI — issue #47 — PR - — deps: P0-13.3
  - acceptance: only listed commands are callable; the permission file lists exactly them; events carry sequence numbers; reconnect replays missing events once; TypeScript types are generated, not hand-written; a stale type fails the build; CSP forbids remote loads
  - tests: Command-list test; replay test; build check for generated types.
- [ ] **P0-13.5** Minimal chat UI with folded tool cards and TR/EN resources — T-UI — issue #48 — PR - — deps: P0-13.4
  - acceptance: a message round trip displays tool cards with status; language switch changes all visible text; no hardcoded UI strings (lint rule or test)
  - tests: Component tests; string-resource completeness test.
- [ ] **P0-13.6** End-to-end scenario tests and interface lessons — T-Core — issue #49 — PR - — deps: P0-13.5
  - acceptance: scenario suite runs locally and in CI (or the reason it cannot yet run in CI is recorded); lessons list in EVIDENCE.md with a proposal per item
  - tests: The suite itself.
- [ ] **P0-13.7** Epic acceptance: thin end-to-end slice with fakes verified — T-Docs — issue #50 — PR - — deps: all above
  - acceptance criteria in PLAN.md verified, EVIDENCE.md complete, plan-report summary quoted, row in docs/plan/TASKS.md set to `done`; this PR closes the epic issue (`Closes #50, Closes #28`)
