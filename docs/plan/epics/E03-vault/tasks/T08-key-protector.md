---
id: T08
epic: E03
title: Add the key protector interface
status: created
issue:
branch:
pr:
---
## Goal
Hardware protection can be added later without touching the vault.

## Acceptance criteria
- E03-C29: The vault works with password and recovery slots when no hardware protector exists.
- E03-C30: The app reports the missing hardware protection; it never claims it.
- E03-C31: A test protector can be added and removed as a third slot without changing the other slots.

## Out of scope
- The macOS implementation (why: needs the Apple developer membership)

## Notes
Design 2.24, 3.6; A20.
