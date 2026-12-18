# P0-03 Tasks

Epic issue: #8 · Plan: [PLAN.md](PLAN.md) · Evidence: [EVIDENCE.md](EVIDENCE.md)

Single place for sub-task state. Marks: `[ ]` open · `[x]` merged into `develop` · `[~]` dropped (reason on the line). Update the line **in the PR that completes the sub-task**. IDs are never reused or renumbered; new sub-tasks get the next free number. The last item is always **Epic acceptance**.

Line format (checked by `scripts/plan-check.sh`):
`- [ ] **<ID>.<n>** Title — <Tier> — issue #<n> — PR #<n> — deps: <IDs or none>`

- [ ] **P0-03.1** Review of slice types and freeze of ids, timestamps and the event envelope — T-Core — issue #51 — PR - — deps: none
  - acceptance: lessons from P0-13 are each resolved or recorded as deferred; envelope and id types are final and documented; versioning rule written down
  - tests: Serialization golden test; property test that ids are unique and opaque.
- [ ] **P0-03.2** Reserved places: session, grants, budget and policy context — T-Core — issue #52 — PR - — deps: P0-03.1
  - acceptance: each item is a type or field with a default and a test that exercises it; narrowing a grant set can only shrink it (test)
  - tests: Property test: a narrowed grant set is a subset; budget split never exceeds the parent.
- [ ] **P0-03.3** Approval request format and plugin kinds — T-Sec — issue #53 — PR - — deps: P0-03.1
  - acceptance: request carries digest, number and expiry; a changed parameter invalidates it (test); defer result and job identity exist in the types; stage record and request-hash event are declared
  - tests: Tamper test on the digest; replay test on the single-use number; expiry test.
- [ ] **P0-03.4** Registry mechanism and the K125 registry tables — T-Core — issue #54 — PR - — deps: P0-03.2
  - acceptance: each registry kind exists and is empty or has a test entry; adding a test entry needs no change in existing code (demonstrated); registering outside the app package fails the dependency check
  - tests: Demonstration test; dependency-check fixture.
- [ ] **P0-03.5** Session lifecycle hooks — T-Core — issue #55 — PR - — deps: P0-03.4
  - acceptance: hook points fire in the fixed order; a strategy can only write events or request a defined session action; a panicking strategy is skipped, an event is written, the session continues; a strategy cannot start a tool call
  - tests: Order test; panic isolation test; test or type-level proof that a strategy has no tool-call handle.
- [ ] **P0-03.6** Contract tests and freeze record — T-Core — issue #56 — PR - — deps: P0-03.3, P0-03.5
  - acceptance: golden tests pass on macOS, Linux and Windows; freeze record lists every port with owner epic; changing a frozen type without an ADR fails review (rule written in the record)
  - tests: Golden tests.
- [ ] **P0-03.7** Epic acceptance: common contracts, registries and lifecycle hooks verified — T-Docs — issue #57 — PR - — deps: all above
  - acceptance criteria in PLAN.md verified, EVIDENCE.md complete, plan-report summary quoted, row in docs/plan/TASKS.md set to `done`; this PR closes the epic issue (`Closes #57, Closes #8`)
