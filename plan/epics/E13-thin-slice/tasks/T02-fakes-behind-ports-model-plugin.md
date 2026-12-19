---
id: T02
epic: E13
title: Fakes behind ports: model, plugin, policy, event log
status: created
issue:
branch:
pr: 
legacy_id: P0-13.2
legacy_issue: 45
tier: T-Core
depends_on: E13-T01
---

## Goal

Port traits for model provider, plugin call, policy decision and event log in the ports package, plus fake implementations in test-support code. Fake policy returns allow or deny from a fixed table.

## Acceptance criteria
- E13-C4: each port has a fake that scripts a scenario
- E13-C5: fakes are unreachable from a release build (build check)
- E13-C6: package dependencies follow the module map

## Out of scope

See the epic scope.

## Tests required

Unit tests per fake; build check that a release build does not link them.

## Notes

Context: K117 (arrive at the interface, not the module), K130.

Security notes: Fakes must fail closed: an unknown call is denied.

Tier: T-Core. Migrated from P0-13.2 (old issue #45, closed unmigrated).
