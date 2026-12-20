---
id: T04
epic: E07
title: Mark and measure the cache
status: created
issue:
branch:
pr:
---
## Goal
Savings are measured, not assumed.

## Acceptance criteria
- E07-C11: The Anthropic adapter marks the layer borders; the OpenAI adapter sends a random project key that does not identify the project.
- E07-C12: Cache reads and writes are stored per call and summed per session.
- E07-C13 [manual]: You accepted the record of the A24 measurement: does leaving out old thinking content break the cache.

## Out of scope
- Cache screen (why: Phase 1)

## Notes
Design 2.14; K115, A24.
