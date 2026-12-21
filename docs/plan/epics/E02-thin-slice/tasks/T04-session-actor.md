---
id: T04
epic: E02
title: Write the session actor
status: completed
issue: 112
branch: feature/112/session-actor
pr: 113
---
## Goal
A session runs in its own task and moves only through defined states.

## Acceptance criteria
- E02-C10: A text answer leads from idle through building context and answering back to idle.
- E02-C11: A tool call leads through evaluating and running back to building context.
- E02-C12: Stop ends a running answer, keeps the partial text and leaves the session paused.
- E02-C13: Every state change is an event.

## Out of scope
- Approval and outbox states (why: E10)

## Notes
Design 2.13; K124.
