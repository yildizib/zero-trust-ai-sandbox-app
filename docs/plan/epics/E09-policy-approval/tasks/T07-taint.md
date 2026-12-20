---
id: T07
epic: E09
title: Track tainted sessions
status: created
issue:
branch:
pr:
---
## Goal
Foreign content makes the next outgoing action more careful.

## Acceptance criteria
- E09-C29: A result of a command marked as tainting sets the taint before the model sees it.
- E09-C30: If setting the taint fails, the result is not given to the model.
- E09-C31: The taint is never removed within a session.
- E09-C32: In a tainted session R2 to a listed target goes through the outbox and to a new target asks.

## Out of scope
- The final source list (why: A7, with the first real sources)

## Notes
Design 2.13, 3.3.
