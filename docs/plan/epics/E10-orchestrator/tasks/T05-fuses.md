---
id: T05
epic: E10
title: Add fuses
status: created
issue:
branch:
pr:
---
## Goal
A runaway session stops by itself.

## Acceptance criteria
- E10-C15: The session pauses at the limit of tool calls per turn (25) and per session.
- E10-C16: The spending limits of E06 also stop a session in the middle of a tool loop, before the next call is sent.
- E10-C17: It pauses after the set number of refusals in a row and after unusually many reads.
- E10-C18: The pause shows which fuse it was.

## Out of scope
- Limits per sub-agent (why: Phase 3)

## Notes
Design 2.13; K21.
