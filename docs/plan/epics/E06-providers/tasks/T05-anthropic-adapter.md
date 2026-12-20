---
id: T05
epic: E06
title: Write the native Anthropic adapter
status: created
issue:
branch:
pr:
---
## Goal
A second, different vendor proves that the common format is neutral.

## Acceptance criteria
- E06-C15: The same provider contract tests pass with recorded Anthropic streams.
- E06-C16: Thinking blocks are sent back unchanged inside a tool loop.
- E06-C17: Thinking content is never sent to another provider.
- E06-C18 [manual]: A real question is answered by both vendors with your own keys.

## Out of scope
- Batch API (why: later token savings)

## Notes
Design 2.17, 2.22; K36, K89. Check the current API documentation when starting.
