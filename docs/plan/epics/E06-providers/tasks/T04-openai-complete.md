---
id: T04
epic: E06
title: Complete the OpenAI-compatible adapter
status: created
issue:
branch:
pr:
---
## Goal
OpenAI, Ollama and compatible services work through one adapter.

## Acceptance criteria
- E06-C12: The provider contract tests pass with recorded OpenAI and Ollama streams.
- E06-C13: Parallel tool calls and image input are translated in both directions.
- E06-C14: No option that stores data at the provider and no provider-side tool is ever sent.

## Out of scope
- Special features of single services (why: on demand)

## Notes
Design 2.17; K36.
