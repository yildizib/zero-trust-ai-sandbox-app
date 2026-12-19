---
id: T06
epic: E13
title: End-to-end scenario tests and interface lessons
status: created
issue:
branch:
pr: 
legacy_id: P0-13.6
legacy_issue: 49
tier: T-Core
depends_on: E13-T05
---

## Goal

Scripted end-to-end scenario through the real UI shell (UI driver or equivalent): allowed call, denied call, reconnect. Write down every place the interfaces felt wrong as input for P0-03.

## Acceptance criteria
- E13-C17: scenario suite runs locally and in CI (or the reason it cannot yet run in CI is recorded)
- E13-C18: lessons list in EVIDENCE.md with a proposal per item

## Out of scope

See the epic scope.

## Tests required

The suite itself.

## Notes

Context: K130: this suite becomes the contract that stabilizes interfaces (QA 3.5).

Security notes: None beyond the slice.

Tier: T-Core. Migrated from P0-13.6 (old issue #49, closed unmigrated).
