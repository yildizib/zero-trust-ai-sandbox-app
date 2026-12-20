---
id: T06
epic: E06
title: Respect capabilities and data class
status: created
issue:
branch:
pr:
---
## Goal
The app never sends content to a provider it is not meant for.

## Acceptance criteria
- E06-C19: A project marked 'local model only' causes no request to a remote provider.
- E06-C20: A provider not allowed for the project's data class is refused before the context is built.
- E06-C21: A model without tool calls is used in chat-only mode.
- E06-C22: When the data class check fails, no request is sent.
- E06-C29: An Ollama model that runs in Ollama's cloud is treated as a remote provider, is refused in a 'local model only' project and is shown as remote.

## Out of scope
- Suggesting a model (why: Phase 1 and later)

## Notes
The local Ollama address also serves cloud models; its model list marks them with `remote_host`. A model whose origin cannot be read counts as remote.
Design 2.17, 3.4; K37.
