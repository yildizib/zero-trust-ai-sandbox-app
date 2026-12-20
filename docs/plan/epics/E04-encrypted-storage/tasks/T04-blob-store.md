---
id: T04
epic: E04
title: Store large content
status: created
issue:
branch:
pr:
---
## Goal
Large outputs do not bloat the database and stay encrypted.

## Acceptance criteria
- E04-C13: A blob is readable only with the key of its project.
- E04-C14: The same content stored twice in a project is kept once.
- E04-C15: The same content in two projects has different identifiers.
- E04-C16: A changed byte in a blob is detected on reading.

## Out of scope
- Storage and artifacts for the user (why: Phase 1)

## Notes
Design 2.15, 2.18.
