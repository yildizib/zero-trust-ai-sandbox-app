---
id: T01
epic: E03
title: Review of slice types and freeze of ids, timestamps and the event envelope
status: created
issue:
branch:
pr: 
legacy_id: P0-03.1
legacy_issue: 51
tier: T-Core
depends_on: 
---

## Goal

Go through the interface lessons of P0-13, fix the shared types, and freeze the persistent id and timestamp on every record (K108), the event envelope (id, session, sequence, time, type name, schema version) and the schema versioning rule.

## Acceptance criteria
- E03-C1: lessons from P0-13 are each resolved or recorded as deferred
- E03-C2: envelope and id types are final and documented
- E03-C3: versioning rule written down

## Out of scope

See the epic scope.

## Tests required

Serialization golden test; property test that ids are unique and opaque.

## Notes

Context: K108 (permanent id and timestamp), K128 (envelope in the shared package), 2.10 rule 5 (versioning at file and process boundaries).

Security notes: Ids must not be derived from secrets or personal data (CODING 2.3).

Tier: T-Core. Migrated from P0-03.1 (old issue #51, closed unmigrated).
