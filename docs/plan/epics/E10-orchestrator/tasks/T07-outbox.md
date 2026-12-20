---
id: T07
epic: E10
title: Add the outbox
status: created
issue:
branch:
pr:
---
## Goal
An outgoing action can be taken back for a short time.

## Acceptance criteria
- E10-C22: An entry runs only after the waiting time (30 seconds by default).
- E10-C23: A cancelled entry never runs and the model is told so.
- E10-C24: After a restart a waiting entry does not run without the user.

## Out of scope
- Waiting time per plugin (why: A8, with the first writing plugin)

## Notes
Design 3.2. Tested with a test-only command.
