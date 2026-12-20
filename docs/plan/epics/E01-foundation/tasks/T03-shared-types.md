---
id: T03
epic: E01
title: Define the shared types
status: created
issue: 75
branch:
pr:
---
## Goal
All modules use one set of identifiers and one event envelope, with room for later phases.

## Acceptance criteria
- E01-C9: An event envelope survives a write and read with ID, session, sequence number, time, type name and schema version unchanged.
- E01-C10: An event with an unknown type or a newer schema version is read without losing its content.
- E01-C11: A session records its origin (user, scheduled, child) and an optional parent session.
- E01-C12: A derived permission set can never contain a permission that its parent lacks.
- E01-C13: The parts of a split budget can never add up to more than the parent budget.

## Out of scope
- Event types of single modules (why: each module owns its own, K128)

## Notes
Design 2.10, 2.15, section 4 (reserved places); K108.
