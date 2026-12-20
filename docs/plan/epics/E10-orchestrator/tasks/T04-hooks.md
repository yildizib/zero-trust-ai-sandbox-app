---
id: T04
epic: E10
title: Add lifecycle hooks
status: created
issue:
branch:
pr:
---
## Goal
New session behaviour is added without opening the session code.

## Acceptance criteria
- E10-C12: Each of the six hooks calls its registered strategies in the fixed order.
- E10-C13: A strategy that crashes is skipped, recorded, and the session continues.
- E10-C14: A strategy cannot start a tool call.

## Out of scope
- Strategies of Phase 1 (why: they need memory and tasks)

## Notes
Design 2.13; K127.
