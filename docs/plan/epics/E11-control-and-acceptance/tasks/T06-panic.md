---
id: T06
epic: E11
title: Add the panic button
status: created
issue:
branch:
pr:
---
## Goal
One action stops everything.

## Acceptance criteria
- E11-C18: Panic pauses all sessions, locks the vault and empties the outbox.
- E11-C19: It works while a call is running and while an approval window is open.
- E11-C20: It is written to the audit log.

## Out of scope
- Lost device plan (why: part of the backup, Phase 1)

## Notes
Design 3.15.
