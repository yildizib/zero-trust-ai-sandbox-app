---
id: T05
epic: E03
title: Session lifecycle hooks
status: created
issue:
branch:
pr: 
legacy_id: P0-03.5
legacy_issue: 55
tier: T-Core
depends_on: E03-T04
---

## Goal

The six hook points of K127 (session start, before model call, after tool result, turn end, idle, close), the strategy trait, fixed order from the registry, crash isolation and the restrictions.

## Acceptance criteria
- E03-C12: hook points fire in the fixed order
- E03-C13: a strategy can only write events or request a defined session action
- E03-C14: a panicking strategy is skipped, an event is written, the session continues
- E03-C15: a strategy cannot start a tool call

## Out of scope

See the epic scope.

## Tests required

Order test; panic isolation test; test or type-level proof that a strategy has no tool-call handle.

## Notes

Context: K127, 2.13.

Security notes: Hooks never carry security decisions (K127); policy, filter and audit stay in the pipeline.

Tier: T-Core. Migrated from P0-03.5 (old issue #55, closed unmigrated).
