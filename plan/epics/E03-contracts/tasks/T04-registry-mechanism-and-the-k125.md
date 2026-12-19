---
id: T04
epic: E03
title: Registry mechanism and the K125 registry tables
status: created
issue:
branch:
pr: 
legacy_id: P0-03.4
legacy_issue: 54
tier: T-Core
depends_on: E03-T02
---

## Goal

One generic compile-time registry used for source types, policy observers, event types, context stages, detectors, environment kinds, session strategies, command manifests and UI panels. Registration happens only in the app package. Module data contract of K128: event type declaration, settings schema declaration, migration slot.

## Acceptance criteria
- E03-C9: each registry kind exists and is empty or has a test entry
- E03-C10: adding a test entry needs no change in existing code (demonstrated)
- E03-C11: registering outside the app package fails the dependency check

## Out of scope

See the epic scope.

## Tests required

Demonstration test; dependency-check fixture.

## Notes

Context: K125, K128, 2.10 (tables).

Security notes: K2 stays true: nothing registers at run time.

Tier: T-Core. Migrated from P0-03.4 (old issue #54, closed unmigrated).
