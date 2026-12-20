---
id: T03
epic: E01
title: Define the shared types
status: completed
issue: 75
branch: feature/75/shared-types
pr: 84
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
How it is built (2026-12-20): the `types` crate only needs `serde` (with its derive macro; already in `vendor/`) and `serde_json` for the generic content. No new package was added. Identifiers are plain numbers handed out by the module that owns them; time is milliseconds since 1970 UTC, so no time library is needed. A session started by another session carries its parent inside its origin, so a child without a parent cannot exist. A derived permission set is made only with `narrow` (an intersection), and a child budget only with `take`, which removes the share from the parent. Reading an event as a type never fails with an error: `Read::Unreadable` says why, and the envelope stays as it was.
Not part of this task, although K108 reserves it: "user present" in the policy context, "later" as an approval result, the job ID in a secret's use and the tool kind "runs in a work environment". Their owners (policy, approval, vault, plugin host) define them.
