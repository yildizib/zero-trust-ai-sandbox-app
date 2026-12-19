---
id: T05
epic: E02
title: Dependency policy gates: licenses, advisories, sources, vendoring
status: created
issue:
branch:
pr: 
legacy_id: P0-02.5
legacy_issue: 39
tier: T-Core
depends_on: E02-T01, E02-T04
---

## Goal

deny.toml (license allow-list, bans, sources), advisory check configuration, cargo vendor setup with source replacement and a documented update procedure, offline build check, npm audit step for production dependencies. Local commands documented; tools that are missing locally are listed with install instructions.

## Acceptance criteria
- E02-C14: cargo deny check and cargo audit pass on the workspace
- E02-C15: cargo build --offline --frozen works from the vendored sources
- E02-C16: a test dependency with a disallowed license is rejected (shown once, not committed)
- E02-C17: update procedure for vendored sources documented

## Out of scope

See the epic scope.

## Tests required

The negative license case is run and its output recorded in EVIDENCE.

## Notes

Context: K53, K100, brainstorm 3.17, ADR 0005, QA-STANDARDS 4 (cargo deny, cargo audit, npm audit). Dependencies are vendored and the build works offline.

Security notes: Supply-chain control: no silent updates. The check never fetches from the network in CI after the vendor step.

Tier: T-Core. Migrated from P0-02.5 (old issue #39, closed unmigrated).
