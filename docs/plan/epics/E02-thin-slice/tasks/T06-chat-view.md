---
id: T06
epic: E02
title: Show the conversation
status: completed
issue: 116
branch: feature/116/chat-view
pr: 117
---
## Goal
The user can send a message and watch the answer and the tool call.

## Acceptance criteria
- E02-C18: Streamed text updates only the last message, not the whole list.
- E02-C19: A tool call card shows its state and, for a refusal, that it was refused.
- E02-C20: After the window reloads, the view continues from the last event number without missing or doubled events.
- E02-C21 [manual]: With Ollama running, a question is answered in the window.

## Out of scope
- Layout of the wireframes (why: E08)

## Notes
Test with the local model `gemma4:e2b` (supports tool calls). Do not use an Ollama `:cloud` model: it sends the text to ollama.com.
Design 2.12, 2.19.
