---
id: T01
epic: E01
title: Rust warm-up and vault/policy core prototype
status: completed
issue:
branch:
pr: 26
legacy_id: P0-01.1
legacy_issue: 18
tier: T-Core
depends_on: 
---

## Goal

Throwaway prototype of a vault (sign/use without revealing a secret) and a tiny policy decision function in spikes/, outside the Cargo workspace. Learn the Rust toolchain on the target stack.

## Acceptance criteria
- E01-C1: Prototype runs with tests; lessons and API shape notes recorded in EVIDENCE.md
- E01-C2: Decision on keeping or deleting the spike recorded

## Out of scope

See the epic scope.

## Notes

Context: Brainstorm part 4 (trials before starting); ADR 0001, 0002, 0005.

Security notes: Trial code is throwaway and lives outside the workspace; no real secrets, personal data or local paths. Result is recorded in EVIDENCE.md and, if it decides something, in an ADR.

Tier: T-Core. Migrated from P0-01.1 (old issue #18, closed unmigrated).
