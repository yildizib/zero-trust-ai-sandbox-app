---
id: T08
epic: E10
title: Recover after a crash
status: created
issue:
branch:
pr:
---
## Goal
A crash never repeats an action.

## Acceptance criteria
- E10-C25: After a crash at any of the nine steps the session is rebuilt from its events.
- E10-C26: A write call that was running is marked as unknown result and is not repeated.
- E10-C27: The user and the model are told about it.

## Out of scope
- Repairing a damaged database (why: backup, Phase 1)

## Notes
Design 2.13; K134.
