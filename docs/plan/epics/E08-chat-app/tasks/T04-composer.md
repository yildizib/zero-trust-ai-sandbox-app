---
id: T04
epic: E08
title: Add composer, model choice and counters
status: created
issue:
branch:
pr:
---
## Goal
The user sees which model answers, what it costs and how full the context is.

## Acceptance criteria
- E08-C13: The model can be chosen per session, and a model not allowed for the data class cannot be chosen.
- E08-C14: Tokens, estimated cost and fill level are updated after each answer.
- E08-C15: The fill level changes its look when the soft limit is passed.
- E08-C16: Stop ends the answer and 'continue' goes on from there.
- E08-C17: A change that resets the cache says so before it is applied.

## Out of scope
- Attachments (why: text files are T09, the rest is Phase 1)

## Notes
Design 2.14, 2.19.
