---
id: T02
epic: E03
title: Reserved places: session, grants, budget and policy context
status: created
issue:
branch:
pr: 
legacy_id: P0-03.2
legacy_issue: 52
tier: T-Core
depends_on: E03-T01
---

## Goal

Session origin (user, scheduled, child), parent-session link, grant set as an explicit narrowable object, nestable budget, and the user-present fact in the policy context.

## Acceptance criteria
- E03-C4: each item is a type or field with a default and a test that exercises it
- E03-C5: narrowing a grant set can only shrink it (test)

## Out of scope

See the epic scope.

## Tests required

Property test: a narrowed grant set is a subset; budget split never exceeds the parent.

## Notes

Context: K108 first rows, Phase 3 and 5 needs.

Security notes: A child can never gain authority; tested.

Tier: T-Core. Migrated from P0-03.2 (old issue #52, closed unmigrated).
