# P0-01 Tasks

Epic issue: #6 · Plan: [PLAN.md](PLAN.md) · Evidence: [EVIDENCE.md](EVIDENCE.md)

Single place for sub-task state. Marks: `[ ]` open · `[x]` merged into `develop` · `[~]` dropped (reason on the line). Update the line **in the PR that completes the sub-task**. IDs are never reused or renumbered; new sub-tasks get the next free number. The last item is always **Epic acceptance**.

Line format (checked by `scripts/plan-check.sh`):
`- [ ] **<ID>.<n>** Title — <Tier> — issue #<n> — PR #<n> — deps: <IDs or none>`

- [x] **P0-01.1** Rust warm-up and vault/policy core prototype — T-Core — issue #18 — PR #26 — deps: none
  - acceptance: prototype runs with tests; lessons recorded; keep-or-delete decision noted
- [x] **P0-01.2** A20: Secure Enclave and biometric Keychain with own certificate — T-Sec — issue #19 — PR #59 — deps: none
  - acceptance: result and exact conditions recorded; ADR drafted for vault key protection
- [~] **P0-01.3** A9: tiny model selection — T-Core — issue #20 — PR - — deps: none — dropped: moved to P1-03
  - acceptance: comparison table, recommendation, licenses checked
- [~] **P0-01.4** A13/A14: pure-Rust git and SSH library maturity — T-Core — issue #21 — PR - — deps: none — dropped: split: git to P1-04, SSH to P2-03, cryptography to P0-01.8
  - acceptance: findings per library; recommendation incl. need for a recorded exception
- [~] **P0-01.5** A11: document extractor libraries — T-Core — issue #22 — PR - — deps: none — dropped: moved to P1-06
  - acceptance: measured text order, tables and Turkish characters; recommendation
- [~] **P0-01.6** Context builder golden corpus and replay test design (T0/T1) — T-Core — issue #23 — PR - — deps: none — dropped: moved to P0-09
  - acceptance: corpus format and replay test design documented for P0-09
- [x] **P0-01.8** A14 (crypto part): cryptography and TLS libraries — T-Sec — issue #29 — PR #60 — deps: none
  - acceptance: findings and recommendation recorded (incl. whether SQLCipher builds with the chosen crypto library); ADR drafted incl. need for a recorded exception
- [x] **P0-01.9** Plugin process isolation on macOS (no network, restricted file view) — T-Sec — issue #33 — PR #61 — deps: none
  - acceptance: what works with the project's own certificate and what does not, measured; ADR drafted for the isolation mechanism incl. fallback and its effect on invariant 4
- [x] **P0-01.7** Epic acceptance: trials recorded as ADRs — T-Docs — issue #24 — PR #62 — deps: all above
  - acceptance: ADRs or no-decision notes for A20, A14 (crypto part) and plugin isolation; spikes removed or archived; plan-report summary quoted; epic row set to done; this PR closes the epic issue
