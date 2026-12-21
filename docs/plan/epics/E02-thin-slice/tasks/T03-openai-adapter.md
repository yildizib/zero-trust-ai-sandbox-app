---
id: T03
epic: E02
title: Write the OpenAI-compatible adapter
status: completed
issue: 110
branch: feature/110/openai-adapter
pr: 111
---
## Goal
The core talks to Ollama in its own provider-neutral message format.

## Acceptance criteria
- E02-C7: A recorded stream is turned into text parts, tool call parts, usage and an end event.
- E02-C8: A tool call that arrives in several parts is assembled into one call.
- E02-C9: A malformed or cut stream produces an error event and no crash.

## Out of scope
- Other vendors (why: E06)

## Notes
Design 2.17; K36.
