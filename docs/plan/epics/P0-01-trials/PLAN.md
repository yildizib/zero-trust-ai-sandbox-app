# P0-01 Trials: close the open decisions that gate Phase 0

- Phase: 0  ·  Highest tier: T-Sec (tier is set per sub-task)
- Epic issue: #6 (tracking only, no branch)  ·  Status: in-progress
- Depends on: none  ·  Blocked by: none
- Related: brainstorm part 4 ("trials before starting"), part 5 (A14, A20) and 3.7, ADR 0001, 0002, 0005

## Goal

After this epic the open decisions that gate the Phase 0 vault and proxy are answered by small, measured experiments and recorded as ADRs (or as explicit no-decision notes). The trial code is throwaway; only the findings stay.

## Scope

In scope:
- Rust warm-up with a throwaway vault and policy-decision prototype (outside the Cargo workspace, in `spikes/`).
- A20: Secure Enclave and biometric Keychain with the project's own certificate.
- A14, cryptography half: cryptography and TLS libraries for the vault and the proxy (incl. the SQLCipher build).
- Plugin process isolation on macOS: no network and a restricted file view at OS level, with the project's own certificate (brainstorm 2.11, 3.7); gates P0-15.

Out of scope:
- Production code, the Cargo workspace and CI stages (P0-02).
- Trials needed later: A9 (P1-03), A11 (P1-06), A13 (P1-04), SSH half of A14 (P2-03), golden corpus (P0-09).

## Design notes

- Spikes live in `spikes/<name>/`, are not part of the workspace, ship nowhere, and are removed or archived in the Epic acceptance sub-task.
- Use only synthetic data; never real secrets, accounts or personal documents.
- Each decision that changes the architecture or the dependency policy is an ADR (`docs/architecture/decisions/`), proposed first and accepted by the maintainer.

## Acceptance criteria

- [ ] Each trial has measured results in EVIDENCE.md (what was run, what was measured, what it means).
- [ ] Each of A20, A14 (crypto part) and plugin isolation is an accepted or rejected ADR, or an explicit written no-decision with the reason.
- [ ] No spike code remains in `develop` except what the maintainer explicitly archives.
- [ ] `scripts/plan-report.sh` shows no FAIL for this epic.

## Security and quality

- Invariants touched (docs/architecture/principles.md): none directly; the trials inform vault, key protection and dependency policy.
- Required tests: each trial states its own measurable criteria; no coverage thresholds for throwaway code.
- Risks and mitigations: A20 may fail (see PLAN.md section 5); the result is then an ADR with a fallback, not a silent downgrade.

## Sub-task breakdown

See [TASKS.md](TASKS.md). Changes to the breakdown are made there; the last sub-task is always **Epic acceptance**.
