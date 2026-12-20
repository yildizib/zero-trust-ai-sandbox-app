---
id: T06
epic: E10
title: Run calls in parallel and cancel them
status: created
issue:
branch:
pr:
---
## Goal
Reads are fast, writes keep their order, stop means stop.

## Acceptance criteria
- E10-C19: Reads run at the same time; writes run one by one in the given order.
- E10-C20: Each call gets its own policy decision, and reads go on while another call waits for approval.
- E10-C21: Stop cancels running calls, ends those that do not react in time and removes waiting outbox entries of the turn.

## Out of scope
- Parallel calls for models that do not support them (why: switched off by capability)

## Notes
Design 2.13; K20.
