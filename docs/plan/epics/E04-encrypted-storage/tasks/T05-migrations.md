---
id: T05
epic: E04
title: Version the schema per module
status: created
issue:
branch:
pr:
---
## Goal
The schema can change without losing old conversations.

## Acceptance criteria
- E04-C17: Migrations of a module run in order and exactly once.
- E04-C18: A failed migration leaves the database as it was.
- E04-C19: A copy is made before a migration and can be opened.
- E04-C20: An event written with an old schema version is read in the new form.

## Out of scope
- Going back to an older version (why: migrations only go forward)

## Notes
Design 2.15; K128.
