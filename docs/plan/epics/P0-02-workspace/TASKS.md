# P0-02 Tasks

Epic issue: #7 · Plan: [PLAN.md](PLAN.md) · Evidence: [EVIDENCE.md](EVIDENCE.md)

Single place for sub-task state. Marks: `[ ]` open · `[x]` merged into `develop` · `[~]` dropped (reason on the line). Update the line **in the PR that completes the sub-task**. IDs are never reused or renumbered; new sub-tasks get the next free number. The last item is always **Epic acceptance**.

Line format (checked by `scripts/plan-check.sh`):
`- [ ] **<ID>.<n>** Title — <Tier> — issue #<n> — PR #<n> — deps: <IDs or none>`

- [ ] **P0-02.1** Cargo workspace, toolchain and lint baseline — T-Core — issue #35 — PR - — deps: none
  - acceptance: fmt, clippy and tests run via check.sh on a minimal member; unsafe forbidden; a `spikes/` directory, if any, excluded; CODING proposals confirmed
  - tests: smoke test; check.sh shows the Rust stages running
- [ ] **P0-02.2** Module map: packages and their single tasks — T-Core — issue #36 — PR - — deps: P0-02.1
  - acceptance: skeletons for types, ports, vault, policy, filter, proxy, app; module map document covers the whole brainstorm package table
  - tests: compile-only smoke tests
- [ ] **P0-02.3** Dependency-direction check in the build — T-Core — issue #37 — PR - — deps: P0-02.2
  - acceptance: passes on the workspace; fixtures fail for a forbidden edge, a cycle and a network crate outside proxy
  - tests: negative fixtures; mutation check on the rule file
- [ ] **P0-02.4** TypeScript workspace and quality scripts — T-UI — issue #38 — PR - — deps: none
  - acceptance: format, lint, types, build, test pass via check.sh; ESLint blocks fs and vault imports; install scripts disabled
  - tests: Vitest smoke; failing ESLint fixture
- [ ] **P0-02.5** Dependency policy gates: licenses, advisories, sources, vendoring — T-Core — issue #39 — PR - — deps: P0-02.1, P0-02.4
  - acceptance: deny, audit and npm audit pass; offline build works from vendored sources; disallowed license rejected once
  - tests: negative license case recorded in EVIDENCE
- [ ] **P0-02.6** CI: Rust and TypeScript stages on three platforms — T-Core — issue #40 — PR - — deps: P0-02.3, P0-02.5
  - acceptance: green on macOS, Linux and Windows; forbidden edge fails CI on a scratch branch; gitleaks on the diff; merge hold (.github)
  - tests: negative scratch PR, closed unmerged
- [ ] **P0-02.7** Epic acceptance: workspace and gates verified — T-Docs — issue #41 — PR - — deps: all above
  - acceptance criteria in PLAN.md verified, EVIDENCE.md complete, plan-report summary quoted, row in docs/plan/TASKS.md set to `done`; this PR closes the epic issue (`Closes #41, Closes #7`)
