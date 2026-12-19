---
id: T06
epic: E03
title: Contract tests and freeze record
status: created
issue:
branch:
pr: 
legacy_id: P0-03.6
legacy_issue: 56
tier: T-Core
depends_on: E03-T03, E03-T05
---

## Goal

Golden serialization tests across the three platforms, the compatibility rule, and a short freeze record: what is frozen, what is provisional and which epic owns each remaining port.

## Acceptance criteria
- E03-C16: golden tests pass on macOS, Linux and Windows
- E03-C17: freeze record lists every port with owner epic
- E03-C18: changing a frozen type without an ADR fails review (rule written in the record)

## Out of scope

See the epic scope.

## Tests required

Golden tests.

## Notes

Context: 2.10 rule 5, QA 3.5 and 3.7.

Security notes: None beyond the above.

Tier: T-Core. Migrated from P0-03.6 (old issue #56, closed unmigrated).
