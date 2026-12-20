---
id: T01
epic: E05
title: Write the filter pipeline
status: created
issue:
branch:
pr:
---
## Goal
All content passes the same steps at four crossing points.

## Acceptance criteria
- E05-C1: User input, model request, tool output and outgoing request all pass the filter.
- E05-C2: When the filter fails, the content is not stored and no model call is made.
- E05-C3: A large text is cut to head, tail and the number of skipped characters, with the note at the start.
- E05-C4: Terminal control sequences and invisible Unicode characters are removed or made visible.
- E05-C5: A new detector is added by its own file and one registration line.

## Out of scope
- output.expand (why: Phase 1)

## Notes
Design 3.4; K47, K118, K131.
