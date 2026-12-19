---
id: E01
title: Trials: close the open decisions that gate Phase 0
status: completed
issue:
legacy_id: P0-01
phase: 0
tier: T-Sec
order: 2
depends_on: 
blocked_by: 
---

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

## Epic acceptance criteria

- [x] Each trial has measured results in evidence-notes.md (what was run, what was measured, what it means).
- [x] Each of A20, A14 (crypto part) and plugin isolation is an accepted or rejected ADR, or an explicit written no-decision with the reason.
- [x] No spike code remains in `develop` except what the maintainer explicitly archives.
- [x] `scripts/plan-report.sh` shows no FAIL for this epic.

## Security and quality

- Invariants touched (docs/architecture/principles.md): none directly; the trials inform vault, key protection and dependency policy.
- Required tests: each trial states its own measurable criteria; no coverage thresholds for throwaway code.
- Risks and mitigations: A20 may fail (see PLAN.md section 5); the result is then an ADR with a fallback, not a silent downgrade.

## Sub-tasks

- T01 Rust warm-up and vault/policy core prototype
- T02 A20: Secure Enclave and biometric Keychain with own certificate
- T08 A14 (crypto part): cryptography and TLS libraries
- T09 Plugin process isolation on macOS (no network, restricted file view)
- T07 Epic acceptance: trials recorded as ADRs

## Dropped sub-tasks (not part of the kit plan)

- E01-T03: A9: tiny model selection (reason: moved to P1-03)
- E01-T04: A13/A14: pure-Rust git and SSH library maturity (reason: split: git to P1-04, SSH to P2-03, cryptography to E01-T08)
- E01-T05: A11: document extractor libraries (reason: moved to P1-06)
- E01-T06: Context builder golden corpus and replay test design (T0/T1) (reason: moved to P0-09)

## Definition of done

Closed under the pre-kit process (all sub-tasks merged, plan-report green). Kit gate not applicable; evidence in `evidence-notes.md`.
