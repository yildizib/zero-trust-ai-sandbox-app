# P0-01 Tasks

Epic issue: #6 · Plan: [PLAN.md](PLAN.md) · Evidence: [EVIDENCE.md](EVIDENCE.md)

Single place for sub-task state. Marks: `[ ]` open · `[x]` merged into `develop` · `[~]` dropped (reason on the line). Update the line **in the PR that completes the sub-task**. IDs are never reused or renumbered; new sub-tasks get the next free number. The last item is always **Epic acceptance**.

Line format (checked by `scripts/plan-check.sh`):
`- [ ] **<ID>.<n>** Title — <Tier> — issue #<n> — PR #<n> — deps: <IDs or none>`

- [x] **P0-01.1** Rust warm-up and vault/policy core prototype — T-Core — issue #18 — PR #26 — deps: none
  - acceptance: prototype runs with tests; lessons recorded; keep-or-delete decision noted
- [ ] **P0-01.2** A20: Secure Enclave and biometric Keychain with own certificate — T-Sec — issue #19 — PR - — deps: none
  - acceptance: result and exact conditions recorded; ADR drafted for vault key protection
- [ ] **P0-01.3** A9: tiny model selection — T-Core — issue #20 — PR - — deps: none
  - acceptance: comparison table, recommendation, licenses checked
- [ ] **P0-01.4** A13/A14: pure-Rust git and SSH library maturity — T-Core — issue #21 — PR - — deps: none
  - acceptance: findings per library; recommendation incl. need for a recorded exception
- [ ] **P0-01.5** A11: document extractor libraries — T-Core — issue #22 — PR - — deps: none
  - acceptance: measured text order, tables and Turkish characters; recommendation
- [ ] **P0-01.6** Context builder golden corpus and replay test design (T0/T1) — T-Core — issue #23 — PR - — deps: none
  - acceptance: corpus format and replay test design documented for P0-09
- [ ] **P0-01.7** Epic acceptance: trials recorded as ADRs — T-Docs — issue #24 — PR - — deps: all above
  - acceptance: ADRs or no-decision notes for A9, A11, A13, A14, A20; spikes removed or archived; plan-report summary quoted; epic row set to done; this PR closes the epic issue
