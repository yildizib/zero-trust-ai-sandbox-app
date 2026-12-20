---
id: T07
epic: E06
title: Handle errors and interrupted streams
status: created
issue:
branch:
pr:
---
## Goal
A network problem never loses text and never sends twice unnoticed.

## Acceptance criteria
- E06-C23: Rate limits and temporary errors are retried with growing pauses up to a limit.
- E06-C24: When a stream breaks, the received part is kept and can be continued.
- E06-C25: A permanent error pauses the session with its reason.

## Out of scope
- Switching to another provider on its own (why: only the user changes it)

## Notes
Design 2.17.
