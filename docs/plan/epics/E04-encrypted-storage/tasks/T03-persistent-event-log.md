---
id: T03
epic: E04
title: Store the event log
status: created
issue:
branch:
pr:
---
## Goal
The event log of E02 keeps its contract and survives restarts.

## Acceptance criteria
- E04-C9: The contract tests of the event log port pass for the stored version.
- E04-C10: After a restart a session shows the same events in the same order.
- E04-C11: A module's table change and its event are both stored or both absent after a simulated crash.
- E04-C12: On start a module that is behind the event log catches up and reaches the same state.

## Out of scope
- Search (why: Phase 1)

## Notes
K128, K134.
