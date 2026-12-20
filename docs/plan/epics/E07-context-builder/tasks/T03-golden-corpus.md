---
id: T03
epic: E07
title: Add the golden corpus and replay test
status: created
issue:
branch:
pr:
---
## Goal
An unintended change of the context is noticed at once.

## Acceptance criteria
- E07-C8: Every stage has a golden fixture; a changed byte fails the test.
- E07-C9: Replaying the recorded sessions gives byte-identical requests.
- E07-C10: The set of active stages is fixed at session start and recorded as an event.

## Out of scope
- Quality comparison between models (why: needs use first)

## Notes
Design 2.14; K122.
